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

# Wave-2 pass (PR 2 onward)

Read after phase 4: `01_story.md`, `02_specs.md` (KN-01..KN-74), `03_archi.md`, `04_plan.md`, `zones.toml`, checked against `crates/web/ui/src` (`markdown.ts`, `kg.ts`, `screens/Knowledge.tsx`, `Frame.tsx`, `Scenarios.tsx`, `Story.tsx`, `route.ts`, `frame.ts`, `marks.tsx`, `progress.ts`, `laws.ts`, `inputs.test.ts`), `render/rules.mjs`, the engine (`wiring/kg.rs`), the real files (`laws/agents.*`, `docs/decisions/`, `.ctdd/cadre/**`), B's plan (`origin/story/st-206-facts-evidence`, `02_specs.md` RG-ST206-1..13), the sources (RC-K, K-1/K-3/K-6, S5) and the sibling plans ST-210 and ST-211 (read only).

**Independence caveat (arbitration A-9).** This pass was run by the planning session, not by a fresh agent. `execution.md` asks for an Opus/medium pass only on a Full zone or the merge gate; this story has none. The findings were looked for against the code and the real files, not the documents. The fixture `F-KNOW` is written by the same session as its tests; the real-file tests (KN-13, 14, 15, 25, 32) and the rehearsal (T-7) are what keep it honest.

Severity: **major** = a green result would mean less than it claims, a pilot-visible lie, or a contract problem; **minor** = a cost or a wording.

## Findings

| Id | Sev | Finding | Evidence |
|---|---|---|---|
| D-1 | major | The light-cycle verdict does not hold for PR 2 onward: the re-scoped story is 16 criteria, 7 tasks, about 3 000 changed lines in PR 2 to 4, a rework of a 339-line screen and a new 12-file surface. The sheet's own switch rule (about 900 lines in PR 2) is met. | `01_story.md` "Cycle decision"; `docs/decisions/light-cycle.md` ("size S or M"; "in doubt, full"); estimates in `04_plan.md`. |
| D-2 | major | AC-11 says png/jpeg/gif/webp images, SVG refused. B.1's plan serves `kind: "image"` for png, jpg/jpeg **and svg**, and `not_text` for gif/webp; C would never see a gif or webp, and an SVG arrives as an image. Reading the sheet, a coder would map SVG to an `<img>`. | RG-ST206-6 (`pic.gif` is `not_text`, `svg` always image, "C renders an svg as an image only"). |
| D-3 | major | Before B.1 only phase documents are indexed, so "a target not in the index is broken" paints every link to any other file as broken: a false statement, in a scenario (S5-V2) whose point is to be exact. | AC-5 as written; `Story.tsx` phase documents are the only index today. Fix: `complete` flag, `unlisted` (Am-1, KN-21). |
| D-4 | major | The Mermaid source "in A's `cycle/04-architecture.md`" does not exist: the three Mermaid blocks of A's framing are in `cycle/03-requirements.md` (lines 53, 105, 129); `04-architecture.md` has none (checked by grep). T-4's fixture, AC-12, K-6, S5 step 4, RC-K6 and the C.6 exit all name the wrong file. | `grep -c mermaid .ctdd/cadre/mvp/cycle/*.md`. Fixture and tests use 03; the cadre text is the orchestrator's to correct (A-8). |
| D-5 | major | The projection in `g` is wiped by ST-211's `listRoute` ("Back to list" clears `g`): a graph node, once left, drops the pilot on Documents. | ST-211 `02_specs.md` WK-05 (`g` cleared, `m` kept). Fix: `m` (Am-2, KN-51). |
| D-6 | major | Pinning "the graph writes stay reachable" by `scanActions` cannot work: the writes go through `send('anvil.kg.x', ...)`, a template (`anvil.kg.${action}`) and constants, none of which the scanner's call list matches; a dropped gesture would pass. Also today a question ask lands on `#/knowledge` where the card is on the first screen; with four projections it would land on Documents. | `inputs.ts` `CALL`; `Knowledge.tsx` `useSend`; ST-210 Am-4b `routeOf`. Fix: render rule with the engine down plus literal guard (KN-58), hand-off of `m=graph` (A-10). |
| D-7 | major | S5 step 3 wants "document revision and date" and step 5 "range of the symbol"; B.1's `repo.file` serves neither a date, an author nor a range. A page that shows a date would have to read git history (not available) or invent one. The decision record's own `Date:` exists only in some records (the real ST-37 record has none). | RG-ST206-8 output; real `ST-37-executor.md` header. The scenario outcome changes: stop 3 if accepted silently (A-3). |
| D-8 | major | An image `src` built from `mime` and `bytes` as-is is an injection and a trust problem: `mime` or `bytes` containing a quote or `javascript:`-like text lands in an attribute; an SVG in `data:` runs no script in `<img>` but the plan relied on CSP. | CSP `img-src 'self' data:` allows `data:`; Am-4, KN-42 (allowlist of two mimes, base64 charset, nothing else). |
| D-9 | major | "Implemented by" and "tests" cannot come from the graph: `kg.read` serves no relation word (K-2 deferred), and a `.spec`'s `\checks` names tests by Rust path (`rust:anvil-agents::tests::...`), not by file. Turning a module path into `crates/agents/tests/lease.rs` is an inference the requirements forbid; the S5 "under five steps" criterion may be unreachable on real data. | `laws/agents.spec` lines 10, 11; `wiring/kg.rs`; RC-K5. Fix: code paths only where written (KN-23); the rehearsal reports the gap (risk 4). |
| D-10 | major | Documents come from repositories: bidi overrides and control characters in a title, a cell or a heading are readable-text attacks; `target="_blank"` without `rel` leaks the opener; T-1's `safe` is only a data field until the renderer reads it (review R-1). | `07_review.md` R-1; ST-210 Am-4 (`clean`). Fix: Am-5, KN-53, KN-62 (`HOSTILE` list). |
| D-11 | minor | `RG-ST37-3.1` is a specification rule id (a heading of the ST-37 specs), not a rule of a `.law`; RC-K4 "a rule id opens the rule in Laws" would route it to a page that has no such rule. Law ids are `INV-nn` and `REF-nn`. | `laws/agents.law`; `.ctdd/stories/ST-37/02_specs.md` line 94. Fix: two kinds, `law` and `spec` (KN-22); a spec id opens its heading in the specs document when listed. |
| D-12 | minor | Step 7 ("which rules guard it") searches `law.status`, which is not in RC-K2's scope sentence; mixing it into the same sentence would make the sentence false, hiding it would drop the step. | RC-K2 literal; S5 step 7. Fix: separate "Rules" group with its own scope sentence (KN-31, KN-32, A-5). |
| D-13 | minor | B.1 refuses a bare `main` and `HEAD` (`invalid_rev`); the UI knows no default branch. | RG-ST206-1; `projects.ts` has no branch field. Fix: `refs/heads/main`, echoed 40-hex shown (A-4). |
| D-14 | minor | "Related knowledge" through `kg.context-for` returns ancestors and motivating nodes as well as direct `file` matches, and the `<repo>` part of a `file:<repo>:<path>` seed is not documented (path or name). A wrong form gives silently no result. | `context_for` in `wiring/kg.rs` (`reason`: `symbol`, `file`, `motivated`, `ancestor`); the `AddNode` placeholder `file:<repo>:<path>`. Fix: show the served `reason` (KN-24); verify the form on one real node at T-5/T-7; a miss says `none found` with its scope. |
| D-15 | minor | A decision record has no uniform header (`Status:` or `- Status:`, `Date:` sometimes, `Story:` rarely): a parser that defaults a missing date would invent one. | `grep` over `docs/decisions/` (28 files). Fix: a missing field is `undefined` and reads `Not stated in this record.` (KN-13, KN-41). |
| D-16 | minor | The Graph projection keeps the old screen's own search field, so the page has two search fields. | `Knowledge.tsx` search form (moved unchanged by decision). Noted for the UX pass (memory: UX in one block). |
| D-17 | minor | The sheet's T-6 start ("after ST-197 merged") is not enough: ST-211 PR 2 cuts `PlanReview` and removes `StoryPage` in `Story.tsx`, and A's S-A1 `rev` change also lands there; the `Markdown` swap needs no store at all. | ST-211 `03_archi.md` section 2; `07_review.md` of ST-203 (integrator note). Fix: T-6 gate widened; the swap may go alone (A-11). |
| D-18 | minor | A 44 px rule on "every control in the place" (KN-57 first draft) fails on the Frame's layer bar (36 px, `min-h-9`) and on inline prose links, neither ours to change. | `Frame.tsx` line 95; ST-211 A-13. Fix: KN-57 scoped and the PR body states the exclusions. |
| D-19 | minor | `docs.ts` could grow past what one file holds (index, links, ids, relations, provenance, mappers): about 500 lines. | `04_plan.md` sizes. Fix: split rule at about 400 lines (`docsLinks.ts`), zones list it. |
| D-20 | minor | The `fx=knowledge` widening is the third edit of the same `route.ts` lines (ST-210 PR 2, ST-211 PR 1); an unordered merge conflicts, and the status line's `fixture` flag in `App.tsx` is `scenarios`-only today. | `App.tsx` line 107; ST-210/211 `zones.toml`. Fix: PR 3 starts after ST-210 PR 2 (A-10), `main` merged first; one `App.tsx` line only if ST-210 did not generalise the flag. |
| D-21 | minor | A document of up to 1 MiB is rendered as one block list: slow, but bounded by B's cap; virtualisation would be a new mechanism. | RG-ST206-5. Fix: `ponytail:` comment with the upgrade path (`03_archi.md` section 6). |
| D-22 | minor | `Frame.tsx`'s index-based focus memory can restore focus on the wrong control when a live list re-renders under it; documents and search results are static after load, so the risk is low, but the graph source updates. | ST-211 D-21 (same finding); not changed here. |

