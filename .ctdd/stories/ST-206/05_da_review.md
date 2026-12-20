# Devil's advocate — ST-206: B.1 Facts and evidence (plan v1)

Read: `01_story.md`, `02_specs.md` (RG-ST206-1..46), `03_archi.md`, `04_plan.md`, `state.json`, `zones.toml`; framing `decision-diff/03-requirements.md`, `04-architecture.md`, `05-breakdown.md`, `06-da-review.md`; `cross-review-abc.md` XR-17; `contracts.md`; `execution.md`; `AGENTS.md`; code on `origin/main` `c94c4998` (`crates/diff/src/{checkout,repo,radius,bounds}.rs`, `crates/core/src/{value,write}.rs`, `crates/cli/src/{serve/gate.rs,mcp/call.rs,wiring/diff.rs,modules.rs}`); `origin/story/st-199-line-map:docs/contract/ST-199.md`; `origin/story/st-200-f476-fixture:crates/diff/tests/fixtures/f476/expected.json`. #499 and #500 are still OPEN (`gh pr view`).

Experiments: git 2.56.1, `GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1`, scratch repos under the session scratchpad; `canon` = ST-199's command verbatim (with `repo::git`'s `-c core.fsmonitor=false`). Scripts `x2.sh`..`x6.sh` in the scratchpad.

## Verdict

**No-go as written: 2 blockers, 10 majors.** The reads PR (PR 1) is close: it becomes **go with amendments** once O-5, O-6, O-7 and O-8 are settled. PR 2 and T-1 must not start before O-1 and O-2 are resolved: O-1 has a deadline (#500's merge freezes `CANON`).

## Objections

### O-1 [BLOCKER] `CANON` has more holes than `renameLimit`; P-6 is too narrow, and `CANON` freezes when #500 merges
- **Source**: RG-ST206-15, 20, 23; RB-B6 ("neutralises local configuration; a binary file is one block"); ST-199 contract "Amendment rule: frozen after merge"; caller duty 5 (S-A1: "no file disappears from the zone checks").
- **Tasks**: T-8 (hostile tests), P-6, and A's S-A1, which uses the same command.
- **Evidence** (measured with `canon`, unless noted):
  | Setting, in the repository or in its content | Effect under `CANON` | Neutraliser checked |
  |---|---|---|
  | **Committed** `.gitmodules` with `submodule.sm.ignore = all` (PR content) | the `sm` section **disappears**: only `.gitmodules` and `m.txt` stay | `--ignore-submodules=none`: section back |
  | `diff.ignoreSubmodules=all` in `.git/config` | submodule section disappears | same |
  | `diff.submodule=diff` | `error: cannot run`, `fatal: external diff died`: exit ≠ 0, so segmentation `failed` (repository-controlled DoS) | `-c diff.submodule=short` |
  | `diff.submodule=log` | `Submodule sm a..b:` / `  > t` lines with no `diff --git` header | same |
  | `core.bigFileThreshold=1` | every text file becomes `Binary files … differ`: 0 fragments | `-c core.bigFileThreshold=<max>` |
  | `core.attributesFile` naming a file with `* -diff` | `m.txt` binary | not neutralised by `--attr-source`. RG-23 lists `core.attributesFile` among the "same bytes" settings: **false** |
  | Uncommitted or checked-out-branch `.gitattributes` `* -diff` | segmentation depends on what the clone has checked out, not on `(base, head)` | `--attr-source=<empty tree>` neutralises it (git ≥ 2.40); `info/attributes` is not neutralised |
  | `diff.orderFile` | order `q, m, a` instead of `a, m, q` | the plan's sort, or `-O/dev/null` |
  | `diff.renameLimit=1`, 3 **inexact** renames | 0 renames, warning on stderr, exit 0 | `-c diff.renameLimit=1000` (3 renames back). With **exact** renames the limit has no effect (x4): RG-23's "git skips exact rename detection" is wrong, and a test built on F-476's "two renamed files" would pass without the pin (a hollow test) |
  | Partial clone (`--filter=blob:none`) | `git diff` lazily fetches missing blobs from the remote (x6: `in-pack` 5 → 6) | `--no-lazy-fetch` (git ≥ 2.44): `fatal: could not fetch … from promisor remote` |
- **Why it blocks**: a PR's own `.gitmodules` can hide a submodule bump from B's segmentation, so the reviewer never sees it, and from A's zone checks once S-A1 adopts `CANON` (the pilot's condition: "no file disappears"). Every row is a contract amendment A × B after #500 merges. The comparison key holds neither the git version nor these settings, so one key can carry different bytes on two clones or after a git upgrade. `report_engine` pins those bytes to a fixture written under git 2.56.
- **Change requested**: one batch `CANON` amendment **before #500 merges**, replacing P-6. It covers submodules, `core.bigFileThreshold`, lazy fetch, order, `renameLimit` and the worktree attribute source, states the minimum git version and records `git --version` in the comparison or key policy. One hostile test per row in T-8, the rename one with inexact renames. Tell A (S-A1) the same day.

