# ST-204 — MVP C.6 Knowledge and documents (light cycle)

Sources: `.ctdd/cadre/mvp/workshop/07-breakdown.md` (C.6, C-AR-5b), `03-requirements.md` RC-K1..K8, `04-information-architecture.md` (Knowledge), `08-contracts.md` (K-1, K-3, K-6), scenario `scenarios/S5-product-understanding.md`, `contracts.md`, `execution.md`. Branch `story/st-204-knowledge-documents`. English only. Status: plan for validation in the wave-0 batch; only T-1 may run in wave 0.

## Cycle decision: light

`docs/decisions/light-cycle.md` asks for: size S or M, zone `Gen`/`Std`, no frozen contract, authorization, presence or executor.

- Size: M (07-breakdown, "M; read-only UI"). Held across the whole story only if the wiring tasks stay small; see "Plan summary".
- Zone: every file is in `crates/web/ui/` and is declared `Gen` in this story's `zones.toml` (the caller creates it, same shape as ST-203's). No Rust, no `crates/core`/`crates/plan`, no `docs/contract/`.
- Contract: none touched. C only **reads** `kg.*`, `agents.story.documents`, `repo.files`, `repo.file`, `law.status`; no write action, no presence, no executor.
- Verdict: **light cycle qualifies for PR 1 (T-1)**; PR 2 (T-2 to T-4) is re-decided at the wave-2 plan validation (DA O-7: 7 tasks, 14 criteria, a rework of `Knowledge.tsx`; "in doubt, full"). Switch rule: a split already needed at T-3, or more than about 900 changed lines in PR 2, runs the rest of PR 2 in the full cycle. The story session writes this one sheet, a fresh coder makes red tests green (`docs/decisions/tests-first-coder.md`), phase 8 is a real review.
- Stops that switch to the full cycle: a Rust change (e.g. B.1 not exposing what K-3 says), a write from Knowledge, a contract row change, a size over M. Doubt on any of them: full, and the lead says so.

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
| AC-5 | `docs.ts` (pure): document index (title = first heading, headings), link resolution to one of `document` (path resolved against the linking document), `anchor`, `rule` (`RG-...`, `INV-...`), `story` (`ST-n`), `external`, `broken` (target not in the index, with the target path: S5-V2), never opening a wrong file. | RC-K4, S5-V2 | 2 |
| AC-6 | Relations shown are only those written in a document (links, rule ids), `\checks`, or graph neighbours, each with its source; nothing inferred. "Related knowledge" (from a decision) and "Explained in" (from a rule) appear only where one of those data links them, and each has a test with and without the link. | RC-K5 | 2 |
| AC-7 | Search merges `anvil.kg.search` statements and document titles and headings; the field says "graph, document titles and headings; full text not searched". "Lease" on F-ANVIL returns graph hits grouped by class plus matching titles. | RC-K2, S5 step 1 | 2 |
| AC-8 | Absence wording: one pure function with four cases (*found*, *not stated in this document*, *none found in the sources searched* + scope, *search unavailable* + the source); the scope is a parameter (graph, titles and headings for S5 step 6; `law.status` of every domain for step 7, "none found"); the noun of what was opened is a parameter ("document", "record"). It throws on an empty scope, and the test carries one `@ts-expect-error` call without scope (`npm run build` fails if the type stops refusing it); the four wordings are literal strings; a test walks every output and asserts none contains "recorded". | RC-K8, S5 steps 6 and 7, acceptance 2 | 2 |
| AC-9 | Knowledge is the G frame's fourth place: list, frame and layers on `kg.*` and phase documents; Documents, Decisions, Diagrams, Graph projections; graph node with class, freshness and neighbours by hop, its lineage and the open questions (`kg.lineage`, `kg.question.*`); "time, revision and relation: not exposed yet" (K-2 deferred). | RC-K1, K7 | 2 |
| AC-10 | Every item shows its provenance: repository, path, revision read, `by`; history "not readable in Anvil yet" when not served; a superseded decision record says so and links its successor. | RC-K7, S5 acceptance 3 | 2 (fixtures) / 3 (real) |
| AC-11 | Documents beyond phase documents and decision records read through `repo.file` at a revision; a refused read (non-commit revision, image over cap, any mime outside png/jpeg/gif/webp, SVG included) says why and shows nothing in its place (S5-V6); code opened from "implemented by" shows its revision and the symbol range only if B.1 serves one, else says so (S5 step 5); an image `src` is resolved against the document path through `repo.file`, never as a raw URL; before B.1 lands the same screens run on labelled fixtures and say "not readable in Anvil yet". | K-3, RC-K1, S5 step 3, V6 | fixtures 2 / real 3 |
| AC-12 | Diagrams: a `.puml` file and a Mermaid block in a document show as labelled sources with path and revision; the committed image sits beside its source only when a file with the same stem and a `png` extension exists (`flow.png` beside `flow.puml`; `formal/session.puml` says "no committed image"). No renderer. | RC-K6, XR-10, XR-18, S5 step 4 | fixtures 2 / real 3 |
| AC-13 | Documents moved into the store by S-A4 (`cycle_doc_revision`) show in Documents with their revision; the phase-document reader of Story.tsx uses the same reader. | RA-K1..K3, A-X2 | 3 (after S-A4 PR 2) |
| AC-15 | No knowledge entry for the concept: documents that mention it are shown and "No knowledge entry" is said (S5-V1); a document and the code it describes opened at different revisions show both revisions and the page does not resolve the difference (S5-V3). | S5-V1, V3 | 2 (fixtures) / 3 |
| AC-14 | S5 rehearsal: from a search, in under five steps, the rule text, the decision record, the code and the tests are reached; evidence recorded, not scored. At 390 px documents and search read and diagrams scroll inside their box (S5-V5). | S5 acceptance 1, V5 | R-rehearsal |

