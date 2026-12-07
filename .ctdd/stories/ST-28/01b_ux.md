# UX: ST-28 (a text block under the decisions list; no new screen)

## Context of use
The **pilot**, in the PR panel (ST-53, frames 05a to 05c "What it decides") or in the terminal after `arbitre diff summarize`; a few times per PR, right after a push, with little attention left: the question is "what do I have to read again?". The **agent** reads the same text after its own push. Native first: one more block of the existing summary text, and the same fields in the panel.

## Journey (iteration 2 of a PR)
1. Pilot opens the PR: sees the line `since 3fa9c1e: 1 new, 1 removed, 1 modified, 3 settled`. No context change: same view as the decisions list.
2. Reads **to review** only (5 rows at most here: new, modified, lost); settled rows are collapsed to a count and expandable.
3. Gives verdicts through ST-27's gesture. Next push: back to 1.
Forced push: step 1 shows the alert line first (see below); the pilot must re-verdict the lost rows (context change: none, they are in "to review").

## Hierarchy
1. (under 2 s) alert line when verdicts were lost, or a rejected decision reappeared. 2. The counts line. 3. `to review` rows with a marker. 4. `rejected, back`, `removed`, then `settled` (collapsed, expandable: the fields carry the ids). Markers have a text form so colour is never required: `+` new, `-` removed, `~` modified, `~!` modified after acceptance (reopened), `!` rejected and back (own section), `?` verdict lost.

## Text rendering (terminal and summary; the interface shows the same fields)
```
since 3fa9c1e: 1 new, 1 modified, 2 lost, 1 rejected back, 1 removed
! 2 acceptances lost since 3fa9c1e: the decisions file is gone or lost its blocks
to review (3)
  +  adds dependency "sha2" to crates/diff/Cargo.toml
  ~! changes dependency "regex" in Cargo.toml              (accepted before, changed)
  ?  creates module rust:arbitre_diff::delta                (acceptance lost)
rejected, back (1)
  !  adds migration migrations/004.sql                      (rejected before, back after an absence)
removed (1)
  -  removes configuration .github/workflows/old.yml
settled (3): 2 accepted, 1 rejected, unchanged
```
First iteration: `first iteration: 7 decisions, 7 new` (with `(no earlier iteration on record)` when no line exists; valid verdicts still settle). Nothing moved and all settled: `no change since 3fa9c1e: 7 settled`. No previous found and `--since` given but unusable: refusal, `since_unavailable`, naming the sha.

## States
- Empty (no decision in either head): `no structural decision in either iteration`.
- Too large / no decisions on one side: refusal `decisions_unavailable` naming the head and the reason.
- Stale: `diff.delta` answers from stored summaries; a head whose summary is absent is computed offline when present, else refused (ST-64 rules).
- Many rows: the text lists ids and summaries in the decisions order; the interface collapses `settled`.

## Options
- **A (recommended)**: one delta block as above, rows grouped by what the pilot must do (to review / removed / settled). Cost: one renderer (about 40 lines, Gen). Sacrifices: no per-category grouping.
- B: the full decisions list with a badge per row (`new`, `modified`, `settled`). Familiar, but the pilot scans 5 to 40 rows to find 3. Cost: the panel recomputes badges.
- C: a separate "history" view of all iterations. Answers a question nobody asked yet (out of scope).
Recommendation: A in text and fields; the panel may render B from the same fields later.

## Verifiable criteria
- The first line states the previous head (7 hex) and counts; with lost verdicts an alert line comes before everything else.
- Every row of `to review` carries one of `+ ~ ~! ? !`; `settled` rows are never listed in the text, only counted by state.
- The text of a loss reads `N acceptances lost` exactly (singular `1 acceptance lost`), `M rejections lost` after it when M > 0.
- No colour needed to read any state.
