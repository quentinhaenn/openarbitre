# ST-196 — Exhaustive project setup: knowledge that covers the codebase (full cycle)

Full cycle: it widens the surface of the confined `setup` session (authorization) and starts several of them at once (executor limits). Phases 1 to 4 in this sheet.

## Origin

Pilot, 2026-12-13: "the absence of knowledge is a real usage blocker; the setup must be far more exhaustive to unlock the tool". On Anvil itself the graph holds a few dozen items for 510 Rust files; `kg context-for` finds nothing on most files, so the agents of a story start blind. ST-78 built one confined session per (project, repository) with `Read`, `Grep`, `Glob`, 70 knowledge items and 35 epics per round; ST-193 fixed the links to files (registry name). One session cannot read a repository, and nothing tells the pilot what is not covered.

## Need

After a setup, every module of the repository has knowledge anchored on its files, the decisions already written in its documents and the traps its git history shows are in the graph, the pilot validated them by module in a few clicks, and the app says, with a number Anvil computed, how much of the repository is covered.

## Terms

- **Unit**: a slice of the repository's readable files, computed by Anvil from the tracked files: `crates/<x>`, `docs`, `scripts`, a split sub-directory when a unit is too big. A setup session works on one unit (its **scope**, a path prefix).
- **Anchor**: a file (`file:<registry name>:<path>`) or a symbol (`sym:<registry name>:<id>`) that exists in the repository at the proposal. An item with no anchor does not exist.
- **Covered file**: a tracked readable file that at least one active stored item `concerns` or `applies_to`. **Coverage**: covered files over readable files, per unit and overall, plus the share of units with at least one covered file.
- **Evidence**: a commit sha or a document path that exists, cited by an item to show where it comes from.

## Acceptance criteria

- AC-1 Anvil computes the units of a repository (`agents.setup.plan`, read) with, per unit, kind (`code`, `docs`, `ctdd`), file count, bytes and an estimate of the tokens a session would use; units over a size cap are split by sub-directory.
- AC-2 `agents.setup.start` accepts a `scope` (a unit prefix); one record and one session per (project, repository, scope); an unscoped start behaves as today. At most 3 setup sessions live per project.
- AC-3 The pilot can start every uncovered unit in one gesture, after seeing the estimate; the app starts them as the cap allows.
- AC-4 The `setup` card gains `code.map`, `code.slice`, `code.symbol`, `code.impact`, `agents.setup.history` and `agents.setup.coverage`; it stays `dontAsk`, built-in tools stay `Read,Grep,Glob`, nothing else is added.
- AC-5 Every proposed item is anchored by files that exist (and symbols that exist): a file or symbol that does not exist is dropped with its reason; an item left with no file is dropped (`files_missing`). An item whose evidence does not exist is dropped. A repository with no registry name cannot be set up (`repo_unregistered`): no item silently turns into an unlinked hypothesis.
- AC-6 A new kind `decision` (class decision) carries what documents decided; docs units ingest `docs/decisions/*`, `CONTRIBUTING.md`, `AGENTS.md`, `README.md` as `decision` or `convention` items linked to the files they concern.
- AC-7 `agents.setup.history` returns, for a scope, hot files, fix-after-fix runs and reverts from git, with commit shas; traps from history cite them as evidence.
- AC-8 The pilot validates by group: per unit then per kind, one "accept all" per group, individual untick kept.
- AC-9 `agents.setup.coverage` (read) returns the coverage computed from the graph and the file list, never from what an agent says; the Project screen shows it per unit and overall, and the list of uncovered files of a unit.
- AC-10 Caps: 70 knowledge items per session (as today), 60 units per run, 1,000 pending items per repository (`setup_full`); a session ends at the existing `a_session_secs` and budget.
- AC-11 A live check, by hand (ignored test with a reason): a scoped session on one crate of Anvil submits items that all pass the anchor checks, and the coverage of that unit rises.
- AC-12 Calibration, by hand, reported in the PR: a run on Anvil itself, the tokens per unit, the item count, the overall coverage before and after, and the share of items the pilot rejected.

## Out of scope

- A coverage threshold or a gate on coverage (displayed only).
- Updating knowledge when code changes (a later story; coverage makes the gap visible).
- Epics from scoped sessions (the unscoped session of a repository keeps them).
- Changing the knowledge classes or relations.

## Traced facts (read before specifying)

