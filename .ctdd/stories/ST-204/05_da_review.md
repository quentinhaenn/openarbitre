# ST-204 — Devil's advocate review of `01_story.md` (C.6, light cycle)

Reviewer: independent devil-advocate pass, read-only on the repo, 2026-12-20. Read: AGENTS.md, `docs/decisions/light-cycle.md`, the sheet, `03-requirements.md` (RC-K1..K8), `07-breakdown.md` (C.6, C-AR-5b), `08-contracts.md` (K-1, K-3, K-6), `execution.md`, scenario S5, `markdown.ts` and its test, `Story.tsx` (consumer), `kg.ts`, `screens/Knowledge.tsx`, `inputs.test.ts`, the sibling zones files (ST-196, ST-197, ST-203). The three real files were measured with a script, not read by eye.

## Verified, no objection

- T-1 is independent of C.1: it adds no `tsx`, CSS, hex, route, shell file; `markdown.ts` / `markdown.test.ts` appear in no sibling `zones.toml` (ST-197: `progress.ts`, `Story.tsx`, `inputs.cases.ts`; ST-203: its own list). `Story.tsx` is the only consumer of `mdBlocks` (grep). `package.json` untouched.
- Wave numbers match `execution.md`: T-1 wave 0 "plan", C.6 T-2 on wave 2, wiring wave 3; K-3, K-1, K-6 are consumed as written, no shape is changed.
- 20 `.puml` sources on disk; `ast.png`, `flow.png`, `verdict.png` in `ctdd-lang/` (AC-12 / T-4 literals hold). kg-model: 3 images (`classes.png`, `relations.png`, `abox.png`), 0 links. ST-04: 0 links, 3 nested list lines, 131 strong. ST-37 record: 0 tables. `tsc` includes `src/**` tests, so a `@ts-expect-error` in a test is checked by `npm run build`.

## Objections

### O-1 High — AC-1 numbers are line counts, and the planned test derives its expectation from the same regex

Evidence (script on the three files): ST-04 has 138 `^\|` lines = **14 tables**, 14 separator lines, so **110 body rows** (124 with headers); kg-model has 83 lines = **7 tables**, **69 body rows**. AC-1 says "138 table rows ... no row lost" and T-1 test 2 says "compare to `^\|` line count minus header and separator lines": that gives 110, not 138; the two statements contradict. A test that recomputes its expectation with a line regex shares the parser's blind spots (an indented table or one without leading pipe is missed by both).
Fix: pin literals per file: tables, header cells, body rows (ST-04: 14 / 110; kg-model: 7 / 69), plus one literal cell spot-check per file (`| Module | A set of actions ... |` first glossary row) and "every body row has as many cells as its header" (true in both files today). Keep the regex cross-check only as a second assertion.

### O-2 Medium — several "measured" facts in the plan are wrong, and the real traps are missed

- "Pipes inside code spans in a few rows": **0** rows. After removing code spans no row changes its cell count (checked on 138 + 83 lines). The "row longer than the header" case occurs in neither file; Flag 3 is moot on real data (the synthetic case still pins "keep every cell").
- ST-04 contains one `![` (line 9): it is `#![no_std]` inside a code span. "No image" in ST-04 passes only if code spans are scanned first. Add it as a literal test.
- kg-model's "2 horizontal rules" are its YAML front matter (lines 1 and 8, `---`). `fontsize: 10pt` directly above the closing `---` is a setext heading in GFM. The plan must say what mdDoc does: hr, one paragraph of the joined `key: value` lines, hr; that is a stated limit, pinned by a test, not a surprise.
- Underscores: 61 snake_case words in ST-04 and 10 `$` math spans (`$p_a$`) in kg-model. An `_emphasis_` rule would italicise across them. Emphasis is `*` only; `snake_case_name` and `$a_b$ and $c_d$` stay text (one test).
- 14 `**strong**` spans in ST-04 contain a code span: spans must nest (strong containing code and links), or those lines lose their code styling.
- HTML-looking text: ST-37 has 3 such lines (the plan says none for it), ST-04 13, kg-model 4 (`<session>` in code spans and cells). All must stay text.
Fix: correct the measures in the sheet; add the five tests above.

### O-3 Medium — real-file tests can silently pass or break for the wrong reason

"Path guard if absent" turns a missing file into a skipped test: it can no longer fail. `node --test src/` runs from `crates/web/ui`, so a repo-root path built from `cwd` breaks in CI. kg-model is a draft in `.ctdd/cadre/` that a legitimate edit changes, turning the test red.
Fix: the file must exist (assert, never skip); resolve from `import.meta.url`; the pinned counts carry a one-line comment "update on purpose" naming the file; ST-04 and ST-37 are closed-story documents, kg-model is the only moving one.

