# ST-242, delivery 2 - Review: the summary, then one decision at a time

Light cycle, size M, zone Gen (interface only: no action, no contract). Proposal: [`01_story.md`](01_story.md), "Level 1", "Where each risk is named", "Level 2", "Level 3", "Banner, route, Back". Approved as in the second mock-up (pilot, 2026-12-22). Look: `captures/b-summary-1440.jpg`, `b-summary-390.jpg`, `b-summary-risk-open-1440.jpg`, `c-decision-1440.jpg`, `c-decision-390.jpg`.

## Need

The page opens on a summary (purpose, risks and blockers, decisions, merge), then shows one selected decision, then depth on demand. No blocker or risk hidden, same guarantees on evidence.

## Acceptance criteria

- **AC-1 Level 1.** Without `g` in the address: title and purpose, "Risks and blockers", the ranked decisions, "Other decisions" (`GateSection`, unchanged), then the depth folds. No `article`, no `diff.excerpt`. The first decision starts inside the first screen at 1440 px (with a short title).
- **AC-2 Risks.** One function, `risks()` in `src/folds.ts`, gives the list; the warnings of the folds come from the same code. One line each, closed; pressed, it shows its names and, when it has a place, "Show it", which opens what holds the row, scrolls to it and gives it the focus. An unknown observation kind or limit code has its line. A source that could not be read adds a line. First, the blockers: kept refusals, then what blocks the merge, else "No blocker reported. The decision check runs when you merge".
- **AC-2 bis Order, marks and words of the accepted mock-up** (`prototype.html`), with no ranking by gravity and one mark for every line. Order: `report`, `no-analyzer`, `decisions`, `unexplained`, `contradicted`, `law-changed`, `rule-removed`, `rule-weakened`, `zone-lowered`, `obs:<kind>`, `no-check`, `no-rule`, `base-rules`, `stale-review`, `tests`, `wide`, `no-source`, `unreadable`, `limit:<code>`. Words: "97% of this change is in no decision", "No check is reported on this head", "No rule covers these 4 decisions", "1 test removed, 2 checking less", "Widely used code in no decision", "2 decisions without a source". The folds keep their words of delivery 1.
- **AC-3 Never good news by omission.** No check reported, a check not succeeded, no rule, an uncovered decision, rules of the base refused or unknown, a summary not read: each is a line.
- **AC-4 Ranking.** `rankDecisions()` in `src/folds.ts`: refused or contradicted first; then risk high, unknown, medium, low; then the most places using the changed code; then the path. The rule is written above the list. Above seven, the rest is one fold naming the highest risk inside; refused, contradicted and high are always listed. Every "Decision N" on the page is the rank.
- **AC-5 Level 2.** `g=<decision id>` (report id or summary id) shows that decision alone: before and after, reason, consequences (the observations it cites), sources, verdict with "no rule covers it" and the changed lines of its files in no decision, previous and next, then depth limited to the files of its evidence (comments, unexplained changes, file changes). An unknown `g` shows the summary and says so.
- **AC-6 Route and Back.** Opening a decision from the summary adds one history entry; previous and next replace it; "Back to the summary" and the browser's Back return in one step, same scroll, same folds open, focus on that decision's row. `j` and `k` change decision, `o` opens the next unread source (going to its decision), `[` `]` change source, `esc` closes the source, then returns to the summary.
- **AC-7 Banner.** It follows the route: "Summary · n decisions for you" (or the open fold being read), or "Decision k of n" with its sentence. It never names a decision the route does not.
- **AC-8 Merge part** (ledger of blockers, checks, rules, verdicts; the GitHub read and Refresh; the Merge heading and `MergeBox`): at level 1, the right column from 1280 px, covered by an opened source; below, after the decisions. It stays mounted at level 2 (hidden) and across 1280 px, so a typed message is never lost. Level 2 keeps the reader column with "Open a source to read it here".
- **AC-9 Unchanged behaviour.** Accept waits for every source shown; a fold, a risk or a decision opened is not a source; Refuse never waits. Gate section and merge box behave as before.
- **AC-10 390 px.** The next step and "blockers · n risks" are in a bar entirely above the navigation; previous, next, folds, risk lines and Merge are 44 px high.
- **AC-11 Depth.** Folds, closed and built when opened: stories and specifications, commit messages and comments, unaddressed observations, unexplained changes, file changes, "How this report was made" (profile, status, revisions, lines cited, run, limits, mechanical changes, legend).

