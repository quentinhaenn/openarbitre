# ST-86 PR 2: specs (dates)

Scope: RG-86-5 of `01_story.md` only (PRs 3 and 4 get their own sheets). Sources: `01_story.md` sections 3, 4 (A-2, A-6), 8; `crates/cli/src/wiring/agents_roadmap.rs` (PR 1, merged #312); `agents_epic.rs` (record pattern, `pilot_only`); `docs/contract/ST-95.md` (add-only style). Capacity per environment already ships in `plan` (ST-95, `plan.capacity.*` with `environment`); PR 2 does not touch it, PR 3 reads it.

## Glossary
| Term | Definition |
|---|---|
| target | optional whole day `YYYY-MM-DD` (A-6) a milestone should be done by |
| end | optional whole day the work of one repository should be done by (D-2) |
| milestone key | the milestone text epics already carry (trimmed, 1 to 80 characters, as ST-63), matched exactly: case-sensitive |

## Decisions taken here
- **D-1 Records.** `agents/milestone/<milestone key>` holds `target`; `agents/end/<repo>` holds `end`. **Milestones are global across repositories (pilot decision 2026-12-08: an epic can be cross-repo): one milestone text has one target date in every repository block where it appears.** The `end` key is the epic's stored `repo` text exactly (`/a/b/` and `/a/b` are two keys). One field each, no list, no link to epics (A-2). A milestone with epics and no record reads `no target`. A record whose milestone has no epic any more is kept and ignored by the read (no cleanup action: YAGNI).
- **D-2 The end date is per repository, not per project (superseded by ST-102: per epic).** A module cannot read the foundation's projects (CADRAGE); the server already groups by repository and the pilot deferred server-side project totals (2026-12-07). The interface shows the end on the repository's block. Story A-2 left "a field on the project record" to be decided at specs: decided, not on the project record. Upgrade path: a project end once totals per project exist.
- **D-3 Setting a date is an action of the module, pilot only** (`pilot_only` and `mutating`, as `agents.epic.drop`): one action, `agents.roadmap.dates.set`.

## RG-86-5.1 Set a date `@Invariant`
`agents.roadmap.dates.set` takes exactly one of (`milestone`, `target`) or (`repo`, `end`); `target` / `end` is `YYYY-MM-DD` or the empty text (clears the record). Clear and missing are told apart by input presence: `target: ""` clears, no `target` with a `milestone` is `dates_invalid`. Output: `{ kind, key, date }` (`date` empty after a clear).
- Both pairs, neither, or a key without its date field: refusal `dates_invalid` naming the missing or extra field.
- A date that is not a real calendar day (`2026-13-40`, `2026-02-30`, a time part): refusal `date_invalid` naming `target` or `end`. Parsed by `jiff::civil::Date`, then required to print back identically (so `2026-1-5` is refused).
- A `milestone` no epic carries (any repository): `milestone_unknown`; a `repo` no epic carries, as stored: `repo_unknown` (PR 1 refusals, same texts). Read from `records("epic")` only. **Clearing skips this check** (a date left on a vanished milestone or repository can be cleared). A past date is allowed (PR 3's forecast says late).
- From a session (not the pilot): refused `not_pilot_action` by the existing gate; nothing written.
- Idempotent: the same date twice stores one record and the answers are equal. Clearing an absent date succeeds.
- AC: milestone `Cockpit` with no `target`: `dates_invalid`, record kept; two repositories with epics of milestone `Cockpit`: one set shows the same target in both blocks; `cockpit` (other case) is `milestone_unknown`; repo `/a/b` when the epic stores `/a/b/`: `repo_unknown`; clear of a milestone with no epic left: ok; set `Cockpit` `2026-12-20`, read: `target 2026-12-20`; set `2026-13-40`: `date_invalid`, record unchanged; set `Cockpit` with `""`: the read has no target; milestone `Nope`: `milestone_unknown`.

## RG-86-5.2 The read carries the dates `@Invariant`
`agents.roadmap.left` gains, add-only: `target` (text, absent when none) on each milestone row; `end` (text, absent when none) on each repository block; `after_end` (boolean, true only when the milestone has a target, its block has an end and target > end) on each milestone row. Counts, totals and PR 1's filters are unchanged.
- Order of milestones inside a block (RG-86-2): by `target` ascending (ISO text compares as dates), those without a target last, then declaration order (stable). With no date at all the output equals PR 1's byte for byte.
- The digest `text` appends ` Target 2026-12-20.` to a milestone line that has one and ` After the end date 2026-12-15.` when `after_end`; a block with an end adds `<repo>: end 2026-12-31.` once. No other wording changes.
- A stored value that does not parse (hand-edited record): the date is dropped from the read and `reason` says `dates not read for <n> records`; never a failure of the whole read.
- AC (fixtures): milestones declared `Alpha`, `Beta`, `Gamma`; targets Beta `2026-12-20`, Alpha `2026-12-25`: order `Beta, Alpha, Gamma`. Block end `2026-12-22`: Alpha `after_end true`, Beta `false`, Gamma no `target`, no `after_end`.

## RG-86-5.3 Interface `@Behavior`
In "What's left" each milestone row shows its target (`Target 20 Dec 2026`, or `No target`) with an `<input type="date">` labelled `Target of <milestone>`, and each repository block an input labelled `End of <repo>`. The date is shown from its Y/M/D parts with a fixed locale (never `new Date("YYYY-MM-DD")`, which shifts by the local offset). The input posts on blur or Enter only when its value is a full ISO date or empty; typing writes nothing; empty clears the record. Inputs are disabled, with the wording of other pilot-only controls, when the service lacks the action (`can([SET]).real`). A milestone with `after_end` shows the words `after the end date` (text, not colour only).
- AC (UI tests): the fixture renders `Target 20 Dec 2026` and an input of value `2026-12-20`; changing it posts `{ milestone, target }`; a row without a target says `No target`; `after_end` renders the words; greyed without the action.

## Contract additions (add-only), written in PR 2 to `docs/contract/ST-86.md` (ST-89; `CONTRIBUTING.md` untouched) and `docs/glossary.md`; `agents.roadmap.dates.set` also in `crates/cli/tests/pilot_only/ST-86.txt`
Action `agents.roadmap.dates.set`; refusals `date_invalid`, `dates_invalid`; fields `target`, `after_end`, `end` of `agents.roadmap.left`; records `agents/milestone/*`, `agents/end/*`. No existing field, type, port or error id changes.

## Out of scope
Forecast, slack, verdicts, alerts, `after` (PR 3); Gantt and colours (PR 4); a date on the epic; a project-level end; deleting orphan records; reminders.

## Wrong cases to try (AGENTS.md)
Parse accepting `2026-1-5`; `after_end` with `>=`; "no target" sorted first; a clear that leaves the record; the action not `pilot_only`.
