# ST-205 — MVP C.4: Laws, one surface to read and edit, and the Bench (full cycle)

Phase 1 (story). Unit C.4 of stream C ([breakdown](../../cadre/mvp/workshop/07-breakdown.md), [execution graph](../../cadre/mvp/execution.md)). Size L, zone `Gen` (UI only). **Full cycle** (decision below). Wave 2 for the fixture part (PR 1 to PR 4), wave 3 for the wiring (PR 5, PR 6). Branches: `story/st-205-amend-model`, `story/st-205-editor`, `story/st-205-laws-read`, `story/st-205-laws-edit`, `story/st-205-wire-check`, `story/st-205-wire-save`. Foundation: ST-203 is merged (C.1a tokens, C.1b shell and frame, #515). T-0 (the CodeMirror spike, `spike-codemirror.md`) is merged and done.

## Need

Today the Laws tab (`screens/Laws.tsx`, `laws.ts`, ST-174) is a read-only page: per repository and domain, the `.law` text in a `<pre>` with its diagnostics under each line (line and column only, no range), a name-resolution table, a model-check line, a lock line, verdict badges, and two buttons (Compile, Verify) behind the presence window. A law cannot be edited, a draft cannot exist, nothing says what a verdict means (test passed, rule exercised, model checked, proof are one badge), a verdict from an older law reads like a current one, and the pilot cannot try a rule on concrete situations.

C.4 replaces it with **one surface for reading and editing** (RC-L11): the coloured `.law` source, read-only or editable in the same component, with the compiler's keywords, diagnostics on their exact range, rule ids and guarantee marks; per rule, its verdict as a hallmark with four distinct guarantee words; the compiler's examples as a Bench whose every row says where it comes from and says **not evaluable** wherever nothing was executed; and a draft lifecycle the pilot can trust (a base revision, unsaved marks, discard, check without writing, an explicit save that creates one commit in a named copy and never on `main`, a three-way view on conflict). It does this **without waiting for A**: the editor, the model, the screens and the draft lifecycle are built and proven on today's `law.status` and on labelled fixtures; `law.check` (S-A5 PR 1) and `law.save` (S-A5 PR 2) are wired in two small tasks that start only when their unit has merged.

C.4 is also where four defects found by the pilot's independent UX review of the shell are fixed or proven, because this is the first story with content that loads late and a control the pilot types in: `Frame.tsx` restores focus by index (a reordered list or content loaded after the first render moves the target), a result is never carried over by position, an empty list never reads "safe", and an old result is shown against the text it was computed on.

Scenarios served: S1 steps 2, 3, 4, 7 (open REF-01, the proposed text as a draft, the unresolved `link.grace_ends` on its exact span, the Bench "not evaluable", check and save), S1-V1, V2, V3, V9, V10, V13, V14 (partly: the page shows the new base; the refusal itself is C.5's), S5 (a rule opened from a document, "Explained in"). The integrated rehearsal needs A and is the last task; everything before it runs on fixtures.

## Cycle decision: full

[`light-cycle.md`](../../../docs/decisions/light-cycle.md): the light cycle needs size S or M, zone `Gen` or `Std` everywhere, and no touch of the frozen contract, **authorization, the presence window or the executor**.

- Size L (breakdown). Zone: every C file is `Gen` (UI TypeScript; no Rust, no `docs/contract/`; nothing under `scripts/full-paths.toml`, which lists no `crates/web` path). Size fails the light cycle on its own.
- **A pilot write: yes.** The `law.save` call path, the unsaved draft that holds the pilot's text, conflict handling and the Touch ID window at the Save button make a surface through which the pilot authorises a commit in a work copy. The engine side of `law.save` is a Full zone owned by A (S-A5 PR 2); C only calls it, through `store.runInWindow` (the presence code is not modified). The pilot's rule applies: a pilot write is the full cycle.
- **A new dependency:** CodeMirror 6 (foundation amendment, mandatory stop 2). The amendment is **validated by the pilot** (2026-12-20); T-1 applies it.
- **Decision: one full cycle, one plan, one devil's advocate, six PRs.**

**Full-zone files in the web UI: none.** `zones.toml` declares every file `Gen`. Re-checked at each PR with `git diff --name-only origin/main..HEAD` against it; a hit stops the unit.

**Mandatory stops that apply** ([execution.md §2](../../cadre/mvp/execution.md)):
1. Full zone, merge gate, authorization, presence, `docs/contract/`: none touched. `presence.ts`, `serve/*`, the gesture `Bar` of `Panel.tsx` and every `.rs` file stay unmodified; a task that needs one stops. The `law.save` call goes through `store.runInWindow` as shipped.
2. **The dependency (already authorised, recorded as validated).** T-1 installs the exact pins and runs `npm install-scripts ls`, which the spike could not complete (an unverified install-scripts notice appeared): **if any package has an install script, T-1 stops** (`.npmrc` already has `ignore-scripts=true`, so nothing would run, but the pilot decides). Any further package, any version other than the pins, `@codemirror/search` (not installed, see "Not in C.4"), or a chunk above the budget is a new amendment and a stop.
3. A change of scope, of a contract row or of a scenario outcome: carried as pilot arbitrations before the tasks they gate (`05_da_review.md`). At wiring, any difference between a merged engine's JSON and `contracts.md`/`08-contracts.md` (field names, the encoding of `range`, the shape of `conflict`, `copy_busy`, `next_base`) is a stop 3, never a fix.
4. Push refused, or checks red after two rounds: as written.
5. A unit over twice its size, or a dependency late: PR 5 waits for S-A5 PR 1 and PR 6 for S-A5 PR 2 (wave 3). If they are late the story closes PR 1 to PR 4 and reports; Check reads "unavailable" and Save reads "saving arrives with A's S-A5 PR 2" (RC-L12), as the breakdown's cut line says.
- **Independent review at the border** (`execution.md`): each wiring task is reviewed by a reviewer that reads the contract row and the scenario, not the implementer's summary; `law.save` is named in the border list.
- No `ci-change` label needed: no `scripts/`, `.github/` or CI file is touched. `render/**`, `Makefile`, `package.json` and `package-lock.json` are `Gen` and not on the judge's list (as in ST-203). CI is off during the rebuild: a PR merges on its listed local checks.

## Scope in

1. **The `.law` dialect in a tokenizer** (`lawMode.ts`, pure): ten token classes, the compiler's 45 keywords with a test that fails when the list and `crates/ctdd/src/lex.rs` differ in either direction (RC-L1).
2. **One editor component** (`src/lawEditor/`, the only importer of `@codemirror/*`, loaded by dynamic `import()` on the Laws route only): read-only or editable by a `Compartment` on one instance, line numbers, undo, diagnostics on their range, a gutter mark and a list that moves the cursor, a conflict view (`@codemirror/merge`), mounted in an **open shadow root** so the CSP header does not change; page tokens reach it as CSS custom properties; fonts as shipped.
3. **The model** (pure): `lawPlace.ts` (a diagnostic's exact range, never a guess), `draft.ts` (the draft reducer: base, unsaved per rule, discard, leave, conflict, save outcomes), `lawChecks.ts` (what a check says, what a save says), `lawVerdicts.ts` (hallmark and guarantee words per rule, stale, never by position), `bench.ts` (two provenances, "not evaluable"), `lawStore.ts` (drafts kept across navigation and reload, corrupt storage survived).
4. **The Laws place and its frame** on the G frame: a list of repositories, domains and rules; a frame per domain with the four layers mapped as Gist (Reading), Behaviour (Bench), Grounds (Proof), Source (the editor); "Show in source" lands on a range; `Fixture data` labelled controls.
5. **The draft lifecycle on a port** (`lawPort.ts`): `check` and `save` are a port with a fixture implementation (PR 3, PR 4) and an engine implementation (PR 5, PR 6), so the screen is proven before A exists.
6. **The four UX-review fixes** (see "Folded from the pilot's UX review"): keyed focus and a settle gate in `Frame.tsx`; the three presentations; head change and return; an old result against its text.
7. **Wiring** (PR 5, PR 6): `law.status` v2 facts, `law.check`, `law.save`, their input builders in `inputs.cases.ts` and `ui-inputs.json`.

Files (all `Gen`): see `zones.toml`. Shared integrator files, each named with its rule in `03_archi.md` section 9: `route.ts` (one widening of `fx`), `shell.tsx` (one mark on the Laws place), `App.tsx` (no change expected), `index.css` (role-based rules, no hex), `render/rules.mjs` and `render/check.mjs` (append-only, story session), `screens/Frame.tsx` (the focus key and the settle gate), `screens/Laws.tsx` (the place; **`RulesCard` keeps its export and signature**, `Story.tsx` and `Project.tsx` import it).

## Acceptance criteria

Each is a unit test (`node --test`) unless marked *render* (scripted headless Chrome over DevTools, engine down, the product CSP header, C-AR-17) or *wiring* (against the merged engine, or its golden sample). Rule ids `LW-nn` are in `02_specs.md`.

1. **AC-1 (RC-L1; LW-01..LW-06)** The tokenizer gives every character a class; the 45 keywords equal the compiler's, in both directions, with a failing fixture each way; an unknown `\word` is invalid, never a keyword; a hostile line (100 000 characters, NUL, bidirectional controls, a lone surrogate) is lexed in bounded time and never throws; `@codemirror/*` is imported only under `src/lawEditor/`.
2. **AC-2 (RC-L2, S1 step 3; LW-10..LW-16)** A diagnostic is placed on its exact range: for the S1 line the range slices to exactly `link.grace_ends` (columns 60 to 74, 1-based inclusive); columns count Unicode code points (an emoji before the span does not shift it); a missing end is a point, never a guessed span; every out-of-text case is listed apart, never clamped; after an edit a diagnostic follows its text and is marked "stale until checked", never removed; a result of another revision is never drawn by position.
3. **AC-3 (RC-L5, L11; LW-20..LW-27)** A draft is tied to a base hash (as served) in a named worktree; unsaved is exact text inequality, per rule too; discard needs one confirmation; leaving the draft inside Laws asks; leaving the place keeps it and marks the rail; drafts survive navigation and reload, corrupt storage is survived; a file that changed under the draft says so (never auto-rebased); text is carried byte for byte (BOM, CRLF, no final newline, NUL).
4. **AC-4 (RC-L12, a; LW-30..LW-33)** Check is explicit, one at a time, an out-of-order answer never overwrites a newer one; **unavailable**, **never checked**, **no diagnostic** and **diagnostics residue** are four distinct presentations; nothing reads "safe", "valid" or "passed" because a list is empty; compile, tests and proof are three separate words.
5. **AC-5 (RC-L6, L8, L13, S1-V2, V3, V13; LW-34..LW-38)** Save names the copy, the pilot and the file before it asks for presence; it never defaults a worktree and never targets `main`; each outcome (`moved`, `unchanged`, `save_to_main`, `path_invalid`, `conflict`, `copy_busy` with `reserved`, `running`, `lost`, `law_save_unbound`, an unknown id, a lost response) reads in its own words; nothing is retried; a conflict never offers to overwrite, and a lost response is not reported as a failure; what became stale after a save is listed with its previous result.
6. **AC-6 (RC-L4, L7, L9, L10, c; LW-40..LW-44)** Each rule shows its hallmark, activations against the minimum, tests run, revision and age; `vacuous`, `missing`, `drift`, `not_run`, `none`, a duplicated id and a verdict from another revision never look like success; the four guarantee words are four words; the generated `.spec` is labelled generated.
7. **AC-7 (RC-B1..B4, S1-V9; LW-50..LW-53)** *Bench* every row carries two provenances never merged; without an executed result it reads "not evaluable" and shows no value (a test fails if any evaluated value is shown); the unresolved name is the reason; "not covered" is empty only if the engine says so; no row is invented.
8. **AC-8 (RC-L11, C-AR-5a; LW-60..LW-68)** *render* One instance, read-only and editable: same node, document, selection and scroll across the switch; the editor is in a shadow root with zero security-policy violation and styled; the entry chunk contains no CodeMirror and the lazy chunk is **at most 135 000 bytes gzip** measured on the built chunk; no Tab trap, a visible focus ring, no looping animation, hostile text shown as text.
9. **AC-9 (RC-F2, RC-F5, RC-V4; LW-70..LW-75)** *render* The place and frame work by keyboard at 1440 and 390 px; editing, Check, Save and Read are in a toolbar at 390 px with 44 px targets; a round trip from the editor to a source document and back, twice, at 1440 and 390 px, warm and with the chunk loaded late, returns to the same text, revision, level, scroll and focus, also after the list above it was reordered.
10. **AC-10 (c, d; LW-76, LW-77)** *render* When the head changes while a draft or document is open, the return says the revision is stale and carries no verdict over by position; an old result whose lines exist with different content shows the base text with its revision.
11. **AC-11 (wiring; LW-90..LW-94)** *wiring* `law.status` v2 facts, `law.check` and `law.save` are read exactly as served; the S1 range literal holds on the engine's sample; the input builders are validated by the existing Rust test through `ui-inputs.json`; S1 steps 3 and 7 and V2, V3, V13 run end to end on a scratch repository with the pilot.
12. **AC-12 (exit)** Screenshots at 1440 and 390 px of the place, the frame at each layer, the editor read and edit, a diagnostic, a conflict and a saved receipt, in G3, G1 and G2 (the PR evidence); the bundle measure and `npm ls @codemirror/state` in the PR 1 and PR 2 bodies.

## Folded from the pilot's UX review (labelled fixtures only; no contract change, no new field)

| | Check | Layer | Rules |
|---|---|---|---|
| (a) | Unavailable, complete-empty-with-residue and "decision with unknown rationale" are three presentations and nothing reads "safe" because a list is empty (RC-R9). Equivalent for laws: check unavailable / checked and no diagnostic / diagnostics residue; verdicts unavailable / no verdict recorded / a result with no provenance | [U] words, [R] render | LW-31, LW-32, LW-44, LW-52 |
| (b) | Editor to a source document and back twice, at 390 and 1440 px, also with the lazy chunk, returns to the same text, revision, level, scroll and focus; `Frame.tsx` restores by index | [U] restore plan, [R] | LW-27, LW-68, LW-75 |
| (c) | When the head changes while a draft or document is open, the return marks the revision stale and never carries a verdict over by position | [U] and [R] | LW-26, LW-27, LW-41, LW-76 |
| (d) | An old result whose lines exist at the head with different content shows the base text with its revision | [U] | LW-16, LW-77 |

## Known limits (accessibility, deferred to post-MVP backlog #506; not a C.4 exit criterion)

The pilot's VoiceOver check of the spike's editor (reported to the orchestrator on 2026-12-20; the raw notes are not in the repository, see open question Q-5) leaves four limits the MVP **ships with and states**, by the pilot's decision:

1. **Read-only state is not announced** by the screen reader on focus (the editor carries `aria-readonly`; VoiceOver does not say it reliably). C.4 shows the mode in words next to the editor (`Reading` / `Editing`) and announces a mode change in the live region of the shell, but cannot make the editor itself speak it.
2. **Safari continuous reading** ("read all") does not run on past the rendered lines of a long file (CodeMirror renders only the visible lines and a margin: 36 lines of 5 000 in the spike).
3. **The change between reading and editing** is not announced by the editor; only our live-region sentence is.
4. **Diagnostics are not reachable as such** by a screen reader inside the editor (range marks and the lint tooltip); the diagnostics panel (a list with the code, the message and a button that moves the cursor) is the accessible path, and C.4 builds it to be complete on its own.

No alternative reading mode is built (decision: none for the MVP). What C.4 keeps: roles and labels of the editor (`role=textbox`, `aria-multiline`, `aria-label`), no Tab trap, a visible focus ring, colour never the only carrier (words and gutter marks), the diagnostics panel, the polite live region for check and save results. Everything else is #506.

## Not in C.4

- `@codemirror/search` (find in the editor): authorised by the amendment as optional, **not installed** (arbitration L-1): no RC-L requirement needs it, it costs 7.6 kB gzip of a thin budget, and its reason (find in a long file for screen readers) is #506. The rule list and the diagnostics panel are the navigation.
- A reading mode other than the editor (a `<pre>`), a Lezer grammar, folding, autocompletion, a formatter, `indentWithTab`.
- Rule evaluation (A-C7): the Bench never shows an evaluated value. Merging text by machine: the conflict view shows three texts; the pilot edits, nothing is merged for them.
- Go to the Rust item's source: the resolution is shown as served (`resolves` ids); a file and line need a location A or B does not serve (arbitration L-8).
- Any engine change, any Rust, any new engine action; the work-item frame and the refusal of a stale validation (C.5); Needs you (C.2); documents (C.6).
- Measurement events (C.3) and Ask Anvil (C.7).

## Dependencies

- **Done:** ST-203 merged (frame, shell, `marks.tsx`, `registers.ts`, `hallmark.ts`, `motion.ts`, `frame.ts`, the render runner and its CSP header); T-0 merged; the fonts are vendored (`public/fonts`, JetBrains Mono 400 and italic among them); the amendment is validated.
- **Wave 2 (PR 1 to PR 4):** start after the plan batch validation (the wave 2 row of the graph) and C.1. PR 3 and PR 4 also need **ST-210 PR 2** for the `fx` key of `route.ts` (a one-line widening, see `03_archi.md` section 9); if it has not merged when T-13 starts, the C lead lands the one-line widening itself.
- **Wave 3:** PR 5 waits for **S-A5 PR 1** (`law.status` v2, `law.check`); PR 6 waits for **S-A5 PR 2** (`law.save`, which itself waits for S-A3 and S-A4 PR 2 on A's side). The S1 demonstration waits for both.
- **Hand-offs:** to ST-211 (C.5): the `lastSaved` record `{workItem?, rev, commit, at}` of `lawStore.ts`, so the next action on the work item carries the returned `rev` (RC-L6); to ST-204 (C.6): a rule id opens `#/laws?sel=<rule id>` and Laws resolves it to its domain and focuses the rule (the `rule` link target of KN-20). Integrator note: `App.tsx`, `route.ts` and `pilotWrites.ts` belong to the stream C lead; C.4 hands its route widening to it.

## Flags (arbitrations for the pilot; none decided here)

Eighteen numbered arbitrations with recommendations end `05_da_review.md`. The ones that change what the pilot sees or what a contract says: **L-1** no in-editor find; **L-2** what "leaving with unsaved changes asks" means in a hash-routed shell; **L-3** `Frame.tsx` gets a focus key and a settle gate; **L-6** the worktree has no default and comes from a pick list; **L-8** go to definition stops at the resolution; **L-11** the four layers carry Reading, Bench, Proof and Source; **L-13** a fresh Opus-medium pass on this plan.
