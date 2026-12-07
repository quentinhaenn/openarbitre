# ST-76: Devil's advocate review (independent, pass 1)

Read: `01_story.md`, `arbitrations.md`, `zones.toml`, `AGENTS.md`, `CONTRIBUTING.md` (frozen contract), `docs/decisions/light-cycle.md`, and the code the sheet builds on (`crates/agents/src/chantier.rs`, `crates/cli/src/wiring/agents_chantier.rs`, `agents_session.rs`, `agents_progress.rs`, `crates/diff/src/checkout.rs`). Base: `origin/st-76/story` merged with `origin/main`.

## Verdict: BLOQUÉ

Three findings make the plan unexecutable as written: the pilot's confirmation of the cycle has no path (and the light proposal has no input at that time), the idempotence key A-2 (a) does not exist in the session record, and the per-task sequence (RG-76-5) neither carries work between sessions nor stays under the pilot's control. The pure parts (T-1, T-3) hold.

## Findings

### F-1 [BLOQUANT] Nothing confirms the cycle: an agent session can create the work item, and Light is never proposed
- **Where**: RG-76-2 ("the work item is created with the cycle the pilot confirmed"), T-2, T-5.
- **Evidence**: no create action exists. A work item is created lazily by the first `session start` in `launch_gate` (`agents_chantier.rs:722-744`, `Chantier::create(&specs, "system", now)`) with `cycle_for` (`:322-336`). `agents.session.start` is not `pilot_only`, and a session (an orchestrator, `agents_session.rs:594-606`) may call it. When the work item is created, no diff exists, and "empty diff = Full" (RG-76-2), so `propose` always returns Full.
- **Impact**: either Light never happens (the feature is dead), or whoever launches first picks the cycle. The plan has no task for a pilot-only, presence-gated confirmation.
- **Minimal fix**: (1) Base the proposal on what is known at creation: size (A-4) and the files the sheet's plan declares, checked against the base zones. (2) Add one `pilot_only` confirmation (a new action, or an input on an existing pilot-only action) that is the only way to get Light. Every other creation stays Full. (3) Admit that confirmation in the frozen-contract list (F-7).

### F-2 [BLOQUANT] The A-2 (a) idempotence key does not exist
- **Where**: RG-76-3 ("exactly once per (work item, phase, round)"), A-2 default (a), architecture "Idempotence key … read from existing session records".
- **Evidence**: session ids are random, `format!("s-{}", random_hex(6)?)` (`agents_session.rs:656`), not `<work item>-<phase>-<n>`. The session record holds `chantier, role, repo, base, branch, copy, model, …, started_at` (`:746-761`): no phase, round or task.
- **Impact**: double launches can't be detected as specified. A-2 falls back to (b), a stored-field change the sheet does not admit.
- **Minimal fix**: a phase-level key that needs no new field: "a live or ended session of this work item exists whose role is in `phase.roles` and whose `started_at` ≥ the `at` of the last `validated` / `resumed` / `reopened` entry that opened the phase". Check it under the launch lock in `reserve` (`:720`). A per-task key needs a stored `task` field: admit it (F-7), or drop per-task launch (F-3).

### F-3 [BLOQUANT] RG-76-5, one session per task: no shared copy, no trigger, and the task list is written by the agent
- **Where**: RG-76-5, T-4, T-5.
- **Evidence**:
  - Every launch makes its own copy and branch from the **repository head** (`base_of`, `agents_session.rs:691-708`; `copy_path`/`branch_name` per session id, `:658-659`). The T-2 session doesn't see T-1's unmerged code, and "the copy's `state.json`" names no single copy.
  - Nothing triggers the next task: RG-76-3 launches only on `decide validate`, and a session ending is not an event (only `agents.session.refresh`, open to any session).
  - The `tasks` map is written by the implementing agent. It can add `T-n` entries (more launches, with no cap on the number) or mark tasks `done` (moves the sequence on, with no pilot gesture).
