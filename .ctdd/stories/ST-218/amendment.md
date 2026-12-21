# ST-218 amendment: `tmp()` returns a guard (to sign)

Frozen scope: test tooling under `crates/cli/tests/support/` and `crates/cli/tests/conformance.rs` (`CONTRIBUTING.md`, "Frozen contract"; thawed during the engine-first rebuild: the change states itself here and its migration in the code PRs). Copy also in `docs/contract/ST-218.md`. Amended by I-3, I-4, I-6, I-7 and by the pilot's decision of 2026-12-21 (log #540): `CARGO_TARGET_TMPDIR` is the single root, with the explicit list of section 4 as the only exclusions. The observer API, the surface contract (`Env`, `Called`, `Surface`) and the fake module do NOT change; the conformance helpers' signatures and `support/agents.rs` DO (section 3).

## 1. Before (`crates/cli/tests/support/mod.rs:40-51`)

```rust
/// Fresh empty directory under the system temp dir.
pub fn tmp(tag: &str) -> PathBuf {
    static N: AtomicUsize = AtomicUsize::new(0);
    let d = std::env::temp_dir().join(format!(
        "anvil-st03-{tag}-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}
```

## 2. After (added by PR 1 as `tmp_guard` and `tmp_outside_repo`; the last PR deletes the old `tmp` above and renames `tmp_guard` to `tmp`)

```rust
/// Fresh empty directory, removed with its content on drop (ST-218). Not removed on
/// `mem::forget`, abort or kill.
#[derive(Debug)]
pub struct Tmp(PathBuf);

impl std::ops::Deref for Tmp {
    type Target = Path;
    fn deref(&self) -> &Path {
        &self.0
    }
}

impl AsRef<Path> for Tmp {
    fn as_ref(&self) -> &Path {
        &self.0
    }
}

impl Drop for Tmp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Under `CARGO_TARGET_TMPDIR` (inside the checkout's `target/`); the system temp dir when Cargo
/// does not set it (unit tests, benches).
pub fn tmp_guard(tag: &str) -> Tmp {
    make(option_env!("CARGO_TARGET_TMPDIR").map_or_else(std::env::temp_dir, PathBuf::from), tag)
}

/// System temp dir, outside any repository: only the tests of `scripts/tmp-outside-repo.txt`.
pub fn tmp_outside_repo(tag: &str) -> Tmp {
    let t = make(std::env::temp_dir(), tag);
    assert!(!t.ancestors().skip(1).any(|a| a.join(".git").exists()), "{t:?} is inside a repository");
    t
}

fn make(root: PathBuf, tag: &str) -> Tmp {
    static N: AtomicUsize = AtomicUsize::new(0);
    loop {
        let d = root.join(format!(
            "anvil-st03-{tag}-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        match std::fs::create_dir(&d) {
            Ok(()) => return Tmp(d),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => panic!("tmp {}: {e}", d.display()),
        }
    }
}
```

The last PR renames `tmp_guard` to `tmp`; `tmp_outside_repo` keeps its name. No environment variable selects the root.

## 3. Other frozen lines that change (I-6), exact

`crates/cli/tests/conformance.rs` (conformance helpers). `Env` (`support/surfaces/mod.rs:14`) stays as is; the helpers return the guard beside it.

| Line | Before | After |
|---|---|---|
| 29 | `fn fresh(tag: &str, observer: &Observer) -> Env {` | `fn fresh(tag: &str, observer: &Observer) -> (Tmp, Env) {` |
| 33-36 | `let env = Env { store: tmp(tag).join("anvil.db"), vars };` | `let dir = tmp_guard(tag); let env = Env { store: dir.join("anvil.db"), vars };` |
| 40 | `env` | `(dir, env)` |
| 60 | `fn copy(env: &Env, tag: &str) -> Env {` | `fn copy(env: &Env, tag: &str) -> (Tmp, Env) {` |
| 61 | `let store = tmp(tag).join("anvil.db");` | `let dir = tmp_guard(tag); let store = dir.join("anvil.db");` |
| 63-66 | `Env { store, vars: .. }` | `(dir, Env { store, vars: .. })` |
| callers 146, 168, 187, 199, 200, 219, 250, 286, 326, 339 | `let c = fresh(..)` / `copy(..)` | `let (_dir, c) = fresh(..)` / `let (_d, x) = copy(..)` (never `_`) |

