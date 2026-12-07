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

## PR 3, iteration 1 (specs RG-ST52-9, 10, archi 14 to 18, plan T-8 to T-10): PASSES WITH RESERVES

`devil-advocate` skill invoked; it returned its method only, applied by hand as an independent reader on the PR 3 addendum. Code read to check the claims: `chantier.rs` (`decide`, `Entry`, codec), `wake.rs` (`push_text`, `NOTE_MAX`), `agents_wake.rs` (`reserve_resume`, `push_tick`, `new_push`), `agents_chantier.rs` (`transition`, `write_step`), `agents_pilot.rs` (`write`), `agents_chantier_tests.rs` and `agents_progress_tests.rs` (callers of `write_step` and `decide`). No blocking finding.

### [MAJOR] F-10 : The screen's field state after an answer is unspecified
- **Axis**: Edge cases. **Source**: RG-ST52-10; `store.tsx` `decide` (a refusal such as `phase_transition_refused` re-reads and keeps the panel). **Tasks**: T-10.
- **Description**: nothing says whether the typed note survives a refusal (window closed, someone answered first) or a success; a lost 500-character note on a refusal, or a stale note re-sent on the next plan round, are both possible.
- **Proof**: the specs state the payload and the result lines only.
- **Fix applied**: RG-ST52-10: the note is kept on a refusal, emptied on success, and the field is keyed by story.

### [MAJOR] F-11 : A note must arrive whole, the 500 cap is only checked on the rule
- **Axis**: Edge cases. **Source**: `wake.rs` `push_text` (body cut to `MSG_MAX` minus head and key, silently); case 36. **Tasks**: T-9.
- **Description**: the cap of 500 is argued to be safe against the cut of the pushed body (1000), but no case proves the 500-character note reaches the tool unchanged with a long work item name and phase name.
- **Proof**: case 33 uses a short note; a future change of the wording prefix could cut a note with no test failing.
- **Fix applied**: case 36 extended: the text delivered to the tool for a 500-character note contains it whole.

### [MINOR] F-12 : `show` is an open read, so any session reads every note
- **Axis**: Sécurité. **Source**: RG-ST52-9 ("`show` history rows gain `note`"); `agents.push.list` hides push text from sessions on purpose. **Tasks**: T-9.
- **Description**: the push text is withheld from a session's `push list`, but the same text is readable by every proven session through `show`.
- **Proof**: contradiction of intent between the two reads.
- **Resolution**: kept and stated (archi 15): the note is pilot-written text meant for a session of that work item, capped at 500, and the read route must be able to serve it when a push is lost (ST-38b decision 2). Not secret by construction; the pilot is told on the screen that sessions can read it (T-10 wording).

### [MINOR] F-13 : Submitter without a tool reference
- **Axis**: Cas d'erreur. **Source**: `reserve_resume` (`session_no_reference`). **Tasks**: T-9.
- **Description**: a submitter record with no `tool_ref` accepts the push, which then fails its checks each tick.
- **Resolution**: covered by the existing ST-38b rule (error recorded, alert after 10 minutes, `push list` shows it); no new case.

### [MINOR] F-14 : `Entry` is a public struct
- **Axis**: Régressions. **Source**: `chantier.rs` `Entry` (all fields `pub`). **Tasks**: T-8.
- **Description**: a new field breaks any literal outside the crate.
- **Resolution**: checked by search: the only constructors are `log` and `entry_of`; the existing `decide(option, now)` keeps its signature (callers in `crates/agents/tests/chantier.rs`, `agents_chantier_tests.rs`, `agents_end*_tests.rs` unchanged).

## Axes without a finding
Complétude: every rule has a case and a task. Cohérence: one push constructor, one delivery, presence rule untouched. Sécurité of the relay: text is cleaned (`strip_control`) and prefixed, the push goes to a session record of the same work item only. Régressions of the codec: key written only when non-empty, byte-identical records.

## PR 3, verdict: PASSES WITH RESERVES
F-10 and F-11 folded into the specs (below the cases); no arbitration needed beyond A-9 and A-10 (defaults taken).

### PR 3, iteration 2 (A-9 decided: the project's orchestrator, T-11)
Checked against `agents_orchestrator.rs` (`orchestrator_retire`, `list`), `arbitre_project.rs`, `arbitre_memory.rs` (`project_of`), `module.rs` (`ModuleStore`), `roadmap.ts` (`projectOf`).
- **[MAJOR] F-15 : the server cannot derive the project.** `ops::projects` needs the raw store; `Context.store` is the agents module's namespace (`ModuleStore` has no cross-module read) and modules do not depend on each other. Resolution: the screen derives it with the existing `projectOf` and sends `project`; archi 19 states the trust (a lookup key, pilot-only action; a wrong key is a wrong recipient, never a wrong write).
- **[MAJOR] F-16 : an empty project matches every non-orchestrator session.** `orchestrates` is empty on ordinary sessions, so a bare equality would send the note to any session. `of_project` returns none for an empty project; case 46 (`project` empty with an orchestrator of `p1` present) covers it.
- **[MINOR] F-17 : a retired orchestrator.** `of_project` ignores released sessions (same predicate as `orchestrator_retire`); case 46.
- **[MINOR] F-18 : the orchestrator's pseudo work item has no stored record.** `reserve_resume` loads none, so no phase gate applies; verified by the orchestrator delivery test.
Verdict unchanged: passes with reserves, no blocking finding.

## Iteration 2 (specs v2, plan v2): PASSES WITH RESERVES

Re-checked against the same code: no blocking finding left. Reserve: the presence behaviour relies on existing gate tests (`serve/tests_go.rs`); A-6 awaits Quentin (default (a) holds).