### O-4 High — `safeHref` is a denylist idea at a trust boundary, and nothing forces the renderer to call it

AC-3 says `javascript:` is "marked unsafe by one predicate that the renderer must use": a rule no test can enforce. Documents come from repositories (K-3), so hostile content is in scope. Cases a one-case test misses: `JaVa\tScript:`, leading spaces or control characters, `vbscript:`, `data:`, `file:`, protocol-relative `//evil`. Also: an image `src` of `classes.png` emitted raw would be fetched from the app server (`'self'`), i.e. a wrong file, not the repository's; CSP (`img-src 'self' data:`, `expose.rs`) blocks external images but the reader should not rely on it.
Fix: allowlist (no scheme, `#`, `http:`, `https:`, `mailto:`), scheme tested after stripping whitespace and control characters, case-insensitive; `mdInline` returns `{k:'link', text, href, safe:boolean, external:boolean}` so the renderer reads `safe` from the data and cannot skip it; images carry `src` as data and the renderer resolves them through `repo.file` only (T-5), an external image shows as its alt text and a link. Test table of hostile hrefs.

### O-5 Medium — span grammar is not defined (nesting, unclosed, precedence)

AC-2 lists spans but not their shape: is `**b**` a `{k:'strong', text}` or `{k:'strong', children}`? What wins in `` `[x](y)` `` (code), in `[**b**](u)`, in `**a [l](u)**`? Without it the "inline scanner about 35 lines" cannot be checked and the renderer in T-3 guesses.
Fix: fix the type in the sheet: `Span = {k:'text',text} | {k:'code',text} | {k:'strong'|'em', spans:Span[]} | {k:'link', spans, href, safe, external} | {k:'img', alt, src}`; precedence code first, then links and images, then strong, then em; an unclosed marker stays literal text.

### O-6 Medium — "reuses the line loop" and "`mdBlocks` byte-for-byte" cannot both hold