## Page contract (read by the browser tests)

- `[data-level=summary]` or `[data-level=decision]` on the folio.
- `[data-blocker]`: the blocker lines. `[data-risks]` holds `details[data-risk=<id>]`, each with a button "Show it" when it has a place.
- Ranked rows: `.purpose a[data-dec=<report decision id>]`, the rest in `details[data-rest]`. The `.alert` of a contradicted decision stays under its row.
- Level 2: one `article#dec-<id>`; buttons whose text starts "Back to the summary", "Previous", "Next".
- Depth: `details[data-fold=stories|quotes|observations|unexplained|diff|report]`.
- `[data-merge]`: the merge part. `[data-lost]`: the notice for an unknown `g`.
- `.risklink`: the "blockers · n risks" link, in the dock and in the phone bar; it returns to the summary.
- The running head stays `.runner`, `data-on="true"` once the title is gone.
- The per-decision progress rows of the dock are removed (the mock-up has none): a decision's progress is on its "Sources" head.

## Shapes

```ts
type Ranked = { id: string; path: string; uses: number; risk: 'high' | 'medium' | 'low' | null; refused: boolean; contradicted: boolean }
rankDecisions(items: Ranked[]): { listed: string[]; rest: string[]; highest: 'high' | 'medium' | 'low' | null /* highest in rest, null = unknown or empty */ }
type Risk = { id: string; words: string; names: string[]; fold?: 'observations' | 'unexplained'; at?: string[] /* observation ids, or decision ids */ }
risks(report: Report, comparison: Comparison | undefined, gate: GateRead, checks: LedgerRow): Risk[]
```

`GateRead` of kind `read` gains `zonesLowered: string[]` from `zones_lowered`. Risk ids: `report`, `no-analyzer`, `decisions`, `contradicted`, `no-source`, `law-changed`, `rule-removed`, `rule-weakened`, `zone-lowered`, `tests` (removed and checking less, one line), `wide`, `obs:<kind>`, `unexplained`, `no-check`, `no-rule`, `base-rules`, `stale-review` (a review that no longer applies), `limit:<code>`, `unreadable` (added by the page). Laws, removed rules and tests count every observation, cited or not; the others, unaddressed ones.

## Tasks

- T-1: this sheet and the red tests. **Done.**
- T-2 `src/folds.ts`: `rankDecisions`, `risks`, shared with `observationWarnings`. `reading()` and its test go. AC-2, 3, 4.
- T-3 `ReviewG3.tsx`: the two levels, the route, the banner, the keys. Reuse `Lazy`, `Head`, `Evidence`, `Unexplained`, `Quotes`, `FullDiff`, `Decision`, `linkDecisions`, `mergeRow`, `visible()` on every quoted text. AC-1, 5 to 11.
- T-4 `g3.css`. AC-8, 10.
- Neighbour streams: `MergeBox.tsx` untouched; `gateReads.ts` gains the one field; `GateReads.tsx` changes only where the review asked it (what a verdict well holds outlives it).

## Tests

- Red, committed with this sheet: `src/folds.test.ts` (rank and risks), `render/review-live.mjs --summary`.
- The older cases of `review-live.mjs`, `reading.mjs` and `lost-answer.mjs` read one long page: the session that wrote the red tests adapts their route and selectors after the code, without weakening an assertion; the PR lists what changed.
