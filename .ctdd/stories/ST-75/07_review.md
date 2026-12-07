# ST-75 review (phase 8, light cycle)

Verdict: APPROVED, with the deviation of 01_story.md (zone Full under the light cycle) left for Quentin to confirm in the PR.

## Reviewer (read against origin/main and the story)

| Criterion | Status | Where |
|---|---|---|
| AC-1 default 360 Mon-Fri, 0 Sat-Sun, with and without calendar, after agenda errors | covered | `blocks.rs` st75 default test; `case_46` (kept, passes under the default); `recompute.rs` case 9 |
| AC-2 Saturday set by hand open, blocks apply, Sunday closed | covered | `st75_a_saturday_set_by_hand...` (connected and not) |
| AC-3 weekday at 0 closed in `plan.day` and `plan.week` | covered | `st75_a_weekday_at_0...` |
| AC-4 default moves only unset days | covered | `st75_the_default_changes...` |
| AC-5 refusals write nothing | covered | `st75_an_invalid_weekday...` (checks values after) |
| AC-6 bad stored field unset and `bad_capacity` | covered | `plan.rs` bad stored capacity test, extended |
| AC-7 old assertions kept | covered | `agenda.rs` weekend test now passes base 0 and adds the open Saturday; DST test uses base 0 |

- No contract type changed; `plan.capacity.set` input and `plan.capacity.show` output are add-only (the Today screen calls `{minutes}` unchanged).
- [MINOR] R-1 (fixed): ST-12 A-10 now carries a "superseded by ST-75" line.
- [MINOR] R-2 (open, accepted): `capacity` and `capacity_show` both read `settings/capacity` to get the default; `capacity_show` needs the raw default, `capacity` the effective days. Two reads of one record, no shared helper worth the line.
- [MINOR] R-3: a default of 0 is refused (it would close Monday to Friday); the weekday form is the way. Stated in the action description and the story.
- Not reviewed: no UI, no screen was looked at (none changed).

## ponytail-review

- `dayplan.rs`: yagni: none. One `WeekCaps` array replaces the weekday test in `calendar_day`; the weekend flag and its special case are gone (-6 lines in `day.rs`).
- `dayplan.rs capacity_set_props/capacity_show_props`: shrink considered; they differ in one property each, kept separate over a flag parameter.
- `block::WORDS` made `pub(crate)` instead of a second weekday-word table: reuse, not duplication.
- No new store helper, no new setting record, no new error id.

Lean already. Ship.

## Wrong cases tried

Each broken once, the named test failed: weekend default as the base (default, Saturday, Sunday, week tests, `case_26`, `case_46`); weekday setting ignored; no upper bound on a weekday value; a default of 0 accepted; closed flag removed (agenda, DST, recompute case 9, week tests); unknown weekday accepted; stored weekday field not validated (`plan.rs` bad capacity test).
