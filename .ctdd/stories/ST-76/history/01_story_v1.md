# ST-76: Deterministic C-TDD cycle (minimal full cycle)

Phases 1 to 4 in one sheet (story, specs, architecture, plan). Zone `Full` (launch path, executor of transitions). Decided by the pilot, 2026-12-07.
Note: `AGENTS.md` has no "Agents and tokens" section in this checkout; nothing here depends on it.

## 1. Story

**Need.** Orchestration threads cost about 23 % of all tokens (measured), context re-read dominating. The transition from one C-TDD phase to the next is mechanical; an LLM should not decide it. This story moves the cycle into OpenArbitre as a state machine. It is not a new engine: it extends ST-39 work items (`chantier.rs`: phases, roles per phase, pilot validation, merge gate, cycle per repository), ST-38b (model per role, `role.rs`), ST-52 (`tasks` in `state.json`) and the light cycle (`docs/decisions/light-cycle.md`).

**Gives the pilot.** One click on "validate" starts the next phase with the right model; the LLM only produces the content of a phase, never moves between phases.

**Out of scope.** Knowledge graph / TBox, mutation, notifications, any change to the frozen contract (see A-1, A-2 in `arbitrations.md`).

## 2. Specs

Rule id `RG-76-n`; acceptance criteria (AC) are tests with literal expected values.

**RG-76-1 Two built-in cycles** (replace `builtin()` as the default of `cycle_for`; a stored per-repository or default cycle still wins, ST-39).
- Full: `sheet` (roles `story-writer`, `specificateur`, `architecte`, `planner`: ONE phase, ONE sheet `01_story.md`), `da` (`devil-advocate`), `skeleton` (`skeleton`), `code` (`codeur`), `review` (`reviewer`).
- Light: `sheet` (same roles), `code` (`codeur`), `review` (`reviewer`).
- All phases `pilot = true` as today. AC: `builtin_full()` names = `[sheet, da, skeleton, code, review]`, `builtin_light()` = `[sheet, code, review]`; both pass `validate_cycle`; a work item created on a repository with a stored cycle gets the stored one.

**RG-76-2 The machine proposes, the pilot confirms.** Pure `propose(facts) -> Proposal { cycle: Full|Light, reasons }`.
- Light only if ALL: size S or M; every file of the diff has zone `Gen` or `Std` read from `zones.toml` as it is on the base (`origin/main`/`main`), never from the story's own head; no file in the frozen-contract list (`CONTRIBUTING.md`) or in a Full path (authorization, presence, executor, launch).
- A file with no zone on the base (new file, or absent from every base `zones.toml`) is `Full`. Unknown size, unreadable zones or empty diff = Full.
- The proposal is shown with its reasons; the work item is created with the cycle the pilot confirmed (default of the confirm = the proposal).
- AC: base zones `Std`, 1 file, size S gives Light; the same file declared only by the head's `zones.toml` gives Full with reason `zone_not_on_base`; size L gives Full; unreadable zones gives Full.

**RG-76-3 Launch of the next phase by code.** When `decide validate` moves phase `p` to `validated` and a next phase exists, the wiring (not an LLM) launches a session for it: role = the first role of the phase, model = `role::assigned(declaration)` (ST-38b), same work item, same copy rules as `session start`. No next phase: nothing launched (merge gate as today).
- Exactly once per validation: a second `validate` of the same decision, or a retry after a crash, launches nothing new while a session already exists for `(work item, phase, round)`.
- Launch refused (cap, role not allowed, repository not trusted) leaves the phase `in_progress` with the existing refusal id, shown to the pilot; no silent skip.
- AC (with `SimLauncher`): validating `sheet` starts one session whose model equals the declaration of the phase role; validating twice starts one; cap reached surfaces `session_cap_reached` and the phase stays launchable by hand.

**RG-76-4 Pilot gates kept.** Every phase with `pilot = true` waits for `validate` before the next starts. The `sheet` validation is the "go on the plan": no `code` session before it (`launch_allowed`, unchanged). Prechecks, caps and budgets never validate for the pilot. AC: a `sheet` in `to_validate` launches nothing; role `codeur` refused until `sheet` is validated.

**RG-76-5 One fresh session per task.** In `code`, tasks are the `tasks` map of the copy's `state.json` (ST-52 reader), ordered by number. The machine launches one session per task `T-n` with status `todo`, sequentially: the next starts only when the previous is `done`. Each session gets the task id and its brief in the prompt, not the previous conversation. A task `blocked`, or a session ended with its task still `in_progress`, stops the sequence and alerts the pilot. All tasks `done`: `code` is handed over to the pilot. Optional local check between tasks: a repository setting `check_command` run by OpenArbitre (no LLM); a failure re-launches the same task once, then alerts.
- AC: three `todo` tasks give three sequential launches; a `blocked` task stops at that task; no task: `code` handed over with a note, nothing launched.

**RG-76-6 Deterministic prechecks.** Code, no LLM, run when a phase is handed over, before the next LLM pass:
- Before `da`: every rule id `RG-*` declared in the sheet appears in at least one task brief; every task has a brief.
- Before `review`: in the files the diff adds or changes, no `#[ignore]` without a reason and a story id, no weak-only assertion where a value is expected (`AGENTS.md`, "Tests must be able to fail"); every file of the diff has a zone on the base (RG-76-2 rule) or is declared in this story's `zones.toml`.
- A non-empty list of findings (rule, file, line) sends the work item back one phase with the findings as the note of the history entry (ST-52 RG-ST52-9) and launches no LLM session for the later phase.
- AC: one failing and one passing fixture per check; a weak assertion blocks `review`; `#[ignore = "x"]` without `ST-76` blocks.

