# ST-76: Deterministic C-TDD cycle (minimal full cycle), v2

Phases 1 to 4 in one sheet (story, specs, architecture, plan). Zone `Full` (launch path, executor of transitions). Decided by the pilot, 2026-12-07. v1 and its devil's advocate verdict are in `history/`; the pilot's decisions on F-1, F-2, F-3, F-9 are applied below.
Sources: `AGENTS.md` "Agents and tokens" (model per role, one fresh subagent per task, task brief), `docs/decisions/light-cycle.md`.

## 1. Story

**Need.** Orchestration threads cost about 23 % of all tokens (measured), context re-read dominating. The move from one C-TDD phase to the next is mechanical; an LLM should not decide it. This story moves the cycle into OpenArbitre as a state machine. It extends ST-39 work items (`chantier.rs`), ST-38b (model per role, `role.rs`) and the light cycle.

**Gives the pilot.** One click on "validate" starts the next phase with the right model; the LLM only writes the content of a phase and reports its own task, never moves between phases.

**Out of scope.** Knowledge graph / TBox, mutation, notifications, per-phase token budgets and a local `check_command` (cut: YAGNI, usage may be unreadable and CI already checks; follow-up story if wanted).

**Frozen contract.** Add-only changes, all listed in section 3 ("Contract additions") and written into `CONTRIBUTING.md` and `docs/glossary.md` by T-7. No existing field, id or action changes meaning.

## 2. Specs

Rule id `RG-76-n`; acceptance criteria (AC) are tests with literal expected values.

**RG-76-1 Two built-in cycles** (replace `builtin()` as the default of `cycle_for`; a stored per-repository or default cycle still wins).
- Full: `sheet` (roles `planner`, `story-writer`, `specificateur`, `architecte`: ONE phase, ONE sheet `01_story.md`), `da` (`devil-advocate`), `skeleton` (`skeleton`), `code` (`codeur`), `review` (`reviewer`).
- Light: `sheet`, `code`, `review`.
- All phases `pilot = true`. The `sheet` session runs on the model declared for its FIRST role, `planner`, for the whole sheet (deliberate: one session, one model; the pilot may declare another).
- AC: `builtin_full()` names = `[sheet, da, skeleton, code, review]`, `builtin_light()` = `[sheet, code, review]`; both pass `validate_cycle`; a repository with a stored cycle gets the stored one; existing work items keep their stored phases (A-5).

**RG-76-2 The machine proposes, only the pilot confirms.**
- Every work item is created Full, size unknown, whoever creates it (an agent session included). No agent action can set Light.
- When the pilot validates `sheet`, the `decide` action takes two add-only inputs, `cycle` (`full|light`) and `size` (`S|M|L`); they are honoured only for `validate` of `sheet`, on the pilot route behind the presence (Touch ID) window. Not given: Full.
- Pure `propose(facts) -> Proposal { cycle, reasons }`, shown to the pilot before the gesture (`agents.chantier.show` adds `proposal`). Facts: the size the pilot gives, the files of the frozen plan (RG-76-5), their zones on the base (`origin/main`), the repository list of Full paths (RG-76-9).
- Light is allowed only if ALL: size S or M; every planned file has zone `Gen` or `Std` on the base; no planned file in the Full-paths list or the frozen-contract list (`CONTRIBUTING.md`); at least one planned file. A file with no zone on the base (new file) is `Full`.
- Asking Light when the proposal says Full is refused (`light_not_allowed`, reasons returned): the confirmation chooses between allowed cycles, it does not waive `light-cycle.md`. Confirming Light drops `da` and `skeleton` from the stored phases (both cycles start with `sheet`, already validated).
- AC: base zones `Std`, 1 planned file, size S: proposal Light, confirm `light` gives phases `[sheet, code, review]`; the same file declared only by the story's own `zones.toml`: Full with reason `zone_not_on_base`; size L: Full; a file of the Full-paths list: Full; `cycle: light` from a session or without presence: refused (`not_pilot_action` / `presence_required`); `light` against a Full proposal: `light_not_allowed`.

