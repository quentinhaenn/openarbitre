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

## Copies (`laws.ts`, `screens/Laws.tsx`)

- **LW-103 [U]** `copiesOf(repo, sessions, stories)` offers a session's `copy` for a repository when the path is inside the repository's directory (whole path component), or when its work item names exactly one story and that story's `repo` is this one. A copy equal to the repository itself is not offered: it is the current text. Several sessions on one path give one entry naming them all. A copy whose repository cannot be told is not offered; the page says how many there are.
- **LW-104 [R]** Nothing is read before the pilot selects a copy; then one `law.status {repo: <copy>}`.
- **LW-105 [R]** An answer belongs to the copy it was asked for. Changing copy clears the previous text at once; a late answer for the first copy is never shown under the second. (`useRead` keeps its last answer when its input changes: the reading component is keyed by the path.)
- **LW-106 [U]** What a read says, one sentence each: reading; the copy cannot be read (with the served reason); the copy has no law of this domain; read at <time>, n findings; read at <time>, no finding. The last one ends with `This is not a test result and not a proof.`
- **LW-107 [U]** `changedLines(current, proposed)` marks the proposed lines absent from the current text, by a longest-common-subsequence on lines, over at most 2 000 lines each; above that no line is marked and the page says so. Identical texts say `Same text as the current law`.
- **LW-30 [R]** `Check again` sends one read and is disabled while one is in flight. No timer. The store's own refresh may re-read; the time shown is that of the answer on screen.
- **LW-108 [R]** A lost service keeps the last text with the time it was read, never a new time.

## Results (`laws.ts`)

- **LW-40 [U]** The mark comes from `hallmarkOf`, fed the served word in lower case. Only `pass` can be struck. An unknown word is unstruck.
- **LW-109 [U]** Before #510 a result has no `stale` field: the mark is not struck, whatever the result, and the words are `pass at <head>, <date>. Whether it still holds is not known.` With #510, `stale: true` is tarnished and names the served reasons; `stale: false` alone allows struck. **PR 2** adds the served case; PR 1 tests the absent one.
- **LW-41 [U]** Results attach by id. `orphans` lists results whose id is not in the text; an id flagged `twice` gets none; a rule with no result says `No result recorded. This does not mean it holds.`
- **LW-110 [U]** Results are those of the main checkout. While a proposed text is shown, the page says `Results below are for the current law, not for this text.` and draws no struck mark in the proposed source.
- **LW-42 [U] PR 2** Four rows, `test passed`, `rule exercised`, `model checked`, `proof`, from the served `words`; a missing field reads `not served`.
- **LW-43 [U]** The `.spec` is shown read-only as `Generated by the compiler`; an empty one says that no spec is generated yet.
- **LW-50, LW-51 [U] PR 2** Examples come only from the served facts, with the compiler's mark (`in`, `out`, `probe`) and `not evaluable`. A stray value in the data is not drawn. No facts: `No behaviour example`.

## Page

- **LW-111 [U]** Address: `#/laws?g=<repository path>&sel=<domain>/<rule id>`. `#/laws?sel=<rule id>` opens the rule when exactly one in scope has that id, else the list says which ones do. An unknown value says so and opens the list. The chosen copy is not in the address: a reload shows the current law.
- **LW-112 [R]** At 1440 px: list, rule and source side by side as the reference; at 390 px: list, then rule with a way back, the source scrolling inside its own box, the page never sideways. Touch targets 44 px.
- **LW-81 [R]** Compile and Verify stay, under the repository's name, with the same calls and the same presence rule. They act on the main checkout and say so.
- **LW-113 [F]** `RulesCard` keeps its export and props (`Story.tsx`, `Project.tsx`).

## Words

- **LW-32 [U]** No sentence of `laws.ts` says safe, valid, correct, verified or proven about a law. The served words `pass` and `passed` appear only as the engine's result.
