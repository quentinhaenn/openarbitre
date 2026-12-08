# ST-102: specs

Rules RG-102-1 to 5 are in `01_story.md`; this file fixes details and wrong cases. Same style as `.ctdd/stories/ST-86/02_specs.md`.

## Glossary
| Term | Definition |
|---|---|
| epic end | optional whole day `YYYY-MM-DD` an epic should be done by; one record per epic name |
| after_target | the epic end is later than its milestone's target (both set) |
| overdue | the epic end is before today (local calendar day) and the epic still has a story left |

## Decisions
- **D-1** Record `agents/epic-end/<epic name>` (category `epic-end`, field `end`). Key = epic name (`[a-z0-9-]`, 1 to 40). One field, no link; orphan records kept and ignored.
- **D-2** `dates.set` has three exclusive pairs: (`milestone`,`target`), (`epic`,`end`) and the deprecated (`repo`,`end`). `end` sits in two pairs, so the pair is told by which key (`epic` or `repo`) is present. Both keys, none, or a key without its date field: `dates_invalid` (text now names the three pairs). Output `{kind, key, date}` with `kind` = `epic` for the new pair (add-only value).
- **D-3** The epic existence check compares the name with the record id of `records("epic")` (not a text field); `epic_unknown` when absent. Skipped when clearing.
- **D-4** The deprecated pair keeps its checks and `repo_unknown`; it writes `agents/end/<repo>`; its descriptor text starts `Deprecated (ST-102)`. `dates::read` stops reading `agents/end` (the `ends` map goes).
- **D-5** `agents.roadmap.left`: epic rows get `end`, `after_target`, `overdue`. Block `end` and milestone `after_end` are never emitted; their descriptor entries stay, text `Deprecated (ST-102), never emitted.`. Milestone order by `target` is unchanged.
- **D-6** "Today": `ctx.clock` converted to the local calendar day (as other wiring does, via `Clock::timezone`), passed into `remaining` as a `&str` so the function stays pure and testable.
- **D-7** Digest: the epic part gains ` Ends 2026-12-20.` then ` After the milestone target 2026-12-15.` / ` Overdue.`; the `<repo>: end ...` line and ` After the end date ...` are removed.

## Rules (testable)
- **RG-102-1** set epic `epic-2` end `2026-12-20`, read: `end 2026-12-20` on that row; `epic-9` unknown: `epic_unknown`, nothing written; `2026-13-40`: `date_invalid` naming `end`; clear with `""` ok even when the epic vanished; same date twice: one record; both `epic` and `repo`: `dates_invalid`; from a session: `not_pilot_action`.
- **RG-102-2** milestone `Cockpit` target `2026-12-15`, epic end `2026-12-20`: `after_target true`; end `2026-12-15`: false (strict `>`); no target: field absent; today `2026-12-21`, epic with a story left: `overdue true`; end equal to today: false (strict `<`); a stored `end` that does not parse: dropped, `reason` counts it (as today's `dates not read for <n> records`).
- **RG-102-3** (UI) the fixture renders `Ends 20 Dec 2026`, input value `2026-12-20`, label `End of <title>`; a change posts `{ epic: <name>, end }`; words `after the milestone target` and `overdue`; greyed without the action or the Touch ID window; no `End of <repo>` input remains.
- **RG-102-4** a stored `agents/end/<repo>` record: the read has no `end` on the block and no `after_end`; `dates.set` `{repo,end}` still returns `{kind: repo, ...}`.

## Contract additions (add-only), in `docs/contract/ST-102.md`
Input `epic` of `agents.roadmap.dates.set`; output `kind` value `epic`; record `agents/epic-end/<epic name>` (`end`); optional fields `end`, `after_target`, `overdue` on `agents.roadmap.left` epic rows. Deprecated, kept: inputs `repo`/`end`, record `agents/end/<repo>`, read fields `end` (block) and `after_end` (milestone row), never emitted. No error id removed; `epic_unknown` reused. `crates/cli/tests/pilot_only/ST-86.txt` unchanged (same action).

## Wrong cases to try
`after_target` with `>=`; `overdue` with `<=`; flags emitted without an end; the epic pair writing the `end` category; a clear that leaves the record; `epic_unknown` raised when clearing; the deprecated pair still shown in the read.
