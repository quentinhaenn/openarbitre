# ST-76: Deterministic C-TDD cycle (one session per phase), v3

Phases 1 to 4 in one sheet (story, specs, architecture, plan). Zone `Full` (launch path, executor of transitions). Decided by the pilot, 2026-12-07. v1, v2 and their devil's advocate verdicts are in `history/`. v3 refocus (pilot, 2026-12-07): per-task session orchestration is removed (no task chain, no task record, no `task` in the key); per-task token saving stays with `AGENTS.md` "Agents and tokens" (the code session dispatches one fresh subagent per plan task inside its own copy).
Sources: `AGENTS.md` "Agents and tokens", `docs/decisions/light-cycle.md`.

## 1. Story

**Need.** Orchestration threads cost about 23 % of all tokens (measured). The move from one C-TDD phase to the next is mechanical; an LLM should not decide it. This story moves the cycle into OpenArbitre as a state machine, extending ST-39 work items (`chantier.rs`), ST-38b (model per role) and the light cycle.

**Gives the pilot.** One click on "validate" starts the next phase, in a fresh session on the right model, on top of the previous phase's work.

**Out of scope.** Per-task sessions, a frozen plan record, knowledge graph / TBox, mutation, notifications, token budgets, local `check_command`.

**Frozen contract.** Add-only, all listed in section 3 and written into `CONTRIBUTING.md` and `docs/glossary.md` by T-7.

## 2. Specs

Rule id `RG-76-n`; acceptance criteria (AC) are tests with literal expected values.

**RG-76-1 Two built-in cycles** (default of `cycle_for`; a stored per-repository or default cycle still wins).
- Full: `sheet` (roles `planner`, `story-writer`, `specificateur`, `architecte`: one phase, one sheet `01_story.md`), `da` (`devil-advocate`), `skeleton` (`skeleton`), `code` (`codeur`), `review` (`reviewer`). Light: `sheet`, `code`, `review`. All `pilot = true`.
- The `sheet` session runs on the model of its FIRST role, `planner` (deliberate; the pilot may declare another).
- AC: `builtin_full()` names = `[sheet, da, skeleton, code, review]`, `builtin_light()` = `[sheet, code, review]`, both pass `validate_cycle`; a stored cycle wins; existing work items keep their stored phases (A-5).

**RG-76-2 The machine proposes, only the pilot confirms, on the sheet the pilot saw.**
- Every work item is created Full, whoever creates it. No agent action sets Light.
- `agents.chantier.show` adds `proposal` (pure `propose(facts)`, reasons included) and `sheet_digest` (SHA-256 of `01_story.md` at the head of the branch of the session that submitted `sheet`, `Chantier::submitter`). Facts: the size the pilot gives, the files named in the sheet's task bullets, their zones on the base (`origin/main`), the Full-paths list (RG-76-8).
- `decide validate sheet` takes `sheet_digest` (required) and add-only `cycle` (`full|light`, default full), `size` (`S|M|L`). Digest differs from the current sheet: refused `gesture_changed` (existing id and pattern, `reply.rs` `live_reason`; the pilot re-reads). `cycle` and `size` are honoured only there, on the pilot route behind presence.
- Light only if ALL: size S or M; every named file has zone `Gen` or `Std` on the base; none in the Full-paths list or the frozen-contract list; at least one file. A file with no zone on the base is `Full`. Light against a Full proposal: allowed for the pilot (A-11, pilot 2026-12-07): the proposal's reasons are stored on the work item and its alert becomes `cycle_lightened`. Confirming Light drops `da` and `skeleton`.
- AC: base `Std`, one file, size S: Light, `[sheet, code, review]`; the file declared only by the story's own `zones.toml`: Full, reason `zone_not_on_base`; size L: Full; a Full-paths file: Full; `cycle: light` from a session or without presence: refused (`not_pilot_action` / `presence_required`); `light` against Full by the pilot: Light, alert `cycle_lightened`, reasons stored; sheet edited after `show`: `gesture_changed`.

