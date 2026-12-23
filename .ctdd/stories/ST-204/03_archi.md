# ST-204 — Architecture (phase 3): C.6 Knowledge and documents, PR 2 onward

Inputs: `01_story.md`, `02_specs.md` (KN-01..KN-82 plus the five rules the independent pass added), `03-requirements.md` RC-K, `04-information-architecture.md` ("Knowledge"), `08-contracts.md` K-1, K-3, K-6, S5, the UI as it stands on `main` after ST-203 (`crates/web/ui/src`, `render/`), the sibling plans ST-210 and ST-211 (read only). This file decides **how**, never **what**: a scope, navigation, contract or dependency decision is an arbitration in `05_da_review.md`, and the design assumes its recommendation until answered.

No Rust, no new npm dependency (no `marked`), no `docs/contract/`, no authorization, presence or executor code, no write action. Everything is `Gen` (`zones.toml`).

## 1. Reality check (verified in the code and in B's plan)

- **Today's Knowledge** (`screens/Knowledge.tsx`, 339 lines, ST-175): one screen, not in a `Frame`: `QuestionsCard` (reads `anvil.kg.question.list`, shows, answers through `st.run`), `AddNode` (`send('anvil.kg.node.add')`), a search form over `anvil.kg.search` with scope modes, class pills, a node list, and `Inspector` (reads `anvil.kg.read` and `anvil.kg.lineage`; withdraw, restore, supersede, link, unlink through `send`). App mounts it as page `knowledge` (`App.tsx` screen map). Local state, not the route, holds the selection.
- **The G shell is on `main`** (#504, #515): `Frame` (`{id, title, status, actions, fixture?, layers, inspect?}`, layer memory, `useShowInSource`), `route.ts` (`sel`, `layer`, `at`, `g`, `m`; `WITH_PROJECT` includes `knowledge`), `marks.tsx` (`Rune`, `Statement`, `Hallmark`, `Moment`), `registers.ts`, `frame.ts` (`outputInfo`, `provenanceOf`, `showInSource`, `age`), `Scenarios.tsx` (the model of a list + frame page on a fixture, `Back to list`, `data-sel`). `frameFixture.ts` is Scenarios' and C.3's to delete; not reused here.
- **`markdown.ts` (T-1, 173 lines)** exports `mdBlocks` (Story.tsx), `mdDoc`, `mdInline`, `safeHref`, `slug`, `outline`, types `DocBlock`, `Span`, `OutlineEntry`. `plain` is private; headings have `id` but no `line`; a code block has no `lang`; `mdInline` is quadratic on an unclosed `[` run (KN-05).
- **No reader component exists.** `Story.tsx`'s local `Markdown` draws `mdBlocks` (headings as paragraphs, no table, no link). `mdBlocks` has one importer.
- **What the engine serves.** `anvil.kg.search|read|context-for|lineage|question.*` exist (`wiring/kg.rs`; `context-for` takes `files: ["file:<repo>:<path>"]` and returns `picks` with `reason` and `freshness`). `agents.story.documents {story}` gives, for a **store** story, `docs[{name,text}]`, `source`, `digest`, `phases` (`toDocs`); S-A4 T-10 removes its `repo` input, so a **repository** story's documents are not read through it: they are the files of `.ctdd/stories/<id>/` read through `repo.files`/`repo.file` (below). `law.status {repo}` gives per domain the `.law` text, the `.spec` text and verdicts (`toDomains`). `repo.files` and `repo.file` are **not on `main`**: B.1 = ST-206 PR 1 (#508 open). Their plan (RG-ST206-1, 2, 5, 6, 8, 9, 12): `rev` is a 40-hex id or a full `refs/heads|remotes|tags/` name (bare `main` and `HEAD` are `invalid_rev`); `repo` is an absolute path of a declared repository; cap 1 MiB; `kind: "text"` with `text`, or `"image"` with `mime` and base64 `bytes` for `png`, `jpg`/`jpeg`, `svg`; any other non-UTF-8 file is `not_text`; refusal ids `invalid_rev`, `path_absent`, `too_large`, `not_text`, `repo_not_declared`, `not_a_repository`, `object_not_local` (partial clone, no download), `list_too_large` (over 20 000). **No commit date, no author, no symbol range is served today.** The pilot agreed (2026-12-20) that B adds the last commit that modified the document (id, committer date ISO 8601 UTC, author name without e-mail) in a separate signed PR; S5 stays; T-5b adopts it (KN-45), and an unavailable part never blocks the read. Whether B can serve the exact location of a symbol (S5 step 5) is held until B answers (A-3b); a range appears only where a document writes it, read at that document's revision (KN-23, KN-81).
- **Facts that differ from the cadre text** (flags 12, 13 of the sheet): the Mermaid blocks of A's cycle framing are in `.ctdd/cadre/mvp/cycle/03-requirements.md` (3 blocks), not in `04-architecture.md` (none); S5's "decision" register word is not one of C.1's four registers.
- **CSP** `img-src 'self' data:` (`expose.rs`): a `data:` image works; an `https:` one is blocked, and the reader does not rely on it (images never become raw `src`).

## 2. Module map

Legend: **A** created, **M** modified, **D** deleted, **R** renamed (moved verbatim). P = pure (`.ts`, `node --test` imports it; `.tsx` cannot be loaded by `node --test`). I = impure. PR = the PR that owns it (`04_plan.md`).

### Pure modules (P), under `crates/web/ui/src/`

| File | | PR | Content |
|---|---|---|---|
| `markdown.ts` | M | 2 | `line` on headings and code blocks, `lang` on code (when written), `plain` exported, `external` on the stripped href, `headingRanges`, the `MD_INLINE_CAP` bound on inline runs (KN-01..05). Legacy `mdBlocks` untouched until T-6. |
| `docs.ts` | A | 2 | Document domain, all pure: `kindOf`, `indexDoc`, `selId`/`parseSel` (the `sel` codec), `decisionMeta`, `imageBeside`, `diagramSources`, `resolveLink`, `idsIn`, `codeRefsIn`, `relationsOf`, `relatedKnowledge`, `explainedIn`, `rulesOfSpec`, `checksOfSpec`, `resolveImage` (KN-10..26), `landingPlan`, `proofLines` (KN-78, 81); later (PR 4a) `provenanceOf`, `refusalWords`, `imageOf`, `revisionNote`, `conceptGap` (KN-40..44); (PR 5) `filesInput`, `fileInput`, `toFiles`, `toFile` (KN-70, 71); (PR 5b) `lastCommitOf` (KN-45); (PR 6) `toStoreDocs` (KN-73). It reuses `markdown.ts`, `kg.ts`, `api.ts`; it never imports a screen. One file while it stays under about 400 lines; it splits then into `docsLinks.ts` (links, ids, relations) and keeps `docs.ts` for the index. |
| `knowledge.ts` | A | 3 | Place logic: `PROJECTIONS`, `projectionOf`, `knowledgeHash`, `docHits`, `mergeSearch`, `lawHits`, `absence`, `whyAnswer`, `indexScope`, `scopeSentence` (KN-35), `evidenceReading`, `EVIDENCE_WORDS`, `leftoversOf` (KN-75, 76), the item views `docView`, `nodeView`, `diagramView`, `phaseView` (KN-30..35, 50..51, 61). |
| `knowledgeFixture.ts` | A | 4a | `F-KNOW` data (labelled), one importer (`knowledgeSource.tsx`), plus the `HOSTILE` list (KN-62). Written with the red tests of PR 4 by the story session. |
| `route.ts` | M | 3 | One entry, `knowledge: 'knowledge'`, in the generic `FIXTURES` map of ST-210 PR 1 (its hand-off 2), plus a `route.test.ts` case; `parseRoute` and `hashOf` are not edited (KN-51). ST-205 and ST-211 add one entry each to the same map: a one-line conflict at most, merge order is the lead's. |
| `inputs.cases.ts`, `ui-inputs.json` | M | 5 | Two new actions (KN-70). |
| `kg.ts` | M | 3 | Only if a pure helper is missing (class grouping is `byClass`/`classPills`; none expected). |

### Impure modules (I)

| File | | PR | Content |
|---|---|---|---|
| `knowledgeSource.tsx` | A | 3 (4, 5, 6) | `useKnowledge()`: the one place that reads for the place: graph (`anvil.kg.search`, `kg.read`, `kg.lineage`, `kg.context-for`, `kg.question.*` through `useRead`/`read`), store stories' documents (`agents.story.documents {story}` per opened story, after S-A4 PR 2), laws (`law.status` per declared repository), and, from PR 5, `repo.files` and `repo.file` (also the documents of repository stories, `.ctdd/stories/<id>/`). Builds the `DocEntry` list and the `complete` flag, returns `{entries, complete, status, fixture, ...}`. Switches to `knowledgeFixture.ts` when `route.fx === 'knowledge'`; module-level signal (`useSyncExternalStore`) for the fixture controls. |
| `screens/Knowledge.tsx` | M (rewritten) | 3 | The place: header, projection tabs, the search field with its scope sentence and results, the list of the current projection, and `<KnowledgeItem>` when `sel` parses. For `m=graph` it mounts `<GraphWorkspace/>` unchanged. No logic: it draws `useKnowledge()` and `knowledge.ts` values. |
| `screens/KnowledgeGraph.tsx` | R | 3 | **The old `Knowledge.tsx`, moved verbatim**: `QuestionsCard`, `AddNode`, `Inspector`, `useSend`, the search form and node list. Only changes: `export function Knowledge()` becomes `export function GraphWorkspace()` and the file is a git rename (`git mv`, one commit with no other edit, so `git diff -M` shows it). |
| `screens/KnowledgeItem.tsx` | A | 3 (4a) | The frame of one item: `Frame` with `id` = the `sel` without anchor, `title`, `status` (kind word, revision), `actions` (links only: "Open in the law editor" is not offered, see section 6), `layers` from the item view; node frames in PR 3, documents, decisions, diagrams and phase documents in PR 4. |
| `screens/DocReader.tsx` | A | 4a (4b: settle gate) | `DocBlock[]` to React: tables (`overflow-x-auto` box), quote, hr, headings with `id` `doc-<slug>` (KN-63) and a "Show in source" button, lists, code, spans (`link` by `resolveLink`, `img` by `resolveImage` with the four-image open budget and `Show image`, a capped span with its note, text with `idsIn` links). With no `resolve` or `image` prop it shows links `safe` only and images as alt text (the Story page default, KN-74). PR 4b adds `useFrameSettle().hold()` while a document loads (KN-79). Takes `resolve(span)` and `image(src)` as props so the fixture and the real source feed it. The only renderer of documents; Story.tsx uses it from PR 6. |
| `screens/Story.tsx` | M | 6 | `Markdown` replaced by `DocReader`; `mdBlocks` import removed. After ST-211 PR 2 (which cuts `PlanReview` and removes `StoryPage`) and the S-A4 PR 2 merge. |
| `markdown.ts` | M | 6 | `mdBlocks`, `Block` and the drift test deleted. |
| `render/rules.mjs` | M | 3, 4a, 4b | Rules KN-50, 52, 58 (PR 3); KN-53..57, 60, 63, 77, 81 (PR 4a); KN-79, 80 (PR 4b); KN-74 (PR 6). Named constants for thresholds. Append only. |
| `guards.test.ts` | M | 3, 4a | The pinned render-rule id list (a single-line array on `main`: each story's append conflicts on that line, resolved by merge with every id kept; the lead may ask ST-210 PR 1 to reformat it one id per line) and importer counts (`knowledgeFixture.ts`: one), the KN-58 content pin, the KN-59 guard. Append only. |
| `index.css` | M | 4 (if needed) | An appended `/* Knowledge */` block only for a role no Tailwind class gives (the vellum reader look); first choice is classes on the existing `.leaf`. |
| `App.tsx` | — | | Not edited: `knowledge: <Knowledge />` stays. ST-210 PR 1 makes the status line's `fixture` flag `r.fx !== undefined`; T-3's first step reads `main`'s `App.tsx` and `shell.tsx` and stops if the flag is still `scenarios`-only (I-11d). |

`shell.tsx`, `frame.ts`, `screens/Frame.tsx`, `marks.tsx`, `registers.ts`, `motion.ts`: **not edited** (used as shipped).

## 3. Data flow

```
 anvil.kg.search / read / lineage / context-for / question.*  ─► kg.ts mappers ┐
 agents.story.documents {story} (store stories, after S-A4 PR 2) ─► toDocs ─► DocEntry │
 law.status {repo} per declared repo     ─► toDomains ─► rules, checks        ├─► useKnowledge() ─► docs.ts / knowledge.ts ─► screens
 repo.files / repo.file   (PR 5, after B.1)  ─► toFiles / toFile ─► DocEntry   │       (index, complete flag)    (views as data)
 fx=knowledge ─► knowledgeFixture.ts (same shapes) ───────────────────────────┘
```

- **One source hook, pure views.** The place, the list, the search and the frame read `useKnowledge()`; no screen joins by itself. Every view is a pure function of `(entries, texts, ctx)` so it is tested without a DOM.
- **Absent is absent.** A field nobody served is the literal "not served ..." or one of the four wordings of `absence()`; no default.
- **Reads are bounded.** The graph reads are those of today plus `kg.context-for` for an opened document; store stories' documents are read per opened story (`{story}` only); laws once per declared repository (cached by `useRead`); from PR 5, one `repo.files` per declared repository, one `repo.file` per opened document and one per image loaded, the first four on open (KN-72). No search reads document text (K-4 stays absent).
- **Revision.** Repository reads ask `rev: 'refs/heads/main'` (arbitration A-4) and show the echoed 40-hex id (8 characters on screen, the full id in `title`). Two items read at different revisions show both (KN-43). The file listing belongs to the revision it was read at: a document shown at another revision resolves its links with `complete: false` (KN-21), so an old revision's links are never judged against the head's listing and no extra read is made.

## 4. The place and the frame

`#/knowledge[/<project>]?m=<projection>&sel=<id>&l=<n>&at=<a-b>`. `m` is the projection (`documents` default; ST-211's `listRoute` keeps `m` and clears `g`, so `g` is not used here); `sel` is the item (`docs.ts` codec, KN-12); `l` and `at` are the Frame's (layer, source range). Search words live in component state of the place (a route change inside the page does not unmount it); they are not in the URL (stated limit, flag 14). A heading anchor rides in `sel` after `#`; `Frame` is given `id` without the anchor, so the layer memory is per item and the anchor is used on arrival only.

| Layer | Document / decision / phase document | Diagram | Graph node |
|---|---|---|---|
| 1 Gist | the reader (`DocReader`), outline, superseded notice | the labelled source, the image beside it or `No committed image` | class, freshness, statement |
| 2 Behaviour | relations with their source (links, ids, code, `\checks`), "Related knowledge", "Explained in" | documents that name the path | neighbours by hop, `time, revision and relation: not exposed yet` |
| 3 Grounds | provenance lines, history word, revision note | provenance lines | lineage, open questions, provenance |
| 4 Source | the raw text with a line gutter; `at` highlights the heading range | the full source | the stored fields; link to the graph tools |

This mapping is a choice of C (arbitration A-2): reading is the first thing a pilot does with a document, so the reader is layer 1. "Show in source" (`useShowInSource`) opens layer 4 at the heading's range and Back restores the scroll (C.1b's memory, not re-implemented). On narrow screens the list and the frame alternate (`Back to list`, Frame's own).

**Search.** One field above the list on every projection: `anvil.kg.search` (existing scope mode of the place: the global scope), merged with `docHits` over the current index (KN-31), plus a separate "Rules" group from `lawHits` with its own scope sentence (arbitration A-5). The scope sentence under the field is `scopeSentence(indexScope(index))` (KN-35): the RC-K2 literal `graph, document titles and headings; full text not searched` when every listed text is indexed (the fixture), and what the index holds otherwise (file names, headings of documents already opened). The wording on real data is arbitration A-12.

**Lists.** Documents: phase documents grouped by story (a store story's documents are read with `{story}` when the group is opened; a repository story's are the `.ctdd/stories/<id>/` files of the listing, KN-83) and, with a listing, repository documents by folder. Decisions: `kind === 'decision'` entries with date, story and status words from `decisionMeta`, superseded ones marked. Diagrams: `.puml` sources and Mermaid blocks. Graph: the workspace below. Before B.1 the Documents list carries the line `Product documents, decision records and diagrams: not readable in Anvil yet.` (the K-3 degraded behaviour), with `fx=knowledge` showing them on the fixture.

## 5. The graph writes: decision and boundary

Decided by the pilot at the wave-0 validation (sheet flag 10): the existing graph writes (`node.add`, `withdraw`, `restore`, `supersede`, `question.answer`, `link`, and `unlink`) are **left untouched in the MVP**. The boundary:

- **Stays, byte for byte:** every component and function of the old `Knowledge.tsx` (`QuestionsCard`, `AddNode`, `Inspector`, `useSend`, the search form, the class pills, the node list) in `screens/KnowledgeGraph.tsx`. Allowed diff: the exported function's name and `export` (rename `Knowledge` to `GraphWorkspace`); nothing else, not an import, a class or a label.
- **Where reachable:** the Graph projection (`m=graph`) is the workspace itself, two activations from anywhere (Places bar, then the `Graph` tab). `Needs you` question asks must land on it: ST-210's `routeOf` for a question ask is `{ page: 'knowledge' }` (its Am-4b); the hand-off is to make it `{ page: 'knowledge', m: 'graph' }` (without it the ask lands on Documents). The old direct link `#/knowledge` keeps working and opens Documents.
- **What the new frame does with them:** nothing. A node frame (from a search result, a lineage line or a neighbour) is read only and carries a plain link, "Graph tools: add, withdraw, supersede, link, answer", to `m=graph`. It does not embed, wrap, re-label or disable any write control, and it cannot reach `useSend` (not exported). The workspace keeps its own local selection; opening a node frame does not preselect it there (a one-line follow-up, not done: sheet flag 15).
- **Search fields:** the place's field searches everything; the workspace keeps its own `Search the statements…` field (unchanged). Two fields on one page is a known friction, noted for the UX pass.
- **Pinned by:** KN-58 (`[R]` render with the engine down: `Add a node`, `Questions for you`; `[F]` the literals still in the file, a content hash of the moved file against `main`'s `Knowledge.tsx`, `Knowledge.tsx` mounting `GraphWorkspace` under `m=graph`; the move commit read with `git show -M`, since the PR's net diff hides the rename), `kg.test.ts` unchanged, `inputs.test.ts` (every action name in source is dumped or ledgered). KN-59 exempts only this file from the no-write guard.
- **Removal later** is a separate decision and a separate PR (delete the file and the tab body); nothing in the new code depends on it.

## 6. Fixture mode and hostile data

`?fx=knowledge` (page `knowledge` only) switches `useKnowledge()` to `F-KNOW`; Frame's `fixture` prop and the status line say `Fixture data`; the three controls of the specs are module-level switches. The real sources are covered by `[U]` mappers and, from PR 5, `[X]`. **Open in the law editor** (S5 "allowed actions") is not drawn: Laws has no deep link until C.4 lands (`laws` ignores `sel`); a plain link to `#/laws` labelled `Laws` appears on a law-id target and nothing says it opens a rule (arbitration A-6).
Hostile content: documents come from repositories. Text nodes only; `clean` on every string from outside; links through `resolveLink` (an unsafe href renders as text without `href`); `target="_blank"` links carry `rel="noopener noreferrer"`; images only through `resolveImage` then `imageOf` (png/jpeg, base64 charset-checked, `data:` URL; external, protocol-relative, `data:` and above-root sources refused, KN-26); an inline run over `MD_INLINE_CAP` is one capped text span (KN-05); a document over the cap or not text is a refused read; a 1 MiB document is rendered as one block list (no virtualisation: stated ceiling, `ponytail:` comment in `DocReader` with the upgrade path).

## 7. Integrator surface (what other units own)

| File | Owner | This story's touch |
|---|---|---|
| `route.ts`, `route.test.ts` | stream C lead (ST-205 and ST-211 add `FIXTURES` entries too) | one `FIXTURES` entry (`knowledge`), PR 3; after ST-210 PR 1 |
| `guards.test.ts`, `render/rules.mjs` | shared append-only | new ids and constants appended, `main` merged first |
| `App.tsx`, `shell.tsx`, `index.css` | integrator | none; `index.css` one appended block at most; the generic fixture flag is ST-210 PR 1's, checked at T-3's start |
| `screens/Story.tsx` | ST-211 PR 2, A's S-A1 `rev`, ST-197/S-A4 | PR 6 only, after those merged; `Markdown` swap, nothing else |
| `screens/Laws.tsx`, `laws.ts` | C.4 | read only (`toDomains`, `STATUS`, `statusInput`) |
| `needs`/`routeOf` of ST-210 | C.2 | hand-off: question asks open `m=graph` (section 5) |

## 8. Risks

1. **`g`/`listRoute`** (D-5): fixed by `m`; if ST-211's `listRoute` changes to clear `m`, the projection resets on Back (a visible regression, caught by KN-51's round trip at integration).
2. **B.1's real shapes** differ from RG-ST206-8/9 (stop 3, not an adaptation); the mapper tests are written from the spec and re-checked at T-5 against the merged contract file.
3. **`complete` false positives:** a repository listing of 20 000+ files is refused (`list_too_large`); the page then treats the index as partial and says so.
4. **The S5 acceptance depends on documents that name code and tests by path**; specs name tests by Rust path (`\checks rust:...`), which is not a file path and is not converted (KN-25). The rehearsal may find fewer than five-step routes; that is a finding, not a defect to patch with an inference.
5. **Moved-code review cost:** `git mv` + one rename commit keeps the diff readable; if the rename is lost (history squash is forbidden, merge commits only), the reviewer reads `git diff -M`.
6. **B's metadata shape is unknown until its PR is signed.** T-5 tolerates any unknown field and an absent block; T-5b adopts the signed shape (K-3 row change: stop 3, named in `01_story.md`). Nothing here invents a field name.
7. **PR 2 and PR 3 size.** The independent pass raised the estimates (`04_plan.md`); the pre-cut line of T-3 is named there.
