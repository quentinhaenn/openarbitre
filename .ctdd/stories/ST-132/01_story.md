# ST-132: ctdd, skeleton_lock seals the red tests

Chantier 4, epic E4.1. Audit 4.1.4, Design C pass 2. Needs ST-130; needs chantier 2 for the real `body_hash`.

## Need
`docs/decisions/tests-first-coder.md` says "make these green without touching a test" and guards it with a local `git diff --name-only`. That catches a changed test file, not a weakened assertion in a file the coder may legitimately add other tests to, nor a deleted test. The seal is per test function.

## Verdicts
| Finding | Verdict | Evidence |
|---|---|---|
| 4.1.4 nothing stops the coder weakening skeleton tests | confirmed | `precheck.rs:105-151` reads `Changed.added` (added lines) only; a removed or edited assert never appears; `weak_assertions_only` is per file, on added lines |
| red tests must compile and fail at the end of skeleton | confirmed missing | no phase hook runs them; `agents_chantier.rs` has no skeleton precheck (only `precheck_sheet` and `precheck_code`) |
| `skeleton_lock` through `codegraph` body_hash | blocked on chantier 2 | `crates/codegraph` and `verify_task_bounds` do not exist (`grep -rn body_hash crates` finds nothing) |

## Rules
**RG-132-1 Seal.** At the `skeleton` submit, every test function added since the sheet base is sealed: `Locks { "<path>::<name>": "<body_hash>" }`, stored as `.ctdd/stories/<ID>/locks.json` (sorted keys, one line) and committed by the skeleton session.

**RG-132-2 Red or refused.** A sealed test that passes when run at seal time is `vacuous_red` and refuses the submit. A test that does not compile refuses it too (`red_not_compiling`).

**RG-132-3 Bounds in the code phase.** At the `code` submit, against the seal: a sealed test whose hash changed is `sealed_changed`; one missing is `sealed_removed`; a changed file outside the union of the tasks' `Files` (story dir, `Cargo.lock`, locks.json excluded) is `file_outside_tasks`. New tests the coder adds are allowed.

**RG-132-4 One hash source.** `ctdd` takes the hash as data (`TestFn { path, name, body_hash }`). The caller gets it from `codegraph` once chantier 2 lands; until then from a text normaliser (whitespace and comments stripped, `ponytail:` ceiling: textual, not AST).

**INV-132-1 Locks are replayable.** `Locks` text round-trips: `parse(print(l)) == l`, malformed text is an error naming the position.

## Acceptance criteria
- AC-1 A skeleton submit seals and stores the locks; a green test blocks it.
- AC-2 A code submit that edits a sealed assertion is refused with the test id; adding a test is accepted.
- AC-3 Contesting a test goes through the owner (tests-first-coder item 3): the owner re-seals in its own commit, the locks diff shows it in the PR.

## Out of scope
Running the tests (the wiring runs `cargo test` and passes `RunResult`); the `diff` crate's own `verify_task_bounds` (chantier 2): when it lands, `verify` delegates to it (T-3 note) and the duplicate goes.

## Dependencies
Chantier 2 (`body_hash`, `verify_task_bounds`): soft, the text normaliser covers the gap. Chantier 1: none.
