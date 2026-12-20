# Implementation plan — ST-204 (MVP C.6): Knowledge and documents, PR 2 onward

Inputs: `01_story.md`, `02_specs.md` (KN-01..KN-74), `03_archi.md`, `zones.toml` (all `Gen`), `.ctdd/cadre/mvp/execution.md` (stops, delegation, border reviews). Language: English. No Rust, no `docs/contract/`, no new dependency, no `scripts/` or `.github/` change (no `ci-change` label), no write action.

Defaults assumed until the pilot answers the arbitrations of `05_da_review.md` ("Wave-2 pass"): every recommendation (A-1 to A-8).

## Five PRs after PR 1: pure model first, screens second, wiring last and small

| PR | Branch | Wave | Task | Starts after | Waits for (engine unit) | Size |
|---|---|---|---|---|---|---|
| 1 | `story/st-204-markdown-reader` | 0 | T-1 | — | — | merged (#502) |
| 2 | `story/st-204-docs-model` | 2 | T-2 | plan batch validated | nothing (pure) | M |
| 3 | `story/st-204-knowledge-place` | 2 | T-3 | PR 2 merged; ST-210 PR 2 merged (`fx`, `clean`) | nothing (graph, phase documents, laws exist) | M |
| 4 | `story/st-204-documents-fixtures` | 2 | T-4 | PR 3 merged | nothing (labelled fixture) | M |
| 5 | `story/st-204-wire-b1` | 3 | T-5 | PR 4 merged | **B.1** (ST-206 PR 1, `repo.files`, `repo.file`) | S |
| 6 | `story/st-204-wire-store` | 3 | T-6 | PR 5 merged; ST-211 PR 2 merged; no open PR touching `Story.tsx` | **S-A4 PR 2** (store documents, `cycle_doc_revision`) | S |
| — | `docs/st-204-rehearsal` | 4 | T-7 | PR 6 merged | every unit above; the pilot | S |

The sheet's earlier table (PR 2 = T-2..T-4, PR 3 = T-5, PR 4 = T-6) is replaced: its own switch rule ("about 900 changed lines in PR 2") is met by the estimates below (T-2 about 700 with tests; T-3 about 900 with the move; T-4 about 1 000). Merge after C.1 (`execution.md`): satisfied, C.1a (#504) and C.1b (#515) are on `main`. `state.json` phases close in PR 6; T-7's PR records the rehearsal. All PRs open as drafts, ready when their local checks pass. Merge commit, `main` merged into the branch first, `anvil diff summarize` before push, no AI trailer.

## Test-first split (AGENTS.md, `docs/decisions/tests-first-coder.md`)

- **Story session** (Sonnet) writes, per PR: the red tests (`*.test.ts`), the skeleton (signatures, frozen tables with their fail-safe rows, stub components that render nothing), the fixture data (`knowledgeFixture.ts` is data, written with the tests), and the render rules with named constants in `render/rules.mjs`.
- **Fresh coder** (Haiku for T-2 and T-5, which are pure mappers; Sonnet for T-3, T-4 and T-6, which carry layout, focus and the Story.tsx swap) makes them green **without touching a test file or `rules.mjs`**; a test it finds wrong is reported, not edited.
- **Guard on return:** the dispatching session runs `git diff --name-only <start>..HEAD` and rejects a coder diff in `*.test.ts`, `render/rules.mjs`, or a file outside the task's list.
- **Wrong case tried:** per task, one deliberate break (named in each task), watched red, noted in the PR body. Mutation testing is suspended (sprint v4.1).
- Logic stays in pure `.ts`; components look a value up. `[R]` rules are run by the lead (Chrome needed); a coder greens `[U]`/`[F]` and `tsc`.
- **Reviews:** phase 8 per PR (`reviewer` and `ponytail-review`, `07_review.md` section "PR n"). T-5 and T-6 add the border review of `execution.md` (a fresh reviewer reads K-3 / RG-ST206 and S5, not the summary).

## Tasks

`state.json` mirrors status (`todo|in_progress|done|blocked`, `note`, `at`, `started`, `pr`). T-1 is `done`. **Waits** names the engine unit a task needs merged; **Start after** names plan or task prerequisites. Sizes: S about 1 session, M about 2.

### T-1 Markdown reader — `done` (PR 1, #502, wave 0). Carries four minors (R-1 to R-4 of `07_review.md`): R-1 to T-4 (KN-53), R-2 and R-3 and R-4 to T-2 (KN-02, KN-03).

### T-2 `docs.ts` pure model and the reader amendments — `pr: 2`, wave 2, size M, story session then fresh coder (Haiku)

- **Start after:** plan batch validated. Independent of ST-210 and of B.1: pure, no screen, no route. **Waits:** none. `clean` is applied at render (T-3, T-4), not here.
- **Rules:** KN-01..04 (`markdown.test.ts`), KN-10..15, KN-20..25 (`docs.test.ts`); UX fold-in: KN-78 (`landingPlan`) and KN-81 (`proofLines`), both `[U]`, in `docs.ts` and `docs.test.ts` (pure: heading id and revision, never a line; base lines, never the head's).
- **Files:** `src/markdown.ts`, `src/markdown.test.ts` (the drift test drops `id`, `line`, `lang`; the other T-1 tests untouched), new `src/docs.ts`, `src/docs.test.ts`; no other file.
- **Reuse (do not re-implement):** `mdDoc`, `mdInline`, `outline`, `slug`, `safeHref` (`markdown.ts`); `toNode`, `byClass`, `CLASSES` (`kg.ts`, not changed); `Obj`, `str`, `list`, `strings` (`api.ts`); the real-file reading style of `markdown.test.ts` (`readFileSync` from `import.meta.url`, a missing file fails). `docs.ts` imports no screen and no store.
- **Brief:** `selId`/`parseSel` is the one place that knows the `sel` grammar (KN-12); a hostile string gives `{kind:'none'}`. `resolveLink` never opens a file that is not in `files` and treats a partial listing as `unlisted` (KN-21). `idsIn` skips code spans, link texts and `ST-n-letters`. `relationsOf` returns only written relations with their source word; the test with and without a link is mandatory (KN-23, KN-24). The real-file literals (20 sources, 3 images, 6 rules, 16 `\checks`, 3 Mermaid blocks) carry an "update on purpose" comment.
- **Test-first:** story session writes the red tests and the skeleton (throwing bodies, frozen tables) in two commits; the coder greens `markdown.ts` and `docs.ts` only.
- **Wrong case tried:** resolve a link by basename (KN-21) and watch it fail; drop the code-span exclusion in `idsIn` (KN-22); land by `line` (KN-78) and return head lines as `base` (KN-81), each watched red.
- **Local checks:** `npm test`, `npx tsc --noEmit`, `npm run build` in `crates/web/ui`. No Cargo.

### T-3 The Knowledge place on the graph, phase documents and laws — `pr: 3`, wave 2, size M, story session then fresh coder (Sonnet)

- **Start after:** T-2 merged; **ST-210 PR 2 merged** (the `fx` key and `clean`; if ST-210 slips, the lead asks the integrator for the `fx` widening and uses a local `clean` of the same shape, reported). **Waits:** none (`kg.*`, `agents.story.documents`, `law.status` exist).
- **Rules:** KN-30..34, KN-50, KN-51, KN-52 (place part), KN-58, KN-59, KN-61 (node view), KN-55 (graph-failure and none-found wordings); UX fold-in: KN-75 (`evidenceReading`, B's three presentations) and KN-76 (the `leftovers` form of `absence()` and `leftoversOf`), `[U]`, with `data-evidence`, `[data-residue-count]`, `[data-residue]`, `data-absence="leftovers"` and `[data-leftovers]` added to the DOM contract; `knowledge.test.ts`, `guards.test.ts`, `render/rules.mjs`.
- **Files:** new `src/knowledge.ts`, `src/knowledge.test.ts`, `src/knowledgeSource.tsx`; `screens/Knowledge.tsx` rewritten, `screens/KnowledgeGraph.tsx` (rename), new `screens/KnowledgeItem.tsx`; `src/route.ts` and `src/route.test.ts` (one widening); `src/guards.test.ts`, `render/rules.mjs`; `kg.ts` only if a pure helper is missing.
- **Order inside the PR (reviewable commits):** (1) `git mv screens/Knowledge.tsx screens/KnowledgeGraph.tsx`, rename `Knowledge` to `GraphWorkspace` and add `export`, nothing else (one commit, the review reads `git diff -M`); (2) red tests and skeleton; (3) green; (4) render rules.
- **Reuse:** `Frame` and `useShowInSource` (`screens/Frame.tsx`); `Rune`, `Statement` (`marks.tsx`); `registerOf` (`registers.ts`); `outputInfo`, `age` (`frame.ts`); `useRead`, `can`, `useStore` (`store.tsx`); `useScope`, `inScope`, `scopeOf` (`kg.ts`); `toDocs`, `DOCUMENTS`, `toStories`, `absolute` (`progress.ts`); `toDomains`, `STATUS`, `statusInput` (`laws.ts`); `useProjects`; `classPills`, `byClass`, `classLabel`, `inspect`, `neighbours`, `lineageOf`, `toQuestions` (`kg.ts`); `Empty`, `Badge`, `Button`, `Loading`, `cx` (`ui.tsx`); `Scenarios.tsx` as the model of list + frame + `data-sel` focus return; `useAnnounce` (`shell.tsx`); ST-210's `clean`.
- **Brief:** the place draws `useKnowledge()`; it holds no rule. The moved graph workspace is not edited (section 5 of `03_archi.md`). The projection is `m`, never `g`. A node frame has no write control and one link to `m=graph`. Without `fx` and before B.1 the Documents list says what it cannot read. DOM names are the contract of `02_specs.md`. No `style=`, no hex, no palette name (R-65 reads `zones.toml`); text at or above 13 px; `min-h-11` on controls at 390.
- **Hand-off (not a task of this story):** ST-210's `routeOf` for a question ask opens `m=graph` (reported to the stream C lead in the PR body).
- **Wrong case tried:** unmount `QuestionsCard` and watch KN-58 fail; render a result with an empty scope sentence and watch KN-31 fail.
- **Evidence:** screenshots of the place at 1440 and 390 in three treatments (PR body); the measure of engine calls of one load of `#/knowledge` before and after `useKnowledge` with the `observe` hook of `api.ts` (PR body; the old screen made the reads of `question.list`, `search`, one `read` per listed node and `project.list`).

### T-4 Documents, Decisions, Diagrams on the labelled fixture — `pr: 4`, wave 2, size M, story session then fresh coder (Sonnet)

- **Start after:** T-3 merged. **Waits:** none. (The fixture stands in for B.1 until T-5.) **UX fold-in gate:** KN-79 and KN-80 need ST-205 PR 4 on `main` (T-21: `data-focus-key`, `restorePlan`, the settle gate `useFrameSettle`, all in `Frame.tsx`). **ST-205 owns that `Frame.tsx` fix; this story edits no frame file and only consumes it** (`DocReader` holds the gate while its text loads and releases it when laid out; the controls it restores carry `data-focus-key`). If ST-205 PR 4 is not merged when T-4 is ready, the rest of T-4 merges, KN-79 and KN-80 stay registered with the reason `waits ST-205 T-21` (named in the PR body) and run in the first of PR 5 or PR 6 opened after it; T-7 does not start until both have run green.
- **Rules:** KN-40..44 (`docs.test.ts`), KN-53..57, KN-60, KN-62, KN-52 (frame part), KN-55 (not-stated, found); UX fold-in: KN-77, KN-79, KN-80, KN-81 (`[R]` side); `render/rules.mjs` (named constants `RESTORE_DEADLINE_MS`, `SCROLL_TOL_PX`, `FIXTURE_LATE_MS`, the four-run matrix of KN-79 as one parameterised rule, as ST-205's LW-75), `guards.test.ts`.
- **Files:** new `src/knowledgeFixture.ts`, `screens/DocReader.tsx`; `src/docs.ts` and `docs.test.ts` (KN-40..44); `src/knowledge.ts` (item views for documents, diagrams, phase documents); `screens/KnowledgeItem.tsx`, `screens/Knowledge.tsx` (lists); `knowledgeSource.tsx` (fixture branch); `src/index.css` only for a missing role (appended block); `render/rules.mjs`, `guards.test.ts`.
- **Reuse:** `mdDoc`, `mdInline`, `outline`, `headingRanges` (T-2); `resolveLink`, `idsIn`, `relationsOf`, `imageBeside`, `diagramSources`, `decisionMeta` (T-2); `Frame` and `useShowInSource`; the `Source` layer markup of `Scenarios.tsx` (gutter, `data-hl`, `data-scroll`); `hashOf`/`href` for every link; `clean`.
- **Brief:** the fixture is built from the real F-ANVIL facts of `02_specs.md` (listing literal, a refused `big.png`, a broken link, a superseded record, the Mermaid block of `03-requirements.md`); the story session writes it with the tests; the coder does not edit it. `DocReader` takes `resolve` and `image` as props; an unsafe link has no `href`; an external link has `rel="noopener noreferrer"`; images only through `imageOf`; text through `clean`. A `ponytail:` comment in `DocReader`: one block list, no virtualisation, upgrade path if a document over 1 MiB is ever served.
- **UX fold-in brief:** the fixture gains the ST-80 record (its text links `ST-37-executor.md#known-limit`), `Simulate: the list reorders`, `Simulate: the document loads late`, `Simulate: the head moved` (renames `known-limit` to `limits` at `9f8e7d60...`, changes `lease.rs` line 17), the `window.__knowFx.moveHead()` accessor on `fx=knowledge` only, and base and head texts of `lease.rs`; all labelled, none sends anything. The revision read rides `history.state` (KN-80), the URL grammar is unchanged. Three consumers now need `Changed since you left` (ST-205, ST-210, this story): import `CHANGED_SINCE` from `frame.ts` once ST-205 PR 4 is on `main`, else a local constant with a `ponytail:` comment naming ST-205, removed by whoever merges second.
- **Wrong case tried:** render a link without reading `safe`; drop `overflow-x-auto` on the table box (KN-57); draw the no-decision-with-unexplained-lines report as `none-found` or `Nothing to review`, and the leftovers case with the `none-found` wording (KN-77); restore the focus by index (KN-79); re-read the head on Back (KN-80); each watched red.
- **Evidence:** screenshots of a document, a decision (superseded), a diagram with and without image, a refused read, at 1440 and 390.

### T-5 `repo.files` and `repo.file` wiring — `pr: 5`, wave 3, size S, fresh coder (Haiku), border review

- **Start after:** T-4 merged. **Waits: B.1 merged** (ST-206 PR 1: `repo.files`, `repo.file`, `docs/contract/ST-206.md`). Before B.1 nothing here runs and the page says "not readable in Anvil yet".
- **Rules:** KN-70, KN-71, KN-72 (`docs.test.ts`), `[X]` golden sample; KN-82 (`[X]`: first step, does `repo.file` read a 40-hex commit id? a refusal is stop 3 and the page words it; the golden sample holds one path at two commits, the KN-81 case; KN-72's count test gains the two-call case); KN-11/20/21 re-run with a real listing; KN-42 re-checked against the merged ids.
- **Files:** `src/docs.ts` (`filesInput`, `fileInput`, `toFiles`, `toFile`), `src/docs.test.ts`, `src/knowledgeSource.tsx` (the `useRead` calls, `complete`), `src/inputs.cases.ts` and `ui-inputs.json` (regenerated with `UPDATE_UI_INPUTS=1`, reviewed), `inputs.uncovered.json` only if a case is deferred; `knowledgeFixture.ts` kept for tests and `fx`.
- **Brief:** first step: compare the merged contract file with RG-ST206-8/9 and with the mappers; a difference is a stop 3 (execution.md), not a local adaptation. `rev` is `refs/heads/main` (arbitration A-4); the answer's `rev` is shown. `repo` comes from `absolute()` of the declared repositories. Images through `imageOf` (png, jpeg); SVG and any other mime refuse with their reason. A refused read shows `refusalWords`, nothing in the image's place. One `repo.files` per repository per load, one `repo.file` per opened document. No full-text search. S5's "revision and date": the commit date is not served; the page says so (KN-40), it does not read git history.
- **Border review:** a fresh reviewer reads K-3, RG-ST206-8/9/12, S5 steps 3 to 5 and the diff, not the summary; `07_review.md` "PR 5".
- **Wrong case tried:** map `kind: "image"` with an SVG mime to `ok`; watch KN-42 fail.

### T-6 Store documents and the phase-document reader — `pr: 6`, wave 3, size S, fresh coder (Sonnet), border review

- **Start after:** T-5 merged; **ST-211 PR 2 merged** (it cuts `PlanReview` and removes `StoryPage` in `Story.tsx`), and no open pull request touches `Story.tsx` (A's S-A1 `rev` change and ST-197 included); `main` merged into the branch first. **Waits: S-A4 PR 2** (store documents with `cycle_doc_revision`). If S-A4 is late, the Story.tsx swap (second half) may go alone as a small PR after ST-211 PR 2: the swap needs no store.
- **Rules:** KN-73, KN-74; KN-53 re-run on the Story page; the T-1 drift test and `mdBlocks` are deleted with it.
- **Files:** `src/docs.ts` (`toStoreDocs`), `src/docs.test.ts`, `src/knowledgeSource.tsx` (store branch), `screens/Story.tsx` (`Markdown` replaced by `DocReader`), `src/markdown.ts` and `markdown.test.ts` (`mdBlocks`, `Block`, the copied loop and the drift test removed), `render/rules.mjs`.
- **Brief:** first step: compare A's merged S-A4 shape with assumption F-A4 (stop 3 on a difference). `Story.tsx`: nothing but the `Markdown` function and its import changes; the pilot-write code of `PhaseReview` is not touched. Documents from the store show their `cycle_doc_revision`. The ponytail note of T-1 (copied loop) is closed here.
- **Border review:** fresh reviewer, reads RA-K1..K3 and S5 step 3.
- **Wrong case tried:** leave one `mdBlocks` call in `Story.tsx` and watch the table render rule (KN-74) fail.

### T-7 Rehearsal and close — `docs/st-204-rehearsal`, wave 4, size S, lead with the pilot

- **Start after:** T-6 merged and B.1, S-A4 PR 2 on `main` (R5 of the README: C.6, `repo.file`, S-A4). **Waits:** the rehearsal slot with the pilot.
- UX fold-in (recorded, not scored): on real data run KN-79's trip once at 1440 and once at 390 (decision to an old record and back, twice) and note whether the return landed on the same text, revision, level, scroll and focus; note the same for a moved head if a real commit allows it. This does **not** claim the PR review journey (C.3's).
- S5 rehearsal on `F-ANVIL` real data, recorded, not scored (evidence in the PR): from "lease" to rule, record, code and tests in under five steps, or the steps that are missing and why (the specs name tests by Rust path, KN-25); "why 5 s" reads the third wording; "which rules guard it" reads none found over `law.status` of every domain; every item shows its revision; the number of kg nodes for project `anvil` (S5 "to measure").
- Phase 8 closes: `07_review.md` per PR present; `state.json` phases closed in this PR; the fixture's status in the README log (kept for tests, reachable only through `fx=knowledge`, A-7 of ST-211's pattern).

## Local checks (every PR)

`npm test`, `npx tsc --noEmit`, `npm run build` in `crates/web/ui`; for PR 3, 4 and 6 `npm run render` (the runner needs Chrome, run by the lead) with the new KN rules and all ST-203, ST-210, ST-211 rules on `main`; PR 5 also `ui-inputs.json` current (`inputs.test.ts`). No Cargo (no Rust touched). `anvil diff summarize` before each push.

## Sizing and the switch rule

Changed lines (estimate, tests and fixtures included): T-2 about 700; T-3 about 900 (of which the move is 339 verbatim); T-4 about 1 000; T-5 about 250; T-6 about 250. If a PR passes about 1 200 changed lines (moved code excluded) or doubles its estimate, the lead splits it under the same task id or stops (execution.md stop 5). The earlier "split already needed at T-3" test of the sheet is met by the PR split above, not by a switch of cycle.