## Disposition

| Id | Outcome | Where |
|---|---|---|
| D-1 | Accepted: full-cycle documents for PR 2 onward, tests-first split, one PR per task | `01_story.md` "Cycle decision", `04_plan.md` |
| D-2 | Accepted: png/jpeg only, SVG refused with its reason; AC-11 edited | Am-4, KN-42, AC-11 |
| D-3 | Accepted | Am-1, KN-20, KN-21, AC-5 |
| D-4 | Accepted for the fixture and tests (03); cadre wording is a flag for the orchestrator | KN-15, flag 12, A-8 |
| D-5 | Accepted | Am-2, KN-51, `03_archi.md` section 4 |
| D-6 | Accepted: render rule plus literal guard; hand-off to ST-210 | KN-58, A-10 |
| D-7 | Flag only (scenario outcome); the page says "not served" meanwhile | KN-40, A-3 |
| D-8 | Accepted | KN-42 |
| D-9 | Accepted (no inference); risk stated, rehearsal reports | KN-23, KN-25, risk 4 |
| D-10 | Accepted | Am-5, KN-53, KN-62 |
| D-11 | Accepted | KN-22 |
| D-12 | Accepted; separate scope sentence is a pilot call | KN-31, KN-32, A-5 |
| D-13 | Accepted; the default is a pilot call | KN-70, A-4 |
| D-14 | Accepted; verified at T-5 and T-7 | KN-24, `04_plan.md` T-5 |
| D-15 | Accepted | KN-13, KN-41 |
| D-16 | Noted (UX pass); not changed (moved code) | `03_archi.md` section 5 |
| D-17 | Accepted | `04_plan.md` T-6, A-11 |
| D-18 | Accepted | KN-57 |
| D-19 | Accepted | `03_archi.md` section 2, zones |
| D-20 | Accepted | `04_plan.md` PR table, A-10 |
| D-21 | Accepted (stated ceiling) | `03_archi.md` section 6 |
| D-22 | Noted, not changed | none |

## Pilot arbitrations needed (wave-2 plan validation)

