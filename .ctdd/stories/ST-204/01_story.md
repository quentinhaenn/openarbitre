# ST-204 — MVP C.6 Knowledge and documents (light cycle for PR 1, full cycle from PR 2)

Sources: `.ctdd/cadre/mvp/workshop/07-breakdown.md` (C.6, C-AR-5b), `03-requirements.md` RC-K1..K8, `04-information-architecture.md` (Knowledge), `08-contracts.md` (K-1, K-3, K-6), scenario `scenarios/S5-product-understanding.md`, `contracts.md`, `execution.md`. Branch `story/st-204-knowledge-documents`. English only. Status: PR 1 (T-1) merged as #502. Plans for PR 2 onward (specs `02_specs.md` KN-01..KN-74, architecture, plan, devil's advocate wave-2 pass) written 2026-12-20 for the wave-2 validation. C.1 is on `main` (#504 C.1a, #515 C.1b: the G shell and `Frame`).

## Cycle decision

`docs/decisions/light-cycle.md` asks for: size S or M, zone `Gen`/`Std`, no frozen contract, authorization, presence or executor; "in doubt, full".

- **PR 1 (T-1): light, done.** Size S, `markdown.ts` only, no contract; reviewed (`07_review.md`), merged as #502.
- **PR 2 onward: full cycle, re-decided at the wave-2 plan (this batch).** Zone and contract still qualify (every file is `Gen` in `zones.toml`, no Rust, no `docs/contract/`, K-3 is B's consumed contract, no write, no presence, no executor). Size does not: 16 criteria, 6 tasks left, about 3 000 changed lines over PR 2 to 4 (estimates in `04_plan.md`), a rework of a 339-line screen, a new pure surface of about 12 files and a labelled fixture; the switch rule written for PR 2 ("a split already needed at T-3, or more than about 900 changed lines") is met, and the devil's advocate (D-1) found no reason to doubt. So the full documents exist (`02_specs.md`, `03_archi.md`, `04_plan.md`, `05_da_review.md` wave-2 pass), the tasks run tests-first with a fresh coder (`docs/decisions/tests-first-coder.md`), phase 8 is a real review per PR (`07_review.md` section "PR n"), and the PRs are cut one per task (arbitration A-1).
- Stops that apply to every PR (execution.md): a Rust change (e.g. B.1 not serving what K-3 says), a write from Knowledge, a contract row change or a scenario outcome change (A-3 is one, asked), a new dependency (none), a size over twice the estimate.

## Need

The pilot comes back to the project after weeks and asks "how does this work and why". Knowledge lets them search, open documents with their tables, links and images, read decision records and diagram sources, follow the relations that exist, and see where each item comes from; every gap reads as a scoped gap, never "not recorded" (S5). This story delivers the Knowledge place of direction G on what ships (`kg.*`, phase documents), the Markdown reader, and the documents, decisions and diagrams as soon as K-3 lands.

## Scope

In: RC-K1 (four projections), K2 (search scope), K3 (reader as data), K4 (links), K5 (relations that exist), K6 (diagram sources), K7 (provenance), K8 (four absence wordings). "Related knowledge" from a decision and "Explained in" from a rule only where data links them.
Out (MVP): full-text search (K-4), graph provenance and relation words (K-2), diagram rendering, drawn graph, Ask Anvil (C.7), any write from Knowledge (S5 "Allowed and refused": only an "open in the law editor" link to S1).

## Acceptance criteria

Each is testable; the "Wave" column says when it can be met.

| # | Criterion | Ids | Wave |
|---|---|---|---|
| AC-1 | A document with a GFM table reads as a table block (header, alignment, rows of cells; escaped `\|` kept inside a cell; a row longer or shorter than the header keeps its own cells, none dropped). On the three real files (ST-04 `02_specs.md`, `docs/decisions/ST-37-executor.md`, `.ctdd/cadre/kg-model/kg-model.md`): Literal counts (lines starting with `|` include headers and separators): ST-04 has 14 tables, 138 table lines, **110 body rows**; kg-model 7 tables, 83 lines, **69 body rows**; the decision record no table; no row lost, every body row has as many cells as its header, one literal cell spot-check per file, no throw. | RC-K3 | 0 |
| AC-2 | Inline links, images, code, strong and emphasis are returned as data spans (`{k:'link', text, href}`, `{k:'img', alt, src}`, ...). `Span = {k:'text',text} | {k:'code',text} | {k:'strong'|'em', spans} | {k:'link', spans, href, safe, external} | {k:'img', alt, src}`; precedence code, then links and images, then strong, then `*em*` (`_` is never emphasis); an unclosed marker stays text. `href` and `src` are strings, never fetched or navigated by the parser. kg-model yields its 3 images with their `src` (`classes.png`, `relations.png`, `abox.png`) and no link; ST-04 yields no image (its `#![no_std]` is code) and `snake_case_name` and `$a_b$ and $c_d$` stay text; 14 ST-04 strong spans contain code, so spans nest. The three real files hold no inline link, so link data is pinned by synthetic cases. | RC-K3, RC-K4 data part | 0 |
| AC-3 | HTML in a document stays text tag for tag (existing test kept), in tables, quotes and link text too; a `link` span carries `safe` and `external`, computed by one allowlist predicate (`safeHref`: no scheme, `#`, `http:`, `https:`, `mailto:`; scheme read after stripping whitespace and control characters, case-insensitive), so the renderer reads the data and cannot skip the check. `javascript:`, `JaVa\tScript:`, `vbscript:`, `data:`, `file:` and `//host` are `safe:false`. An image `src` is never emitted raw by the renderer (T-5 resolves it through `repo.file`). | R-UI-8 | 0 |
| AC-4 | Headings carry a stable anchor (GitHub-style slug, duplicates suffixed `-1`, `-2`) and `outline(blocks)` lists them with level; an unterminated fence, an empty text and a table without a body do not throw. Ids are built from the plain text of the heading (markers and backticks removed). A leading YAML front matter (kg-model) reads as hr, one joined paragraph, hr: a stated limit, pinned by a test. | RC-K3 outline, anchors | 0 |
| AC-5 | `docs.ts` (pure): document index (title = first heading, headings), link resolution to one of `document` (path resolved against the linking document), `anchor`, `rule` (`RG-...`, `INV-...`), `story` (`ST-n`), `external`, `broken` (target not in a **complete** listing, with the target path: S5-V2) or `unlisted` (the listing is partial, so "not readable in Anvil yet", never `broken`), never opening a wrong file. Rule ids are `law` (`INV-nn`, `REF-nn`) or `spec` (`RG-ST37-3.1`) targets. | RC-K4, S5-V2 | 2 |
| AC-6 | Relations shown are only those written in a document (links, rule ids), `\checks`, or graph neighbours, each with its source; nothing inferred. "Related knowledge" (from a decision) and "Explained in" (from a rule) appear only where one of those data links them, and each has a test with and without the link. | RC-K5 | 2 |
| AC-7 | Search merges `anvil.kg.search` statements and document titles and headings; the field says "graph, document titles and headings; full text not searched". "Lease" on F-ANVIL returns graph hits grouped by class plus matching titles. | RC-K2, S5 step 1 | 2 |
| AC-8 | Absence wording: one pure function with four cases (*found*, *not stated in this document*, *none found in the sources searched* + scope, *search unavailable* + the source); the scope is a parameter (graph, titles and headings for S5 step 6; `law.status` of every domain for step 7, "none found"); the noun of what was opened is a parameter ("document", "record"). It throws on an empty scope, and the test carries one `@ts-expect-error` call without scope (`npm run build` fails if the type stops refusing it); the four wordings are literal strings; a test walks every output and asserts none contains "recorded". | RC-K8, S5 steps 6 and 7, acceptance 2 | 2 |
| AC-9 | Knowledge is the G frame's fourth place: list, frame and layers on `kg.*` and phase documents; Documents, Decisions, Diagrams, Graph projections; graph node with class, freshness and neighbours by hop, its lineage and the open questions (`kg.lineage`, `kg.question.*`); "time, revision and relation: not exposed yet" (K-2 deferred). | RC-K1, K7 | 2 |
| AC-10 | Every item shows its provenance: repository, path, revision read, `by`; the commit date and the author are not served by B.1 and read "not served"; history "not readable in Anvil yet" when not served; a superseded decision record says so and links its successor. | RC-K7, S5 acceptance 3 | 2 (fixtures) / 3 (real) |
| AC-11 | Documents beyond phase documents and decision records read through `repo.file` at a revision; a refused read (non-commit revision, image over cap, any mime outside png and jpeg, SVG included; B.1 serves png, jpeg and svg as images and gif/webp as `not_text`) says why and shows nothing in its place (S5-V6); code opened from "implemented by" shows its revision and the symbol range only if B.1 serves one, else says so (S5 step 5); an image `src` is resolved against the document path through `repo.file`, never as a raw URL; before B.1 lands the same screens run on labelled fixtures and say "not readable in Anvil yet". | K-3, RC-K1, S5 step 3, V6 | fixtures 2 / real 3 |
| AC-12 | Diagrams: a `.puml` file and a Mermaid block in a document (the three blocks of A's framing are in `cycle/03-requirements.md`, none in `04-architecture.md`) show as labelled sources with path and revision; the committed image sits beside its source only when a file with the same stem and a `png` extension exists (`flow.png` beside `flow.puml`; `formal/session.puml` says "no committed image"). No renderer. | RC-K6, XR-10, XR-18, S5 step 4 | fixtures 2 / real 3 |
| AC-13 | Documents moved into the store by S-A4 (`cycle_doc_revision`) show in Documents with their revision; the phase-document reader of Story.tsx uses the same reader. | RA-K1..K3, A-X2 | 3 (after S-A4 PR 2) |
| AC-15 | No knowledge entry for the concept: documents that mention it are shown and "No knowledge entry" is said (S5-V1); a document and the code it describes opened at different revisions show both revisions and the page does not resolve the difference (S5-V3). | S5-V1, V3 | 2 (fixtures) / 3 |
| AC-14 | S5 rehearsal: from a search, in under five steps, the rule text, the decision record, the code and the tests are reached; evidence recorded, not scored. At 390 px documents and search read and diagrams scroll inside their box (S5-V5). | S5 acceptance 1, V5 | R-rehearsal |
| AC-16 | The graph writes of the shipped screen (`node.add`, `withdraw`, `restore`, `supersede`, `question.answer`, `link`, `unlink`) stay reachable and unchanged (pilot decision, wave 0): the old screen is moved verbatim to `screens/KnowledgeGraph.tsx` and is the Graph projection; the new frames add no write; a test pins that they stay reachable. | pilot decision | 2 |
| AC-17 | **UX review check 1 (RC-R9, RB-R3).** For a B evidence document three presentations stay apart in words and in the DOM: (1) analysis unavailable, `Analysis unavailable: nothing was read.`; (2) complete analysis, no decision, non-empty residue (B's unexplained remainder), `No decision found, 12 changed lines unexplained. Still needs review.`, with its count and a way to open the lines, never styled as empty; (3) a decision whose rationale is unknown, `Not stated in this record.`. Separately, the Knowledge absences (unavailable, none found, `leftovers`: concepts with no entry, unresolved links) are not B's residue and keep their own forms. Extends AC-8; no wording invented outside `absence()` and `evidenceReading()`. | KN-75, KN-76, KN-77 | 2 |
| AC-18 | **UX review checks 2 and 3.** From an origin frame (a decision) to an old proof's document and back, twice, at 1440 and 390 px, also with a reordered list and with the document loaded late: same text, revision, decision, level, scroll and focus, by key and heading id and never by position. When the head moves while the document is open the return says `Changed since you left`, keeps the revision read, and carries nothing over by position. The `Frame.tsx` fix is ST-205's (PR 4, T-21); this story consumes it and edits no shared frame file. | KN-78, KN-79, KN-80, KN-82 | 2 (fixture; needs ST-205 PR 4) / 3 |
| AC-19 | **UX review check 4.** An old proof's lines that exist at the head with different content show the base text with its revision and say the head differs; the head's text is never shown as the proof's. | KN-81 | 2 (fixture) / 3 |

*UX review fold-in (2026-12-20):* AC-17 to AC-19 add checks to this story. "Residue" is B's notion (changed fragments no decision explains, RB-R3; B's report `residuals`). No contract change, no new story, no priority change, no new engine field; fixtures stay labelled; the four reading levels stay and the pilot picks the depth; an extra explanation never unlocks a merge gate; translation, technical help and prior-decision links stay exploratory and are not built here.

## Tasks

`wave` is the execution.md depth for reporting; "start after" is what gates. A task status is mirrored by the caller in `state.json` `tasks` (not written here). The task brief is what the task's agent reads; it reads nothing else of `.ctdd`.

### T-1 Markdown reader (wave 0; DONE, merged as #502)

- Rules: AC-1, AC-2, AC-3, AC-4 (RC-K3, R-UI-8; data part of RC-K4).
- Start after: launch plan validation only. No shell, no G token, no route, no `kg.*`, no network.
- Files touched: `crates/web/ui/src/markdown.ts`, `crates/web/ui/src/markdown.test.ts`, and the story's own `.ctdd/stories/ST-204/**`. **Not** `Story.tsx` (see "Collisions"). No other file.
- Design: keep `mdBlocks` and `Block` unchanged (Story.tsx and its test are the only consumer; ST-197 edits Story.tsx). Add `mdDoc(text): DocBlock[]` with `DocBlock = Block | {t:'table', align, head: string[], rows: string[][]} | {t:'quote', text} | {t:'hr'}` plus headings carrying `id`, and `mdInline(text): Span[]` (shape in AC-2), `slug`, `outline`, `safeHref` (AC-3). `mdDoc` starts from the line loop of `mdBlocks`, copied while Story.tsx cannot change (a `ponytail:` comment, one line: the copy goes in T-6, when `mdBlocks` is removed); a test fails if the two drift (red test 6). Cell texts stay plain strings; spans are computed at render by `mdInline`, so no HTML ever exists.
- Reuse: the fence/list/paragraph loop in `markdown.ts`; node:test style of `markdown.test.ts`.
- Red tests first (`markdown.test.ts`, literal expected values):
  1. A 3-column table with an alignment row yields head, align and rows; an escaped `\|` stays in its cell; a table directly after a paragraph and before a list.
  2. The three real files read from disk (`fs.readFileSync`, path from `import.meta.url`; a missing file fails the test, never skips it; each pinned count carries a one-line "update on purpose" comment, kg-model being a draft): the literals of AC-1 (ST-04: 14 tables, 110 body rows; kg-model: 7 tables, 69 body rows), one cell spot-check per file, every body row as wide as its header, the `^\|` line count as a second assertion only; `ST-37-executor.md` no table and a heading list matching its `^#` lines; kg-model front matter as hr, paragraph, hr. Wrong case: a table row with more cells than the header keeps all cells (synthetic, since no real row is wider).
  3. `mdInline`: `[t](a.md#x)` link, `![alt](classes.png)` image, code containing `[x](y)` stays code, `**b**`, `*i*`, `**`code` and [l](u)**` nests, `#![no_std]` in code is no image, `snake_case_name` and `$a_b$ and $c_d$` stay text, unclosed `[a](` and `**a` stay text.
  4. HTML stays text inside a table cell, a quote and a link text; `safeHref` false for `javascript:alert(1)`, `JaVa\tScript:x`, ` javascript:x`, `vbscript:`, `data:`, `file:`, `//evil`; true for `./a.md`, `#x`, `https://x`, `mailto:a@b`; the link span carries `safe` and `external`.
  5. `slug`/`outline`: duplicates suffixed, punctuation and backticks stripped, `Cycle & plan` -> `cycle--plan` rule written literally in the test (GitHub rule: lowercase, drop all but letters, digits, space, hyphen, underscore, spaces to hyphens).
  6. Existing four tests untouched and green; on their four inputs `mdDoc` and `mdBlocks` agree once heading ids are dropped.
- Parser decision rule, recorded in the PR body with the measures (C-AR-5b): keep `markdown.ts`; propose `marked` only if (a) the test on the three real files fails after a fair attempt, or (b) `markdown.ts` exceeds ~250 lines. Measured on the real files by script (DA, 2026-12-20): ST-04 spec 138 table lines = 14 tables, 110 body rows, 4 to 9 columns, 131 strong (14 containing code), ~589 inline code spans, 3 nested list lines, no link, no image (its one `![` is `#![no_std]` in code), 13 lines with HTML-looking text, 61 snake_case words; kg-model 83 table lines = 7 tables, 69 body rows, 3 images (no link), front matter (two `---` lines), 10 `$` math spans; ST-37 record 14 strong, 64 code spans, no table, 3 HTML-looking lines. No table row of the three files has a pipe inside a code span or a different cell count than its header. That is one table scanner (about 25 lines), one nesting inline scanner (about 50), headings with ids and `outline` (about 15), front matter and hr: with today's 44 lines, an estimate of 150 to 190 lines, under 250; the report is read against that band. T-1 does the real measurement (final line count, real-file pass) and states it; it never adds `marked` itself.
- Wrong case tried: drop the escaped-pipe handling and watch test 1 fail.
- Local checks: `npm test` and `npm run build` in `crates/web/ui` (no Cargo).

### T-2..T-7 (PR 2 onward): see `04_plan.md`

The planned tasks, with their `pr`, size, start-after and engine unit waited for, are in `04_plan.md`; their rules are `02_specs.md` KN-01..KN-74. Summary:

| Task | What | PR | Wave | Waits for |
|---|---|---|---|---|
| T-1 | Markdown reader | 1 | 0 | merged (#502) |
| T-2 | `docs.ts` pure model and reader amendments | 2 | 2 | nothing |
| T-3 | The Knowledge place on `kg.*`, phase documents and laws; graph workspace moved verbatim | 3 | 2 | ST-210 PR 2 (`fx`, `clean`) |
| T-4 | Documents, Decisions, Diagrams on the labelled fixture; `DocReader` | 4 | 2 | nothing |
| T-5 | `repo.files` and `repo.file` wiring | 5 | 3 | **B.1** (ST-206 PR 1) |
| T-6 | Store documents; `Story.tsx` on `DocReader`; `mdBlocks` deleted | 6 | 3 | **S-A4 PR 2**; ST-211 PR 2 |
| T-7 | S5 rehearsal and close | docs PR | 4 | the pilot |

## PRs

| PR | Tasks | Merge after |
|---|---|---|
| 1 | T-1 | merged (#502) |
| 2 | T-2 | plan validated (pure) |
| 3 | T-3 | PR 2; ST-210 PR 2 |
| 4 | T-4 | PR 3 (its round-trip rules KN-79 and KN-80 also need ST-205 PR 4 on `main`, see `04_plan.md` T-4) |
| 5 | T-5 | PR 4; B.1 |
| 6 | T-6 | PR 5; ST-211 PR 2; S-A4 PR 2 |

The earlier split (PR 2 = T-2..T-4, PR 3 = T-5, PR 4 = T-6) is replaced (arbitration A-1). Merge commit, `main` merged into the branch first, `npm test` and `npm run build` for each PR (and `npm run render` for PR 3, 4, 6), `anvil diff summarize` before push, no AI trailer. The caller closes phases in `state.json` in the last PR.

## Collisions (checked)

T-1 touches `crates/web/ui/src/markdown.ts` and `markdown.test.ts` only (plus this story's folder).
- ST-203 (C.1, sibling worktree `st-203`): its `zones.toml` file list has `index.css`, `theme.ts`, `ui.tsx`, `route.ts`, `App.tsx`, `shell.tsx`, `marks.tsx`, `registers.ts`, `hallmark.ts`, `glyphs.ts`, `motion.ts`, `frame.ts`, `frameFixture.ts`, `guards.test.ts`, `screens/{Frame,Scenarios,AgentPanel,Settings,Roadmap}.tsx`, `public/fonts/**`, `render/**`, `package.json`, `Makefile`, `docs/brand/**`. None is `markdown.ts` or its test: **no collision**. `guards.test.ts` (R-42, R-65) derives its file list from `zones.toml` and scans for hex colours and `outline:none` in `tsx`/`css`: T-1 adds no `tsx`, no CSS, no hex. T-1 uses no G token, no `App.tsx`, no `route.ts`.
- ST-197 owns `Story.tsx`, the only consumer of `mdBlocks`: T-1 leaves `mdBlocks` and `Block` byte-for-byte, so there is no collision and Story.tsx's compile does not change.
- T-3 and T-4 will touch `Knowledge.tsx` and `kg.ts`: not in ST-203's list. A change to `route.ts`/`App.tsx` goes through the integrator rule (ST-203 `03_archi.md` section 13).
- `package.json`/lockfile: untouched (no new dependency).

**Wave-2 update (PR 2 onward).** #515 shipped the G shell (`Frame`, `route.ts` with `sel`/`layer`/`at`/`g`/`m`, `marks.tsx`, `Scenarios.tsx`); `frameFixture.ts` is C.3's to delete and is not reused. Shared integrator files and what this story does to them (details `03_archi.md` section 7):
- `route.ts`, `route.test.ts`: one widening (`fx` accepts `knowledge`), PR 3, after ST-210 PR 2 and with ST-211 PR 1's widening merged first or `main` merged in. The projection is `m` (ST-211's `listRoute` clears `g`).
- `render/rules.mjs`, `guards.test.ts`: append-only (KN ids, one fixture importer, the no-write guard).
- `App.tsx`, `shell.tsx`, `index.css`: not edited (`index.css` one appended block at most; `App.tsx` one line only if the status line's `fixture` flag is not yet generic).
- `screens/Story.tsx`: PR 6 only, after ST-211 PR 2 (which cuts `PlanReview` and removes `StoryPage`), A's S-A1 `rev` change and the S-A4 PR 2 merge.
- `screens/Frame.tsx`, `frame.ts`, `marks.tsx`, `registers.ts`: used, not edited. ST-210's `routeOf` for a question ask must open `m=graph` (hand-off, A-10).
- `markdown.ts`/`markdown.test.ts`: this story's alone (PR 2 amends, PR 6 deletes `mdBlocks`).

## Flags for the pilot

Never decided by this plan; each is for the wave-0 batch or the stop named.

1. **`marked`** (new dependency, mandatory stop 2): **decided no** (pilot, wave 0). Original text: recommended **no**. The plan keeps `markdown.ts`; T-1 measures. If T-1 reports (a) or (b) of the decision rule, the lead stops and asks; nothing is vendored or added to `package.json` in wave 0.
2. **A second parser entry (`mdDoc`) next to `mdBlocks`**: it avoids editing `Story.tsx` while ST-197 owns it (a new `Block` type would break its unguarded last branch under `tsc`); the price is a copied loop and two exports for a while (removed in T-6, drift test). Alternative: change `Block` in place and edit Story.tsx now (collision with ST-197). Recommended: as planned.
3. **Table rows longer than the header**: none in the three real files (no pipe inside a code span); GFM would truncate; the plan keeps every cell so no data is hidden. Pilot to confirm, or ask for GFM truncation.
4. **Navigation**: Knowledge layers and document deep links (`#knowledge/...`) need route rows in `route.ts`, which C.1's integrator owns; the plan requests, never edits (navigation flag).
5. **Direction G and fixtures**: the Knowledge frame uses G components of C.1 only, no new token; a missing role is asked from C.1, never added here.
6. **Contract and scenario**: K-3's shapes (`repo.files`, `repo.file`, size cap, `mime`) are taken as written in `contracts.md`; any mismatch with B.1 is a stop 3. S5 expects document "revision and date" and "range of the symbol" on `repo.file`: if B.1 does not carry a commit date or a symbol range, the scenario outcome changes (stop 3). `by` on documents is not in K-3: shown only where the store or phase documents carry it.
7. **Search over document titles**: the title index needs the document list, which is K-3 (`repo.files`) for repo documents; before B.1 the title search covers phase documents and fixtures only. The scope sentence stays literal either way (RC-K2); pilot to confirm this narrower interim scope reads acceptably.
8. **Story id link `ST-n`** opens Work: a work item for a story with no work item (old stories) is "not in Work", a scope note not a broken link; pilot to confirm the wording.
9. **Size** (see "Cycle decision" for PR 2): if the Knowledge frame plus the four projections exceed M at T-3, split into two PRs under the same id (not a new scope); an overrun of 2x is stop 5.

10. **Existing graph writes in `Knowledge.tsx`** — **DECIDED (pilot, wave 0): left untouched in the MVP**; boundary in `03_archi.md` section 5, pinned by AC-16 and KN-58. Original text: (`node.add`, `withdraw`, `restore`, `supersede`, `question.answer`, link; ST-175): the sheet and S5 say Knowledge is read-only in the MVP. T-3 leaves them as they are; keeping, moving or removing them is the pilot's decision.
11. **Wording**: S5 step 6 says "not stated in this record", RC-K8 says "not stated in this document". AC-8 takes the noun as a parameter; the cadre text is not edited here.

12. **Cadre wording, Mermaid.** A's Mermaid blocks are in `cycle/03-requirements.md`; K-6, S5 step 4, RC-K6 and the C.6 exit say `04-architecture.md`, which has none. Tests and fixture use 03; the cadre text is the orchestrator's to correct (A-8).
13. **S5's "decision" register.** S5 step 2 lists fact, intent, decision, unknown; C.1's registers are fact, intent, reading, unknown. Knowledge shows the item kind `Decision` as a word and the register of its basis (A-8).
14. **Search words are not in the URL.** Back from an item inside the page keeps them (component state); a reload or a link does not. Stated limit.
15. **Preselecting a node in the graph tools.** A node frame links to the Graph projection but does not preselect the node there (one line in the moved code, which the decision leaves untouched); follow-up if the rehearsal asks.

## Plan summary

- Effort: size M as framed, about 8 to 10 agent sessions for PR 2 to 6 (story session for red tests and skeleton, a fresh coder per task; T-7 one rehearsal with the pilot).
- Delivery: PR 2 (pure model) can start at validation; PR 3 and 4 run on labelled fixtures once ST-210 PR 2 is merged; PR 5 waits for B.1 (ST-206 PR 1); PR 6 for ST-211 PR 2 and S-A4 PR 2. Before them Knowledge shows the graph, phase documents, laws and fixtures, and says what it cannot read.
- Watch: (1) B.1's real shapes against K-3 and RG-ST206-8/9 (date and range not served, A-3); (2) `route.ts`/`Story.tsx` ownership by other units; (3) the absence wording (never "recorded", never an absence without its scope); (4) the graph workspace moved byte for byte; (5) the S5 "under five steps" target on real documents (tests are named by Rust path in specs).