- **Impact**: the sequence can't produce the code, and an agent drives launches.
- **Minimal fix**: cut RG-76-5 from this story (YAGNI: `code` gets one session, launched like any phase, and AGENTS.md "one fresh subagent per task" stays the session's job). Otherwise, the sheet must state: (a) the copy each task continues from; (b) the trigger; (c) a task list frozen at the `sheet` validation, with a cap on the number of launches.

### F-4 [MAJEUR] The work item's `alert` is a bool that only encodes `cycle_bypassed`
- **Where**: architecture ("existing `alert` field"), T-6, T-7.
- **Evidence**:
  - The field is `pub alert: bool` (`chantier.rs:208`). It is encoded as `if self.alert { "cycle_bypassed" } else { "" }` (`:557`) and decoded as `!t("alert").is_empty()` (`:586`), so a stored `cap_reached` is rewritten as `cycle_bypassed` on the next write.
  - The output schemas say "Empty or cycle_bypassed" (`agents_chantier.rs:100, 122`), and the list hard-codes it (`:811`).
  - The alert is never cleared.
- **Minimal fix**: change `alert` to a small enum, or a list (as the session `alerts` field already is), with clearing. Update both schemas. List the new values in the frozen-contract section.

### F-5 [MAJEUR] The machine's transitions have no actor and some don't exist
- **Where**: RG-76-6 (send-back with note), RG-76-7 ("work item in `to_validate`"), RG-76-5 ("`code` handed over to the pilot"), A-6.
- **Evidence**:
  - `reopen` always logs `by "pilot"` (`chantier.rs:444`), so a precheck send-back would be written as a pilot decision.
  - A note goes with `resume` only (`:399-403`, `Entry.note` doc `:145`), not with `reopened`.
  - `ToValidate` is set only by `submit` from a session in an allowed role (`:322-353`). No transition lets the machine put a phase in `to_validate` or hand `code` over.
  - The precheck before `da` runs after the pilot validated `sheet`, so the send-back overrides the pilot's go.
- **Minimal fix**: (1) Run prechecks at `submit` time. A failure keeps the phase `in_progress` (or refuses the submit) with the findings returned to the session. No pilot-attributed write, no new transition. (2) If a machine transition is kept, add a `system` actor to `Entry.by` and spell it out in RG-76-6/7.

### F-6 [MAJEUR] The caps are counted on launches that never happen automatically
- **Where**: RG-76-7, T-4, T-6.
- **Evidence**: a `da` re-iteration starts from `decide resume` (`chantier.rs:411-416`), and a review fix from `back-code` → `reopen` (`:417-421, 432`). Neither is a `validate`, so RG-76-3 launches nothing. The caps would only refuse hand launches, and the refusal has no error id.
- **Minimal fix**: say the cap is checked in `launch_gate` (`agents_chantier.rs:722`) for every launch, manual or automatic, from `Phase.round` (`da`) and the count of `reopened` entries with phase `code` (fix loop). Name the refusal id (add-only, F-7). Drop "work item in `to_validate`" (F-5).

### F-7 [MAJEUR] Frozen-contract touches are not admitted
- **Where**: §1 "Out of scope … any change to the frozen contract", A-1, A-2.
- **Evidence**: `CONTRIBUTING.md:97-127` lists every store record field, action input, error id and state word that a story adds. Precedent: ST-38a lists the fields `n_sessions, a_session_secs, default_sandbox` of `agents/settings/pilot`. ST-76 adds:
  - the settings fields budget and `check_command` (A-1 (a));
  - alert values (F-4);
  - a cap refusal id (F-6);
  - a confirmation action or input with a size (F-1);
  - possibly a session field `task` (F-2).

  No task updates `CONTRIBUTING.md` or `docs/glossary.md`.
- **Minimal fix**: replace "no change to the frozen contract" with the add-only list, and put the `CONTRIBUTING.md` and glossary update in T-5/T-6.

### F-8 [MAJEUR] The ST-52 task reader sits in the CLI crate; `machine.rs` can't reuse it
- **Where**: T-4 ("task sequencing over ST-52 `Parsed` tasks", reuse "ST-52 `Task`"), architecture row "tasks and rows".
- **Evidence**: `Task`, `Parsed` and `read_state` are in `crates/cli/src/wiring/agents_progress.rs:24, 39, 128`. `crates/agents` can't depend on `crates/cli`.
- **Impact**: as written, T-4 would re-implement the parser.
- **Minimal fix**: a planned move of `Task`/`read_state` into `crates/agents`, with `agents_progress.rs` re-using it. Or have `machine.rs` take plain `(id, status)` pairs built by the wiring. Moot if F-3 cuts RG-76-5.

### F-9 [MAJEUR] The "Full path" list is undefined, and the base zones can be lowered
- **Where**: RG-76-2 ("no file … in a Full path (authorization, presence, executor, launch)"), RG-76-6.
- **Evidence**:
  - The base zones are the union of every `.ctdd/stories/*/zones.toml` at a sha (`crates/diff/src/checkout.rs:87-94`).
  - Full comes only by omission (`zones.rs:84-91`), so any merged story that lists a launch file as `Std` lowers it for every later story.
  - The explicit list is the only guard, and no file defines it. "Frozen-contract list" is a list of types and records, not of paths.
- **Minimal fix**: write the list in the sheet as a constant (at least `crates/agents/src/{chantier,machine,pilot}.rs`, `crates/cli/src/wiring/{agents_session,agents_chantier,agents_exec,agents_pilot}.rs`, `crates/cli/src/serve/presence.rs`), plus one AC on it.

### F-10 [MINEUR] "Retry after a crash" has no path
- **Where**: RG-76-3.
- **Evidence**: a second `decide validate` on a validated phase is refused ("no phase is waiting", `chantier.rs:396-398`), so nothing ever retries.
- **Minimal fix**: say the recovery is a hand launch and that there is no reconciler. The phase-level key of F-2 also stops an orchestrator's hand launch from doubling an automatic one.

### F-11 [MINEUR] YAGNI: `check_command` and the budget
- **Evidence**: `check_command` adds a stored, command-running setting plus a retry loop for what CI and AGENTS.md's local checks already do. The budget (T-7) rests on usage that A-3 says may be unreadable.
- **Minimal fix**: cut `check_command`. Move T-7 to a follow-up story once per-session usage is readable.

### F-12 [MINEUR] The "brief" format is not defined
- **Where**: RG-76-6 ("every task has a brief"), RG-76-5 ("its brief in the prompt").
- **Evidence**: AGENTS.md:54 puts briefs under each task of `04_plan.md`. Here they are bullets under `**T-n**` in `01_story.md`, and the tasks live in `state.json`.
- **Minimal fix**: fix the format the precheck parses (the `**T-n …**` heading and the bullets up to the next heading), with a fixture.

### F-13 [MINEUR] The sheet's note on line 4 is stale
- **Where**: `01_story.md:4`.
- **Evidence**: after merging main, AGENTS.md has "Agents and tokens" (`AGENTS.md:50-55`, one fresh subagent per task, model per role). It is the source of RG-76-5 and should be cited, not denied.

### F-14 [MINEUR] The `sheet` model comes from its first role only
- **Where**: RG-76-3, `sheet` phase.
- **Evidence**: "role = the first role of the phase" means `story-writer`'s declared model writes specs, architecture and plan too.
- **Minimal fix**: state it as deliberate, or make `planner` the first role.

## Holds
- T-1: `validate_cycle` and `cycle_for` (a stored cycle wins) are reused correctly. A-5 holds: existing work items keep their stored phases.
- RG-76-4: `launch_allowed` (`chantier.rs:302-319`) already blocks `codeur` before `sheet` is validated. `decide` is `pilot_only` (`agents_chantier.rs:152`), so a launch made inside it runs under the pilot's gesture.
- `zones.toml`: `chantier.rs`, `machine.rs` and both wiring files are Full by omission. `cycle.rs` and `precheck.rs` as Std are acceptable only once F-1 makes the pilot's confirmation the gate, and F-5 keeps prechecks from advancing anything.