Each has a recommendation; the plan assumes it until answered. Already decided by the pilot and **not** reopened: no `marked`; the existing graph writes are left untouched (boundary in `03_archi.md` section 5, KN-58); no new dependency; fonts and navigation as shipped; the accessibility deferral (#506); labelled fixtures before engines merge.

1. **A-1 PR slicing.** Five PRs after PR 1 (T-2, T-3, T-4, T-5, T-6) instead of the sheet's three (T-2..T-4 together). Recommend: five, because the sheet's own switch rule (about 900 lines) is met and each PR then reviews in one sitting; the cost is more merges (CI is off, local checks).
2. **A-2 Layer mapping of a document.** Gist = the reader, Behaviour = relations with their source, Grounds = provenance and revision note, Source = raw text with the heading range. Recommend: yes (reading is the first act; "Show in source" keeps the position). Alternative: Gist = provenance and outline, reader in Behaviour.
3. **A-3 What B.1 does not serve (commit date, author, symbol range). Superseded: split into A-3a (agreed) and A-3b (held) in the list after the independent pass.** S5 step 3 ("revision and date") and step 5 ("range of the symbol") change: the page shows the revision, says "date: not served", and shows a range only where a document writes it (`file:17`). This changes a scenario outcome (mandatory stop 3). Recommend: accept for the MVP and ask B now, while ST-206 PR 1 is open, for one field (the commit's date) on `repo.file`; if refused, the sentence stays.
4. **A-4 Revision asked.** `refs/heads/main` for every declared repository (B.1 refuses bare `main` and `HEAD`), the echoed 40-hex id shown. Recommend: yes; a repository without that branch reads `invalid_rev` in words. Alternative: a per-project branch setting (new setting, not now).
5. **A-5 Rules in the search.** A separate "Rules" group over the `.law` and `.spec` text of every domain, with its own scope sentence ("law.status of every domain (agents)"), leaving RC-K2's sentence untouched. Recommend: yes (S5 step 7 needs it). Alternative: no search of rules; step 7 reads "not offered" and the pilot uses Laws.
6. **A-6 No "open in the law editor" yet.** Laws has no deep link until C.4; a law id links to the Laws page with the id in the text, and nothing claims it opens the rule. Recommend: yes; the link gets a deep target when C.4 exposes one (a one-line change in C.6).
7. **A-7 Images.** png and jpeg shown; SVG refused with "SVG is not shown in the MVP" (B serves it as an image; gif and webp are not served at all). Recommend: refuse SVG (no S5 image is an SVG; avoids a data-URL SVG path). Alternative: show SVG through `<img>` only (B's contract note allows it).
8. **A-8 Cadre wording to correct (orchestrator's docs PR, not here).** The Mermaid blocks are in `cycle/03-requirements.md`, not `04-architecture.md` (K-6, S5 step 4, RC-K6, C.6 exit); S5 step 2's "decision" is not a register of C.1 (fact, intent, reading, unknown): Knowledge shows the item kind word `Decision` and the register of its basis. Recommend: yes, correct both.
9. **A-9 Independence of this pass.** Run by the planning session. Recommend: accept (no Full zone, no merge gate); the real-file tests and the rehearsal are the independent checks.
10. **A-10 Ordering with C.2.** C.6 PR 3 starts after ST-210 PR 2 merged (the `fx` key and `clean`); ST-210's question asks open `m=graph` (its `routeOf` literal changes), else they land on Documents. Recommend: yes, as C.5 did (its A-9); fallback if ST-210 slips: the integrator widens `fx` and C.6 carries a local `clean`, reported.
11. **A-11 T-6 split.** The `Story.tsx` swap (no store needed) may go alone after ST-211 PR 2 if S-A4 PR 2 is late. Recommend: yes.

## UX review fold-in (2026-12-20)

The pilot's independent UX and extensibility review asks for no contract change, no new story, no new field and no priority change; labelled fixtures only; the four G reading levels and the pilot's choice of depth stay; an extra explanation never unlocks a merge gate; translation, technical help and prior-decision links stay exploratory. Four checks land in this story as rules on existing tasks (`02_specs.md` section H, KN-75..KN-82; AC-17..AC-19):

- **Check 1 (RC-R9, RB-R3):** "residue" is B's unexplained remainder. `evidenceReading()` (KN-75) gives a B evidence document three presentations: analysis unavailable, complete with no decision and non-empty residue (still needs review, count and a way to open it), rationale unknown; KN-76 keeps the Knowledge reading (concepts with no entry, unresolved links) as the separate `leftovers` form of `absence()`; KN-77 renders all of them as distinct DOM states. KN-33's four literals are unchanged and KN-44's `No knowledge entry` note becomes the `leftovers` form. Open question for B: a report fragment equals a changed line (AR-8) for the count.
- **Checks 2 and 3 (round trip, head moved):** KN-78 (`landingPlan`, heading id and revision, never a line), KN-79 (twice, 1440 and 390, reordered list, late load), KN-80 (`Changed since you left`, the revision read is kept in `history.state`, nothing carried over by position). **Ownership: ST-205 (PR 4, T-21) owns the `Frame.tsx` fix** (`data-focus-key`, `restorePlan`, settle gate); this story edits no frame file, so `03_archi.md` section 5 ("not edited") still holds. Consequence recorded in T-4: KN-79 and KN-80 wait for ST-205 PR 4 and are the only rules that do.
- **Check 4:** KN-81 (`proofLines`: base text with its revision, never the head's). KN-82 is the one assumption on B.1 (a read by commit id); a refusal is stop 3.
- **Risk carried:** `history.state` is front-end only, so a reload drops the remembered revision and reads the head (stated in KN-80). Fixture growth (ST-80 record, three controls, a late-load hold) is the cost of the check; no production code path exists for any of them.

# Independent DA pass (fresh agent)

Reviewer: fresh devil's advocate, did not write the plan, read-only on everything but this file, 2026-12-20. Judged against the sources, not the plan's own summary: AGENTS.md, CONTRIBUTING.md, `light-cycle.md`, `tests-first-coder.md`, `execution.md`, `contracts.md`, RC-K1..K8, `04-information-architecture.md`, K-1..K-6, S5, B's `decision-diff/04-architecture.md` (Report, Residuals, Stmt, Decision), ST-206 `02_specs.md` (RG-ST206-6, 8, 9), the shipped UI (`markdown.ts`, `route.ts`, `Frame.tsx`, `screens/Knowledge.tsx`, `guards.test.ts`, `render/rules.mjs`) and the sibling plans ST-205, ST-210, ST-211 (zones, plans, specs). Pilot position taken as given: S5 is kept; B adds last-commit metadata to `repo.file` in a separate PR; "residue" is B's unexplained remainder; no S5 amendment is proposed below.

Severity: **blocker** = merging the plan as written produces a wrong statement to the pilot or a rule that cannot be satisfied; **major** = a green result means less than it claims, or a collision or contract problem; **minor** = cost, wording, or a gap with a cheap fix. Counts: 1 blocker, 12 major, 9 minor.

## Findings

### Blocker

**I-1 (blocker) `02_specs.md` KN-75, `01_story.md` AC-17: the residue reading covers one report shape out of four, and says "nothing was read" for a report that was read.**
Attack, against B's `Report` (`decision-diff/04-architecture.md`, lines 34-63, examples 2, 3, 6): (a) `status` has three values, `complete|partial|unavailable`. KN-75 maps "not `complete`" to `Analysis unavailable: nothing was read.` A `partial` report (example 3: adapter offline, deterministic content kept, a limit stated) has decisions, blocks and residuals; telling the pilot nothing was read is false, and it hides the decisions that were. Only `unavailable` carries no list and no residual (example 4). (b) Presentation 2 requires `decisions` empty. Examples 2 and 6 are `complete` with a decision (`config`; the `lock()` decision) and a non-empty remainder (blocks `unexplained`, an uncited authorization fragment, an `unaddressed` observation). KN-75 returns, for them, no residue presentation at all (only `rationale-unknown` per decision, or nothing). That is RC-R9's exact case ("partial and unexplained lines stay listed when every decision is accepted") and it is the common one; the plan's rule passes its own literals and still lets a non-empty remainder read as nothing to review. (c) `n === 0` and `decisions` empty returns `none`, ignoring `unaddressed: [observation id]` (a removed rule id with no decision is unaddressed with zero uncited fragments). (d) `rationale: Stmt|unknown` is the literal `unknown` or a `Stmt` whose `basis` is `observed|executed|declared|confirmed|inferred`. "A decision whose `rationale` basis is `unknown`" invents a basis value no contract serves; and a rationale with basis `inferred` is also not "stated in the record" and is shown as a statement with its basis (RC-R2), which the rule never says.
Fix: `evidenceReading(report)` returns a set, not one presentation: `{availability: 'unavailable'|'partial'|'complete', remainder?: {lines, unaddressed}, rationales: [...]}`. Wordings: `unavailable` keeps `Analysis unavailable: nothing was read.` (no digit); `partial` says `Analysis partial: <limit text>.` with what was read; the remainder sentence is built from `residuals.fragments.uncited` plus `unaddressed.length`, for **any** decisions count (`No decision found, ...` only when decisions is empty, else `<n> changed lines unexplained by these decisions. Still needs review.`); `none` only when `complete`, `uncited === 0` and `unaddressed` is empty. Rationale: `rationale === 'unknown'` (literal) or absent; a `Stmt` shows its `basis` word. Add the four literal reports above as golden fixtures copied from B's examples 2, 3, 4 and 6 (fixtures B-C1), not hand-made ones. Wrong cases to add: `partial` rendered as unavailable; example 2 rendered with no residue line.
Recommendation: **accept**, before PR 3 (T-3 owns KN-75).

### Major

**I-2 (major) KN-75..77 vs ST-210 N-80: the same reading is specified twice, on different inputs and different words; and Knowledge has no source for a B report.**
ST-210 `02_specs.md` N-80 words presentation 2 `No decision to review, <n> changed lines unexplained. Still needs review.` from B-X5's `lines {full_zone {unexplained, partial}, other}` (partial counted in); KN-75 words `No decision found, <n> ...` from `residuals.fragments.uncited` (partial excluded). The same PR would show 12 in Needs you and a different count in Knowledge, with two sentences. Both use `data-residue-count`. Also Knowledge reads no B action in this story (K-1, K-3, K-6 serve `kg.*`, phase documents, `repo.*`; no `diff.*`), so `[data-evidence]` exists on the fixture only: no wiring task (T-5, T-6) ever feeds it, and KN-77 passes against data nothing real produces.
Fix: one pure function (`evidenceReading`), owned by whichever story merges first (ST-210), imported by Knowledge; KN-75 keeps only the Knowledge-side rendering rules. If the pilot wants it in Knowledge before C.3, add the source to the plan (B-X5 read), else say in AC-17 that it is fixture-only until C.3 and drop it from "Wave 2 done". Also: KN-75 throws `Error('residue count not a count')` on engine data (`uncited` `-1`, `'12'`, `NaN`): an uncaught throw in a render path blanks the page for a malformed field, while `toFiles` correctly returns `{ok:false}`. A malformed count must map to `analysis-unavailable` with a reason, never throw.
Recommendation: **accept** the dedupe and the no-throw; the placement of the shared function is the lead's call.

**I-3 (major) KN-30, KN-31, KN-72, AC-7: titles and headings of repository documents cannot be searched under the plan's own read budget, and the scope sentence overclaims.**
`indexDoc({path, text})` needs the text; headings need the text. KN-72 forbids reading every document ("one `repo.file` per opened document", "no read of all documents"), `repo.files` returns paths only (RG-ST206-9), and phase documents are read per opened story (`03_archi.md` section 4). So before a document is opened it has no title or heading to match; S5 step 1 ("lease" matches the title of the ST-37 record) works only on the fixture, where the texts are bundled. Yet `scope` is always the literal `graph, document titles and headings; full text not searched` and `absence()` on `zzzz` says `None found in the sources searched: graph, document titles and headings` (KN-77 e). That is an absence with a scope that names sources not searched, the thing RC-K8 forbids (flag 7 notes "narrower interim scope" but the code keeps the literal).
Fix: say what is indexed. Title search over **file names** from the listing (no read) plus headings of documents already read in this session; the scope parameter of `absence()` lists the sources actually read (`file names of 2384 files`, `headings of 3 documents already opened`, or `phase documents of opened stories`), computed from the index, not a constant. RC-K2's sentence stays for the field label if the pilot keeps it, but the none-found sentence is built from the index. Add a test: index with only file names, `none-found` names `file names`.
Recommendation: **accept**.

**I-4 (major) AC-10, KN-40, KN-41, KN-13, T-5: the plan does not take the metadata the pilot agreed to, and its literals become false the day B ships it.**
The pilot agreed (README 2026-12-20): a separate B PR gives `repo.file` the last commit that modified the document (id, committer date ISO 8601 UTC, author name without email), unavailable metadata never blocks the read, and the git date is never presented as the date a decision was taken; S5 stays. The plan: KN-40 hardcodes `Written by: not served by the repository read` for repository files; AC-10 says "commit date and author are not served by B.1"; KN-71 `toFile` rejects a malformed answer as `{ok:false}`; A-3 still recommends "ask B for one field" and calls S5 step 3 a changed scenario outcome. No field name exists yet (the contract is unsigned), so none may be invented here either.
Fix, without amending S5: (1) T-5's `toFile` ignores unknown fields and accepts an optional last-commit object; absent, null or any invalid part (non-hex id, date not matching `^\d{4}-\d\d-\d\dT\d\d:\d\d:\d\dZ$`, an author containing `<` or `@`) makes that part "not available", never `ok:false` (read still shown). Test: a valid read with a broken metadata block shows the text and the line `Last changed: not available`. (2) Two separate labelled lines, never merged: `Revision read: <8>` and `Last changed in <8> on <date> UTC by <name>`; the string `Written by` is retired for repository files (it is the graph's `by`; same word, different meaning). Author and date pass `clean`; the date is formatted from the string, never `new Date()` (locale and timezone drift). (3) A decision record shows `Date:` only from its own text (KN-13). With no `Date:` and metadata present it reads `Date: Not stated in this record.` and, apart, the last-changed line. A test with both pins that the Decisions list never falls back to the git date and never sorts on it as "date of decision". (4) The adoption is one small task after the B contract is signed (T-5b, S); T-5 does not wait for it. (5) The metadata PR changes a K-3 contract row: that is mandatory stop 3, name it in `01_story.md`, so it is not a surprise at merge.
Recommendation: **accept**.

**I-5 (major) KN-20, KN-21, KN-80: links of an old revision are resolved against the head's listing.**
`ctx.files` is one listing, read at `refs/heads/main` (A-4). The old proof is read at `225e5c23` (KN-79, KN-80, KN-82). A link valid at that revision and renamed since reads `broken` (`docs/old/lease.md`), which is false for the revision shown (S5-V2 wants exactness); the converse (a file added after) resolves a link that did not exist then. KN-80 says relations are "recomputed from the text of the revision shown" but the listing is not recomputed.
Fix: `complete` and `files` belong to a revision: `repo.files` at the revision of the document read (one more read, only on opening an old revision, and counted in KN-72), or, when that is not read, links to anything not in the head listing read `unlisted` (with the wording that the listing is of another revision), never `broken`. Test: the ST-37 record at `225e5c23`, a target renamed at the head: not `broken`.
Recommendation: **accept**.

**I-6 (major) KN-58, AC-16, `03_archi.md` section 5: the guard that "the seven graph writes are untouched" is weak, and the rename claim is false for the PR.**
(a) `[F]` checks that `KnowledgeGraph.tsx` still contains seven string literals. It passes if the file is edited elsewhere (a changed input, a removed button that leaves the literal in dead code, an altered import), and if the new `Knowledge.tsx` no longer mounts `GraphWorkspace` for `m=graph`. (b) `[R]` with the engine down covers `Add a node` and `Questions for you` only; `supersede`, `withdraw`, `restore`, `link`, `unlink` and `question.answer` live in `Inspector` and the answer form, which need engine data to render. So five of seven writes have no reachability proof, only a literal. (c) `git mv` plus a new `Knowledge.tsx` at the old path: the PR's net `git diff -M` shows `Knowledge.tsx` as modified and `KnowledgeGraph.tsx` as **added** (rename detection needs the source gone); only the first commit reads as a rename, and the PR page shows an add and a rewrite. The "review reads `git diff -M`" step therefore proves nothing on the PR diff. (d) Archi section 5 lists exports and route entries as untouched, but nothing pins that App's `knowledge: <Knowledge/>` and `PLACE_ENTRY` still reach it.
Fix: pin the content: a test computes a hash of `KnowledgeGraph.tsx` with the one allowed substitution (`export function GraphWorkspace` for `function Knowledge`) and compares it with a literal hash taken from `main`'s `Knowledge.tsx` (update only on purpose, a stated "moved verbatim" invariant); add a `[R]` with a stubbed engine (the golden JSON of a node, as KN-71's `[X]` form) that opens a node in the workspace and asserts the buttons `Withdraw`, `Restore`, `Supersede`, `Link`, `Unlink` and the answer form exist; assert the new `Knowledge.tsx` imports `GraphWorkspace` and renders it under `m=graph` (a render rule, not text). Say in the PR body that the diff is read with `git diff -M --find-copies-harder` or commit by commit.
Recommendation: **accept**.

**I-7 (major) KN-79: "`history.length` equal before the first leg and after the last" fails on correct code.**
Following a link pushes an entry; `Back` never shrinks `history.length`. After leg 1 the length is `n+1`; leg 2 replaces the forward entry, so it stays `n+1`. The assertion as written is false for any implementation that navigates by hash (the route is a hash), so the rule cannot pass, or its author will weaken it until it asserts nothing.
Fix: assert that loading and restoring add nothing: sample `history.length` right after arrival at the proof (after the push), then again after the restore applies, equal; and the total after the last return is exactly `n+1`. Pin both literals.
Recommendation: **accept**.

**I-8 (major) T-4 and KN-79/80: `DocReader` must consume `useFrameSettle().hold()` and `data-focus-key` from a PR that is not on `main`, and the plan's escape ("registered with the reason, runs in the first of PR 5 or PR 6") has no owner and a wrong wait.**
ST-205 PR 4 (T-21, size L, the last of ST-205's four wave-2 PRs) delivers `useFrameSettle`; until then `import { useFrameSettle }` does not compile, so T-4 either ships `DocReader` without the gate (and (iii) of KN-79 cannot be written) or does not build. PR 5 waits for B.1 and PR 6 for S-A4, which is the wrong gate for a wave-2 UX check: AC-18 is declared wave 2 and may run at wave 3 or later, in a PR (T-5, a Haiku task of size S) whose brief says nothing of it, then T-7 is blocked on it.
Fix: split T-4. T-4a: fixture, `DocReader`, document list and frame, KN-40..44, KN-53..57, KN-60, KN-62 (no ST-205 dependency, no settle gate). T-4b: Decisions, Diagrams, KN-77, KN-79, KN-80, KN-81 (R), gated explicitly on ST-205 PR 4 merged; the reader gets `hold()` there, in a small named change. T-4b is its own PR, owned by the story session, not folded into T-5 or T-6. Also name the Frame API the plan relies on (`data-focus-key` grammar, `hold()` and release signature) from ST-205's `03_archi.md`, not from memory, and have the same agent check it at T-4b start (stop 3 on a difference).
Recommendation: **accept**.

**I-9 (major) Image `src` has no resolution rule, and KN-72 contradicts AC-11.**
KN-20 resolves link spans only. An image `src` can be `classes.png` (kg-model), `../x.png`, `https://evil/x.png`, `//host/x.png`, `data:image/svg+xml,...`, `javascript:` or a path above the root; no rule maps these to `loaded|refused|fixture` nor says what an external or data-URL source shows (AC-3 promises "never emitted raw", `[data-image]` has no external state). Separately, each loaded image is one `repo.file` (AC-11, KN-42), up to 1 MiB base64 in JSON each, so "opening one document makes exactly one `repo.file` call" (KN-72) is false for any document with an image (kg-model has three) and the count test either excludes images silently or fails; a document with 50 images triggers 50 reads on open.
Fix: `resolveImage(span, from, ctx)` in `docs.ts` with literals for each hostile form above (external, protocol-relative, `data:`, above-root, backslash, percent-encoded slash: all `refused` with a reason, none fetched); a state `external` shown as alt text plus the `href` as plain text. Images load on demand (a `Show image` button per image, or intersection, capped at a small number per open) and KN-72's counts become "one `repo.file` per opened document plus one per image the pilot asked for".
Recommendation: **accept**.

**I-10 (major) KN-23, KN-81, AC-11, A-3: a line range written in a document is applied to the head, and the plan frames the symbol range as a scenario change the pilot already settled.**
(a) The pilot: S5 stays and B checks what B.1 offers for the exact symbol location. The plan still says "S5 step 5 changes (stop 3)" and keeps A-3 open. Reading the code: a kg `Symbol` is `sym:<repo>:<id>` (`refs.rs`), no location; `repo.file` returns text only; the only locators are B's own (`blocks.rs` enclosing symbol with span, and the `Evidence.range` of a decision). So today no served source gives C a symbol range; the plan should say "pending B's answer", not decide, and state the one candidate (B's span of an enclosing symbol exposed on an action) without proposing an S5 edit. (b) `codeRefsIn` takes `exec.rs:17` from prose and C opens `crates/agents/src/exec.rs` at the head highlighting line 17. A line number in prose is true at the writing revision; at the head it may point at another line. That is AC-19's error (head text read as the proof's) reintroduced one layer up, and KN-81's `proofLines` only runs from the `Simulate` path on a "stored revision" that `codeRefsIn` never returns (it yields `{path, range}`, no `rev`).
Fix: `codeRefsIn` carries the document's revision read as `rev`; opening a written range always goes through `proofLines` (base lines at that revision, note when the head differs); the highlight is never applied to head text without that note. Test: a ref `a.rs:17` written in a document read at `225e5c23`, head line 17 different: base shown, note shown, no head line.
Recommendation: **accept**.

**I-11 (major) Integrator-file collisions the plan does not state.**
(a) ST-210 `04_plan.md` T-16 deletes "the `fx` key of `route.ts`" when its fixture goes. C.6 widens that key to `knowledge` and keeps `F-KNOW` "for tests, reachable only through `fx=knowledge`" (README log item of T-7). ST-210's removal will break Knowledge's `fx`, or silently drop it. `fx` is widened by four stories now (ST-210 PR 2, ST-211 PR 1, ST-205 PR 3, this PR 3). Hand-off needed: ST-210 T-16 removes only its own `'needs'` value; and the final cleanup of `fx` is one shared task, not a per-story delete.
(b) `route.ts` `Route` has no `fx` on `main` today; the plan says "one widening", but it is the fourth edit of one line (type), plus `parseRoute` and `hashOf`. Merge order is "after ST-210 PR 2", but ST-205 PR 3 and ST-211 PR 1 have the same gate and are unordered between themselves and with this PR: three PRs open on one line. The plan says "`main` merged first" but names no sequence; the lead must order them at the wave-2 batch.
(c) `guards.test.ts` pins the render-rule id list and importer counts, and `rules.mjs` is append-only for four stories: pinned arrays on one line conflict on every merge. State the pin format (one id per line) or expect a conflict per PR.
(d) `App.tsx`/`shell.tsx` (status-line `fixture` flag, three owners: ST-210, ST-205, ST-211) are "not edited" here only if ST-210 PR 2 makes the flag generic; that assumption is checked nowhere. Fix: the T-3 start checklist reads `main`'s `shell.tsx` and stops if the flag is still `scenarios`-only.
Recommendation: **accept**; (a) is a hand-off the lead must send now.

**I-12 (major) `markdown.ts` is a DoS surface on hostile documents, and T-2 is the last cheap place to fix it.**
`mdInline` does `text.slice(i)` and runs five regexes on the rest for each character. Anchored `^\[([^\]]*)\]\(...)` and `^\*\*(.+?)\*\*` scan to the end of the rest for each `[` or `*` that never closes. A paragraph is the joined lines of a block, so a 1 MiB document (B's cap) whose body is `[[[[...` or `**a **a ...` costs O(n²) regex work: seconds to minutes of main-thread freeze in the pilot's browser from a file in a declared repository. KN-62's worst case is a 3 000-character line; AC-4 tests "does not throw", not "terminates".
Fix: in T-2, one complexity test (a 200 000-character unclosed `[` run and an unclosed `**` run finish under a named bound, measured as a ratio against a 20 000-character run, not wall clock), and a cap in `mdInline` (a block longer than N characters renders as one plain text span, with a line saying so). A scanner that advances by index without re-slicing is the durable fix; the cap is the cheap one.
Recommendation: **accept** the test and the cap; the rewrite is optional.

**I-13 (major) Cycle decision: contract touch and an unlisted stop.**
The cycle decision (Gen, no frozen contract) holds for the code, but two items are contract or scenario events the plan does not register as stops in `01_story.md` "Stops that apply": (1) the K-3 row changes when B's metadata PR lands (I-4); (2) T-5 regenerates `ui-inputs.json`, a pinned list of engine inputs that other units read (`inputs.test.ts`): a coder-generated JSON diff is reviewed as text and approved by the lead. Neither moves the zone; both belong in the stop list. Also T-5 is assigned to Haiku: it carries the `complete` flag logic, the per-revision handling (I-5), the image budget (I-9) and a stop-3 comparison with B's merged contract; that is judgment, not a mechanical mapper. Use Sonnet for the wiring, Haiku only for `toFiles`/`toFile` against the golden sample.
Recommendation: **accept**.

### Minor

**I-14 (minor) KN-20 asserts "`unsafe` or `broken`, never `document`" for `a%2Fb.md`, `/etc/hosts`, `file:///x`.** An either-or literal passes for both outcomes and for a wrong reason. Pin one outcome per input (`unsafe` for `file:` and absolute paths, `broken` for `%2F`), written literally.

**I-15 (minor) KN-33 throws on `scope: []` but accepts `scope: ['']` or `[' ']`**, giving `sources searched: .`. Throw on any blank entry; add the two cases to the empty-scope test.

**I-16 (minor) Heading ids come from hostile text and are placed in the page's DOM.** `slug` yields `root`, `main`, `knowledge`, or an id the app uses for `aria-labelledby`; a document heading "Root" duplicates the app's mount id. Prefix reader ids (`doc-` plus slug) in `DocReader` and keep `sel` anchors unprefixed, with a test that a heading `Root` does not produce `id="root"`.

**I-17 (minor) `history.state` carries three writers.** `Frame.tsx` writes `{scroll, focus}` by `replaceState({...history.state, ...})`; ST-210 N-82 saves `{id, source, version, verb}`; KN-80 adds the revision read. A shared key collision (`id`) or a writer that overwrites instead of spreading loses another's state. Namespace the KN-80 key (`knowRev`) and add a test that the three keys coexist after one round trip.

**I-18 (minor) KN-72's count test runs on the fixture-fed source**, which never calls the engine; it cannot detect an N+1 read on the real branch. Feed the real branch of `knowledgeSource` with a stubbed transport (the `observe` hook of `api.ts`) in PR 5.

**I-19 (minor) T-6: `DocReader`'s `resolve` and `image` props have no value for the Story page.** The page has no `useKnowledge()` context, so its phase-document links and images either import the Knowledge source into `Story.tsx` (heavy, and a second collision) or are unresolved. Define the default: with no `resolve`, links read `safe` only (external and anchors work, relative links render as text with their target), images render as alt text; KN-74's hostile-link test runs on that default.

**I-20 (minor) Estimates and the PR chain.** T-2 about 700 changed lines covers 20 rules with real-file tests plus KN-78 and KN-81 (`docs.ts` alone is planned at 400 lines before its split); T-3 about 900 includes 339 moved lines, so about 560 of new code for `knowledge.ts` (search, absence, views, KN-75/76), `knowledgeSource.tsx`, two screens and two guard files; T-4 about 1 000 for the fixture, reader, three projections, four layers and five UX rules. Expect T-2 about 1 100, T-3 about 1 400 net of the move, T-4 beyond the 1 200 line split trigger; splitting T-4 (I-8) absorbs the last. PR 6 "after PR 5" is a false dependency (B.1 and S-A4 are independent; only `knowledgeSource.tsx` and `docs.ts` overlap): let the Story.tsx swap go after ST-211 PR 2 regardless, as A-11 already allows.

**I-21 (minor) Cut from three PRs to five is right, with one amendment.** One PR per task keeps each reviewable and gives the wiring its own PR (T-5, T-6 isolated from layout work, good). Cost: T-3 is serialized behind ST-210 PR 2 and T-4 behind T-3, so no Knowledge screen reaches `main` before ST-210 PR 2 whatever happens in B and A. Accept as planned, plus the T-4 split of I-8.

**I-22 (minor) 390 px and landing.** KN-57 pins the 44 px rule on tab, row, button, outline link; it excludes inline links, which are the main touch targets in a reader (a table of 110 rows of links): state the exclusion's residual risk and add the fix to the same follow-up as ST-211 A-13. KN-78 `landingPlan` has no case for a heading id that exists twice (`A-1`, `A-1`): ids are unique by construction here (KN-03 pins `a, a-1, a-1`, which is **not** unique: the third `A` gets `a-1`, the same as the second). Pin it as a stated limit with a test that the landing goes to the first, and say so in the PR.

## Verdict

**Not ready to validate as written; ready after I-1, I-3, I-4, I-5 and I-8 are applied.** The shape (pure model first, screens second, wiring last, PR per task) and the zone and cycle choice are sound, and the plan is more careful than most about not inferring relations or revisions. The failures are specific: the residue rule that must never read as "nothing to review" still lets two real report shapes (`partial`, and any decision with an unexplained remainder) read as nothing, the search scope sentence overclaims against its own read budget, the pilot's metadata decision is not designed in and its literals go false, old-revision links are judged against the head, and two render rules (history length, the five graph writes) cannot prove what they claim. None needs a contract or scenario change; I-4 and I-13 add one stop to register, and I-11(a) is a hand-off the lead should send to ST-210 now.

Not touched by this pass: any file but this one; nothing was run (no Chrome, no tests).

# Disposition of the independent pass

Folded 2026-12-21 by the planning session, each claim checked against its source before deciding (B's `decision-diff/04-architecture.md` Report and "Outputs for C", `contracts.md`, K-3 in `08-contracts.md`, S5, ST-205 `03_archi.md` and `04_plan.md`, ST-210 `02_specs.md` N-80 and `04_plan.md` "Hand-offs to sibling plans", and the shipped code `markdown.ts`, `route.ts`, `Frame.tsx`, `guards.test.ts`, `main.tsx`; the quadratic cost of `mdInline` was measured). Pilot positions taken as given: S5 stays; B adds last-commit metadata in a separate signed PR (id, committer date ISO 8601 UTC, author name without e-mail; unavailable metadata never blocks reading; the git date is never the date a decision was taken); the symbol-location half of A-3 is held until B answers; "residue" is B's unexplained remainder. No contract row, scope or scenario outcome is changed here: what would change one is an arbitration below. Rule ids are stable; new rules were appended (KN-05, KN-26, KN-35, KN-45, KN-63); amended rules carry "Amended by I-n".

Counts: 22 findings; **16 accepted**, **4 accepted in part** (I-2, I-6, I-8, I-12: the rejected parts are listed below and in the table), **2 split** (I-3 and I-10: the mechanical part is accepted, the rest is a pilot arbitration, A-12 and A-3b), **0 rejected whole**. Arbitrations opened or changed: A-3a (agreed), A-3b, A-12, A-13, A-14.

| I-n | Outcome | Where applied, or the reason |
|---|---|---|
| I-1 | accept | Verified against B's `Report`: `status` has three values, `unaddressed` and `rationale: Stmt|unknown` exist, and examples 2, 3, 4, 6 are the four shapes. `02_specs.md` KN-75 rewritten (set of availability, remainder, rationales; `partial` words are ST-210's `Partial analysis. Still needs review.`; a malformed count is `remainder-unknown`, ST-210's `lines-unknown` words, not `analysis-unavailable`, because "nothing was read" would be false); KN-77 (c2); `01_story.md` AC-17; DOM values. Amended: B's examples 2, 3 and 6 are prose, not JSON, so the golden literals are built from the prose until B.1 publishes B's JSON, and T-5's `[X]` re-checks them (stop 3 on a difference). |
| I-2 | accept in part; arbitrate the source | Accepted: no throw on a malformed count (KN-75), the shared sentence table `EVIDENCE_WORDS` and the `partial`/`unknown` words aligned with ST-210, and the statement that `[data-evidence]` is fixture-only (KN-75, AC-17). **Rejected: one pure function.** ST-210's `summaryReading` reads B-X5's per-PR summary (`lines`), this story reads the full `Report`; unifying forces a mapper between two shapes neither contract defines. The presentation-2 sentence still differs (`No decision found` / `No decision to review`) and the counts may differ (`uncited` against unexplained plus partial): hand-off and A-14. Whether Knowledge gets a source for B's report is A-13. |
| I-3 | accept the mechanism; arbitrate the wording (A-12) | Verified: KN-72 forbids reading documents, `repo.files` serves paths, so a constant scope sentence names sources not searched (RC-K8). New KN-35 `indexScope` / `scopeSentence`; KN-30, KN-31, KN-11 amended; AC-7. On the fixture the computed sentence equals RC-K2 and S5 step 6 letter for letter, so no scenario outcome moves there; on real data the sentence differs from the literal, which is A-12. |
| I-4 | accept | Consistent with the pilot's agreement. KN-40 (no `Written by` for repository files, `Last changed` line), new KN-45 (`lastCommitOf`, validation per part, two separate lines, never the decision date, no `new Date()`), AC-10, T-5b added, `toFile` tolerant (KN-71 via KN-45), stop 3 named once at T-5b in `01_story.md`. No field name invented. The author check rejects `<`, `>` and an e-mail-shaped token, not any `@` (the DA's `@` test would reject a name such as `dev@home`). A-3 split into A-3a (agreed) and A-3b. |
| I-5 | accept (simpler variant) | Verified: KN-80 recomputed relations but not the listing. KN-21 amended: `complete` is true only when the listing's revision is the document's, else `unlisted`; no extra `repo.files` read (the DA's first option costs a read per old revision). AC-5, KN-80. |
| I-6 | accept in part | (a), (c), (d) accepted: KN-58 gains a content hash pin against `main`'s `Knowledge.tsx`, a mount check of `GraphWorkspace` under `m=graph`, the `App.tsx` and `PLACE_ENTRY` lines pinned, and the review reads the move commit with `git show -M` (the DA is right that the PR's net diff cannot show a rename when a new file sits at the old path). **Rejected (b): a stubbed-engine render of the five Inspector writes.** The runner has no engine stub and the byte pin proves the code that was reachable is unchanged; the upgrade path is recorded. AC-16, `03_archi.md` section 5, T-3. |
| I-7 | accept | Verified by reasoning on hash navigation: `Back` never shrinks `history.length`, so "equal before and after" fails on correct code. KN-79 now pins `n+1` at arrival, after the restore, and after the second return. |
| I-8 | accept in part | Verified: `useFrameSettle` is ST-205 PR 4 (T-21), L; T-4 could not compile its gate without it, and the escape "run in PR 5 or PR 6" had no owner and a wrong gate. T-4 is cut into T-4a and T-4b with the PR numbering 4a/4b, PR 4b owned by the story session. **Rejected: the DA's allocation** (Decisions and Diagrams in PR 4b): that would gate two lists on ST-205 for nothing. T-4a keeps all three projections, KN-77 and KN-81 `[R]`; T-4b is only KN-79, KN-80 and `DocReader`'s `hold()`. The API relied on is named (ST-205 `03_archi.md`: `FrameSettle`, `hold()` returning `release()`, `data-focus-key`) and re-read at T-4b's start. `04_plan.md`, `state.json`, AC-18. |
| I-9 | accept | Verified: no image `src` rule existed and KN-72 contradicted AC-11 (kg-model has three images). New KN-26 `resolveImage` (hostile literals, `external` shown as text), image budget (4 on open, `Show image` for the rest), KN-72 counts images, DOM contract, AC-11. |
| I-10 | (a) arbitrate; (b) accept | (a) Verified: a kg `Symbol` has no location and `repo.file` returns text only. The plan no longer says "S5 step 5 changes"; the exact symbol location is held until B answers (A-3b), the one candidate being B's enclosing-symbol span exposed on an action; no S5 edit proposed. (b) Accepted: `codeRefsIn` carries the document's `rev` (KN-23), opening a written range always goes through `proofLines` (KN-81), AC-11, AC-19. |
| I-11 | accept | (a) is resolved by ST-210's hand-off 2 (its T-16 deletes only the `cockpit` entry, the `fx` mechanism stays): this plan adds one `knowledge: 'knowledge'` entry to ST-210 PR 1's generic `FIXTURES` map and edits no `parseRoute` or `hashOf` line (KN-51, `03_archi.md` sections 2 and 7, T-3). (b) accepted: the start moves to ST-210 PR 1; merge order among the three `FIXTURES` additions is the lead's. (c) accepted as a stated expectation: the pinned rule-id array is single-line on `main`, so each append conflicts and is resolved by merge (suggestion to ST-210 PR 1: one id per line). (d) accepted: T-3's first step reads `main`'s status-line flag and stops if it is still `scenarios`-only. |
| I-12 | accept in part | Verified and measured: 20 000 `[` take 189 ms and 40 000 take 710 ms on `main` (quadratic; a 1 MiB paragraph freezes the tab). New KN-05, cap `MD_INLINE_CAP` = 5 000 characters (the DA's order of magnitude would still cost seconds; the real files' largest run is 537) with a capped span and a note. **Rejected: the claim about `**` and backtick runs**: they close quickly and stay linear in practice (20 000 `**a ` take 4 ms), so the tests use unclosed `[`, `![` and `[a](`. The index-advancing scanner stays optional (`ponytail:` comment). |
| I-13 | accept | Stops in `01_story.md`: K-3 row change at T-5b (pilot-agreed, still a stop 3 so it is not a surprise) and the lead's approval of the `ui-inputs.json` diff. T-5 split by judgment: Haiku for the pure mappers, Sonnet for the source wiring; T-5b Haiku. |
| I-14 | accept | KN-20: one outcome per input (`file:///x` and `/etc/hosts` are `unsafe`, `a%2Fb.md` is `broken` with its target). |
| I-15 | accept | KN-33 throws on any blank scope entry; the cases are added to the empty-scope test. |
| I-16 | accept | Verified: `index.html` holds `id="root"`. New KN-63: reader ids are `doc-<slug>`, the `sel` anchor stays bare. |
| I-17 | accept | KN-80: key `knowRev`, plus a coexistence test with `Frame.tsx`'s `{scroll, focus}` and ST-210 N-82's keys. |
| I-18 | accept | KN-72: the real branch of `knowledgeSource` runs on a stubbed transport through `observe` in PR 5; T-5 files and rules. |
| I-19 | accept | KN-74 and `03_archi.md`: `DocReader` defaults for the Story page (links `safe` only, images as alt text); `Story.tsx` imports no Knowledge source. T-6 brief. |
| I-20 | accept | Estimates raised (T-2 about 1 100, T-3 about 1 300 net of the move, T-4a about 900, T-4b about 300, T-5b about 150) with a named pre-cut line for T-3; PR 6 no longer waits for PR 5 (it starts after PR 4a and ST-211 PR 2; the store half still waits for S-A4 PR 2). |
| I-21 | accept | Nothing beyond the T-4 split (I-8); the plan's cut by task stays. |
| I-22 | accept | (a) KN-57 states the inline-link exclusion's residual risk and joins ST-211 A-13's follow-up. (b) KN-78 pins that a duplicate id lands on the first heading. The DA misread the example (KN-03's headings are `A, A, A-1`, not three `A`), but the conclusion holds: ids `a, a-1, a-1` are not unique when the document writes a colliding heading. |

## Hand-offs to the sibling plans and to B (read-only here; the leads apply them)

- **ST-210:** (1) start line is now ST-210 PR 1 (`clean.ts`, the `FIXTURES` map, the generic status-line flag), as its hand-off 1 says; this plan adds one `knowledge` entry and relies on T-16 deleting only the `cockpit` entry, which resolves I-11(a). (2) The `partial`, `unavailable` and `lines-unknown` sentences are the same words in both stories; the presentation-2 sentence differs (`No decision to review` in N-80, `No decision found` here) and the counts may differ: the two leads choose one sentence and confirm with B that `residuals.fragments.uncited` equals B-X5's unexplained-plus-partial lines (A-14). (3) Suggestion: PR 1 reformats the pinned rule-id array in `guards.test.ts` one id per line.
- **ST-205:** the API this story consumes at PR 4b is `FrameSettle`, `useFrameSettle().hold()` returning `release()` and `data-focus-key` (its `03_archi.md`); a change of that surface is reported to this story. `history.state` keeps `{scroll, focus}` by spreading (the coexistence test is here, KN-80).
- **ST-211:** A-13's follow-up also carries the 44 px of inline links in a reader (KN-57); `Story.tsx` is edited here only at T-6, after ST-211 PR 2.
- **B:** the last-commit metadata PR (field name and shape, signed before merge); JSON fixtures for examples 2, 3, 4 and 6 in B.1; the line-count equivalence above; the answer on the exact symbol location (A-3b).

## Pilot arbitrations after the independent pass

A-1 to A-11 stand as above (assumed: the recommendation). Changed or new:

- **A-3a Commit date and author. Agreed by the pilot (2026-12-20), not reopened.** B adds the last commit that modified the document (id, committer date ISO 8601 UTC, author name without e-mail) to `repo.file` in a separate PR, signed before merge; unavailable metadata never blocks reading; the git date is never the date a decision was taken; S5 stays. Adopted by T-5b (KN-45); stop 3 fires once there.
- **A-3b Exact symbol location (S5 step 5). Held until B answers.** The plan proposes no amendment. Today no served source gives C a symbol range (a kg `Symbol` has no location, `repo.file` returns text); the one candidate is B's enclosing-symbol span exposed on an action. Until then a range appears only where a document writes it, at that document's revision (KN-81).
- **A-12 Scope sentence on real data (I-3).** Under KN-72's read budget the RC-K2 / S5 step 6 literal `graph, document titles and headings; full text not searched` is false before documents are opened. The plan computes the sentence from the index (KN-35): equal to the literal on the fixture, and on real data it names file names and the headings of documents already opened. Recommend: accept the computed sentence. Alternatives: keep the literal and allow a bounded read of headings (a cap per repository, a new read budget and a contract of its own), or keep the literal and accept the overclaim (against RC-K8).
- **A-13 A source for B's evidence report in Knowledge (I-2).** No `diff.*` action is read by this story, so the four evidence shapes of AC-17 exist on the labelled fixture only. Recommend: leave it fixture-only until C.3's `diff` read exists and wire it then (one read, no new contract). Alternative: add a B-report read to T-5 now (needs B's report action served and signed).
- **A-14 One sentence for presentation 2 (lead-level, with ST-210).** `No decision found, <n> changed lines unexplained.` (Knowledge, AC-17) against `No decision to review, <n> changed lines unexplained.` (Needs you, N-80). Recommend: one table, `EVIDENCE_WORDS`, owned by whichever story merges first; until aligned both stay as written.