`crates/cli/tests/support/agents.rs` (under frozen `support/`): `ctx_bare` (line 93) becomes `ctx_bare_in(home: Tmp)` (same body, `let home = tmp(tag);` removed) and `ctx_bare(tag)` is `ctx_bare_in(tmp_guard(tag))`; `ctx(tag)` is unchanged in form; a new `ctx_outside_repo(tag)` is `ctx_bare_in(tmp_outside_repo(tag))` plus the two `accept_cards` lines of `ctx`. `Ctx` gains a last field `_dir: Tmp` (so a `Ctx` keeps its home alive; no `Ctx` literal outside this file). The other helpers that bind `tmp()` and return a struct (`source.rs ctx_in`) get the same last field in their own file (not frozen). `crates/cli/tests/tmp_guard.rs` is new (Gen).

Not frozen, same PRs, no signature needed: the 90 call sites and the non-frozen fixture helpers (`04_plan.md` T-2).

## 4. Tests that keep the system temp dir (new, pilot decision 2026-12-21)

The single root is `CARGO_TARGET_TMPDIR`, which sits inside a git checkout (`target/` of a worktree; `target-a`..`target-orch` at the root of the main checkout). Two tests change outcome inside a repository and use `tmp_outside_repo` (same guard, same drop, system temp dir). Checked on `origin/main` `b1c0ff48`; list in `scripts/tmp-outside-repo.txt`:

| File and line | Test, helper | Why it must be outside a repository |
|---|---|---|
| `crates/cli/tests/diff.rs:197` | `a8_module_off_outside_repository_and_subdirectory`, `tmp("a8-outside")` | runs `anvil diff check` with this directory as cwd and asserts `not inside a git repository`; `git rev-parse --show-toplevel` (`crates/diff/src/repo.rs:60`) would find the checkout |
| `crates/cli/tests/agents_exec.rs:491` | `a_copy_git_cannot_read_decides_nothing`, `ctx("git")` becomes `ctx_outside_repo("git")` (`support/agents.rs`) | overwrites `.git/HEAD` of the copy with garbage and asserts `gesture_copy_unreadable`; git skips a directory whose `.git` is not a valid repository and climbs, so inside a checkout it would read the outer repository |

Not on the list, checked: `crates/ctdd/src/rt.rs:82` starts at `CARGO_MANIFEST_DIR`, which Cargo sets for every test and which child processes inherit; no CLI test unsets it and no ctdd test uses this helper. `location.rs:66` and `serve.rs:793` use the temporary as cwd with a relative store, no repository discovery. Every other test that runs git `git init`s its own repository inside the temporary (a nested repository is its own top level), or builds a plain directory and asserts nothing about discovery (`gate_repo_reads.rs:158` checks a subdirectory of a nested repository).

How each category is determined: the list is static (grep audit above, re-run by the PR author with the patterns `rev-parse|not inside a git|current_dir|\.git` plus any cwd = temporary). It cannot rot silently, by three checks: (1) `scripts/check-tmp-guard.sh` rule (e): every call of `tmp_outside_repo(` or `ctx_outside_repo(` sits in a function named in the list file, and every listed function contains one; (2) `tmp_outside_repo` panics at run time if an ancestor of the directory holds `.git`; (3) a test that needs to be outside and is not listed fails in the normal run, because the PR step also checks that `CARGO_TARGET_TMPDIR` is inside a repository (`git -C "$CARGO_TARGET_TMPDIR" rev-parse --show-toplevel` must succeed, else the run is blind to this and the step fails). With `CARGO_TARGET_DIR` set outside every repository the check (3) fails on purpose: run the suite with the target directory inside the checkout.



## What changes for a call site

- `let home = tmp("x");` unchanged in form; `home.join(..)`, `&home` as `&Path`, `home.display()` unchanged.
- `tmp(tag).join(..)` and `.canonicalize()` compile but drop the guard at once and the binary rebuilds the directory (`store.rs:55`): 27 sites, listed by the detector (`scripts/check-tmp-guard.sh`), each binds the guard first.
- A `PathBuf` is wanted: `home.to_path_buf()`, only while the guard stays bound; never `.clone()`/`.to_owned()`.

## Pilot signs

Lines: sections 2, 3 and 4. Points: **P-1** `CARGO_TARGET_TMPDIR` is the single root (your decision of 2026-12-21), with the two explicit exclusions of section 4 on the system temp dir (the earlier proposal, default `temp_dir()` with an opt-in extra root, is withdrawn); **P-2** no `into_path`/`keep`; **P-3** the `conformance.rs` and `support/agents.rs` signature changes; **P-4** size L, PR 1 (Full) then Gen batches then a mechanical rename PR (Full). Signature: __________ (pilot), date __________.
