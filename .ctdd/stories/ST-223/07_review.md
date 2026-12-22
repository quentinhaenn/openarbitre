# Phase 8 review: ST-223 PR 1 (pure rules)

Scope: `crates/diff/src/{review,lineage,request,merge}.rs` (new), `carry.rs`, `revision.rs`, `compose.rs` (the `superseded` block), their tests, `docs/contract/ST-223.md`, `scripts/full-paths.toml`.
Reviewer: independent, Opus, read-only, on commit `7ce250ef`. Two passes: correctness, then over-engineering. It read git objects and ran nothing: "proved" means traced by hand.

## Verdict

**Changes requested**, one High. All findings are settled below. The fixes were then read twice by a second independent reviewer (Opus, who wrote none of them): see "Counter-review".

## Findings

| F | Severity | Finding | Outcome |
|---|---|---|---|
| F-1 | **High** | A rejection vanished with no act of the pilot: a neighbour on the same block, accepted before the rejected decision was withdrawn, took it over | Fixed. A successor takes over only while it owes, or once accepted after the first lineage record naming it (tightened by N-1, N-2 and N-4). `Entry` and `Lineage` carry a time. Spec: C-3 |
| F-2 | Medium | A hunk moved unchanged in the same file read as `gone`, so accepting the successor of another block cleared the rejection | Fixed: `unmapped`. Ceiling, in the code: a move to another file still reads as `gone` |
| F-3 | Medium | A withdrawn carrier with no lineage record could never be acknowledged, and blocked the PR for good | Fixed: `last_revision` always gives a revision |
| F-4 | Medium | A question on a decision still refused after the pilot accepted that decision | Rule clarified (C-5): the row counts questions on lines; the count itself is PR 2 |
| F-5 | Medium | An unreadable log or lineage could reach the merge row as an empty list | Fixed: `outstanding` takes a `Result` |
| F-6 | Low | An acknowledged decision back with other content was `stale`; D-10 says `to_review` | Fixed (C-2) |
| F-7 | Low | A question on lines that cannot be followed left the gate unanswered | Fixed (C-4) |
| F-8 | Low | Warnings were served as open to override | Fixed, also for a refusal already lifted |
| F-9 | Low | A change accepted through its successor, then removed, is owed once more | Accepted: strict, one acknowledgement clears it. Stated in RG-24 |
| F-10 | Low | An empty `blocks` had two meanings | Reworded in the code and in contract row R-1 |
| F-11 | Low | The role and claim the model gives a source were shown but not in the review revision | Fixed (C-1). What Anvil itself says of a changed line is left out: it holds line numbers that move at each head |

Over-engineering: `Kind` repeated `Verdict`, removed; two public types were named `Outcome`, one is now `Ran`, the other `Resolved`. `outstanding` stays, with the signature of F-5.

For PR 2: the order in which the store lists lineages no longer matters (F-1's time); the wiring needs a public way to get the fates of blocks for questions on lines; an override names codes, not the items behind them (stated in RG-24).

## Sequences worked through by the reviewer

Fourteen, by hand. Three were wrong and are now tests: an accepted neighbour on the same block (F-1), a moved hunk (F-2), a successor with no record (F-3). The other eleven gave the expected result, among them variants V1 to V4 of scenario S4, a loop, a merge of two rejected decisions, and a chain of three.

## Wrong cases tried

- Before the review: 36. 34 caught, one did not compile (the visited set of `owes`), one survived: in `later()` of `carry.rs`, a followed block that can no longer be told. A test was added; it now fails on that case.
- On the fixes: 15. 14 caught, one did not compile (the order of `Acknowledged` in `state`).
- On the counter-review's: 17 different ones (some tried again after a change). 14 were caught at once; three survived and have a test since: an acceptance at the very moment of the naming, a question on older content, the latest of two inherited rejections.

## Counter-review (2026-12-22, on `42854c36`, then on `d6ba8926`)

**First reading: changes requested**, two High. **Second reading: approved once S-1 and its test are in**, with no third reading needed. Both are in, S-2 too. By hand, nothing run by the reviewer.

| Id | Severity | Finding | Outcome |
|---|---|---|---|
| N-1 | **High** | Acknowledging a successor erased the rejection of the decision it came from; against the pilot's precision on C-2 | Fixed: only an acceptance takes over |
| N-2 | **High** | An acceptance older than the rejection took it over, when a branch went back and forth | Fixed, also when the rejection is inherited |
| N-3 | Medium | An acknowledgement closed an unanswered question; against the pilot's precision on C-5 | Fixed |
| N-4 | Medium | A successor that took more lines after its acceptance covered them | Fixed: the acceptance must be of the current revision |
| N-5 | Medium | A rejected part undone, then put back as it was, is no longer owed once the successor of the rest is accepted: it comes back as a new decision, a warning at normal importance | **Not fixed**, accepted by the pilot for PR 1 only, five conditions before PR 2 (specs); stated under "Stated ceilings" of the specs and in contract row R-1: the record holds no content hash |
| N-6 | Low | Successors that do not count, empty revision, a comment | Fixed. The reason `change_removed` of a moved hunk stays: a tested ST-207 choice, no rule here reads it. Two lineage records of the same time: left as they are |
| S-1 | Low | An acceptance or a question of another content closed the question | Fixed (C-5) |
| S-2 | Low | A rejection already settled could be asked for once more | Fixed, one walk instead of two |

PR 2 must give `carriers` the current review revision of every live decision, and the log oldest first.

## Not checked

- Mutation testing: suspended during the sprint.
- Nothing is wired yet: no store, action or screen uses these rules before PR 2 and 3.
