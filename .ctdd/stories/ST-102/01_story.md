# ST-102: end dates on epics, not repositories (story sheet)

Pilot decision (Quentin, 2026-12-08): "a repository has no end date". ST-86 PR 2 (#349, merged the same day) gave each repository an end date (`agents/end/<repo>`). What the pilot meant is an end date per **epic**; a project end comes later, with per-project totals. Full cycle: it changes a shipped, contract-listed action and read (`docs/contract/ST-86.md`). Sources: `.ctdd/stories/ST-86/` (01 RG-86-5, 02 D-1 to D-3, 05), `crates/cli/src/wiring/agents_dates.rs`, `agents_roadmap.rs`, `agents_epic.rs`, `crates/web/ui/src/left.ts`, `screens/Progress.tsx`.

## Need
The pilot sets a date where the work is planned: on an epic. He sees on What's left whether an epic ends after its milestone target (the milestone cannot hold) or is overdue.

## User story
**US-1.** As the pilot, I set or clear an end date on an epic in What's left, and I am told in words when that end is after the milestone's target or already past, so that I move the epic or the milestone.

## Acceptance criteria
- **RG-102-1 Set.** `agents.roadmap.dates.set` accepts a pair `epic` (epic name) and `end` (`YYYY-MM-DD`, or empty to clear). Stored as the add-only field `end` on the epic record `agents/epic/<name>`. Same pilot-only gate, `date_invalid`, idempotence. Unknown or dropped epic: `epic_unknown`; clearing never raises it. Pairs `{epic, target}` and `{milestone, end}`: `dates_invalid`.
- **RG-102-2 Read.** `agents.epic.list` rows and the epic rows of `agents.roadmap.left` gain optional `end`; the latter also `after_target` (end, milestone target, end > target) and `overdue` (end < local today). Recomputed at each read. The digest appends ` Ends 2026-12-20.`, ` After the milestone target 2026-12-15.`, ` Overdue.`. No target, no end: output equals today's, minus `after_end`.
- **RG-102-3 Interface.** Each epic row shows `Ends 20 Dec 2026` or `No end date`, an `<input type="date">` labelled `End of <epic title>`, and the words `after the milestone target` / `overdue`. The repository End input is gone.
- **RG-102-4 Repository end removed (amendment A-1, `05_devil.md`).** The inputs `repo`/`end` pair, `agents/end/*` reads, block `end` and milestone `after_end` are removed, not deprecated. Old records stay, unread.
- **RG-102-5 Docs.** `docs/contract/ST-102.md` (amendment and additions), `docs/glossary.md`.

## Frozen contract finding
Removal needs a foundation amendment; the pilot granted it on 2026-12-08 (A-1).

## Open questions, with defaults
- **A-1 Remove or deprecate?** Decided: **remove** (amendment granted).
- **A-2 Where to store the epic end?** Decided: **a field `end` on the epic record** (see `05_devil.md`).
- **A-3 Flags.** `after_target` and `overdue`; the forecast stays out.
- **A-4 End on a finished epic?** Kept, not shown.
- **A-5 Project end.** Out of scope; arrives with per-project totals.

## Out of scope
Forecast, slack, project end, deleting orphan records, epic end in the Gantt (PR 4 reads it later), a milestone-level end.
