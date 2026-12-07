# Devil's Advocate review: ST-52, C-TDD progress and task status

Phase 5 applied by hand as an independent reader (`devil-advocate` skill: 7 axes, severities). Code read to check the claims: `crates/cli/src/serve/{routes,gate}.rs` (pilot route, `window`), `crates/cli/src/wiring/agents_chantier.rs` (`decide`, `transition`, `list_chantiers`, `show_of`), `crates/agents/src/chantier.rs` (`decide`, `builtin`), `crates/agents/src/resource.rs` (copy layout), `crates/cli/src/wiring/arbitre_project.rs`, `crates/web/ui/src/{api,greyed}.ts`, the 25 `.ctdd/stories/*/state.json` files, `crates/cli/tests/agents_chantier.rs` and `agents_chantier_tests.rs`.

## Iteration 1 (plan v1, specs v1): BLOCKED

### [BLOCKING] F-1 : Approve is claimed window-free, but every pilot action needs the presence window
- **Axis**: Coherence, Security. **Source**: story AC-3.2; specs RG-ST52-5; archi decision 3; `gate.rs:206-213` (`go` calls `window(ctx)?` for any pilot-only action; `routes.rs:349-373` `pilot_route` -> `gate::go`). **Tasks**: T-3, T-6.
- **Description**: `agents.chantier.decide` is `pilot_only` (`agents_chantier.rs`, `pilot(...)`), so the only way to run it from the screen is `gate::go`, which refuses with `presence_required` unless the window is open. The specs promise "no presence window" and T-3 asserts it.
- **Proof**: T-3 as written cannot pass; AC-3.2 is false; a screen built to the spec shows an Approve button that always fails for a pilot without a window. Making it window-free would change presence rules (frozen contract), out of a light-cycle story.
- **Fix applied**: AC-3.2, RG-ST52-5 and decision 3 say the window is required (no go, no confirmation); buttons disabled with a message while closed; case 21; new arbitration A-6 (default: keep the window).

### [BLOCKING] F-2 : T-3 end to end "through the binary" cannot call `decide`
- **Axis**: Testability. **Source**: `crates/cli/tests/agents_chantier.rs:1-4` ("pilot-only actions have no surface yet: tested in-process in `agents_chantier_tests.rs`"); `main.rs` refuses `pilot_only` (test at `main.rs:253`). **Tasks**: T-3.
- **Description**: cases 10, 11, 12 (`decide validate|resume`) were planned in `crates/cli/tests/agents_progress.rs` through the binary and the pilot route; the binary has no pilot surface and the HTTP route needs a WebAuthn presence.
- **Proof**: the task is not executable as planned.
- **Fix applied**: T-3 split: binary test for the open `list`; in-process `wiring/agents_progress_tests.rs` for `decide` (pattern of `agents_chantier_tests.rs`); the window rule is left to the existing `serve/tests_go.rs`.

### [MAJOR] F-3 : The `state.json` status mapping contradicts the recorded data
- **Axis**: Edge cases. **Source**: specs RG-ST52-3 ("anything else -> closed"); the 25 repo files use `skipped` (also with a reason in parentheses), `passe_avec_reserves`, `done_pr1`, `done_pr2`; `current_phase` is `"done"` in ST-01 to ST-03 and an integer in one file; keys `7_impl`, `8_review_done_awaiting_pr`. **Tasks**: T-1.
- **Description**: with "anything else -> closed", a finished story with a skipped skeleton or `passe_avec_reserves` shows `current` = that step forever (AC-1.1 wrong, list full of stuck stories); a numeric `current_phase` has no stated handling; a file without `phases` has no rule.
- **Proof**: cases 7, 8 only cover `done`, `to_validate`, pending; real files break the first manual run.
- **Fix applied**: RG-ST52-3 rewritten (pending or missing = not validated; any other text = validated; any `current_phase` type; no `phases` = unreadable; key names as written); AC-1.4; cases 16, 17, 18; T-1.

### [MAJOR] F-4 : The `repo` input is a read of caller-chosen paths, unbounded
- **Axis**: Security. **Source**: specs RG-ST52-1 (open read, `repo` free list); `routes.rs:259-282` (an open read runs for the UI and for agent sessions). **Tasks**: T-2.
- **Description**: no rule on path form, count, symlinks, size. `.ctdd/stories/<dir>/state.json` may be a symlink to any file (parsed; a JSON file elsewhere would leak `tasks` fields in `note`); a huge file or thousands of directories costs a call.
- **Proof**: the spec says nothing, T-2 tests no hostile input.
- **Fix applied**: RG-ST52-1: absolute, no `..`, 20 repos, 200 dirs, regular files only via `symlink_metadata`, 1 MiB, note cut at 200, fixed-field output, `input_invalid` refusal; cases 18, 19, 20; T-2 tests each guard against the code without it; archi decision 8 records the residual (path probing) with a `ponytail:` ceiling. Who may call: open read kept (the UI needs it; an allow-list would couple to the memory module).

### [MAJOR] F-5 : Task lookup of a store story never works as written
- **Axis**: Coherence. **Source**: specs RG-ST52-2 ("else the only story directory if exactly one"); `resource.rs` `copy_path` (`<data>/worktrees/<c>/<session>` is a git copy of the repository); this repository has 25 story directories. **Tasks**: T-2.
- **Description**: the fallback is dead (a copy always holds every story) and a work item not named after the story id lowercased (the worktree named `epic-2-orchestration` here) finds no tasks and shows twice (store row and repo row).
- **Proof**: case 6 passes in a one-directory fixture and fails in life.
- **Fix applied**: fallback removed; naming convention stated (specs, AGENTS.md in T-4); case 22.

### [MINOR] F-6 : `review` field collides with `agents.chantier.show`
- **Source**: specs row shape vs `show_of` (`review` = main review locator). **Fix applied**: row field renamed `waiting`.

### [MINOR] F-7 : Counts computed on the server and again in the screen
- **Axis**: Over-engineering. **Source**: specs row `done,total,blocked`, AC-2.2. **Fix applied**: dropped from the action; `progress.ts` counts (T-5).

### [MINOR] F-8 : Ended work items and finished stories
- **Source**: `Chantier.end` exists (`show_of`); a store story ended `abandoned` shows its phase as running; 25 finished repo stories flood the page. **Fix applied**: row `end`, case 23, collapsed finished group (T-6).

### [MINOR] F-9 : Per-task greenness
- **Source**: plan T-1 (new module unused until T-2 registers it: `dead_code` under `-D warnings`); T-6 and T-7 (dist drift). **Fix applied**: T-1 and T-2 one commit; T-6 and T-7 one commit. Zone note: `wiring/agents.rs` stays `Full` by omission (two registration lines), recorded in archi.

## Axes without a finding
- Completeness of US-1 to US-3 against the plan: nothing left after fixes. Two-source merge (store wins, lowercase): sound given the naming convention. `crates/agents/` untouched: `Chantier::decode`, `decide`, `resume` exist with the claimed behaviour (`chantier.rs:358-383`; `back-` only to earlier phases). `to_validate` and `plan` match `builtin()`. Race on `decide`: reuses the lock of `transition`.

## Iteration 2 (specs v2, plan v2): PASSES WITH RESERVES

Re-checked against the same code: no blocking finding left. Reserve: the presence behaviour relies on existing gate tests (`serve/tests_go.rs`); A-6 awaits Quentin (default (a) holds).