- `crates/agents/src/setup.rs`: `ALLOWED` is 5 actions; `TOOLS` `Read,Grep,Glob`; `ROUND_KNOWLEDGE` 70, `ROUND_EPICS` 35; `KINDS` is `convention`, `trap`, `finding`, `structure` (class `file/component`); `key(project, repo)` is 12 hex of FNV-1a over `project NUL repo`, so one record per repository; `parse` drops a candidate with no file (`files_missing`) and a path with `..`, absolute or over 300 characters (`file_outside`) but never checks that a file exists.
- `crates/cli/src/wiring/agents_setup.rs` `setup_submit` appends items to the record (`k<n>`, `e<n>`) under a file lock, counts per round against the two limits (`setup_full`); `setup_show` returns per repository `name` (the registry name, empty when the repository is not registered), items, dropped.
- `crates/web/ui/src/setup.ts` `nodeInput`: classes `trap -> finding negative`, `finding -> finding positive`, `decision`, `convention`, `file/component -> finding positive`; links `concerns:file:<name>:<path>` (`applies_to` for a convention). **With no registry name there is no link and a finding becomes a `hypothesis`**: an unanchored item reaches the graph today.
- Memory tbox (`crates/memory/src/kg/tbox.rs`): stored classes decision, finding, hypothesis, convention, question, concept; anchors repository, file, symbol (`refs.rs`: `file:<repo>:<path>`, `sym:<repo>:<codegraph id>`). `concerns`: decision, hypothesis, finding to anchor; `applies_to`: convention to project, repository, file, symbol; `motivates`, `derives_from`, `supersedes`, `contradicts` exist between decisions. **Everything this story needs exists**: no class, no relation is added. (`trap` is not a class: a trap is a negative finding.)
- Codegraph tools exist as actions `code.map`, `code.slice`, `code.symbol`, `code.impact` (`crates/cli/src/wiring/code.rs`). Measured on Anvil (`anvil code map`): the whole map is 3,263 lines, 233 KB, about 58k tokens; `--path-prefix crates/memory` is 126 lines, 8.6 KB, about 2k tokens. A map per unit fits a session; the whole one does not.
- Anvil's size: 2,100 tracked files, 510 `.rs`, 26 `docs/decisions` files, 172 `.ctdd/stories` directories (French history), 0 revert commits in `main`'s log. Most-touched files since 2026-11-01: `crates/cli/src/wiring/agents.rs` (40 commits), `crates/plan/src/lib.rs` (37), `crates/cli/src/modules.rs` (37): hot spots are visible from `git log --name-only` alone.
- `anvil kg search --project Anvil --words setup` returns 2 items; `--words decision` returns 2: the 26 decision documents are in no node.
- Session cap: `session::check_cap(live, n_sessions)` counts the live sessions of one work item; each setup is its own work item (`setup-<key>`), so today nothing bounds several setups at once.
- ST-192 (role cards, in flight): every role gets a card (mode, allow rules, visible actions), `setup` stays `dontAsk` with today's list; a changed card needs the pilot's acceptance per project.
- No `laws/` directory exists on `main`: ST-192 creates the first law and the `law` tooling's file format is read from it.

## Specs

Rules are tested; ids are refusals (add-only) unless said otherwise. Constants: `UNIT_BYTES_MAX` 300,000; `UNITS_MAX` 60; `PARALLEL_MAX` 3; `REPO_PENDING_MAX` 1,000; `HISTORY_ROWS_MAX` 30; `EVIDENCE_MAX` 5; `SYMBOLS_MAX` 20.