### O-2 [BLOCKER] `comparison-f476.json` cannot be written by hand faithfully, and the "neither side bent" rule turns that into a certain late stop
- **Source**: RG-44, RG-45, AC-11; plan T-1 ("hand-written", "change to a fixture after C started = contract amendment"), T-9 / T-15 `report_engine` byte for byte.
- **Description**: to be byte-exact, the shared comparison must predict every output of six analyzers that do not exist yet:
  - observation `text` ("a deterministic English sentence", RG-31): no literal anywhere;
  - `impact` callers and tests for every changed Rust symbol: computed over the whole head tree (`radius.rs` indexes every `.rs` of the snapshot). T-1 measures only symbol ids and structural ids, not impact sets;
  - `tests` output for the `conformance.rs` 353–360 hunk;
  - analyzer `limits`;
  - 8 content hashes (RG-19's length-prefixed preimage);
  - the form of the symbol id: per-file `extract_rust` (RG-22) or crate-qualified `Project` id (radius).

  RG-32 is also ambiguous ("one observation per file section", then conditions), so whether a plain file yields an observation is not decidable. When PR 3 meets the fixture, one side must move. The plan forbids bending either, and a fixture change after C starts is a contract amendment. So AC-11 guarantees a mandatory stop at the end of the critical path.
- **Also**: "byte for byte" is undefined, because hand-written JSON is not canonical (`anvil_core::encode` emits no whitespace). T-1's red test "with an empty fixtures dir" passes vacuously unless it asserts the file list.
- **Change requested**: say which parts of each fixture are normative before C starts (shape, ids, counts, ranges, statuses). Either specify every other literal (texts, hash preimages, symbol id form, impact sets measured by a quoted command), or have PR 3 regenerate the non-normative parts with a reviewed diff. Define the comparison as `encode(decode(file))`. Make T-1's test assert the expected file names.

### O-3 [MAJOR] Report and Decision shapes deviate from the frozen report contract v1 beyond what P-5 lists
- **Source**: `04-architecture.md` "Report contract (v1)" (contracts.md row: *defined*); RB-R1; RG-26, RG-29, RG-41, RG-42; P-5 "all add-only or a move".
- **Description**:
  1. RG-26 moves `requested_ref` out of `Comparison.base` and says it "stays in the report". RG-42's `Report` has no `base`, `head`, `segmentation`, `contract` or analyzer pins, so `requested_ref` is lost and RB-R1 is not met.
  2. `Report.withdrawn` (not optional in v1) is absent from RG-42, and P-5 does not mention it.
  3. RG-41's deterministic decision omits fields v1 requires: `before`, `rationale`, `alternatives`, `risks`, `questions`, `symbols`, `guarantees`, `impact`. P-5 makes only `evidence_revision`, `review_revision` and `review.*` optional.
  4. Removing a field ("a move") is breaking, not add-only, so the `docs/contract/ST-206.md` header "add-only" is wrong.
  5. `ex5a`/`ex5b` (`stale`, `withdrawn`, `outstanding_rejection`) and `ex3` (`interpretation`) need B.2 and B.3 shapes in `model.rs` (T-7, sized M), whose round-trip test covers all six fixtures.
  6. Limit entries are `{code, text}` in P-5 but `{analyzer, code, text}` in RG-28's example.
- **Change requested**: P-5 lists every deviation, flags each as breaking or additive, and adds the RB-R1 pins to `Report`. T-7 says which fixture types are B.1's and which are opaque.

### O-4 [MAJOR] The plan's interfaces cannot carry non-UTF-8 diffs, and the specs contradict each other on what happens
- **Source**: RG-21 (a non-UTF-8 path gives one block `unreadable: not_utf8`), RB-R4 (one unreadable file degrades only its blocks), RG-15 (non-UTF-8 output makes segmentation `failed`), archi "the parser works on bytes".
- **Tasks**: T-8.
- **Description**: `canon_diff -> Result<String, SegError>`, `segment(diff: &str, …)` and `LineMap::parse(&str)` cannot hold the bytes the plan promises to hash raw. T-8's wrong case ("decode a non-UTF-8 diff lossily before hashing") cannot be written against these signatures. One Latin-1 line in any file of a PR would fail the whole comparison (RG-15), against RG-21 and RB-R4.
- **Change requested**: settle bytes versus `str` at the interface, and say what `LineMap` receives when the text is not UTF-8. Then add a T-8 test: one Latin-1 file plus one normal file gives `partial`, or degrades only its own block.

### O-5 [MAJOR] The declared-repository rule is enforced on the serve route only; RB-X5 makes it unconditional
- **Source**: RB-X5 ("the `repo` must be a declared repository"); RG-12 / Q6 ("answered without the pilot"); `execution.md` §2 stop 1 (authorization).
- **Evidence**: `mcp/call.rs` runs every tool as `Principal::Agent { session: crate::call::caller() }`. An unproven caller gets `card_of_caller = None` and sees the full tool list (l.65–90). `needs_declared_repo` is called only in `serve/gate.rs` l.469. So any local MCP client without a session can call `repo.file` with `repo` set to any git repository on the machine: private clones and other projects. Separately, `repo::root` runs `rev-parse --show-toplevel` from `repo`. A declared directory that is not itself a repository top level climbs to an enclosing repository (for example a dotfiles repository at `~`), outside what was declared.
- **Change requested**: put this to the pilot as its own point (authorization: stop 1). Either check the declared repository wherever the action runs, or record the exception in the contract. Require `root(repo)` to equal the canonical `repo`.

### O-6 [MAJOR] Reads go to the network in partial clones
- **Source**: RG-4, RG-8 (`requires_network` empty), RG-42 ("never fetches").
- **Evidence** (x6): in a `--filter=blob:none` clone, `git cat-file -s <base>:a.txt` fetched the blob from the remote (`in-pack` 4 → 5). `repo::git` removes `GIT_*` and disables global config, so credential helpers are off; over HTTPS git may then prompt on the terminal and the serve process hangs.
- **Tasks**: T-2 (`entry_at`, `read_at`, `list_files`), T-11 (`read_tree_capped`), `has_commit`, `merge-base`.
- **Change requested**: no lazy fetch in any B.1 git call (the `--no-lazy-fetch` option or `GIT_NO_LAZY_FETCH=1`), with a test on a partial clone. A missing object becomes a refusal or `unreadable`. State the minimum git version in the contract.

### O-7 [MAJOR] T-3's brief contradicts RG-2, RG-6 and RB-X5
- **Source**: RB-X5 (images `png`, `svg`, `jpg`); RG-6 (`png`, `jpg`, `jpeg`, `svg`, by extension only; `pic.gif` → `not_text`); RG-2 (trailing `/`, empty, `.` and `..` components refused; a leading `:` is a valid shape).
- **Description**: T-3 says "classify (png/jpg/jpeg/gif/webp by extension then magic)" and "valid_path (4096 bytes, no `..`, no leading `/` or `:`, no NUL)". The brief drops `svg`, adds `gif` and `webp` plus a magic-byte check, and leaves out RG-2's trailing-`/` rule. RG-9 needs that rule, because `under: "dir/"` must give `path_absent`. Under tests-first, the red tests follow the brief, so the contract drifts silently. RG-6 also gives `svg` back as bytes; the contract should say C renders it only as an image, never inline, given C's CSP.
- **Change requested**: align T-3's brief with RG-2 and RG-6, or raise the difference as part of P-3 or P-4.

### O-8 [MAJOR] PR 1's early start goes against the execution graph, and no pilot point covers it
- **Source**: `execution.md` §1, row B.1 "Start after: plan; K0.1, K0.2" ("the orchestrator reads only this table").
- **Description**: the plan says "PR 1 starts now, needs neither #499 nor #500". That is a graph change. It is not among P-1..P-9, and P-8 is only the split.
- **Change requested**: add a pilot point (start of PR 1 before K0) or follow the graph.

### O-9 [MAJOR] Coverage gaps against the rows the framing gives B.1
- **Source**: `05-breakdown.md` B.1: RB-R1–R7, R9, RB-B*, RB-E*, RB-D3–D4, RB-G*, RB-X1, RB-X5, RB-M2 (deterministic part).
- **Traceability check** (RB row → RG → task):
  | Row | RG | Task |
  |---|---|---|
  | R1 | 29, 42 | T-9, T-15; partial: O-3 |
  | R2, R3, R4 | 28, 20 | T-9 |
  | R5 | 29, 42 | T-15 |
  | **R6** | **none** | **none** |
  | R7 | 41 | T-15 |
  | R9 | 25, 27, 40 | T-9, T-14 |
  | B1 | 16, 19 | T-8 |
  | B2 | 22 | T-8 |
  | B3, B5 | 40 | T-14 |
  | B4 | 39 | T-14 |
  | B6 | 15, 23 | T-8; O-1 |
  | B7 | 40 | T-14 |
  | E1, E2 | 36, 37 | T-13 |
  | E3 | 10 | T-5 |
  | **E4** | **none** | **none** |
  | E5, E6 | 36, 38 | T-13 |
  | D3, D4 | 41 | T-14 |
  | **G1** | 35 defers it ("no guarantee results") | **none** |
  | G2 | 33 | T-11 |
  | G3 | 34 | T-12 |
  | X1 | 10, 11 | T-5 |
  | X5 | 1–9 | T-2..T-4 |
  | M2 | 23, 40 | T-8, T-14 |
- **Description**:
  - RB-R6 (late result kept as superseded) is in neither the specs nor the out-of-scope list. It needs B.2's report store: say so.
  - RB-E4 ("the raw PR diff stay[s] reachable from any decision") has no action. `canon_diff` text is "not stored", and the epic exit requires navigation decision → raw diff → residuals.
  - RB-G1: deterministic decisions carry no `guarantees`, not even `none`. This is deferred without a pilot point.
- **Change requested**: declare R6 and G1 out of B.1 with the pilot (stop 3: a scope change), or add tasks. Give RB-E4 a carrier, for example `diff.report` returning the canonical diff, or a contract note that C uses `repo.file` at both revisions.

### O-10 [MAJOR] No budget on fragments or on the size of the comparison
- **Source**: Budgets table (archi); RG-27 (body stored in one field); RG-42 (returned to C).
- **Description**: the only cap is 300 sections. 300 reformatted files of 3 000 lines each give about 1.8 M fragments: hundreds of MB of canonical JSON, stored as one store field, returned in one response and held several times as `Value` trees. `repo.files` has no count cap either (a monorepo with `under: ""`).
- **Change requested**: add caps on fragment count and comparison bytes, each with a status or refusal and boundary tests (like 300/301), and a cap on `repo.files` length.

### O-11 [MAJOR] Which base `diff.excerpt` should read for the old side is ambiguous, and the wrong choice shows wrong lines
- **Source**: RG-10 ("the caller passes the base oid as `ref` for `old`"), RG-38 (the old side reads at the **resolved** base), RG-29 (requested and resolved differ when `main` moved).
- **Description**: C has `Pr.base_oid`, the requested base. Fragment line numbers are relative to the resolved merge base. If C passes the requested oid, the excerpt shows other lines with no error.
- **Change requested**: the contract and RG-10 name `comparison.base.resolved` for `old`, with a test where requested ≠ resolved.

### O-12 [MAJOR] PR 3 is too big to review in one piece
- **Source**: AGENTS.md ("A PR too complex to review is split"); plan "PR 3 about 1500–2000 lines, XL".
- **Description**: one PR holds a Full `evidence.rs`, a Full `checkout.rs` (`read_tree_capped`), a Full line in `lib.rs`, six analyzers, `mechanical`, `account` and the `diff.report` action. The split rule only triggers at "twice L", after the code exists.
- **Change requested**: split now. PR 3a: analyzers with `read_tree_capped`. PR 3b: `evidence.rs`, `mechanical`, `account`, `diff.report`. P-1 and P-9 apply to 3b only.

### O-13 [MINOR] Write-if-absent is not atomic, and stored comparisons are never recomputed
- **Evidence**: `Change` has `Field` and `Delete` only (`core/src/write.rs`), and `store()` is read-then-apply. Two concurrent `diff.report` calls (hook and UI) both see the record absent; the conflict is never detected and the last stamp wins.
- **Also**:
  - nothing forces an analyzer version bump when an analyzer's behaviour changes, so an old comparison is reused forever;
  - verification through non-git ports puts state from outside the comparison inside it, yet the key is "facts only".
- **Change requested**: say the race is accepted, or add a check after the write. Make "version bump on behaviour change" a review rule. Forbid non-git refs in comparisons.

### O-14 [MINOR] Zones and test locking
- **Evidence**:
  - The new `crates/cli/tests/{repo_reads,diff_excerpt,comparison_store,diff_report}.rs` are covered by no declaration, so they are Full by omission.
  - The +1 gate test goes inside `serve/gate.rs`, a Full source file the coder also edits. Neither `verify_task_bounds` nor `git diff --name-only` can protect that test.
  - PR 1 adds `pub mod reads;` to `lib.rs` (Full), and PR 1's stop list does not name it.
  - `radius.rs` is Std (ST-119 `zones.toml`), so R-4 does not hold.
- **Change requested**: declare the CLI test files, put the gate test in its own file, and list `lib.rs` in PR 1's stops.

### O-15 [MINOR] PR 2 may fail clippy on dead code
- **Description**: `store_comparison`, `COMPARISON` and `build` arrive in the `anvil` binary crate with no production caller until PR 3. Under `-D warnings`, `dead_code` fails.
- **Change requested**: give them a caller in PR 2, or move them to PR 3.

### O-16 [MINOR] The sort key that neutralises `orderFile` is not specified
- **Evidence**: (x2) with rename detection, git lists `z.txt → a.txt` first, by its **new** path. RG-24 says "blocks in diff order"; the archi says "sort bytewise by path".
- **Change requested**: sort on the block's `path` (the new path; the old path for a deletion). Test it with a rename whose old and new paths sort on opposite sides of another file.

### O-17 [MINOR] The `rev` character set admits `stash`, `refs/stash`, `HEAD` and `FETCH_HEAD`
- **Description**: these are commits, so they are allowed, but `stash` carries uncommitted working-tree content, and `HEAD` depends on the clone's checkout.
- **Change requested**: accept a 40-hex id or a name under `refs/heads/`, `refs/remotes/` or `refs/tags/` only, or note the exposure in the contract.

### O-18 [MINOR] Which P-points are true stops
- **Description**:
  - P-1, P-2, P-3, P-5, P-6 and P-9 change a `contracts.md` row or ST-199's contract: stop 3.
  - P-4 is covered by stop 1 anyway (`docs/contract/`).
  - P-7 narrows RB-B4 within its own "in doubt, unexplained" and needs no stop.
  - P-8 belongs to plan validation, not to a stop.
  - Missing: points for O-5 (authorization) and O-8 (graph).
  - Nothing is smuggled as add-only except the items in O-3.

### O-19 [MINOR] Fragment ids are ambiguous when a path contains `#` or `:`
- **Description**: for example `a#1.rs#1:old:3`. RB-L3's fragment-set requests will parse these ids.
- **Change requested**: parse from the right, and test a path containing `#` and `:`.

### O-20 [MINOR] AC-4 depends on the host repository's history
- **Description**: the test reads `3d25983b` from the project clone, so it fails in a shallow clone. `ab04` already has `h1.patch` and `h2.patch`.
- **Change requested**: build the #478 case from `ab04`.

### O-21 [MINOR] T-15 edits `inputs.cases.ts`, contrary to RG-43
- **Description**: RG-43 says "B.1 adds none by hand"; the specs replaced AC-12's ledger with a schema test.
- **Change requested**: pick one.

### O-22 [MINOR] Coder models
- **Description**: T-2 is the hostile-input core in a Full file and is assigned to Haiku, with the note "Sonnet-level care not required", while mutation testing is suspended. The tests carry the contract, but the wrong-case discipline depends on the coder.
- **Change requested**: Sonnet for T-2, as for T-8, T-9 and T-13. T-8 in two coder rounds is realistic only once O-4's interface is fixed.

### O-23 [MINOR] "At most four wiring lines in `wiring/diff.rs`" does not hold
- **Description**: extending `revalidate` (decode, recompute `sha256`) is logic.
- **Change requested**: move that check into `diff_read.rs`, or drop the cap.

## Axes with no fault found

- **Fragment counts**: derivable. F-476 `hunk_headers` give 6, 2, 2, 2, 2, 12, 4, 9: 39 fragments, 22 old and 17 new, matching AC-1 and RG-16/17. The ST-04 spec heading is at l.199 and item 5 at l.205, matching RG-33 and AC-3.
- **Reads, hostile configuration** (x4): with `core.fsmonitor`, `filter.x.{smudge,clean,process}`, `diff.y.{textconv,command}`, `diff.external` and `core.hooksPath` all pointing to a marker script, `ls-tree --literal-pathspecs`, `cat-file blob`, `rev-parse`, `merge-base` and `canon` started nothing. `cat-file blob` returns the committed bytes, CRLF kept. RG-14 holds.
- **Path and rev injection** (x1): `--literal-pathspecs ls-tree --full-tree` gives nothing for `:/AGENTS.md`. `crates/` lists children (caught by the byte-equal check). `../x` is a fatal error, which must map to `path_absent` (`valid_path` catches it first). `main..main^{commit}` fails `--verify`. Arguments after `--` and `--end-of-options` are safe. NUL is refused by `valid_path` before `Command` sees it.
- **Encoding**: `bytes` as padded base64 is sound (no `Value` bytes variant, RFC 4648 vectors planned). A cap of 1 MiB for text and images is reasonable.
- **Determinism, other cases**: CRLF stays in the line, binary is one block, an empty commit gives zero blocks, and a merge commit as head goes through the merge base.
- **Per-symbol impact**: feasible without a new `radius.rs` function. `Project::impact(&[id])` already takes a list; build the project once, then call it per symbol.
- **Order of PRs 1 → 2 → 3**: sound, apart from O-8 and O-12.

---

## Disposition (plan v2)

All 23 objections accepted; none rejected (each was checked against the DA's quoted evidence and the code paths it cites; none was found wrong). Where I narrowed a requested change it is said. Rule ids are `RG-ST206-n` in `02_specs.md`; tasks are in `04_plan.md`; pilot points in the table at the end of `02_specs.md`.

| Obj. | Verdict | Folded in |
|---|---|---|
| O-1 | Accepted, then **settled by Amendment A1** (see "A1 fold" below). B.1 cannot freeze `CANON` (ST-199 owns it); the requirement became A1: 13 holes, `canon-2`, minimum git 2.45.0, `CANON_ARGS` Rust const compared with the contract text, one real hostile test per row. (v2 text: ten rows, git 2.44, `#[ignore]` placeholders, P-6 widened: superseded.) RG-23's false claims (`core.attributesFile`, exact renames) corrected. | RG-47, RG-23, RG-15; T-8; P-6; archi "Determinism", "Dependency"; AC-13; story open questions |
| O-2 | Accepted. Normative vs informative parts declared before C starts; "byte for byte" = `encode(decode(file))`; informative parts regenerated by the engine at PR 3b with C notified; T-1's test asserts the exact file list; RG-32 ambiguity fixed. | RG-44, RG-45, RG-32; T-1, T-15; plan "Fixtures for C"; AC-11; risk R-7 |
| O-3 | Accepted. Field-by-field table against the v1 report contract; `Report.withdrawn`, `base`/`head`/`segmentation`/`contract` pins (requested ref per RB-R1) restored; deterministic decisions carry every v1 field; each breaking move (`requested_ref`) or loosening flagged; limit entries unified to `{analyzer, code, text}`; typed vs opaque types in T-7. | RG-41, RG-42 (table), RG-26, RG-29; T-7, T-14; P-5; contract header no longer "add-only" |
| O-4 | Accepted. `Vec<u8>`/`&[u8]` interfaces; `LineMap::parse` receives the lossy text (only content lines can differ; a `not_utf8` block is never carried); a non-UTF-8 content line never fails the comparison; test: Latin-1 file plus normal file. | RG-48, RG-15, RG-21; T-8; AC-14 |
| O-5 | Accepted. New pilot point P-10: the declared-repository check on every caller path, plus `root(repo)` equals the canonical `repo`; recommendation yes (RB-X5 unconditional); authorization = mandatory stop 1 before PR 1's skeleton; T-4 starts with a read-only trace to one choke point. | RG-12; T-4; P-10; PR 1 stops |
| O-6 | Accepted. `--no-lazy-fetch` plus env on every B.1 git call, `object_not_local` refusal, `git_unsupported` below 2.44, partial-clone tests for reads and diff; no network declared. | RG-49, RG-1, RG-46; T-2, T-8 row 10 |
| O-7 | Accepted. T-3's brief aligned with RG-2 (trailing `/`, empty/`.`/`..`, leading `:` valid) and RG-6 (`png jpg jpeg svg` by extension only, no `gif`/`webp`/magic); `svg` rendered as an image only, in the contract. | T-3; RG-6; P-3 |
| O-8 | Accepted. New P-11: PR 1 before K0.1/K0.2, recommended for PR 1 only (needs neither `LineMap` nor F-476, scratch repos); PR 2 waits. Stop 5 (graph). | P-11; plan stops; archi "Dependency" |
| O-9 | Accepted. RB-R6: rule RG-51 (comparisons immutable and kept, B.1 marks nothing superseded; the two values B.2 needs) and a test in T-17. RB-E4: rule RG-52 (carrier = comparison plus two `diff.excerpt` calls, test in T-15). RB-G1 deferral is pilot point P-12 (`guarantees: []`). | RG-51, RG-52, RG-41; T-15, T-17; P-12 |
| O-10 | Accepted. `MAX_LIST = 20_000` (`list_too_large`), `MAX_FRAGMENTS = 20_000` (`too_many_fragments`, counted from hunk headers before building), `MAX_COMPARISON_BYTES = 8_388_608` (`comparison_too_large`); boundary tests; the numbers are proposals listed in P-5. | RG-50, RG-9, RG-28, RG-46; T-2, T-8, T-9 |
| O-11 | Accepted. `old` reads `comparison.base.resolved`, never `requested_oid`; worked example where the wrong one shows wrong lines; test with requested != resolved. | RG-10; T-5 |
| O-12 | Accepted. PR 3 split now: 3a (capped trees, analyzers: T-11, T-12, T-16) and 3b (evidence, mechanical, account, store, `diff.report`: T-13, T-14, T-17, T-15); merge order 1, 2, 3a, 3b; state `pr` fields 1, 2, 3, 4 (whole numbers). P-1, P-9, P-12 apply to 3b. | plan; state.json; story table |
| O-13 | Accepted. Post-write check detects the concurrent-write race (the store has no compare-and-set); version bump on analyzer behaviour change is a review rule; no non-git Ref in a comparison. | RG-27, RG-25; T-17 |
| O-14 | Accepted. CLI test files declared Gen; gate tests in `crates/cli/tests/gate_repo_reads.rs`; `lib.rs` named in PR 1's stops; `radius.rs` verified Std (ST-119), so R-4 withdrawn. | zones.toml; plan; archi zone table |
| O-15 | Accepted. Store, `COMPARISON`, `revalidate` extension move to PR 3b (T-17) next to their caller; PR 2 is library code only. | T-9, T-17; plan "Dead code" |
| O-16 | Accepted. Sort key = block path (new path; old for a deletion), bytewise, before numbering occurrences; test with a rename across another file under `diff.orderFile`. | RG-24; T-8 |
| O-17 | Accepted. `rev` is a 40-hex id or a full `refs/{heads,remotes,tags}/` name; bare names, `HEAD`, `FETCH_HEAD`, `stash`, `refs/stash`, reflog forms refused. This also changes the v1 example (`main` is now `invalid_rev`). | RG-1; T-2 |
| O-18 | Accepted. Stops per point in the P table: P-1, 2, 3, 4, 5, 6, 9, 12 stop 3; P-10 stop 1; P-11 stop 5; P-7 and P-8 not stops. | specs P table; plan sign-off summary |
| O-19 | Accepted. Fragment ids parsed from the right, tests with `#` and `:` in paths. | RG-53; T-7; AC-14 |
| O-20 | Accepted. AC-4 built from `ab04`'s `h1.patch` and `h2.patch`, not from `3d25983b` in the host clone. | story AC-4; T-8 (7) |
| O-21 | Accepted. B.1 does not edit `inputs.cases.ts` (RG-43 stands; AC-12 is a schema test); removed from T-15 and `zones.toml`. | RG-43; T-15; AC-12 |
| O-22 | Accepted. Sonnet for T-2, T-8, T-9, T-11, T-13, T-17 (Full file or hostile core); T-8's two rounds are realistic now that the byte interface is fixed. | plan roles |
| O-23 | Accepted. The `revalidate` extension moves to `diff_read.rs`; the "four wiring lines" cap is dropped for "wiring lines only". | plan cross-PR rules; archi |

Not folded as asked, with the reason: none. One judgement call, flagged for the pilot in P-5: the numeric caps of RG-50 and the neutralisers' exact values in RG-47 (`core.attributesFile=/dev/null`, the `bigFileThreshold` value) are my proposals, to be verified by the author of the ST-199 amendment against the DA's scripts `x2`..`x6`; I did not re-run those experiments.

## A1 fold (plan v3, 2026-12-20)

Amendment A1 of `docs/contract/ST-199.md` (`canon-2`) is signed by the pilot and folded. What changed:

- **RG-23, RG-25, RG-47, RG-49 rewritten; RG-54, RG-55, RG-56 added.** RG-47 holds the signed command by reference and the 13-row table (A1 adds `GIT_ATTR_NOSYSTEM`, replace refs, `core.abbrev` / `--full-index`, `GIT_DIFF_OPTS`, `-O/dev/null`, `--submodule=short`, `bigFileThreshold=2g`, global options before `diff`, to the DA's ten rows), caller duties 6 to 10, and the parity test. Label `canon-2`; reports under `canon-1` are never reused (RG-25). Minimum git **2.45.0** (the pilot's correction of 2.44; `--attr-source` is 2.41.0). RG-54: floor and binary diagnostic. RG-55: `unsafe_attributes` instead of a documented limit for `info/attributes`. RG-56: real git 2.45.0 before B.1 ships. RG-49: partial clones need local objects, no implicit fetch, segmentation `failed` otherwise.
- **Plan**: T-8 grows (13 hostile tests, third coder round, still XL); new **T-18** (PR 1, M) and **T-19** (PR 2, M); PR 1 has 6 tasks, PR 2 has 6, total 19 tasks. The `#[ignore]` placeholders and the old stop on "P-6 before #500 merges" are gone; **P-6 is decided and leaves the pilot list**; PR 2 gains a merge condition (a green real-2.45.0 run).
- **Conflict found, resolved**: A1 duty 7 says the environment holds no `GIT_*` beyond the three; RG-49 (DA O-6) put `GIT_NO_LAZY_FETCH` and `GIT_TERMINAL_PROMPT` on every B.1 git call. For `canon_diff` the environment is exactly the three (the `--no-lazy-fetch` flag covers it); the two extras stay on the read calls only.
- **A1 open points for the pilot**: the real-2.45.0 build needs network access to fetch the tarball and a C toolchain; no system install is planned and any needs the pilot's go. Versions 2.46 to 2.55 stay untested by design.