**RG-76-3 One session per phase, launched by code.**
- When the pilot validates phase `p` (or reopens a phase, below) and a launch is due, the wiring launches one session: role = first role of the phase, model = `role::assigned`, same launch path and gate as `session start`. No next phase: nothing (merge gate as today).
- **Base (F-18).** The copy starts from the branch of the session that last submitted the previous phase (`Chantier::submitter`), at its head, so `da` sees the sheet, `code` sees sheet and skeleton. A new internal `base` parameter of the machine's launches only (hand launches keep `base_unsupported`); it must name a branch of a session of the same work item. Each phase gets its own copy and branch, so the work item's line is linear and no copy is shared.
- **Copy safety (F-15).** A failed launch removes only the copy and branch it created, never the base's.
- **Message.** Work item, phase, round, role; the files to read: `AGENTS.md` "Agents and tokens", `.ctdd/stories/<ID>/01_story.md`, `arbitrations.md`, and per phase `05_da_review.md` (skeleton), the skeleton files (code), `07_review.md` (review); on a send-back the pilot's note and the review locator (`07_review.md`).
- **Send-back (F-19).** `reopen` of any phase (incl. `back-code`) launches that phase's session with the pilot's note, new round, under the caps.
- Launch refused (cap, role, trust, key) leaves the phase `in_progress` with the refusal id shown to the pilot; launchable by hand.
- AC (`SimLauncher`): validating `sheet` starts one session on `planner`'s model with base = the sheet session's branch and the message listing `01_story.md`; `reopen code` with a note starts a `codeur` session with that note, round 2; a failing launch leaves the base branch and its copy intact.

**RG-76-4 Pilot gates kept.** Every phase waits for `validate`. `code` refused before `sheet` is validated (`launch_allowed`). Prechecks and caps never validate for the pilot. AC: `sheet` in `to_validate` launches nothing; `codeur` refused until `sheet` is validated.

**RG-76-5 Deterministic prechecks, at `submit`.** Pure code. Findings (rule, file, line) refuse the submit (`precheck_failed`); phase stays `in_progress`; nothing written as the pilot. Reads the submitting session's branch head.
- `sheet`: every `RG-n-m` id of the sheet is in a task's `Rules` bullet; every task has the three bullets; every named file has a base zone or is declared in the story's `zones.toml`.
- `code` (F-16): every task of the story's `state.json` `tasks` is `done` (a missing or empty map refuses); in changed files, no `#[ignore]` without a reason and story id, no weak-only assertion; every changed file is a named file of the sheet, or an exclusion (F-21): `.ctdd/stories/<work item>/**`, `crates/web/dist/**`, `Cargo.lock`, and `lib.rs`, `mod.rs`, `tests/` of a crate holding a named file (`file_not_planned`); in a Light work item no changed file has zone `Full` on the base.
- `ponytail:` `state.json` is agent-written, so the `done` check stops an honest skip, not a lie; the pilot's review is the backstop.
- AC: one failing and one passing fixture per check; `#[ignore = "x"]` without `ST-76` refused; a task `todo` refused; a changed `state.json` and a rebuilt `dist` accepted; a file outside the sheet refused; the sheet fixture parses to the expected ids and files.

**RG-76-6 Caps and idempotence, at every launch** (`launch_gate`, `agents_chantier.rs`; hand and machine alike).
- Key `(work item, phase, round)` as add-only session fields `phase`, `round`. A key that already has a session, live or ended, is refused `launch_exists`, also after a restart (checked under the lock in `reserve`).
- `da` at most 3 launches; at most 2 `reopened` entries with phase `code`. Over: `cycle_cap_reached`, alert `cap_reached`; the pilot decides. No cap on tasks (no task chain).
- Crash mid-phase: no reconciler; `decide resume` on an `in_progress` phase whose sessions all ended bumps `round` (A-9).
- AC: same key twice, also after rebuilding in-memory state: `launch_exists`; 4th `da` launch, 3rd fix round: `cycle_cap_reached`; a hand launch counts.

