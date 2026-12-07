# Arbitrations for Quentin: ST-26

Defaults below are taken (recorded in `state.json` as "default (pending Quentin)") and the work continues; a different answer is cheap to apply unless noted. G-3 (the labelling) is your gesture, described in `ST-25/04_plan.md`.

## A-1 : Granularity of a decision
- **Question**: one decision per dependency and one per file for the public API, or coarser.
- **Options**: (a) per dependency (`adds dependency "x" to <manifest>`), per file for the public API; (b) per manifest, per crate; (c) per changed file.
- **Recommendation**: (a). It is the granularity of AC-16.1's example and lets you reject one dependency without the others; (b) hides what you would reject; (c) is the 40-file list again. The harness scores units, so the choice does not move any number; it changes how many lines you read (a PR adding six dependencies gives six).

**Answer (Quentin, 2026-12-07):** default kept.

## A-2 : Risk when a repository declares no zone
- **Question**: what `risk` shows when no `zones.toml` exists (every external repository).
- **Options**: (a) `unrated`, a fourth value; (b) `high` (a file no zone covers is `Full`, as the judge reads it); (c) `medium`.
- **Recommendation**: (a). (b) makes every decision of a plain repository "high": a risk that carries no information is worse than none. Costs the interface a fourth label ("not rated"). In a zoned repository an uncovered file stays `Full`, so `high`. The invariants file is `high` everywhere.

**Answer (Quentin, 2026-12-07):** default kept.

## A-3 : Recall and precision targets
- **Question**: ST-26 must "reach objectives on the harness"; which numbers (ST-25 A-7 left them to this story).
- **Options**: (a) 80 % recall and 70 % precision per measured category on `dev`, plus beating the path baseline on precision with recall not lower; (b) decide after the first baseline numbers exist, before round one of T-6; (c) the baseline comparison alone.
- **Recommendation**: (a) as the default, and (b) as the moment you can change it: T-6 prints the baseline table first, and I ask once more with it in front of you. Any absolute number set before a measure is a guess; the baseline comparison is the part that needs no guess, so it stays whatever you answer.

**Answer (Quentin, 2026-12-07):** default kept.

## A-4 : Size limit (RENVOI-9)
- **Question**: how large a change `decisions` is computed for.
- **Options**: (a) up to 1000 changed files, above that the summary has verdict and rules but no decisions, with `decisions_error = "change_too_large"`; (b) no limit; (c) 300.
- **Recommendation**: (a). A refusal that says why beats a slow hook or a truncated list nobody notices. 1000 is a round figure, not a measurement (the eval set has at most 40 files per case); T-3 times a real extraction, and the limit moves with that figure.

**Answer (Quentin, 2026-12-07):** default kept.

## A-5 : Definitions awaiting your validation (AMB-18, CONFLIT-15)
- **Question**: the cadre marks both "à valider". AMB-18: a decision `violates` if a violation falls on its locations, `respects` if a rule covers them without violation, `uncovered` otherwise. CONFLIT-15: cosmetic = formatting, comments, renaming non-exported symbols; renaming a public item is a decision.
- **Options**: (a) both as written, matched **by file** (a violation anywhere in one of the decision's files counts); (b) AMB-18 by the decision's own lines (needs diff hunks, a follow-up); (c) change either definition.
- **Recommendation**: (a). By file is how ST-25 scores and what the checker can answer today; its cost is a pre-existing violation in a touched file marks the decision `violates` (the verdict already fails for it). (b) when you see that noise on real PRs.

**Answer (Quentin, 2026-12-07):** default kept.

## A-6 : A `test` split below target
- **Question**: the `test` split is run once; if a target is missed, what happens.
- **Options**: (a) the numbers are recorded as they are, no retuning on `test`, the PR stays a draft and you decide; the summary wiring (PR 4) waits; (b) merge anyway with the numbers; (c) retune and run again.
- **Recommendation**: (a). (c) turns the held-out split into a second `dev`; (b) puts an extractor you have not accepted in front of the pilot. A miss is a result: more labelled cases, or a looser target, is your call.

**Answer (Quentin, 2026-12-07):** default kept.