## Tasks

`wave` is the execution.md depth for reporting; "start after" is what gates. A task status is mirrored by the caller in `state.json` `tasks` (not written here). The task brief is what the task's agent reads; it reads nothing else of `.ctdd`.

### T-1 Markdown reader (wave 0, start now, independent of C.1)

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

### T-2 `docs.ts` pure model (wave 2, start after C.1 fixtures are published; merge after C.1, per `execution.md`)

- Rules: AC-5, AC-6, AC-7, AC-8, AC-15, part of AC-10 (RC-K2, K4, K5, K7, K8).
- Files: new `src/docs.ts`, `src/docs.test.ts`. Reuse: `kg.ts` (`toNode`, `searchInput`, `byClass`), `markdown.ts` (`mdDoc`, `outline`, `safeHref`), `api.ts` (`Obj`, `str`, `list`).
- Red tests: index of a document set (title, headings); link resolution table (relative with `..`, anchor-only, rule id, story id, external, broken with its target); relations only from written links/rule ids; search merge keeps graph grouping and title hits, scope sentence literal; one test per absence wording and a failing-by-design case (absence rendered without scope is refused by the function's type: scope is required); superseded record detection from its text status line and successor link; "history not readable yet" literal. No route shape is encoded here: targets are plain data (`{kind:'rule', id}`) that C.1's `route.ts` helpers map in T-3.

### T-3 The Knowledge place on `kg.*` and phase documents (wave 2, start after C.1 merged and T-2)

- Rules: AC-9, part of AC-10 (RC-K1, K7), AC-7 wired.
- Files: `src/screens/Knowledge.tsx` reworked into the G frame (list / frame / layers, vellum leaf with outline, anchors, source toggle that keeps position), `src/kg.ts` only for added pure helpers. Not `App.tsx`, `route.ts`, `shell.tsx`: C.1's integrator owns them; a route row for a Knowledge layer or document is requested from the integrator, never edited here.
- Data: `anvil.kg.search|read|lineage|question.*` (unchanged, K-1) and `agents.story.documents` for phase documents; Documents projection lists phase documents per story, and says what it cannot read ("not readable in Anvil yet") for the rest.
- Reuse: C.1's `Frame`, registers, glyph and mark components (read their API from ST-203's `03_archi.md` once merged), `useRead`, `Empty`, `useScope`. Rendering test follows C.1's render-runner rules if its fixture mechanism allows (otherwise a labelled fixture and screenshots in the PR).
- Out: no new write; the "open in the law editor" link is a plain link to Laws. The existing graph gestures of `Knowledge.tsx` (`node.add`, `withdraw`, `restore`, `supersede`, `question.answer`, link) stay reachable and unchanged: removing them is the pilot's call (Flag 10).

### T-4 Documents, Decisions, Diagrams on labelled fixtures (wave 2, same start as T-3)

