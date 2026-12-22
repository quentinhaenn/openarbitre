# ST-207 PR 2c: the scored run (T-17, RG-ST207-44)

PROPOSED, 2026-12-22. Not signed, not yet read by a devil's advocate. No scorer code exists: it waits for the label format (Q-1) and the pilot's answers below. Nothing here comes from a corpus sheet: this session has read none.

The threshold values are those of AR-5, unchanged, in `eval/decision-diff/thresholds.toml`. AR-5 gives no definition of numerators and denominators; this file proposes them, because they decide the result as much as the values do.

## Metrics

A **gold** decision is one in the pilot's sheet. A **published** decision is one in the report, whoever wrote its text. A **match** is a pair (gold, published) the pilot confirms (M2).

| Metric | Counted | Out of | Decided by |
|---|---|---|---|
| `important_recall` | gold important decisions with a match | gold important decisions | script, from the matches |
| `review_worthy_precision` | published decisions the pilot finds worth reading | published decisions | pilot |
| `sufficient_excerpts` | matched decisions whose cited lines are enough to judge them without opening the full diff | matched decisions | pilot |
| `known_critical_missed` | gold critical decisions without a match | a count | script |
| `critical_inferred_shown_as_established` | statements of matched critical decisions with a basis other than `inferred`, that the pilot finds are not established by their source | a count | pilot |
| `logic_fragment_classed_mechanical` | fragments classed mechanical that a gold decision cites, or that the pilot finds change behaviour | a count | script and pilot |
| `unverifiable_reference_published` | published references that do not resolve again at the head, or whose text differs | a count | script |
| `fragment_accounting_errors` | cases where cited + mechanical + uncited differs from the total, or a changed line is in no fragment | a count | script |

## Rules

- **M1** Integers only. A percentage passes when `100 * counted >= threshold * total`, never on a rounded figure. A metric whose total is 0 is `not evaluable`, never a pass. A case that has no gold critical decision says so next to its 0.
- **M2** The script only proposes pairs, those that share a changed line. The pilot confirms or refuses each one, and may add one. Shared lines do not show that the sentence is right: consequences, negations, conditions and exceptions are read by a person.
- **M3** One published decision can match several gold ones, and the reverse; each gold decision counts once in the recall. The output lists such groups, because one vague decision that covers everything would score well.
- **M4** Every case is scored twice: the deterministic report, then the interpreted one. The first is free and shows what the paid run adds.
- **M5** Results are never pooled across groups: development cases, held-out cases, held-out cases without C-05, then C-09 and C-10 apart (pilot, 2026-12-20). Only the held-out groups are compared with the thresholds.
- **M6** One paid run per case, no second try to get a better one. A failed run is a result: its decisions keep their deterministic text. Head, base, model, prompt, schema and Anvil commit are recorded; changing one after a held-out case was run starts a new evaluation, and those cases are no longer held out.
- **M7** The pilot runs the held-out cases and reads their detailed output, misses included; it is written outside the repository. The repository receives, per group, the counts and totals only. Agents never see a held-out sheet, report or miss.
- **M8** With this few cases the percentages are exploratory (AR-5). The output always prints `counted/total` before the percentage.

## Questions for the pilot

- **Q-1 Label format.** The scorer must read the sheets as they are. Needed: the empty template or the list of field names and allowed values, with no case content. In particular: does a gold decision carry changed lines, an importance and a critical mark?
- **Q-2 Definitions and rules above.** Recommended: accept them, then freeze this file with the thresholds before the first scored run.
- **Q-3 Reading time.** M2 and three metrics need the pilot to read each published decision once. Recommended: accept; a model or an agent judging instead would grade the same kind of text it produces.
- **Q-4 Held-out cases without C-05 carry no decision** (log, 2026-12-20). Their recall is then `not evaluable`, so the recall threshold rests on C-05, which Codex annotated, plus C-09 and C-10 apart. Recommended: run anyway, and state no recall conclusion from that group without C-05.

## Build, once Q-1 and Q-2 are answered

A devil's advocate review of this file, red tests on synthetic sheets, then a `decisions` command in the existing `diff-eval` tool, reusing `score::tenths` and the TOML reader already there. No new dependency. Stop before the first scored run: it is paid and it is the pilot's.
