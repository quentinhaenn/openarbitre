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
3. **A-3 What B.1 does not serve (commit date, author, symbol range).** S5 step 3 ("revision and date") and step 5 ("range of the symbol") change: the page shows the revision, says "date: not served", and shows a range only where a document writes it (`file:17`). This changes a scenario outcome (mandatory stop 3). Recommend: accept for the MVP and ask B now, while ST-206 PR 1 is open, for one field (the commit's date) on `repo.file`; if refused, the sentence stays.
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
