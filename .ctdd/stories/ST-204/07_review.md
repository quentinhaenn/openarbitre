# ST-204 T-1 review (phase 8)

Scope: `crates/web/ui/src/markdown.ts` (+129 lines, 173 total) and `markdown.test.ts` (+184), commits 4b0c9d25 (red tests) and f8bd88db (implementation). Reviewed against `01_story.md` (T-1, AC-1..AC-4) and `05_da_review.md`. Skills run: `reviewer`, `ponytail:ponytail-review`.

## Verdict: ready (APPROVED), no blocker, no major. Four minors to carry into later tasks.

## Verified
- Diff against the merge base is 6 files, additions only: `markdown.ts`, `markdown.test.ts` and `.ctdd/stories/ST-204/**`. Nothing else is touched. (A diff against the current `origin/main` also shows ST-205 deletions: `main` moved after the branch point, not this branch's change.)
- `mdBlocks` and `Block` are byte-identical to the base: 0 removed lines in the diff of `markdown.ts`. The four legacy tests are untouched, plus the drift test `mdDoc` vs `mdBlocks`.
- `npm test`: 557 pass, 0 fail. `npx tsc --noEmit`: clean.
- Size: 173 lines, under the 250-line `marked` threshold (decision rule a/b of the sheet: not triggered, no dependency added).
- AC-1: counts 14 tables / 110 rows (ST-04), 7 / 69 (kg-model), no table (ST-37); rectangular check, spot cells, line count as second assertion. AC-2/AC-4 pinned: 3 images, 131 strong (14 with code), front matter as hr/p/hr, outline of ST-37.
- Tests can fail: literal expected values throughout; `assert.equal` on counts and cells; no `is_ok`-style checks; real files read (missing file throws). Coder's "wrong case tried": removing the `\|` unescape in `cells()` made the escaped-pipe test fail; restored; local checks run (`npm test`, `tsc`).

## safeHref, hostile inputs tried (probe test run then deleted)
Refused (false): `JAVASCRIPT:x`, `java\tscript:x`, `java\nscript:x`, NUL inside the scheme, leading spaces / NBSP / U+2028 / BOM, `data:`, `a:b`, `\\host`, `\/host`, `/\host`, `//host`, `vbscript:`, `file:`, `ftp:`.
Accepted (true), all correct for a browser that does not decode entities in an attribute set from data: `HTTP://x`, `mailto:`, `./x:y`, `x/y:z`, `?q=javascript:x`, `%6Aavascript:x`, `javascript&colon;x`, `javascript&#58;x`, `&#106;avascript:x`, `jav&#x09;ascript:x`, `\u200bjavascript:x`.
Reading: the allowlist is sound for the intended use (React `href={...}` as a property, no `innerHTML`). The entity and zero-width forms are relative URLs for the browser, not a scheme. Stripping `\s` and C0 is stricter than the URL parser (also strips NBSP, harmless).

## Findings
- [MINOR] R-1 `safeHref` is only safe while the renderer sets the href as an attribute value, never through `innerHTML`, `dangerouslySetInnerHTML` or an entity-decoding path (`javascript&colon;x` returns true). Action for T-6: the renderer reads `safe`, renders unsafe links as text, and a render test with a hostile href asserts no `href`. Not a T-1 defect.
- [MINOR] R-2 `external` is computed on `m[2].trim()` while `safe` strips inner whitespace/control: `ht\ttp://x` is `safe:true, external:false` (browser would navigate it as external). Harmless (no safety impact); suggestion: compute `external` on the same stripped value, one line.
- [MINOR] R-3 Link/image href ends at the first `)`: `[b](https://x/a_(b))` gives href `https://x/a_(b` and a stray `)`. A data-truncation, not unsafe. The three real files hold no link; state it as a limit in the PR body.
- [MINOR] R-4 Table limits (all outside the real files, none contradicts AC-1): a body row without a leading `|` ends the table (`a|b` / `---|---` / `1|2` gives an empty body and a paragraph `1|2`); a pipe inside a code span splits the cell (GFM does the same unless escaped). Duplicate-slug collision: headings `A, A, A-1` give ids `a, a-1, a-1` (GitHub has the same quirk); anchors are not guaranteed unique. Pin or note in the PR body.
- Not covered by a test, low value: `* * *` hr form (becomes a list item), `\` escapes outside tables.

## DA faults (05_da_review.md)
T-1 related points addressed: the drift test between `mdDoc` and `mdBlocks`, the `ponytail:` comment (line 107, one line), cells kept when a row is wider than the header, `mdBlocks`/`Block` unchanged so `Story.tsx` compiles unchanged, `marked` threshold measured (173 lines).

## Comments and style (AGENTS.md)
One-line what-comments, a pointer in the `ponytail:` one. No why-prose in code. Good.

## Ponytail findings
- `markdown.ts:L107-L146` shrink: `mdDoc` repeats the line loop of `mdBlocks` (about 35 lines). Deliberate and bounded (ST-204 flag 2: `Story.tsx` is owned by ST-197), carries a `ponytail:` comment, drift test present, removed in T-6. Keep.
- `markdown.ts:SPANS` yagni: none; 5 regex rows are the shortest form that nests; no dependency. Lean.
- `markdown.test.ts` allSpans/flat helpers: used by the real-file test only, fine.
net: -0 lines possible now; -35 lines at T-6 when `mdBlocks` goes.
