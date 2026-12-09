# ST-117: verify_task_bounds

Full cycle (guard of the tests-first rule), epic E2-B, size M. Depends on ST-110 (body_hash, skeleton, is_test).

## Need

`docs/decisions/tests-first-coder.md` decision 4: after a coder returns, the dispatcher checks that no test file changed (`git diff --name-only`). A file-level check forbids the coder from adding tests in the same file and cannot tell a trafficked test from an untouched one. A test-level check is exact: each locked test must keep its `body_hash` and its skeleton (attributes included, so `#[ignore]` is caught).

## Verdict table

| Finding | Verdict | Evidence |
|---|---|---|
| `verify_task_bounds(diff, allowed_files, locked_test_body_hashes)` exists | false (absent) | no occurrence outside the audit; today's guard is a shell `git diff --name-only` in the decision |
| body_hash alone proves a test is untouched | false as worded | `#[ignore]`, `#[should_panic]` sit outside the body; the lock compares `body_hash` and `skeleton` (ST-110 T-2 puts attributes in the skeleton) |
| wiring in `agents_chantier.rs` | deferred | `crates/cli/src/wiring/agents_chantier.rs:1208,1255` already read diff zones; calling `verify_task_bounds` there is chantier 4 |

## Acceptance criteria
- AC-1: `verify_task_bounds(changes, allowed, locked) -> Result<(), Vec<Bound>>`; `changes` = `[Change{path, kind: Added|Modified|Deleted|Renamed{from}, before: Option<String>, after: Option<String>}]`; `allowed` = paths or `**` globs (same `glob` as zones); `locked` = `[Locked{file, name, body_hash, skeleton}]`.
- AC-2: `Bound::Outside{path}` for each changed path not allowed (path with `..` or absolute: `Bound::BadPath`); `Bound::LockedChanged{file,name}`, `LockedRemoved`, `LockedFileMoved`.
- AC-3: a comment-only or whitespace-only edit of a locked test passes.
- AC-4: an empty `allowed` allows nothing.

## Tasks
T-1 scope; T-2 locked tests; T-3 types, ordering and messages.
