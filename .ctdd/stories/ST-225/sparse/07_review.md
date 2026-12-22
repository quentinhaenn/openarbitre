# Phase 8 review: checks on a sparse checkout (PR #612)

Independent, read only. Pass 1: `29779d05`. Pass 2: `e3d97dbf..ab773baf`.

**Final verdict: APPROVED** (pass 2). Pass 1 was CHANGES REQUESTED (F-1 blocking, F-2 with it).

## Pass 2

| Finding | State at `ab773baf` |
|---|---|
| F-1 hidden TypeScript | Fixed. The guard uses `lang_of`, the function the indexer filters on, plus the laws, the specs and the manifests: everything `front`, `back` and the spec reading of `verify` open. |
| F-2 law test | Fixed. Five refused cases, one per arm of the predicate (Rust and TypeScript for `lang_of`), and a hidden document that passes. |
| F-3 other incomplete scopes | Submodules and `--no-checkout` documented, not fixed. Names that are not UTF-8 are neither. Follow-up. |
| F-4 partial `.spec` written | Fixed: the guard no longer depends on `check`; the test covers both modes. |
| F-5 existence test | Fixed for a directory (`on_disk`, shared with `list`; no test covers that case). Case-insensitive disk: open, rare. |
| F-6 wording | Docs and `laws/README.md` fixed. Hidden code under `fixtures/` still refuses: accepted, on the safe side. PR body: see N-2. |

New, none blocking:
- **N-1 (low, delete):** `repo::is_manifest` (`crates/diff/src/repo.rs:101`) repeats the public `extract::paths::is_manifest` (`crates/diff/src/extract/paths.rs:37`), same body. Remove the new one and call the existing one from `check.rs` and `law.rs`.
- **N-2 (low, before merge):** the PR body is stale. Row 3 omits TypeScript, says any file under `laws/`, and omits `law compile` without `--check`; the count is still 998; the tree is not named (`ab773baf` is tree `111bdfc7`); the review line and the known limits (submodules, `--no-checkout`) need an update.
- **N-3 (low):** the test no longer calls `verify` on a sparse checkout. It is still refused, by reading: `verify` runs `law.compile` with `check` first, and `drifted` finds no `spec_drift` in the refusal, so the error is returned as is. One `verify(&d)` assertion on a refused case would keep that.

Not run in pass 2: cargo, `anvil`. The 1010 passing tests and the wrong cases are the author's report.

## Findings of pass 1

### F-1 (high, blocking): `law compile --check` still passes with hidden TypeScript
`crates/cli/src/wiring/law.rs:298-300` guards `laws/`, `.rs` and `Cargo.toml`. `back` gives every listed file to `index_tree`, which indexes what `anvil_codegraph::lang_of` accepts (`crates/codegraph/src/lib.rs:28`): also `.ts`, `.mts`, `.tsx`. Their symbols and their `// CTDD:` tests enter the same `Index` as the Rust ones.

- Scenario A: `web/a.test.ts` holds `// CTDD: REF-99` above `test('x', ...)`, and no law defines REF-99. Full checkout: `unknown_rule_tag`, an error, `law_check_failed`. Sparse checkout hiding `web/`: not refused, passes.
- Scenario B: a law names `quote`; `Quote` is a Rust struct and a TypeScript interface. Full: `ambiguous`, an error. `web/` hidden: resolves, passes.

`law verify` starts with the same check. This repository has a TypeScript interface, so the case is real.
Fix: replace the `.rs` arm with `anvil_codegraph::lang_of(p).is_some()`, the function the indexer uses, so the two cannot diverge. Add a hidden `.ts` case to the test. Correct the third row of the PR table.

### F-2 (medium): the law test does not hold the predicate
`crates/cli/src/wiring/law_tests.rs:283` hides a `.law` and a `.rs` only. By reading, two wrong versions survive: dropping the `Cargo.toml` arm, and `|_| true` (every sparse checkout refused). Add `Cargo.toml` to the table, and one passing check with only a document hidden, as `base.rs` does for `diff check`.

### F-3 (medium, existing, follow-up): other incomplete scopes still pass
Not caused by this commit, but within the pilot's rule. `refuse_left_out` sees skip-worktree entries only.
- Submodules: `repo::list` drops the directory (`crates/diff/src/repo.rs:90`). Rust code in a submodule, present or not, is never checked and never reported, and `docs/diff-check.md` does not say so.
- `git clone --no-checkout`: the index is empty (0 entries, tried), so `diff check` finds no rules file and nothing left out: "no invariant declared", exit 0.
- A tracked name that is not UTF-8 (Linux): the lossy path does not exist on disk, so `list` drops it silently.

At least document submodules here; the rest can be its own story.

### F-4 (low, follow-up): `law compile` without `--check` writes from a partial scope
With a tagged test hidden, the written `.spec` loses its `\checks` line (`crates/ctdd/src/spec.rs:52-109`). `trace::check` compares rule hashes only, so a later full `--check` does not notice. It writes rather than gives a verdict, so not blocking; guarding both modes would remove the `if check`.

### F-5 (low): existence test looser than `list`
`repo.rs:107` counts any entry at the path as present; `list` also requires that it is not a directory. A hidden `src/a.rs` replaced by a directory of that name is neither listed nor refused. Likewise on a case-insensitive disk, a hidden `src/Foo.rs` counts as present when `src/foo.rs` exists (tried). Both are rare; for the first, use the same condition as `list`.

### F-6 (low): wording
- `docs/diff-check.md:46`: "code or a `Cargo.toml` the rules need" reads as per-rule scope. Any code or manifest in the repository refuses, once a rule exists, including languages that are only listed as `not_checked`. The PR body says it right.
- `law.rs:299`: `ends_with("Cargo.toml")` also accepts `MyCargo.toml`; `check::reads` compares the file name. `laws/` also refuses for a hidden `laws/README.md`, and `.rs` for hidden `fixtures/`, which `back` ignores. These are false refusals on the safe side.
- The PR body does not name the tree its checks passed on (AGENTS.md, verification policy B).

## Checked, no defect found
- `diff check` inputs: the Rust reader reads `.rs` and `Cargo.toml` only; `not_checked` adds `KNOWN`. `check::reads` covers all three. `suspect` and `weakened` come from that same snapshot; `untested_rules` and the base rules are read from git.
- `--base` with a hidden rules file: refused before the base is read. A malformed file on disk still wins.
- `diff summarize` goes through `check_tree` (git objects), not through the guard.
- Plain git 2.56.1: a hand-set skip-worktree bit gives `S`, and `sparse-checkout disable` cleared it and restored the file, so the advice holds. A cone sparse index is expanded to one `S` line per file. A skip-worktree file present on disk is not refused. A linked worktree of a full checkout gives only `H`.
- `assume-unchanged` gives `H`: such a file missing on disk counts as deleted, as documented for deletions.
- `ls-files -t`: git's manual prefers `status --porcelain` and `diff-files` for scripts, but neither reports skip-worktree. `S` is documented as "tracked file that is skip-worktree" and `-z` removes quoting. Acceptable; other git versions were not tried.

## Over-engineering
Nothing to delete. One helper, three uses, no new id or type.

## Not run
No cargo, no `anvil` binary: F-1, F-2 and F-4 come from reading the code. The PR's test counts and wrong cases were not reproduced. Linux, Windows and older git were not tried.
