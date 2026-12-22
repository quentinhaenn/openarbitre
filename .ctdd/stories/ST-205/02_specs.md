# ST-205: specs (reduced scope)

Rules keep the `LW` number of `3d0ed00e` where the meaning is the same; new rules start at LW-100. `[U]` unit test, `[R]` scripted browser on the built page with a stubbed service, `[F]` test on source files. Rules marked **PR 2** need #510.

## Source text (`lawMode.ts`)

- **LW-01 [U]** `lexLine(line)` returns `{from, to, cls}[]` in UTF-16 offsets, covering each non-space character once. Classes: `comment` (only when `%` is the first character of the line), `keyword`, `invalid`, `title`, `id`, `value`, `builtin`, `term`, `literal`, `operator`. The table of examples is the one of `3d0ed00e` LW-01.
- **LW-02 [U]** An unknown `\word`, a lone `\`, an unknown character, a literal with an unknown unit and an unclosed title are `invalid`, never `keyword`.
- **LW-03 [F]** The keyword list equals `KEYWORDS` of `crates/ctdd/src/lex.rs`, both ways. A copy with one word added and one with one word removed must each fail by name; an unreadable array fails, never passes.
- **LW-04 [U]** Lines of 100 000 characters, a NUL, bidirectional controls and a lone surrogate never throw and finish within 200 ms. Text reaches the page as text nodes; bidirectional controls are shown as a visible mark.
- **LW-100 [U]** `rulesOf(text)`: a rule starts at a line whose first two tokens are one of the compiler's rule keywords and an `id`, and ends before the next rule or at the end, trailing blank and comment lines excluded. It gives `{id, title, start, end}`. An id used twice gives two rules flagged `twice`. A text with no rule gives an empty list and the page says so.

## Findings on the text (`laws.ts`)

- **LW-101 [U]** `placeOf(finding, text)` returns `line` for today's `{line, col}`, `span` when `range` is served, `outside` otherwise. Columns are 1-based and count characters, not UTF-16 units: an emoji before the span does not shift it. `outside` covers line 0, a line past the end, a column past the end, an end before its start and a whole-file finding. Nothing is clamped.
- **LW-10 [U] PR 2** On the Atlas proposed text, `range` line 12, columns 55 to 69 selects exactly `link.grace_ends`; the numbers are read from `expected.json`.
- **LW-102 [R]** Each finding is under its line in the source and in a list below it; a list entry moves focus to the line. Colour is never the only sign: a rune and the code are written.

## Copies and Check (`laws.ts`, `screens/Laws.tsx`), PR 2

- **LW-103 [U]** `copiesOf(repo, sessions, projects)` lists the distinct `copy` paths of the sessions placed in a project that has this repository (`placement`, as in `workScope.ts`), the repository's own path excluded; several sessions on one path give one entry naming them all. The list is an offer, not a proof: LW-104 decides.
- **LW-104 [R]** Selecting a copy reads `law.status {repo: <copy>}`, then sends the text it returned to `law.check {repo, domain, text, worktree: <copy>}`. Nothing is shown as the copy's text before `law.check` answers. `worktree_unknown` reads `This folder is not a working copy of <repository>` and the text read is dropped. (A leftover folder inside the repository makes `law.status` answer for the main checkout: only the check catches it.)
- **LW-105 [R]** An answer is kept only if its copy is still the selected one and it is the latest request.
- **LW-91 [U]** The input has exactly these keys. A text whose encoded request is over the limit measured in T-5 is not sent: `This text is too long to check here`.
- **LW-106 [U]** One sentence each: checking; the copy cannot be read, with the served reason (one unreadable law refuses the whole copy: the sentence says so); no law of this domain in the copy; refused, with its reason; checked at <time>, n findings; checked at <time>, no finding. The last ends with `This is not a test result and not a proof.`
- **LW-30, LW-108 [R]** `Check again` does LW-104 once and is disabled meanwhile; no timer, no check on a store refresh. The reads are explicit calls of `read` held in the screen (last answer, its time, in flight, error), not `useRead`, which returns to nothing when remounted and hides a lost service. When the service is down the last answer stays, with its own time and the failure beside it.
- **LW-107 [U]** `compareLines(current, proposed)` gives the lines kept, added and removed (longest common subsequence, at most 2 000 lines each; above, nothing is marked and the page says so). Removed lines are shown in place, removed rules are named at the top. The label is `Compared with the main checkout's law, which may have changed since this copy was made`. Identical texts say so. A test removes one condition only.

## Results (`laws.ts`)

- **LW-40 [U]** The mark comes from `hallmarkOf`, fed the served word in lower case. Only `pass` can be struck. An unknown word is unstruck. The served `detail` is always shown.
- **LW-109 [U]** With no `stale` field nothing is struck, whatever the result: `pass at <head>, <date>. Whether it still holds is not known.` The same rule feeds `RulesCard`, whose green `PASS` disappears. **PR 2:** `stale: true` is tarnished and names the served reasons; `stale: false` alone allows struck.
- **LW-41 [U]** Results attach by id. `orphans` lists results whose id is not in the text; an id flagged `twice` gets none; a rule with no result says `No result recorded. This does not mean it holds.`
- **LW-114 [U]** `spec_drift` leaves the list of findings: `The compiled spec is older than this law`. `modelCheck`, which says "passed" when there is no finding, is deleted; findings of the model check stay in the list.
- **LW-110 [U] PR 2** With a copy selected, the results are those `law.status` served for that copy, under its name, else `No verification in this copy`.
- **LW-42 [U] PR 2** Four rows, `test passed`, `rule exercised`, `model checked`, `proof`, from the served `words`; a missing field reads `not served`.
- **LW-45 [U] PR 2** The names of a rule are listed with the served state: `exact`, `ambiguous`, `missing`. The table shown today, built from findings, goes in PR 2, not before.
- **LW-43 [U]** The `.spec` is shown read-only as `Generated by the compiler`; an empty one says that no spec is generated yet.
- **LW-50, LW-51 [U] PR 2** Each example shows two things apart: where it comes from (`generated`, with the compiler's mark `in`, `out` or `probe`) and its result, `not evaluable`, followed by `unresolved name <name>` when its rule has a missing name. A stray value in the data is not drawn. No example: `No behaviour example`.
- **LW-52 [U] PR 2** Situations not covered: the engine's list when served; an absent field reads `not stated by the engine`, never `none`.
- **LW-115 [U]** The lock line and its holder stay (`lockLine`).

## Page

- **LW-111 [U]** Address: `#/laws?g=<repository path>&sel=<domain>/<rule id>`. `#/laws?sel=<rule id>` opens the rule when exactly one in scope has that id, else the list says which ones do. An unknown value says so and opens the list. The chosen copy is not in the address: a reload shows the current law.
- **LW-112 [R]** At 1440 px: list, rule and source side by side as the reference; at 390 px: list, then rule with a way back, the source scrolling inside its own box, the page never sideways. Touch targets 44 px.
- **LW-81 [R]** Compile and Verify stay, under the repository's name, with the same calls and the same presence rule. They act on the main checkout and say so.
- **LW-113 [F]** `RulesCard` keeps its export and props (`Story.tsx`, `Project.tsx`); its words change with LW-109.

## Words

- **LW-32 [U]** No sentence of `laws.ts` says safe, valid, correct, verified or proven about a law. The served words `pass` and `passed` appear only as the engine's result, and in the label `test passed`.