- **RG-196-1 Readable files.** A tracked file is readable unless a path segment is `dist`, `node_modules` or `target`, its name ends `.lock` or has a binary extension (`png jpg jpeg gif ico woff woff2 pdf wasm`), or it is over 200,000 bytes. `units(files)` is pure over `(path, bytes)`. (AC-1)
- **RG-196-2 Units.** Start groups: `crates/<x>` (depth 2), else the first segment; files at the root form the unit `.`. A unit over `UNIT_BYTES_MAX` and holding sub-directories splits into one unit per sub-directory, its own direct files forming `<prefix>` with `direct: true`; recursion stops when a unit fits or has no sub-directory (an oversize leaf stays, flagged `oversize`). Kind: `ctdd` under `.ctdd/`, `docs` under `docs/` and for root `*.md`, else `code`. Units are sorted by path; the `ctdd` kind is `off` (not started by "all"). Every readable file is in exactly one unit. (AC-1)
- **RG-196-3 Plan action.** `agents.setup.plan` (read, input `project`, `repo`) returns `{units: [{scope, kind, files, bytes, estimate_tokens, off, oversize, covered_files}]}` and `{total_estimate}`. `estimate_tokens = 20000 + bytes / 2` (map, slices and file reads; recalibrated by AC-12). More than `UNITS_MAX` startable units: the first 60 by uncovered bytes, descending, and `truncated: true`. (AC-1, AC-10)
- **RG-196-4 Scope and key.** `agents.setup.start` takes optional `scope`; it must equal a unit of RG-196-2 (`scope_invalid`, message names the nearest units). The record key is `key(project, repo)` when `scope` is empty (unchanged), else the first 12 hex of `id("", "{project}\0{repo}\0{scope}")`. Two scopes of one repository have two records, two work items (`setup-<key>`), and never share items. `agents.setup.show` lists a row per record with its `scope`. (AC-2)
- **RG-196-5 Parallel.** Starting a setup while `PARALLEL_MAX` setup sessions of the project are live is refused `setup_parallel_full` (message gives the live count); a stopped or ended session does not count. The existing `session_cap_reached`, quota and trust gates run after it, unchanged. (AC-2)
- **RG-196-6 Scoped sessions.** A scoped record has `ROUND_EPICS` 0: an epic candidate is dropped `epics_not_here`. Its prompt names the scope and tells the session to start from `code.map` with that prefix, to read what `agents.setup.coverage` lists as uncovered first, to call `agents.setup.history` for the scope, and to stay within it for the files it reads (its anchors may name any existing file). It lists no more of the repository's content than today. (AC-2, AC-4)
- **RG-196-7 Card.** The setup card (ST-192; before it merges, `setup::ALLOWED`) gains exactly `code.map`, `code.slice`, `code.symbol`, `code.impact`, `agents.setup.history`, `agents.setup.coverage`; mode stays `dontAsk`, tools stay `Read,Grep,Glob`; every other action is refused `setup_forbidden` as today. The allow rules stay one `mcp__anvil__<tool>` per action. (AC-4)
- **RG-196-8 File anchors.** At submit, each file of a candidate is checked against the repository's tracked files (the same listing as RG-196-1, without the size filter): a missing one is dropped `file_unknown` (the item stays with its other files); an item left with none is dropped `files_missing`. (AC-5)
- **RG-196-9 Symbol anchors.** A candidate may carry `symbols` (at most `SYMBOLS_MAX`, codegraph ids). Each is checked against the codegraph of the repository: a missing one is dropped `symbol_unknown`. A kept symbol adds its file to the item's files and becomes the link `sym:<registry name>:<id>`. An item with symbols and no file is valid when one symbol is kept. (AC-5)
- **RG-196-10 Evidence.** A candidate may carry `evidence` (at most `EVIDENCE_MAX`): a commit sha (7 to 40 hex) or a tracked document path. Every entry is checked (`git cat-file -e` / the tracked listing); one that does not exist drops the **item** `evidence_unknown`. A `trap` item with no evidence is kept but marked `unverified: true` in `agents.setup.show`. Evidence is stored with the item and shown to the pilot; it is not a graph link. (AC-5, AC-7)
- **RG-196-11 Kind `decision`.** `KINDS` gains `decision` with class `decision`; the prompt lists it. `nodeInput` maps it as today (`decision`, `concerns` its files). A `decision` item must carry evidence (a document path or commit) else `evidence_missing` (item dropped). (AC-6)
- **RG-196-12 Duplicates.** A candidate whose normalised text (lower case, whitespace collapsed) and sorted file set equal a pending item of the same project is dropped `duplicate`. (AC-5)
- **RG-196-13 Unregistered repository.** `agents.setup.start` for a repository with no registry name in its project is refused `repo_unregistered` (message: register the repository in the project first). The interface's `plan` refuses an item whose repository has no name, so no item is written without its link. (AC-5)
- **RG-196-14 History action.** `agents.setup.history` (read; a setup session sees its own repository, the pilot any) with input `project`, `repo`, `scope` returns at most `HISTORY_ROWS_MAX` rows `{file, commits, fixes, last, shas: [{sha, subject}]}` in scope, ranked by `commits`, from the last 12 months, plus `reverts: [{sha, subject}]` (commits that say they revert one) and `fix_chains: [{file, shas}]` (a file with 3 or more `fix`-subject commits inside 14 days). Parsing is pure over `git log --name-status --format=` text; the git run goes through `anvil_sources::git`. No write, no network. (AC-7)
- **RG-196-15 Coverage.** `coverage(readable, anchored)` is pure: `anchored` is the set of `(repo name, path)` that an active stored item of the project links with `concerns` or `applies_to`. Per unit `{scope, files, covered, uncovered: [first 50 paths, largest first]}`; overall `{files, covered, units, units_covered}`. A file outside the readable set that is anchored does not count. A superseded or withdrawn item does not count. (AC-9)
- **RG-196-16 Coverage action.** `agents.setup.coverage` (read) returns RG-196-15 for a project and repository; a setup session may pass its own scope only. The numbers come from the store and the file list only. (AC-9)
- **RG-196-17 Caps.** A submit that would take the repository's pending items (all its records) over `REPO_PENDING_MAX` is refused `setup_full`; per-record round limits stay 70 and 35. (AC-10)
- **RG-196-18 Grouped validation.** The interface groups pending items by unit (the unit of the item's first file), then kind; a group has one control that ticks its items; the existing per-item untick and edit stay; `plan` writes the ticked items in order and marks them as today. A group of 100 items sends no more than one `agents.setup.mark`. (AC-8)
- **RG-196-19 Run all.** The Project screen shows `agents.setup.plan`: per unit its estimate and covered share, a total, and one "Set up uncovered units" that, after a confirmation naming the total estimate, starts units in plan order; on `setup_parallel_full` it waits and retries when a session ends (the screen already polls `agents.setup.show`). It never starts `off` units. (AC-3)
- **RG-196-20 Coverage display.** The Project screen shows overall coverage (files and units), a bar per unit, and for a unit its uncovered files; the figures are those of RG-196-16. (AC-9)
- **RG-196-21 Live (ignored, run by hand).** One scoped session on `crates/memory` of Anvil: every kept item passes RG-196-8..11; coverage of the unit after is above before. `#[ignore = "starts a real session (ST-196 AC-11)"]`. (AC-11)

Error ids added (refusals): `scope_invalid`, `setup_parallel_full`, `repo_unregistered`. Drop reasons (not errors): `file_unknown`, `symbol_unknown`, `evidence_unknown`, `evidence_missing`, `duplicate`, `epics_not_here`. `setup_full` is reused.

## Architecture

- **Pure core, `crates/agents/src/setup_units.rs` (new, Std)**: `Unit`, `readable`, `units`, `coverage`, `estimate`, and the parser of the git log (`history_rows`). No I/O, in the style of `setup.rs`. `setup.rs` keeps keys, kinds, prompt, `parse`; it gains `scope` in `key`, the `decision` kind, `evidence` and `symbols` in `Knowledge`, and the new drop reasons that need no I/O (`epics_not_here`, `evidence_missing`, `duplicate`).
- **Checks that need the world, in the wiring (`agents_setup.rs`)**: after `parse`, the submit path resolves files against the tracked listing, symbols against the codegraph project, evidence with git, then applies the caps under the same file lock. Listing and codegraph: the walk `code.rs` already does for `code.map` (reuse, do not rebuild a second walker); git: `anvil_sources::git` (add a `log_files` and `object_exists` only if missing).
- **New actions** in `agents_setup.rs`: `agents.setup.plan` (read), `agents.setup.history` (read), `agents.setup.coverage` (read); all three also callable by the pilot route. None is `pilot_only` (read), so the conformance checks 1, 2 and 7 apply.
- **Coverage read**: the set of anchored files comes from the knowledge graph through `anvil_memory::ops` (the same read `kg context-for` uses). Only if no read of "active edges to file refs by project" exists, one small read function is added there (crate `memory`, Full by omission); the brief of T-3 says to look first.
- **Records**: `agents/setup/<key>` gains `scope` and per-item `evidence`, `unverified`, `symbols`; old records read as scope empty. No migration (nothing to save before users).
- **Interface**: `setup.ts` (`nodeInput` adds `sym:` links and the missing-name refusal; `groups` by unit then kind), new `setupCoverage.ts` (pure helpers: bar, estimate text, run-all queue), `SetupPanel.tsx` and `Project.tsx` for the display. Client tests with `npm test`.
- **Cost model**: one session per unit; its input is the unit's map plus the slices and files it reads. Estimate `20,000 + bytes / 2` tokens (RG-196-3) is a first guess to calibrate on Anvil (AC-12): about 20 code units and 3 to 4 docs units, mostly under 300 KB, so a first run of the order of 3 to 6 million tokens across 25 sessions; a unit that is one crate (`crates/memory`: map 2k tokens, a few dozen files) costs a fraction of that. The caps bound it: 60 units, 3 live, 70 items a session, the session time and budget limits. The pilot sees the total before the run (RG-196-19).
- **Pilot-validation load**: 1,000 pending items is the ceiling; at an expected 150 to 400 items for Anvil, grouped by unit and kind, review is by group, not by item.
- **Contract** (`docs/contract/ST-196.md`, add-only): error ids above, the three read actions, the `scope` input of `agents.setup.start`, the `scope` field of `agents.setup.show` rows and of `agents/setup/<key>`, the `decision` kind, the `evidence` and `symbols` candidate fields, the new drop reasons. No frozen Rust type changes.
- **Law**: no `laws/setup.law` in this story: the law format and `anvil law` toolchain arrive with ST-192 (`laws/agents.law`), and none is on `main`. T-11 adds INV-01 (every stored setup item has at least one existing anchor) and INV-02 (coverage counts only active anchored files) once ST-192 has landed.

## Plan

Three PRs, in this order. **TF** = tests first: the story session writes the skeleton and red tests; a fresh Haiku coder makes them green without touching a test (`docs/decisions/tests-first-coder.md`). Dependency: land after ST-192 if possible (RG-196-7 then edits the setup card, whose digest change asks the pilot to accept it again); otherwise edit `setup::ALLOWED`, and ST-192's rebase moves the six names into the card.

PR 1, the engine:

- **T-1 Units and coverage, pure (TF)**: `setup_units.rs` with `readable`, `units`, `estimate`, `coverage`, `todo!()` bodies. Rules RG-196-1, 2, 3 (estimate), 15. Files: crates/agents/src/setup_units.rs, crates/agents/src/lib.rs. Reuse: `setup::key` style, tests of `slug`. Tests: literal file lists (a 700 KB crate splits, a 200 KB one does not, `dist` and `.lock` excluded, every file in exactly one unit), coverage on a table incl. a superseded item and an anchored non-readable file (wrong case: count a file twice).
- **T-2 Setup rules (TF)**: `scope` in `key` (literal hex, empty scope unchanged), kind `decision`, `evidence`, `symbols`, drops `epics_not_here`, `evidence_missing`, `duplicate`, the prompt text with scope. Rules RG-196-4 (key), 6, 11, 12. Files: crates/agents/src/setup.rs, crates/agents/src/refusal.rs. Reuse: `parse`, `Dropped`, `KINDS`, the prompt test pattern (fixed frame, only allowed actions named).
- **T-3 History and git reads (TF)**: pure `history_rows` over a `git log` fixture text, ranking, reverts, fix chains; the git runner. Rule RG-196-14. Files: crates/agents/src/setup_units.rs, crates/sources/src/git.rs. Reuse: `anvil_sources::git`. Look first for an existing log/`cat-file` helper there. Also: the anchored-files read for coverage (memory ops; look first, add only if absent).
- **T-4 Submit checks and caps**: wiring checks of files, symbols, evidence; `repo_unregistered`, `setup_parallel_full`, `scope_invalid`, `REPO_PENDING_MAX`. Rules RG-196-4, 5, 8, 9, 10, 13, 17. Files: crates/cli/src/wiring/agents_setup.rs, crates/cli/src/wiring/agents_setup_tests.rs, crates/cli/src/wiring/code.rs (expose the file list and project it already builds). Reuse: `setup_submit`, `project_keys`, `check_cap` pattern, `with_declared`, fixtures of `agents_setup_tests`. Wrong case to try: skip the existence check, a test with a made-up path must fail.
- **T-5 Plan, history, coverage actions (TF)**: three descriptors and handlers; conformance over surfaces. Rules RG-196-3, 14, 15, 16. Files: crates/cli/src/wiring/agents_setup.rs, crates/cli/src/wiring/agents.rs. Reuse: `descriptors`, `setup_show` row building, the `call.rs` catalogue walk.

PR 2, the session surface:

- **T-6 Card and prompt wiring**: the six actions into the setup card (or `ALLOWED`), the prompt of a scoped session, the launch of a scoped setup (`setup_start` takes `scope`). Rules RG-196-6, 7. Files: crates/agents/src/setup.rs, crates/cli/src/wiring/agents_setup.rs; ST-192's `card.rs` if landed. Reuse: `only_the_five_actions_are_allowed` becomes eleven, its negative cases stay (`setup_forbidden`); `agents_setup_live.rs` pattern.
- **T-7 Contract and glossary**: `docs/contract/ST-196.md`, `docs/glossary.md` rows (unit, anchor, coverage, evidence), `crates/cli/tests/pilot_only` unchanged (no pilot-only action). Files: docs/contract/ST-196.md, docs/glossary.md.

PR 3, the interface and checks:

- **T-8 Client helpers (Gen, TF)**: `setupCoverage.ts` and `setup.ts` changes (`sym:` links, refusal without name, `groups` by unit then kind, run-all queue with retry on `setup_parallel_full`). Rules RG-196-13 (UI half), 18, 19. Files: crates/web/ui/src/setup.ts, crates/web/ui/src/setupCoverage.ts and tests. Reuse: `nodeInput`, `groups`, `startPlan`, `validate`.
- **T-9 Screens (Gen)**: coverage bars, plan table with estimate and confirmation, group controls. Rules RG-196-19, 20. Files: crates/web/ui/src/screens/SetupPanel.tsx, crates/web/ui/src/screens/Project.tsx. Reuse: the panel's polling of `agents.setup.show`.
- **T-10 Live test**: the ignored scoped-session test. Rule RG-196-21. Files: crates/cli/tests/agents_setup_scoped_live.rs. Reuse: `agents_setup_live.rs`.
- **T-11 Calibration and law**: AC-12 run on Anvil reported in the PR body, the estimate constant adjusted if off by more than 2x; the law file once ST-192 has landed. Files: laws/setup.law (conditional), crates/agents/src/setup_units.rs (constant).

Checks before each push: `cargo fmt --check`, `cargo clippy -p <crate> --all-targets --all-features -- -D warnings`, `cargo test -p <crate> --all-features` for `anvil-agents`, `anvil-sources`, `anvil` (and `anvil-memory` if touched), `npm test` in `crates/web/ui`, `anvil diff summarize` before the push. `make graph` not needed (no `Cargo.toml` change). Mutation suspended (sprint v4.1).

## Tool report (for the pilot)

- `anvil code map`: useful to size units (whole repository 233 KB; per prefix 2k to a few k tokens); no per-file byte size or tracked-file listing, so units are computed from the file walk, not from it.
- `anvil code symbol|slice|impact`: right granularity for a session; they exist as actions already, so only the card changes.
- `anvil kg search --project Anvil`: confirms the gap (2 items for `setup`, 2 for `decision`; the 26 decision documents are in no node). Read-only, nothing written.

## Open questions for the pilot

- **Q-1** Old `.ctdd/stories` (172 directories, French, history): ingest them? Recommendation: no by default (`off` unit); ingest on demand per story, since the useful ones are already summarised in `docs/decisions` and the story sheets are long. Cost of all of them would be about as high as the code.
- **Q-2** Must a `trap` carry evidence (a commit)? Recommendation: no, keep it optional and show "unverified" (RG-196-10): a trap read in code is valid; forcing a commit would push the agent to invent history.
- **Q-3** Parallel limit 3 per project. Recommendation: 3 (matches today's session cap spirit, leaves quota for stories); it is a constant, raise it when a run on Anvil shows headroom.
- **Q-4** Coverage unit of measure: files, not symbols. Recommendation: files (an item on a symbol also covers its file); symbol coverage is a later refinement.
- **Q-5** `decision` items cite documents; when a document is later edited the item goes stale. Recommendation: accept in v1 (the evidence path shows where to re-read); a re-setup of the docs unit supersedes through the pilot's validation.
- **Q-6** Order with ST-192: this story edits the setup card. Recommendation: merge ST-192 first, so the card is edited once and the pilot accepts the new digest once.
- **Q-7** A setup run is token-heavy (estimate 3 to 6 million tokens on Anvil, to calibrate). Recommendation: run docs units first (cheap, high value, 26 decisions), then code units by uncovered bytes, with the total shown before every run; no automatic re-run.
