# Review, PR 1: `plan.recompute` (ST-11 T-1, T-2)

Applied adversarially by the implementing session with the `reviewer` axes (spec conformity, tests that can fail, frozen contract, zones) and the `ponytail-review` axes (what to delete); the skills return instructions only, so no separate agent ran. Diff: `crates/plan/src/{recompute,dayarb,lib}.rs`, `crates/plan/tests/{recompute,plan}.rs`, `crates/plan/Cargo.toml`, `CONTRIBUTING.md`.

## Verdict
PASSES. No blocking finding.

## Spec conformity
- RG-ST11-1: `T` is `Day.today` from `propose` (no second clock read); the closed test reads `caps[0].closed` of the capacities `propose` holds (counted: one `events` call per run, cases 1, 10, 12-14); `first_sight` ranks are written before the test (case 9 checks the store position on the second run only). One `write`, empty ops write nothing.
- Port failure: `derive(may_retire = false)` retires nothing; `question_ops(.., create = false)` creates nothing. The retire rule is not duplicated.
- Closed day: no create, no retire, no planned day (case 9 keeps Friday's question open over the weekend; case 10 on an all-day absence).
- Output `skipped` is `""` when not skipped, so it does not collide with `agenda: none` (independent read m-4); the schema allows the empty string.
- Not built, by A-8 (b): `tasks.rs`, signals, launchd, docs.

## Findings
- [minor, fixed] `plan.arbitrate.apply` and `plan.recompute` shared the "create new + retire gone" block: factored into `dayarb::question_ops` (one source), no duplicated flow.
- [minor, fixed] `descriptors_are_offline_and_delete_is_logged_as_delete` lists the action names: `plan.recompute` added. CONTRIBUTING add-only list gets one line.
- [minor, kept] The test helpers (`M`, `inp`, `field`, ...) repeat those of `tests/arbitrate.rs`: two copies, below the three that call for a shared helper (AGENTS.md DRY).
- [accepted] The midnight case (`T` read twice) has no test: `SimClock` moves only by hand between calls, so a second read inside one run cannot be observed. The invariant holds by construction (no `today(..)` call in `recompute.rs`).

## Ponytail
Nothing to delete: one new file of 45 lines, one extracted helper, no trait, no dependency, no option. `question_ops`'s `create` flag is the single point where a port failure differs from `apply`.

## Tests that fail when the code is wrong
Each behaviour broken once, the named tests fail (see the PR body, "Wrong case tried"). Case 17 (random days, clock jumps, calendar on and off) fails on every variant that touches the stored set.

## Independent review
Separate session, diff `origin/main...HEAD`, `reviewer` and `ponytail-review` axes applied by hand (the skills return instructions only). No blocking finding, no code change.

- `question_ops` extraction: `plan.arbitrate.apply` keeps its behaviour (`create = true`, `asked` from the helper, `retired` still `stored.retire.len()`). Wrong cases tried on the shared function: never create (arbitrate 12 tests fail, recompute 13), drop the retire ops (arbitrate 3, recompute 5). Both actions' tests catch each.
- `plan.recompute`: `write` gets an empty `own`, so no planned day can be written; one `propose` call, hence one calendar read and one clock read. Wrong cases tried in `recompute.rs`: `create` forced on a port failure (3 tests fail), closed-day skip removed (4 fail).
- ST-13 rules (two options, id checked over every stored status, retire only on none or read agenda, reopened never recreated) live in `question::derive`, untouched and not duplicated.
- CONTRIBUTING add-only: one line added, nothing reworded.
- Over-engineering: none; why-comments: one line each, pointing to the story.
- Ran: `cargo fmt --check`, clippy `-D warnings` on `arbitre-plan` and `arbitre` (all targets, all features), `cargo test -p arbitre-plan --all-features`, `cargo test -p arbitre --all-features --test conformance --test plan -- --test-threads=2`.
