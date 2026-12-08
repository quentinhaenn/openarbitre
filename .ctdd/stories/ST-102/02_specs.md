# ST-102: specs

Rules RG-102-1 to 5 are in `01_story.md`; this file fixes details and wrong cases. Same style as `.ctdd/stories/ST-86/02_specs.md`.

## Glossary
| Term | Definition |
|---|---|
| epic end | optional whole day `YYYY-MM-DD` an epic should be done by; one record per epic name |
| after_target | the epic end is later than its milestone's target (both set) |
| overdue | the epic end is before today (local calendar day) and the epic still has a story left |

## Decisions
- **D-1** The epic end is the field `end` of `agents/epic/<name>`, empty text when cleared. `epic.open` writes it empty at creation only. `epic.list` rows expose it when non-empty.
- **D-2** `dates.set` has two exclusive pairs: (`milestone`,`target`) and (`epic`,`end`); anything else is `dates_invalid`. Output `{kind, key, date}`, `kind` = `epic` or `milestone`.
- **D-3** Existence: `state(EPIC, name)` filtered on `Present`; `epic_unknown` when absent and setting; clearing a missing epic writes nothing.
- **D-4** `Dates` keeps `targets` and `unread`; `agents/end` is not read.
- **D-5** `remaining` takes `today: &str` (`arbitre_plan::today(ctx.clock)`) and computes `after_target`/`overdue` on epic rows; block `end` and milestone `after_end` are gone.
- **D-6** Digest: epic ends are appended to their milestone line.

## Rules (testable)
- **RG-102-1** set, read, clear, idempotent; unknown and dropped epic: `epic_unknown`; bad day `date_invalid`; `{epic, target}`, `{milestone, end}`, `{repo, end}`: `dates_invalid`; re-open keeps the end; drop then re-create has none.
- **RG-102-2** target 12-15: end 12-20 `after_target true`, end 12-15 false; no target: key absent; clock 2026-12-20T23:30Z in Europe/Paris: end 12-20 `overdue true`, 22:30Z false; no end: no flag; a milestone with only a target has no `after_end`.
- **RG-102-3** UI: words, label `End of <title>`, post `{epic, end}`.
- **RG-102-4** a legacy `agents/end/<repo>` record changes nothing in the read.

## Contract
`docs/contract/ST-102.md`.

## Wrong cases to try
`after_target` with `>=`; `overdue` with `<=`; `overdue` on UTC instead of the local day; flags without an end; the epic pair clearing by deleting the record; `epic_unknown` skipped for a dropped epic; `epic.open` not writing the empty `end` at creation.
