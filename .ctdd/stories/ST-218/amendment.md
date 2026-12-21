# ST-218 amendment: `tmp()` returns a guard (to sign)

Frozen scope: test tooling under `crates/cli/tests/support/` and `crates/cli/tests/conformance.rs` (`CONTRIBUTING.md`, "Frozen contract"; thawed during the engine-first rebuild: the change states itself here and its migration in the code PRs). Copy also in `docs/contract/ST-218.md`. Amended by I-3, I-4, I-6, I-7. The observer API, the surface contract (`Env`, `Called`, `Surface`) and the fake module do NOT change; the conformance helpers' signatures and `support/agents.rs` DO (section 3).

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

## 2. After (added by PR 1 as `tmp_guard`; the last PR deletes the old `tmp` above and renames `tmp_guard` to `tmp`)

```rust
/// Fresh empty directory, removed with its content on drop (ST-218). Root: the system temp dir,
/// or `CARGO_TARGET_TMPDIR` when `ANVIL_TEST_TMP=target`. Not removed on `mem::forget`, abort or kill.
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

pub fn tmp_guard(tag: &str) -> Tmp {
    static N: AtomicUsize = AtomicUsize::new(0);
    let root = match std::env::var("ANVIL_TEST_TMP").as_deref() {
        Ok("target") => PathBuf::from(env!("CARGO_TARGET_TMPDIR")),
        _ => std::env::temp_dir(),
    };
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

`crates/cli/tests/support/agents.rs` (under frozen `support/`): `ctx_bare` (line 94) and the other helpers that bind `tmp()` and return a `Ctx` return `(Tmp, Ctx)`, or `Ctx` gets no change and the helper keeps the guard in a field of the caller's fixture; the exact choice is made in PR 1 per helper and its lines are appended here before the pilot signs that PR. `crates/cli/tests/tmp_guard.rs` is new (Gen).

Not frozen, same PRs, no signature needed: the 90 call sites and the non-frozen fixture helpers (`04_plan.md` T-2).

## What changes for a call site

- `let home = tmp("x");` unchanged in form; `home.join(..)`, `&home` as `&Path`, `home.display()` unchanged.
- `tmp(tag).join(..)` and `.canonicalize()` compile but drop the guard at once and the binary rebuilds the directory (`store.rs:55`): 27 sites, listed by the detector (`scripts/check-tmp-guard.sh`), each binds the guard first.
- A `PathBuf` is wanted: `home.to_path_buf()`, only while the guard stays bound; never `.clone()`/`.to_owned()`.

## Pilot signs

Lines: sections 2 and 3. Points: **P-1** default root `temp_dir()`, `CARGO_TARGET_TMPDIR` opt-in only (replaces "only root"); **P-2** no `into_path`/`keep`; **P-3** the `conformance.rs` and `support/agents.rs` signature changes; **P-4** size L, PR 1 (Full) then Gen batches then a mechanical rename PR (Full). Signature: __________ (pilot), date __________.
