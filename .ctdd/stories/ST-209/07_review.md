# Code Review: ST-209 PR 1, honest guarantees

Reviewer: Opus, independent session (zone `Full`: guarantees shown to the pilot). It read the code only and ran no test.

- **Scope**: `git diff 90c641d2 dfa96e8b` (90c641d2 is the head of ST-197 PR 2), the work of the first session included.
- **Verdict of the first pass**: changes requested, 3 blocking, 7 major, 9 minor.

## Findings and what was done

| # | Finding | Outcome |
|---|---|---|
| B-1 | `REF-02` read `MISSING`: its test had moved and the spec was not compiled again, so `law verify` could not pass | Fixed: specs compiled again |
| B-2 | The rules of `cycle`, `task` and `document` reported no case; five of them also listed wiring tests that `cargo test` names differently (`#[path]` modules) | Fixed: 8 rules report their cases in `crates/agents/tests`; an outcome takes the id of the code index when only one test can be meant (`align`), which replaces the special module made for REF-02 |
| B-3 | A law whose `\domain` is not its file name escaped the drift check and could read `PASS` | Fixed: refused; a `.spec` of another domain than its file too |
| M-1 | `verify` read the drift before it waited for another run, and the revision after: a law edited in between got a fresh `PASS` | Fixed: lock, revision, then everything it dates |
| M-2 | A new tagged test, an edited minimum or a deleted `\example` was not drift | Fixed: checks, examples and minimum are compared with a fresh build |
| M-3 | The tests that report the cases of the `agents` rules were not checks of these rules: a failing one did not block | Fixed: tagged |
| M-4 | A changed `Cargo.lock` was not `dirty`, against the pilot's definition | Fixed |
| M-5 | An unreadable or broken `.spec` gave no diagnostic, and `compile --check` passed | Fixed |
| M-6 | Called names, reject terms and binders had no exact range | Fixed |
| M-7 | The Verify button showed a green `PASS` when nothing was recorded, or on a dirty tree | Fixed, tested in `laws.test.ts`; not seen in a browser |
| m-1 | On a stale row, `model_checked` is that of the law as it is now | Kept; written in the contract |
| m-2 | Hits left by a killed run could be counted | Fixed |
| m-3 | A malformed hit had no location, and was lost on a refusal | Fixed |
| m-4 | A draft said nothing of another law that does not parse | Fixed |
| m-5 | `law.check` can answer `law_unreadable` | Written in the contract |
| m-6 | A `.spec` without its law could read `PASS` | Fixed: refused |
| m-7 | The app read a missing `stale` flag as fresh | Fixed |
| m-8 | Nothing tested the time and the commands of a record | Test added |
| m-9 | Task states were late | Updated |

## Found while fixing

- The new drift check showed that the tests of the S1 fixture were checks of this repository's `REF-01`: only a top-level `fixtures/` was left out of the code index. Now one at any depth is.
- `s1_two_runs_identical_records` compared counts only, and passed with a case key taken from a clock. It compares the keys now.
- `law.status` rewrote `.git/index` through `git status`. It no longer does.

## Second pass (`git diff dfa96e8b dd40e1e2`): changes requested, 2 major, 11 minor

The first-pass findings are closed. New ones:

| # | Finding | Outcome |
|---|---|---|
| 1 | Major: `align` could give an ignored check the outcome of a macro-made test of the same name | Fixed: the check's file must be mounted by `#[path]`, the module name must match, and an ignored candidate stops the match |
| 2 | Major: the cases of `REF-04`, `REF-05` and `TR-02` varied inputs these rules do not read, to reach 10 | Fixed: real counts 1, 3 and 8. These rules read `VACUOUS`: the minimum is the pilot's decision |
| 3 | The guard of `TR-04` is the comparison with the test's table | Kept; `lang.md` says what a case of a transition is |
| 4 | A law ignored by git was not checked for drift, its `.spec` was verified all the same | Fixed: refused, tested; it closes the small window in `verify` too |
| 5 | `laws/a.law.law` was taken for `a` | Fixed |
| 6 | `law.status` answers `parse_error` for a law of another domain than its file | Written in the contract |
| 7 | The app placed a finding of the `.spec` on the law's text | Fixed, tested |
| 8 | A verify answer without revisions read as fresh in the app | Fixed, tested |
| 9 | A hand edit of some lines of a `.spec` is not drift | Written in the contract: `law.verify` does not read them |
| 10 | Contract sentences missing or not always true | Fixed |
| 11 | An outdated `Cargo.lock` gives `revision_moved` with no reason | Message names `Cargo.lock` |
| 12 | Merging `main` can bring a new tagged test while the skeleton lock holds the `.spec`: drift, and compiling breaks the lock | For S-A5 PR 2, which owns the lock; nothing gates on `law.verify` in PR 1 |

The fixes of the second pass were not reviewed again.

## Known, not fixed

- A test tagged with a rule that does not exist is not shown by `law.status` (it blocks `law.compile`): the finding has no file.
- The code index skips a source file it cannot read, for `status`, `compile` and `check` alike (older than this story).
- `law verify` on this repository runs every test of `anvil`, 461 s on the pilot's Mac: a smaller test target for the checks would be faster (OPEN-209-8).

## Simplification (`ponytail-review`)

Taken: the module made for REF-02 is gone. Left, about 80 lines by the reviewer's estimate: `Row` and `Verdict` are close to each other, `draft` repeats the order of the passes of `front` and `back`, `law_features_tests.rs` copies three helpers. They touch a `Full` zone and change nothing for the user.