- Rules: AC-10, AC-11, AC-12 (fixture variants), S5-V2, V3, V6.
- Files: `src/knowledgeFixture.ts` (labelled `Fixture data`, same pattern as C.1's `frameFixture.ts`), tests in `docs.test.ts`, screen parts in `Knowledge.tsx`. A fixture is built from the real F-ANVIL facts: `ST-37-executor.md`, ST-37 specs rule RG-ST37-3.1, `.ctdd/cadre/ctdd-lang/flow.puml` + `flow.png`, `.ctdd/cadre/formal/session.puml` without image, a Mermaid block of A's `cycle/04-architecture.md`, a refused read (image over cap), a broken link.
- Image beside source: pure function on a path list (`same stem, png`), test on the 20 sources and 3 PNGs of `ctdd-lang/` listed literally.

### T-5 Documents and diagrams on `repo.files` and `repo.file` (wave 3, wiring; start after B.1 merged: K-3)

- Rules: AC-11, AC-12, AC-10 real; S5 steps 3, 4, 5, 8.
- Files: `src/docs.ts` (pure input builders and mappers on `repo.files {repo, rev, under}` and `repo.file {repo, rev, path}`, text or `{mime, bytes}`, as `kg.ts` does; the fetch is `useRead` in the screen; `{mime, bytes}` becomes an image only for png/jpeg/gif/webp), `src/inputs.cases.ts` (and the ledger `inputs.uncovered.json` if a case is deferred: `inputs.test.ts` requires every action name found in source), `Knowledge.tsx`, `knowledgeFixture.ts` kept for tests only. Before B.1: nothing here runs; the fixture stays the fallback and the page says "not readable in Anvil yet". A contract mismatch against B.1's merged shapes is a stop (execution.md stop 3), not a local adaptation.
- Border review: independent review of this wiring task by a fresh reviewer reading the contract row K-3 and S5, not the summary (execution.md, "Independent reviews at the borders").

### T-6 Store documents and phase-document reader (wave 3, wiring; start after ST-197 / S-A4 PR 2 merged)

- Rules: AC-13 (RA-K1..K3, A-X2, S5 step 3).
- Files: `src/screens/Knowledge.tsx` Documents source; `src/screens/Story.tsx` `Markdown` component moved to `mdDoc` (tables, links) and `mdBlocks` deleted. ST-197 owns `Story.tsx` until it merges; A's S-A1 `rev` change and C.5's Work rework also reach it. T-6 starts only after ST-197 is merged and no open pull request touches `Story.tsx`, and merges `main` first. Documents read from the store carry `cycle_doc_revision`.
- Fallback before: phase documents through `agents.story.documents` as today (T-3).

### T-7 Rehearsal and review (wave 4, with the pilot)

- S5 rehearsal on `F-ANVIL`, recorded, not scored: under five steps from "lease" to rule, record, code, tests; "why 5 s" reads the third wording; "which rules guard it" reads *none found* over `law.status` of every domain; every item shows its revision.
- Phase 8: `reviewer` and `ponytail-review`, `07_review.md` present, one PR per task group (PRs below).

## PRs

| PR | Tasks | Merge after |
|---|---|---|
| 1 | T-1 | nothing (wave 0) |
| 2 | T-2, T-3, T-4 | C.1 (frame on `main`) |
| 3 | T-5 | B.1 |
| 4 | T-6 | ST-197 / S-A4 PR 2 |

Merge commit, `main` merged into the branch first, `npm test` and `npm run build` for each PR, `anvil diff summarize` before push, no AI trailer. The caller closes phases in `state.json` in the merging PR.

## Collisions (checked)

T-1 touches `crates/web/ui/src/markdown.ts` and `markdown.test.ts` only (plus this story's folder).
- ST-203 (C.1, sibling worktree `st-203`): its `zones.toml` file list has `index.css`, `theme.ts`, `ui.tsx`, `route.ts`, `App.tsx`, `shell.tsx`, `marks.tsx`, `registers.ts`, `hallmark.ts`, `glyphs.ts`, `motion.ts`, `frame.ts`, `frameFixture.ts`, `guards.test.ts`, `screens/{Frame,Scenarios,AgentPanel,Settings,Roadmap}.tsx`, `public/fonts/**`, `render/**`, `package.json`, `Makefile`, `docs/brand/**`. None is `markdown.ts` or its test: **no collision**. `guards.test.ts` (R-42, R-65) derives its file list from `zones.toml` and scans for hex colours and `outline:none` in `tsx`/`css`: T-1 adds no `tsx`, no CSS, no hex. T-1 uses no G token, no `App.tsx`, no `route.ts`.
- ST-197 owns `Story.tsx`, the only consumer of `mdBlocks`: T-1 leaves `mdBlocks` and `Block` byte-for-byte, so there is no collision and Story.tsx's compile does not change.
- T-3 and T-4 will touch `Knowledge.tsx` and `kg.ts`: not in ST-203's list. A change to `route.ts`/`App.tsx` goes through the integrator rule (ST-203 `03_archi.md` section 13).
- `package.json`/lockfile: untouched (no new dependency).

## Flags for the pilot

Never decided by this plan; each is for the wave-0 batch or the stop named.

1. **`marked`** (new dependency, mandatory stop 2): recommended **no**. The plan keeps `markdown.ts`; T-1 measures. If T-1 reports (a) or (b) of the decision rule, the lead stops and asks; nothing is vendored or added to `package.json` in wave 0.
2. **A second parser entry (`mdDoc`) next to `mdBlocks`**: it avoids editing `Story.tsx` while ST-197 owns it (a new `Block` type would break its unguarded last branch under `tsc`); the price is a copied loop and two exports for a while (removed in T-6, drift test). Alternative: change `Block` in place and edit Story.tsx now (collision with ST-197). Recommended: as planned.
3. **Table rows longer than the header**: none in the three real files (no pipe inside a code span); GFM would truncate; the plan keeps every cell so no data is hidden. Pilot to confirm, or ask for GFM truncation.
4. **Navigation**: Knowledge layers and document deep links (`#knowledge/...`) need route rows in `route.ts`, which C.1's integrator owns; the plan requests, never edits (navigation flag).
5. **Direction G and fixtures**: the Knowledge frame uses G components of C.1 only, no new token; a missing role is asked from C.1, never added here.
6. **Contract and scenario**: K-3's shapes (`repo.files`, `repo.file`, size cap, `mime`) are taken as written in `contracts.md`; any mismatch with B.1 is a stop 3. S5 expects document "revision and date" and "range of the symbol" on `repo.file`: if B.1 does not carry a commit date or a symbol range, the scenario outcome changes (stop 3). `by` on documents is not in K-3: shown only where the store or phase documents carry it.
7. **Search over document titles**: the title index needs the document list, which is K-3 (`repo.files`) for repo documents; before B.1 the title search covers phase documents and fixtures only. The scope sentence stays literal either way (RC-K2); pilot to confirm this narrower interim scope reads acceptably.
8. **Story id link `ST-n`** opens Work: a work item for a story with no work item (old stories) is "not in Work", a scope note not a broken link; pilot to confirm the wording.
9. **Size** (see "Cycle decision" for PR 2): if the Knowledge frame plus the four projections exceed M at T-3, split into two PRs under the same id (not a new scope); an overrun of 2x is stop 5.

10. **Existing graph writes in `Knowledge.tsx`** (`node.add`, `withdraw`, `restore`, `supersede`, `question.answer`, link; ST-175): the sheet and S5 say Knowledge is read-only in the MVP. T-3 leaves them as they are; keeping, moving or removing them is the pilot's decision.
11. **Wording**: S5 step 6 says "not stated in this record", RC-K8 says "not stated in this document". AC-8 takes the noun as a parameter; the cadre text is not edited here.

## Plan summary

- Effort: size M, about 6 to 8 sessions of agents in total (human estimate 4 to 5 days, divided by 3 per memory). T-1 alone: one story session (red tests) plus one fresh coder, under half a day; T-2 to T-4 about 3 sessions; T-5 and T-6 one small session each; T-7 one rehearsal with the pilot.
- Delivery: wave 0 is T-1 only (PR 1, independent of C.1 and mergeable alone). T-2 to T-4 wait for C.1's frame on `main` (wave 2). T-5 waits for B.1 (`repo.files`, `repo.file`); T-6 for ST-197 / S-A4 PR 2. Before them the Knowledge place runs on `kg.*`, phase documents and labelled fixtures, and says so.
- Watch: (1) the `marked` threshold, measured in T-1 and reported; (2) `Story.tsx` and `App.tsx`/`route.ts` ownership by other units; (3) B.1's real shapes against K-3 (date, range, size cap); (4) absence wording: no rendering of an absence without its scope, no "recorded"; (5) table rows with pipes inside code, real ST-04 data.