**RG-76-7 Caps.** `da`: at most 3 iterations; `review` then `code` (fix) loop: at most 2. Counted from `Phase.round` and history entries. Over the cap: nothing launched, work item in `to_validate` with alert `cap_reached`; the pilot decides (validate, reopen, amend). AC: the 4th `da` launch is refused with the alert; the 3rd review fix round is refused.

**RG-76-8 Budget is an alert.** A per-phase budget (tokens and/or turns, optional repository setting) is compared with what the tool reports for the phase's sessions. Over budget: alert on the work item row, session untouched; never a stop. AC: usage 101 against budget 100 shows `budget_over` and the session stays live; no budget, no alert; usage unreadable, no alert and no error.

**RG-76-9 No LLM transition.** Every transition is a pure function of (work item, `state.json` tasks, prechecks, settings, pilot decision). AC: the module has no `Ai` port and no session read; same inputs, same step.

## 3. Architecture

Logic in `crates/agents`; wiring only calls it. No new dependency.

| Change | Where | Zone |
|---|---|---|
| `builtin_full`, `builtin_light`; `builtin()` becomes the full one | `crates/agents/src/chantier.rs` | Full |
| `propose`, `Facts`, `Proposal` (pure, advisory) | new `crates/agents/src/cycle.rs` | Std |
| `precheck` (pure over text and a file list with base zones) | new `crates/agents/src/precheck.rs` | Std |
| `next_launch(chantier, tasks, history) -> Option<Launch>`, caps, budget alert (pure) | new `crates/agents/src/machine.rs` | Full |
| launch after validate, precheck call, base-zone read, `check_command` | `crates/cli/src/wiring/agents_chantier.rs`, `agents_session.rs` | Full |
| base zones and diff | reuse `crates/diff/src/zones.rs` (no new parser) | existing |
| tasks and rows | reuse `agents_progress::read_state` (ST-52) | existing |
| alerts `cap_reached`, `budget_over` | existing `alert` field of the work item | Full |

Ports: launching through the existing `Launcher` (`SimLauncher` in tests); zones and diff through `crates/diff`; settings through `agents/settings/*` (optional fields, see A-1).

Flow: `decide validate` (pilot) -> `Chantier::decide` (pure, existing) -> wiring runs `precheck` for the phase handed over -> `machine::next_launch` -> `Launcher` start with `role::assigned`. Idempotence key `(work item, phase, round, task)` read from existing session records (A-2).

## 4. Plan

Order: T-1 to T-3 (PR 1, inert: nothing launches), T-4 to T-6 (PR 2, the launch path), T-7 (PR 3). Each PR merges on green CI; PR 2 is Full and needs the independent devil's advocate first.

**T-1 Two cycles** (PR 1)
- Rules: RG-76-1. Files: `chantier.rs` (+ tests), default in `cycle_for` of `agents_chantier.rs`.
- Reuse: `Spec::new`, `validate_cycle`, `encode_specs`; a stored cycle still wins.

**T-2 Proposal** (PR 1)
- Rules: RG-76-2. Files: new `cycle.rs` (+ `lib.rs` export), pure; base-zone facts built by the wiring in T-5.
- Reuse: zone resolution of `crates/diff/src/zones.rs` (strictest wins, uncovered = Full); conditions of `docs/decisions/light-cycle.md`.

**T-3 Prechecks** (PR 1)
- Rules: RG-76-6. Files: new `precheck.rs`: `rules_covered(sheet)`, `weak_tests(src)`, `ignored_without_story(src, story)`, `files_without_zone(files, base_zones, own_zones)`.
- Reuse: the weak-assertion list of `AGENTS.md`; if `scripts/lib/judge.py` already holds the same patterns, read it and align, do not diverge.

**T-4 Machine** (PR 2)
- Rules: RG-76-3, 4, 5, 7, 9. Files: new `machine.rs`: `next_launch`, task sequencing over ST-52 `Parsed` tasks, cap counters from `Phase.round` and entries.
- Reuse: `Chantier::current`, `launch_allowed`, `Phase.round`, `role::assigned`, ST-52 `Task`.

**T-5 Wiring of the launch** (PR 2)
- Rules: RG-76-3, 4, 5, 6 (call site), 2 (facts). Files: `agents_chantier.rs`, `agents_session.rs`; base zones and diff through `crates/diff`; optional `check_command` (child process, no shell string, timeout).
- Reuse: `decide` flow, `Launcher` start, `check_start`/`check_cap`, ST-52 `read_state`, `SimLauncher` for the binary test.

**T-6 Caps alert and send-back** (PR 2)
- Rules: RG-76-7, 6 (send back with note). Files: `chantier.rs` (alert value `cap_reached`), `agents_chantier.rs`.
- Reuse: `decide_with` note (ST-52), the `alert` field of the work item.

**T-7 Budget alert and screen** (PR 3)
- Rules: RG-76-8. Files: `machine.rs` (`budget_over`), settings read in `agents_session.rs`, `crates/web/ui/src/screens/Progress.tsx` and `progress.ts` (alert shown, dist rebuilt).
- Reuse: ST-52 progress rows, the alert pattern of `role.rs` (`gap_alert`).

**PR split.** PR 1: T-1 to T-3 (pure, inert). PR 2: T-4 to T-6 (launch path, Full). PR 3: T-7. Each PR states one wrong case tried per rule; phase 8 review per PR (`reviewer` and `ponytail-review`, `07_review.md`).
