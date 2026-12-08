# ST-102: end dates on epics, not repositories (story sheet)

Pilot decision (Quentin, 2026-12-08): "a repository has no end date". ST-86 PR 2 (#349, merged the same day) gave each repository an end date (`agents/end/<repo>`). What the pilot meant is an end date per **epic**; a project end comes later, with per-project totals. Full cycle: it changes a shipped, contract-listed action and read (`docs/contract/ST-86.md`). Sources: `.ctdd/stories/ST-86/` (01 RG-86-5, 02 D-1 to D-3, 05), `crates/cli/src/wiring/agents_dates.rs`, `agents_roadmap.rs`, `agents_epic.rs`, `crates/web/ui/src/left.ts`, `screens/Progress.tsx`.

## Need
The pilot sets a date where the work is planned: on an epic. He sees on What's left whether an epic ends after its milestone target (the milestone cannot hold) or is overdue.

## User story
**US-1.** As the pilot, I set or clear an end date on an epic in What's left, and I am told in words when that end is after the milestone's target or already past, so that I move the epic or the milestone.

## Acceptance criteria
- **RG-102-1 Set.** `agents.roadmap.dates.set` accepts a third pair, `epic` (the epic name, the record id) and `end` (`YYYY-MM-DD`, or empty to clear). Stored as `agents/epic-end/<epic name>` field `end`. Same pilot-only gate, same `date_invalid`, same idempotence, clearing skips the existence check. Unknown epic name: refusal `epic_unknown` (existing id, `agents_epic.rs`).
- **RG-102-2 Read.** Each epic row of `agents.roadmap.left` gains optional `end` (absent when none), `after_target` (true only when the epic has an end, its milestone has a target and end > target) and `overdue` (true only when the epic has an end, end < today in the local calendar day, and the epic is listed, so it has a story left). Flags are recomputed at each read, never stored. The digest appends ` Ends 2026-12-20.`, ` After the milestone target 2026-12-15.`, ` Overdue.` to the epic's part. No target, no end: output equals today's.
- **RG-102-3 Interface.** Each epic row in What's left shows `Ends 20 Dec 2026` or `No end date`, an `<input type="date">` labelled `End of <epic title>` (same `DateInput`, same blur/Enter rule), and the words `after the milestone target` / `overdue` (text, not colour only). The repository End input and its row are gone.
- **RG-102-4 Repository end retired (deprecation, see A-1).** No interface input, no emission: `agents.roadmap.left` never writes `end` on a block nor `after_end` on a milestone row again; `dates.set` with `repo`/`end` still validates and stores (documented deprecated, effect none); `agents/end/*` records are kept and ignored. The milestone `after_end` flag and its words leave the interface.
- **RG-102-5 Docs.** `docs/contract/ST-102.md` (add-only entry and the deprecation), `docs/glossary.md` (epic end, repo end deprecated), the `ponytail:` line of `agents_dates.rs` replaced by one about the project end.

## Frozen contract finding
`CONTRIBUTING.md` "Frozen contract" and `docs/contract/README.md`: additions are add-only (error ids never removed; records and fields add-only, per the `docs/contract/ST-86.md` style). **Removing the action inputs `repo`/`end`, the record `agents/end/<repo>` or the fields `end`/`after_end` is not allowed without a foundation amendment**, however recent. So: deprecate (kept, hidden, documented). The read fields are optional ("absent when none"), so never emitting them stays inside the declared contract; the inputs stay accepted; records stay. A removal can be granted later by an explicit amendment (A-1).

## Open questions, with defaults
- **A-1 Remove or deprecate the repository end?** Default **deprecate** (above). If the pilot grants an amendment (only our own UI used it, shipped hours ago): a follow-up deletes the input pair, the record reads and the descriptor fields in one PR.
- **A-2 Where to store the epic end?** Default **a separate record `agents/epic-end/<epic name>`**, like the milestone target: `agents.epic.open` rewrites the epic record and could drop a field on re-declaration; the epic layout stays untouched.
- **A-3 Which flags?** Default **both `after_target` and `overdue`**; the forecast (ST-86 PR 3: slack, verdicts) stays out. `overdue` uses the local calendar day (A-6 of ST-86).
- **A-4 End on a finished epic?** Default **kept, not shown** (What's left lists epics with a story left only).
- **A-5 Project end.** Out of scope; arrives with per-project totals.

## Out of scope
Forecast, slack, project end, deleting orphan records, epic end in the Gantt (PR 4 reads it later), a milestone-level end.
