# ST-117: verify_task_bounds

Full cycle (guard of the tests-first rule), epic E2-B, size M. Depends on ST-110 (body_hash, skeleton, is_test, tree-sitter walk) and ST-115 (lands first). Coder B4 (Sonnet).

## Need

`docs/decisions/tests-first-coder.md` decision 4: after a coder returns, the dispatcher checks that no test file changed (`git diff --name-only`). A file-level check forbids the coder from adding tests in the same file and cannot tell a trafficked test from an untouched one. A test-level check is exact: each locked test must keep its `body_hash` and its skeleton (attributes included, so `#[ignore]` is caught).

## Verdict table

| Finding | Verdict | Evidence |
|---|---|---|
| `verify_task_bounds(diff, allowed_files, locked_test_body_hashes)` exists | false (absent) | no occurrence outside the audit; today's guard is a shell `git diff --name-only` in the decision |
| body_hash alone proves a test is untouched | false as worded | `#[ignore]`, `#[should_panic]` sit outside the body; the lock compares `body_hash` and `skeleton` (ST-110 T-2 puts attributes in the skeleton) |
| locking only the `#[test]` fns is enough | false (blocking, `05_devil.md` B4) | a coder can leave every test intact and shadow `assert_eq!` with a local `macro_rules!`, add `#![cfg(any())]` (the file compiles to nothing), swap a `use x as y` target or edit `tests/common/mod.rs`; all pass a per-test hash. Hence every item and every fixture is locked |
| `bounds.rs` gate file is Full | by `scripts/full-paths.toml` (ST-115), not by omission | `crates/diff/src/bounds.rs` is added to the list by ST-115, which lands first |
| wiring in `agents_chantier.rs` | deferred | `crates/cli/src/wiring/agents_chantier.rs:1208,1255` already read diff zones; calling `verify_task_bounds` there is chantier 4 |

## Acceptance criteria
- AC-1: `verify_task_bounds(changes, allowed, locked) -> Result<(), Vec<Bound>>`; `changes` = `[Change{path, kind: Added|Modified|Deleted|Renamed{from}, before: Option<String>, after: Option<String>}]`; `allowed` = paths or `**` globs (same `glob` as zones); `locked` = `[LockedFile{file, items: [{key, hash}]}]` for Rust and `[LockedBytes{file, sha256}]` for non-Rust files.
- AC-2: `Bound::Outside{path}` for each changed path not allowed (path with `..` or absolute: `Bound::BadPath`); `Bound::LockedChanged{file,name}`, `LockedRemoved`, `LockedFileMoved`.
- AC-3: a comment-only or whitespace-only edit of a locked file passes.
- AC-4: an empty `allowed` allows nothing.
- AC-1b: the signature stays the pilot's, `verify_task_bounds(diff, allowed_files, locked_test_body_hashes)`: `diff` = `changes`, `allowed_files` = `allowed`, `locked_test_body_hashes` = `locked`. The whole-file item locking of AC-5 (uses, macros, helpers, inner attributes) feeds `locked_test_body_hashes`; no fourth parameter.
- AC-5 (B4): a locked Rust test file is locked item by item: EVERY top-level item is hashed (SHA-256 of its token stream, attributes included): tests, `use` declarations, `macro_rules!`, helper fns, consts, inner attributes (`#![...]`). Item key = name (fn, macro, const...), the bound name for a `use`, the attribute text for an inner attribute. The only change allowed to a locked file is a NEW `#[test]` fn; any other new, edited or removed item is `LockedChanged` (or `LockedRemoved`). Helper modules (`tests/common/mod.rs`) are locked files like the rest. Non-Rust fixtures under `tests/` are locked by the SHA-256 of their bytes (`LockedBytes`).
- AC-6: scope is Rust only. TypeScript tests cannot be locked (no item model without ST-111); their guard stays the local `git diff --name-only` of `tests-first-coder.md` decision 4. `docs/decisions/tests-first-coder.md` is amended in this story to say how the two relate.

## Tasks
T-1 scope; T-2 locked tests; T-3 types, ordering and messages.