The sheet keeps `mdBlocks` untouched yet says `mdDoc` reuses its loop. Either the loop is copied (a second parser, two places to fix) or `mdBlocks` is edited. The second entry is justified (Story.tsx's `b.t` chain ends in an unguarded `<pre>{b.text}` branch, so a new block type in `Block` would break `tsc` in a file ST-197 owns).
Fix: allowed copy, but marked `ponytail:` with removal in T-6, and a test that fails if they drift: on the four existing fixtures `mdDoc(x)` equals `mdBlocks(x)` (same headings, paragraphs, lists, code); headings gain `id`, so compare after dropping `id`.

### O-7 Medium — the light-cycle verdict holds for PR 1 only

Conditions: size S/M (07-breakdown says M, but this sheet has 7 tasks, 4 PRs, 14 ACs, a rework of a 339-line `Knowledge.tsx`, a pure model with search merge, a fixture set); zone Gen (true, every file is under `crates/web/ui/src`, none is in `scripts/full-paths.toml`, no `crates/core` or `crates/plan`); no frozen contract / authorization / presence / executor (true for reads; K-3 is a consumed contract, not the frozen one). T-1 qualifies without doubt. Stories 2 to 4 fall under "in doubt, full": the sheet itself says "held only if the wiring tasks stay small".
Fix: declare light for PR 1; PR 2 (T-2..T-4) is re-decided at the wave-2 plan validation with a stated switch rule (more than ~900 changed lines or a split already needed at T-3: full cycle for the remainder). Sheet edit.

### O-8 High (flag, scope) — the existing `Knowledge.tsx` writes; the sheet says Knowledge is read-only

`screens/Knowledge.tsx` today sends `anvil.kg.node.add`, `withdraw`, `restore`, `supersede`, `question.answer`, and links nodes (ST-175, shipped, pilot writes). The sheet's scope and S5 ("no write offered from Knowledge in the MVP except an open-in-the-law-editor link") never say what T-3's rework does with them: dropping shipped gestures is a scope change, keeping them contradicts "read-only UI".
Sheet edit: T-3 keeps those gestures reachable and unchanged (no new write, no edit to their inputs); removing them is the pilot's call, listed as a flag. Not decided here.

### O-9 Medium — S5 / RC-K steps with no criterion

- S5-V1 (no kg node for the concept: "No knowledge entry: showing documents that mention it"), S5-V3 (code changed since the specs: both shown with revisions, no resolution by the UI), step 5 ("implemented by" opens the code at a revision with the symbol range), step 7 ("which rules guard it": *none found* over `law.status` of every domain, scope differs from the kg scope), step 8 (history from `kg.lineage` and the record date), RC-K1 lineage and open questions, "Related knowledge" / "Explained in" (named in Scope, tested nowhere).
Fix: add AC-15 (V1, V3), extend AC-8 (scope is a parameter: step 7's scope is `law.status` of all domains), AC-6 ("Related knowledge", "Explained in"), AC-9 (lineage, open questions), AC-11 (step 5 code at a revision; the range is shown only if B.1 serves it, else said).
Flag (cadre, not edited): S5 step 6 reads "not stated in this **record**" while RC-K8 fixes "not stated in this **document**". AC-8 takes the K8 wording with the noun of what was opened as a parameter; the pilot may want the two sources aligned.

### O-10 Medium — AC-8 as written is untestable at runtime

"Refused by the function's type" is checked by `tsc` only, and "a rendering without its scope fails" has no runtime check.
Fix: the function throws on an empty scope (runtime test) and the test file carries one `// @ts-expect-error` call without scope (`npm run build` fails if the type stops refusing it); the four wordings are literal strings in the test; a test walks every output of the function and asserts none contains "recorded" (case-insensitive).

### O-11 Low — start rules

- T-2 "start after C.1 merged" is stricter than `execution.md` (start after "plan; C.1 (fixtures)", merge after C.1). The table is authoritative: align the wording (T-2 is pure and could start on C.1's fixtures branch; the wave stays 2).
- T-6 moves `Story.tsx`'s `Markdown`; ST-197 owns the file, and A's S-A1 `rev` change and C.5's Work rework also reach it (ST-203 sheet, "Integrators"). "After ST-197 merged" is not enough: start only when no open PR touches `Story.tsx`, `main` merged first.

### O-12 Low — T-3 and T-5 file lists miss the input-coverage test

`inputs.test.ts` scans source for action names and requires each in `inputs.cases.ts` or the ledger `inputs.uncovered.json`. T-5 adds `repo.files` and `repo.file` and T-3 may add inputs; both files are absent from the task lists. T-5 also puts a "loader" in `docs.ts`, which the sheet calls pure.
Fix: add `inputs.cases.ts` (+ ledger) to T-5; `docs.ts` stays pure (`filesInput`, `fileInput`, `toFile` mappers, like `kg.ts`), the fetch is `useRead` in the screen. At the K-3 boundary, `{mime, bytes}` becomes an image only for `image/png|jpeg|gif|webp`; any other mime (SVG included) shows as a refused read with its reason. Zones: those two files are Gen too (see `zones.toml`).

### O-13 Low — the 120 to 140 line estimate is optimistic

With nested spans (O-5), front matter, `\|` handling, setext-safe hr, ids and `outline`, 150 to 190 lines is the realistic range. The decision rule does not change (250 lines, or failing the real files): the sheet should state the band so the report is read against it.

### O-14 Rejected, over-engineering check: `docs.ts` and the second parser entry

`docs.ts` is not speculative: RC-K2, K4, K5, K8 and S5-V2 each need a pure, unit-tested function (index, link resolution, search merge, absence), and ST-203 names `docs.ts` among files it will not create. The second parser entry costs a few duplicated lines for a bounded time (O-6). Both stay.

### O-15 Rejected, adopt `marked` now

The three real files contain no construct beyond a table scanner, an inline scanner and headings (O-2 shows the traps are small and testable). A dependency is a foundation amendment and a mandatory stop; the sheet's measured-rule stays (a) failing real files, (b) over 250 lines.

## Verdict

**GO for T-1 / PR 1 (wave 0) after the sheet edits below.** The independence from C.1 and from ST-197 holds; the tests can fail once O-1 to O-6 are in. PR 2 and later: conditional on the O-7 re-decision at wave 2; O-8 (existing write gestures) and the S5 step-6 wording are pilot flags.

## Disposition

| Id | Outcome | Where |
|---|---|---|
| O-1 | Accepted | AC-1, T-1 test 2 |
| O-2 | Accepted | T-1 measures and tests 2, 3; Flag 3 reworded |
| O-3 | Accepted | T-1 test 2 |
| O-4 | Accepted | AC-2, AC-3, T-1 design, test 4; AC-11 (image src through `repo.file`) |
| O-5 | Accepted | AC-2, T-1 design |
| O-6 | Accepted | T-1 design, test 6 |
| O-7 | Accepted | "Cycle decision" |
| O-8 | Flag only (scope); T-3 wording says gestures stay as they are | Flag 10 |
| O-9 | Accepted (new AC-15, AC-6/8/9/11 extended); S5/K8 wording mismatch: flag only | AC table, Flag 11 |
| O-10 | Accepted | AC-8, T-2 |
| O-11 | Accepted | T-2, T-6 |
| O-12 | Accepted | T-5, `zones.toml` |
| O-13 | Accepted | T-1 parser decision rule |
| O-14 | Rejected: needed by RC-K2/K4/K5/K8, S5-V2; cost bounded | none |
| O-15 | Rejected: no evidence, mandatory stop 2 stands | Flag 1 unchanged |