**RG-76-3 Launch of the next phase by code.** When `decide validate` moves phase `p` to `validated` and a next phase exists, the wiring (not an LLM) launches it: role = first role of the phase, model = `role::assigned` (ST-38b), same copy rules as `session start`. For `code` see RG-76-5. No next phase: nothing launched (merge gate as today).
- Launch refused (cap, role not allowed, repository not trusted, key exists) leaves the phase `in_progress` with the refusal id shown to the pilot; no silent skip.
- AC (with `SimLauncher`): validating `sheet` starts one session on the model of its first role; a refused launch surfaces its id and the phase stays launchable by hand.

**RG-76-4 Pilot gates kept.** Every `pilot = true` phase waits for `validate`. No `code` session before `sheet` is validated (`launch_allowed`, unchanged). Prechecks and caps never validate for the pilot. AC: `sheet` in `to_validate` launches nothing; `codeur` refused until `sheet` is validated.

**RG-76-5 Frozen plan, one fresh session per task, one copy.**
- At the pilot's go (`validate` of `sheet`), OpenArbitre parses the tasks of the sheet (format below) and stores them in the record `agents/plan/<work item>`: ordered `{id, status: todo, files, rules, brief}`. From then on the machine reads only this record, never the branch. Adding or removing a task after the go = the pilot reopens `sheet` (existing `reopen`) and validates again, which freezes again. No task, or a task missing a bullet: the validation is refused (`precheck_failed`).
- `code` runs in ONE working copy of the work item, created for the first task and reused by every later task (sequential; each task a fresh session, so T-2 sees T-1's code). No task session starts while another session of the work item is live.
- The machine launches the first `todo` task when `code` starts, with the task id and brief in the prompt (not the previous conversation). The task's session reports through `agents.chantier.task` (`done|blocked`, one-line note): accepted only from the session launched for that task, while it is `in_progress` (`task_not_current` otherwise). On `done` the machine launches the next `todo` task. On the last `done` it performs the `submit` of `code` as that session (prechecks of RG-76-6 apply): the phase goes `to_validate`, no new actor.
- `blocked`, or a task session ended with its task still `in_progress`: the sequence stops, alert kind `task_blocked` / `task_open` (RG-76-8). Recovery, no reconciler: the pilot calls `agents.chantier.task-set` (`pilot_only`; `todo` or `done`, so skipping too, A-8). `todo` bumps the phase `round` (new key, RG-76-7) and relaunches the task.
- Task format in section 4: a heading `**T-n <title>** (PR k)`, then bullets up to the next `**T-` heading, `## ` heading or `**PR split`: `- Rules: RG-76-a, b`, `- Files: path, path`, `- Reuse: ...`. The brief is the bullets' text, stored as is (at most 2000 characters).
- AC: three `todo` tasks give three sequential launches on the same copy path; `done` from another session: `task_not_current`; a task added in the branch after the go is never launched; `blocked` stops at that task and sets the alert; `task-set todo` after an ended session relaunches once; no task: validation refused.

**RG-76-6 Deterministic prechecks, at `submit`.** Pure code, no LLM, run when a session submits a phase. A non-empty list of findings (rule, file, line) refuses the submit (`precheck_failed`, findings in the answer); the phase stays `in_progress`; no transition, no pilot-attributed write.
- Submit of `sheet`: every `RG-n-m` id of the sheet appears in at least one task `Rules` bullet; every task has the three bullets; every planned file has a base zone or is a new file declared in this story's `zones.toml`.
- Submit of `code`: in the files the diff adds or changes, no `#[ignore]` without a reason and a story id, no weak-only assertion where a value is expected (`AGENTS.md`); every changed file is in the frozen plan's files (`file_not_planned`, the guard that keeps a Light story light); every changed file has a base zone or is declared in the story's `zones.toml`.
- AC: one failing and one passing fixture per check; `#[ignore = "x"]` without `ST-76` refused; a changed file outside the plan refused; the task-format fixture parses to the expected ids and files.

**RG-76-7 Caps and idempotence, checked at every launch.** Checked in `launch_gate` (`agents_chantier.rs`), for hand launches and the machine's alike.
- Key = `(work item, phase, round, task)`, stored on the session record (add-only `phase`, `round`, `task`; `task` empty outside `code`). A launch whose key already has a session, live or ended, is refused `launch_exists`, also after a restart; checked under the launch lock in `reserve`.
- `da`: at most 3 launches (3 distinct rounds). Fix loop: at most 2 `reopened` entries with phase `code`. Over: `cycle_cap_reached`, alert kind `cap_reached`; the pilot decides (validate, reopen, amend).
- Crash mid-phase: no reconciler; the pilot retries (`decide resume` for a phase, `task-set todo` for a task); both bump `round` (A-9).
- AC: a second launch of the same key, also after rebuilding the in-memory state, refused `launch_exists`; 4th `da` launch refused; 3rd fix round refused; a hand launch counts like an automatic one.

**RG-76-8 Alert is a kind, not a bool.** `alert` of the work item becomes text: empty, `cycle_bypassed` (kept), `cap_reached`, `task_blocked`, `task_open`. Decoding keeps old stored values; a pilot `decide`, `reopen`, `resume` or `task-set` clears it. Schemas and list say so. AC: `cap_reached` survives write and read; a stored `cycle_bypassed` reads back; a pilot decision clears.

**RG-76-9 Repository list of Full paths, out of reach of a story.** `scripts/full-paths.toml` (patterns, `PurePosixPath.full_match` as zones) lists the paths always `Full`: `crates/agents/src/{chantier,machine,launcher,session,pilot,exec,role,wake}.rs`, `crates/cli/src/wiring/{agents_session,agents_chantier,agents_exec,agents_pilot,agents_wake}.rs`, `crates/cli/src/serve/{presence,gate,lock}.rs`. Under `scripts/`, so the judge protects it (red without the `ci-change` label, which only Quentin sets). The judge treats a path of the list as `Full` whatever the stories' `zones.toml` say; a lowering is red as for any zone. Effect: `crates/agents/src/{launcher,session}.rs` (Full only by omission today) and `crates/cli/src/wiring/agents_session.rs` (lowered to `Std` by `.ctdd/stories/ST-42/zones.toml`, still listed there) are Full for every story, light proposals included. AC (judge fixture): a story `zones.toml` listing `launcher.rs` as `Std` is red; list unreadable on the base: red (fail closed).

**RG-76-10 No LLM transition.** Every transition is a pure function of (work item, frozen plan, prechecks, pilot decision, the session's own report). The module has no `Ai` port and no session read. AC: same inputs, same step.

## 3. Architecture

Logic in `crates/agents` (depends on the foundation only; never on `crates/cli` or another module); wiring only calls it. No new dependency. The ST-52 reader (`Task`, `read_state`) stays in `agents_progress.rs` for the progress screen, untouched: the machine does not read a copy's `state.json`, so nothing moves out of the CLI crate; the sheet parser is new, pure, in `crates/agents`.

| Change | Where | Zone |
|---|---|---|
| `builtin_full`, `builtin_light`; alert kind; `round` bump on retry | `crates/agents/src/chantier.rs` | Full (list) |
| `parse_sheet` (tasks, rule ids, files), `precheck` | new `crates/agents/src/sheet.rs`, `precheck.rs` | Std |
| `propose`, `Facts`, `Proposal` | new `crates/agents/src/cycle.rs` | Std |
| `next_launch(plan, sessions) -> Option<Launch>`, caps | new `crates/agents/src/machine.rs` | Full (list) |
| Full-paths list and zones read on the base | `crates/diff` (reuses `checkout.rs`) | existing |
| launch after validate and after task `done`, key, confirm, freeze, task actions | `agents_chantier.rs`, `agents_session.rs` | Full (list) |
| `scripts/full-paths.toml`, judge rule | `scripts/`, `scripts/lib/judge.py` | ci-change |
| alert kinds on the progress screen | `Progress.tsx`, `progress.ts` | Gen |

Flow: `decide validate sheet` (pilot, presence) -> `Chantier::decide` -> freeze plan, apply confirmed cycle -> `machine::next_launch` -> `launch_gate` (caps, key) -> `Launcher` with `role::assigned`. Task `done` (session) -> same `next_launch` -> same gate. The chain after a task `done` runs without a fresh presence gesture; it is bounded by the plan frozen at the pilot's go and by the caps.

**Contract additions (all add-only).**
- Session record fields: `phase`, `round`, `task`.
- Record `agents/plan/<work item>`: `tasks` (list of `{id, status, files, rules, brief}`), `size`, `cycle`, `copy`, `frozen_at`.
- Work item `alert`: values of RG-76-8 (schemas of `agents.chantier.list` and `show`).
- Actions: `agents.chantier.task` (session, its own task), `agents.chantier.task-set` (`pilot_only`); inputs `cycle`, `size` on `agents.chantier.decide`; output `proposal` on `agents.chantier.show`.
- Error ids: `light_not_allowed`, `precheck_failed`, `cycle_cap_reached`, `launch_exists`, `task_not_current`.
- Not frozen contract (ci-change PR): `scripts/full-paths.toml` and the judge rule.

## 4. Plan

Order: PR 0 (ci-change, alone, nothing under `crates/`), then PR 1 (inert), PR 2 (contract and storage, nothing launches), PR 3 (launch path). Each merges on green CI; PR 2 and 3 are Full and get the independent devil's advocate on their skeleton first.

**T-1 Full-paths list and judge rule** (PR 0)
- Rules: RG-76-9
- Files: scripts/full-paths.toml, scripts/lib/judge.py, scripts/lib/test_ci.py
- Reuse: zone pattern matching of `judge.py`; the `ci-change` label is Quentin's.

**T-2 Two cycles** (PR 1)
- Rules: RG-76-1
- Files: crates/agents/src/chantier.rs, crates/cli/src/wiring/agents_chantier.rs
- Reuse: `Spec::new`, `validate_cycle`, `encode_specs`; stored cycle wins.

**T-3 Sheet parser and prechecks** (PR 1)
- Rules: RG-76-5, RG-76-6
- Files: crates/agents/src/sheet.rs, crates/agents/src/precheck.rs, crates/agents/src/lib.rs
- Reuse: weak-assertion list of `AGENTS.md`, patterns of `scripts/lib/judge.py` (align, do not diverge); fixtures cut from this sheet.

**T-4 Proposal and Full paths on the base** (PR 1)
- Rules: RG-76-2, RG-76-9
- Files: crates/agents/src/cycle.rs, crates/diff/src/zones.rs, crates/diff/src/checkout.rs
- Reuse: strictest-zone resolution and base reading of `checkout.rs`; conditions of `light-cycle.md`.

**T-5 Alert kind, session key, caps** (PR 2)
- Rules: RG-76-7, RG-76-8
- Files: crates/agents/src/chantier.rs, crates/cli/src/wiring/agents_session.rs, crates/cli/src/wiring/agents_chantier.rs
- Reuse: `reserve` launch lock, `launch_gate`, `Phase.round`, `Entry` history.

**T-6 Confirmation, frozen plan, task actions** (PR 2)
- Rules: RG-76-2, RG-76-5
- Files: crates/cli/src/wiring/agents_chantier.rs, crates/agents/src/chantier.rs
- Reuse: `pilot_only` descriptors and presence gate, `reopen`, `decide`, functions of T-3 and T-4.

**T-7 Contract text** (PR 2)
- Rules: RG-76-2, RG-76-5, RG-76-7, RG-76-8
- Files: CONTRIBUTING.md, docs/glossary.md
- Reuse: the ST-70 and ST-49 add-only lines of the frozen-contract section; terms: frozen plan, confirmation, Full paths, task key.

**T-8 Machine and launch path** (PR 3)
- Rules: RG-76-3, RG-76-4, RG-76-5, RG-76-6, RG-76-10
- Files: crates/agents/src/machine.rs, crates/cli/src/wiring/agents_chantier.rs, crates/cli/src/wiring/agents_session.rs
- Reuse: `Launcher` and `SimLauncher`, `role::assigned`, `check_start`/`check_cap`, `copy_path`, `launch_gate`; prechecks called at `submit`.

**T-9 Alerts on the screen** (PR 3)
- Rules: RG-76-8
- Files: crates/web/ui/src/screens/Progress.tsx, crates/web/ui/src/progress.ts, crates/web/dist
- Reuse: progress rows (ST-52), alert pattern of `role.rs` (`gap_alert`); `npm test` and dist rebuild.

**PR split.** PR 0: T-1 (ci-change). PR 1: T-2 to T-4 (pure, inert). PR 2: T-5 to T-7 (contract and storage). PR 3: T-8, T-9 (launch path). Each PR states one wrong case tried per rule; phase 8 review per PR (`reviewer` and `ponytail-review`, `07_review.md`).