**RG-76-7 Alert is a kind.** `alert` becomes text: empty, `cycle_bypassed` (kept), `cap_reached`, `cycle_lightened`. Old values decode; a pilot decision clears. AC: `cap_reached` round-trips; stored `cycle_bypassed` reads back; a pilot decision clears.

**RG-76-8 Repository list of Full paths.** `scripts/full-paths.toml` (patterns as zones) lists the paths always `Full`: `crates/agents/src/{chantier,machine,launcher,session,pilot,exec,role,wake}.rs`, `crates/cli/src/wiring/{agents_session,agents_chantier,agents_exec,agents_pilot,agents_wake}.rs`, `crates/cli/src/serve/{presence,gate,lock}.rs`. Under `scripts/` (protected: red without Quentin's `ci-change` label).
- The judge applies it to the `zones.toml` files a PR adds or changes (F-20): an entry listing a listed path as `Std` or `Gen` is red. Existing files are untouched by the rule, so main stays green.
- One correction, in T-1 (same PR, label): remove the entry from the nine merged files that lower a listed path (grep of every `zones.toml`; the pilot named six, three more found): `agents_session.rs` from ST-38a, ST-42, ST-49, ST-60; `agents_pilot.rs` from ST-44; `crates/agents/src/pilot.rs` from ST-61; `agents_exec.rs` from ST-37 and ST-72; `serve/presence.rs` (Std) and `serve/lock.rs` (Gen) from ST-36. No other story lists a listed path.
- AC (judge fixture): a changed `zones.toml` listing `launcher.rs` as `Std` is red; an unchanged one is not; list unreadable on the base: red; after T-1 the nine files no longer list those paths.

**RG-76-9 No LLM transition.** Every transition is a pure function of (work item, prechecks, pilot decision, the session's own submit). No `Ai` port, no session read. AC: same inputs, same step.

## 3. Architecture

Logic in `crates/agents` (foundation only); wiring calls it. No new dependency. Flow: `decide validate` / `reopen` (pilot, presence) -> `Chantier` step -> `machine::next_launch` -> `launch_gate` (caps, key) -> `Launcher` with `role::assigned`, base and message. `submit` (session) -> `precheck` -> `Chantier::submit`.

| Change | Where | Zone |
|---|---|---|
| `builtin_full/light`, alert kind, `round` bump | `crates/agents/src/chantier.rs` | Full (list) |
| `parse_sheet`, `precheck` | new `sheet.rs`, `precheck.rs` | Std |
| `propose`, `Facts`, `Proposal` | new `cycle.rs` | Std |
| `next_launch(item, sessions, history) -> Option<Launch>`, caps, message | new `machine.rs` | Full (list) |
| Zones and Full paths on the base | `crates/diff` | existing |
| launch on validate and reopen, base, key, digest, prechecks at submit | `agents_chantier.rs`, `agents_session.rs` | Full (list) |
| judge rule, list, nine `zones.toml` | `scripts/`, `.ctdd/stories/` | ci-change |
| `cap_reached` on the progress screen | `Progress.tsx`, `progress.ts` | Gen |

**Contract additions (all add-only).**
- Session record fields `phase`, `round`.
- Work item `alert` values (RG-76-7), in the schemas of `agents.chantier.list` and `show`.
- Inputs `cycle`, `size`, `sheet_digest` on `agents.chantier.decide`; outputs `proposal`, `sheet_digest` on `agents.chantier.show`.
- Error ids `precheck_failed`, `cycle_cap_reached`, `launch_exists` (`gesture_changed` exists).
- Not contract (ci-change PR): `scripts/full-paths.toml`, the judge rule, the nine `zones.toml`.
- Cut from v2: `agents/plan` record, `agents.chantier.task`, `task-set`, session field `task`, ids `task_not_current`, alerts `task_blocked`, `task_open`.

## 4. Plan

Order: PR 0 (ci-change, nothing under `crates/`), PR 1 (inert), PR 2 (contract and storage, nothing launches), PR 3 (launch path). Each merges on green CI; PR 2 and 3 are Full and get the independent devil's advocate on their skeleton.

**T-1 Full-paths list, judge rule, nine zones corrected** (PR 0)
- Rules: RG-76-8
- Files: scripts/full-paths.toml, scripts/lib/judge.py, scripts/lib/test_ci.py, .ctdd/stories/ST-38a/zones.toml, .ctdd/stories/ST-42/zones.toml, .ctdd/stories/ST-44/zones.toml, .ctdd/stories/ST-49/zones.toml, .ctdd/stories/ST-60/zones.toml, .ctdd/stories/ST-61/zones.toml, .ctdd/stories/ST-37/zones.toml, .ctdd/stories/ST-72/zones.toml, .ctdd/stories/ST-36/zones.toml
- Reuse: `zone_of` and `read_zones` of `judge.py`.

**T-2 Two cycles** (PR 1)
- Rules: RG-76-1
- Files: crates/agents/src/chantier.rs, crates/cli/src/wiring/agents_chantier.rs
- Reuse: `Spec::new`, `validate_cycle`, `encode_specs`.

**T-3 Sheet parser and prechecks** (PR 1)
- Rules: RG-76-5
- Files: crates/agents/src/sheet.rs, crates/agents/src/precheck.rs, crates/agents/src/lib.rs
- Reuse: weak-assertion list of `AGENTS.md`, patterns of `scripts/lib/judge.py`; fixtures cut from this sheet.

**T-4 Proposal** (PR 1)
- Rules: RG-76-2
- Files: crates/agents/src/cycle.rs, crates/diff/src/zones.rs, crates/diff/src/checkout.rs
- Reuse: strictest-zone resolution and base reading of `checkout.rs`; conditions of `light-cycle.md`.

**T-5 Alert kind, session key, caps** (PR 2)
- Rules: RG-76-6, RG-76-7
- Files: crates/agents/src/chantier.rs, crates/cli/src/wiring/agents_session.rs, crates/cli/src/wiring/agents_chantier.rs
- Reuse: `reserve` launch lock, `launch_gate`, `Phase.round`, `Entry` history.

**T-6 Confirmation bound to the sheet digest** (PR 2)
- Rules: RG-76-2
- Files: crates/cli/src/wiring/agents_chantier.rs, crates/agents/src/chantier.rs
- Reuse: `pilot_only` descriptors and presence gate, `gesture_changed` (`refusal.rs`), `decide`; T-3, T-4.

**T-7 Contract text** (PR 2)
- Rules: RG-76-2, RG-76-6, RG-76-7
- Files: CONTRIBUTING.md, docs/glossary.md
- Reuse: the ST-70 and ST-49 add-only lines of the frozen-contract section.

**T-8 Machine and launch path** (PR 3)
- Rules: RG-76-3, RG-76-4, RG-76-5, RG-76-9
- Files: crates/agents/src/machine.rs, crates/cli/src/wiring/agents_chantier.rs, crates/cli/src/wiring/agents_session.rs
- Reuse: `Launcher` and `SimLauncher`, `role::assigned`, `launch_gate`, `submitter`, `copy_path`; prechecks called at `submit`; `undo` limited to what the launch created.

**T-9 Cap alert on the screen** (PR 3)
- Rules: RG-76-7
- Files: crates/web/ui/src/screens/Progress.tsx, crates/web/ui/src/progress.ts, crates/web/dist
- Reuse: progress rows (ST-52), `gap_alert` pattern; `npm test`, dist rebuild.

**PR split.** PR 0: T-1. PR 1: T-2 to T-4. PR 2: T-5 to T-7. PR 3: T-8, T-9. Each PR states one wrong case tried per rule; phase 8 review per PR (`reviewer`, `ponytail-review`, `07_review.md`).
