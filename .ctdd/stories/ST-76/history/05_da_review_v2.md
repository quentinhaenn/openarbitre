# ST-76: Devil's advocate review (independent, pass 2)

Read: `01_story.md` v2, `arbitrations.md`, `zones.toml`, `history/05_da_review_v1.md`, `AGENTS.md`, `CONTRIBUTING.md`, and the code: `crates/agents/src/{chantier,session}.rs`, `crates/cli/src/wiring/{agents_chantier,agents_session}.rs`, `crates/cli/src/serve/{gate,routes}.rs`, `scripts/lib/{judge,mutation}.py`, every `.ctdd/stories/*/zones.toml`. Base: `origin/st-76/story` at `697d5ed`.

## Verdict: BLOQUÉ

v2 closes the gate questions: only the pilot, behind presence, gets Light (F-1), the key is stored (F-2), prechecks refuse a submit and write nothing as the pilot (F-5), the contract additions are listed (F-7). The per-task chain (RG-76-5) is still not executable: it contradicts its own live-session rule, and the launch path it reuses creates and deletes copies per session (F-15). Fixes are short sheet amendments, no new design.

## Pass-1 findings

| # | Status | Evidence |
|---|---|---|
| F-1 | RESOLVED | RG-76-2: created Full; `cycle`/`size` only on `decide validate sheet`, a `pilot_only` action (presence: `gate.rs:280` `window`, `routes.rs:274` refuses it elsewhere); `light_not_allowed`. |
| F-2 | RESOLVED | RG-76-7: add-only session fields `phase, round, task`, checked under the lock in `reserve` (`agents_session.rs:713`). `round` moves on submit (`chantier.rs:345`) and on A-9 retries. |
| F-3 | PARTLY | Copy, trigger and freeze are now stated, but see F-15 (contradiction, copy reuse), F-16 (direct submit), F-17 (no task cap, freeze reads agent-writable text). |
| F-4 | RESOLVED | RG-76-8: text kinds, old values decoded, cleared by a pilot decision, schemas named. |
| F-5 | RESOLVED | RG-76-6: prechecks at submit, refusal only; the last task's submit is the session's own, no new actor. |
| F-6 | PARTLY | Caps in `launch_gate` for every launch, id `cycle_cap_reached`. But a fix round has no launch: see F-19. |
| F-7 | RESOLVED | §3 "Contract additions", T-7. Gaps are minor (F-23). |
| F-8 | RESOLVED | The machine reads `agents/plan/<work item>`, never a copy's `state.json`; parser new in `crates/agents`. |
| F-9 | PARTLY | List written (RG-76-9) under `scripts/`. Its AC conflicts with six merged `zones.toml` (F-20). |
| F-10 | RESOLVED | No reconciler; retry by `decide resume` / `task-set todo`, both bump `round` (A-9). |
| F-11 | RESOLVED | `check_command` and budget cut (§1, A-1). |
| F-12 | RESOLVED | Task format fixed (RG-76-5); this sheet's tasks follow it and cover RG-76-1..10. |
| F-13 | RESOLVED | `01_story.md:4` cites AGENTS.md "Agents and tokens". |
| F-14 | RESOLVED | `planner` first, stated deliberate (RG-76-1). |

## New findings

Numbered from F-15: F-10 to F-14 are pass 1's minors.

### F-15 [BLOQUANT] The task chain contradicts its live-session rule, and the launch path cannot reuse a copy
- **Where**: RG-76-5 bullets 2 and 3, T-8.
- **Evidence**:
  - "No task session starts while another session of the work item is live" vs "On `done` the machine launches the next `todo` task": the session calling `agents.chantier.task done` is live when it calls. Either the next launch is refused by the rule, or two sessions write the same copy.
  - `launch_of` always runs `worktree_add(repo, copy, branch)` (`agents_session.rs:790`) with a copy path and branch derived from the new session id (`copy_path`, `session.rs:314`). Reusing a copy is a launch variant the plan does not name.
  - `undo` removes the copy when a launch fails (`agents_session.rs:825`). A failed launch of task k on the shared copy deletes the unpushed work of tasks 1..k-1.
- **Minimal fix**: state that `done` stops the reporting session (under the launch lock, `stop_live`) before the next launch; name the copy path and branch per work item (stored in `agents/plan`), a launch that skips `worktree_add` when the copy exists, and an `undo` that never removes a copy it did not create. One AC each.

### F-16 [MAJEUR] A codeur session can submit `code` and skip the frozen plan
- **Where**: RG-76-5, RG-76-6 (submit of `code`).
- **Evidence**: `submit` accepts any session whose role is allowed in the current phase (`chantier.rs:322-353`); a task session is `codeur`. Nothing requires every task `done`. A hand launch in `code` with an empty `task` gets its own key and is not bound to the sequence. Also undefined: the task's state when the last `done` triggers a submit refused by a precheck (stored `done`, nothing left to launch: dead end).
- **Minimal fix**: precheck at submit of `code`: every task of the frozen plan is `done`. Launches in `code` take their task from the machine (first `todo`), never empty. A last `done` whose submit fails is refused and the task stays `in_progress`.

### F-17 [MAJEUR] The freeze reads agent-writable text at gesture time, with no cap on the number of tasks
- **Where**: RG-76-5 bullet 1, A-10.
- **Evidence**: the sheet session can still push to its branch after its submit; the plan is parsed at `validate`, so the stored tasks may differ from what the pilot read. The answer lists them only after the gesture. The task count is unbounded (2000 characters bounds a brief, not the list), so the chain the pilot approved has no ceiling. The repository already binds a gesture to what was shown (`seen.fingerprint`, `gesture_changed`, `gate.rs` `go`).
- **Minimal fix**: `show` returns a digest of the parsed plan; `decide validate sheet` carries it and is refused on mismatch (A-10's alternative). Add a constant cap on tasks (refused `precheck_failed` above it).

### F-18 [MAJEUR] Which branch a launched phase starts from, and what its prompt says, is undefined
- **Where**: RG-76-3, RG-76-5, A-10.
- **Evidence**: every launch copies the repository head and refuses any other base (`base_of`, `agents_session.rs:691-708`, `base_unsupported`). Each session has its own branch. So the `da` copy has no `01_story.md`, the `code` copy has neither sheet nor skeleton, and "the head of the sheet's branch" (A-10) is ambiguous once `sheet` had two rounds. RG-76-3 defines the role and model of an automatic launch, not its prompt.
- **Minimal fix**: state the branch each phase continues from (the last submitting session's branch of the previous phase) and that the machine's prompt names it, or that each phase's PR merges before the next launch. Freeze reads the branch of the session whose submit is being validated.

### F-19 [MAJEUR] A review send-back (`back-code`) launches nothing
- **Where**: RG-76-7 (fix loop), RG-76-3.
- **Evidence**: `back-code` calls `reopen` (`chantier.rs:432-449`): `code` is `in_progress`, every task is `done`. RG-76-3 launches only on `validate`, RG-76-5 only the first `todo` task. The cap counts rounds nobody launches. `task-set todo` reruns an old brief without the review's findings.
- **Minimal fix**: on `reopen code` the machine launches one fix session (task `fix-<round>`, the pilot's note and the review locator in the prompt), counted by the cap. Or state that the pilot uses `task-set todo` with a note, and carry the note to the prompt.

### F-20 [MAJEUR] RG-76-9's AC turns six merged zones files red, and the raise is wider than stated
- **Where**: RG-76-9, T-1.
- **Evidence**: the judge reads every `zones.toml` of the head (`judge.py:34-41`, strictest zone, `mutation.py:73-78`). Listed `Std` today: `agents_session.rs` (ST-38a, ST-42, ST-49, ST-60 `zones.toml`), `agents_pilot.rs` (ST-44), `crates/agents/src/pilot.rs` (ST-61). "A story `zones.toml` listing a Full path as `Std` is red" then fails every PR. And if the list overrides first, base and head both read Full and the AC can never be red. The sheet names only ST-42 and `agents_session.rs`.
- **Minimal fix**: the rule judges only `zones.toml` files the PR changes (or the override alone, and the AC is "zone_of returns Full"). Name the three files raised from `Std` to `Full`.

### F-21 [MAJEUR] `file_not_planned` refuses files the cycle itself writes
- **Where**: RG-76-6, submit of `code`.
- **Evidence**: AGENTS.md has the implementing agent update `.ctdd/stories/<id>/state.json` per task, and A-13 keeps it. T-9 rebuilds `crates/web/dist` (generated files). A new module edits `lib.rs`; a test file sits next to its source. None is in a task's `Files` unless listed by hand.
- **Minimal fix**: exempt `.ctdd/stories/<this story>/`; `Files` entries are patterns (as zones), so `crates/web/dist/**` covers the build.

### F-22 [MINEUR] PR 1 is neither inert nor Std
- T-2 replaces the default cycle on merge (new work items get `sheet, da, skeleton, ...` while nothing launches them) and edits `chantier.rs`, `agents_chantier.rs` (Full list); T-4 edits `crates/diff/src/{zones,checkout}.rs` (Full by omission). §4 gives the skeleton review to PR 2 and 3 only. **Fix**: PR 1 gets it too, or T-2 moves to PR 3.

### F-23 [MINEUR] Contract and text gaps
- `zone_not_on_base`, `file_not_planned` (reason or finding words) and the widened `decide resume` (A-9: accepted on an `in_progress` phase) are not in §3 "Contract additions".
- RG-76-2 still tests planned files against "the frozen-contract list (`CONTRIBUTING.md`)": that list holds records and ids, not paths (pass 1, F-9). Drop it; the Full-paths list does that job.
- The rule-id precheck (`RG-n-m`) would require cross-references such as `RG-ST39-1.4` in a task. Limit it to this story's prefix.
- `agents/plan` stores `cycle`, already the work item's phases (one source per fact). Reopening `sheet` refreezes: the statuses of `done` tasks are not stated.

## A-12 (next task without a fresh presence gesture)

Acceptable. The chain only runs tasks the pilot froze under presence, in role `codeur`, one at a time, under the caps; it can never advance a phase (the last `done` ends at `to_validate`, the pilot still validates). A gesture per task would turn the machine back into a hand orchestrator. Condition: F-16 and F-17, so that the chain is exactly the one the pilot saw, and cannot be cut short by a direct submit.

## Holds
- Module rule: `crates/agents` depends on `arbitre-core` only (`Cargo.toml`); `propose` takes `Facts` built by the wiring from `crates/diff`.
- Caps and key in `launch_gate`/`reserve` cover hand and automatic launches alike; restart-safe since the key is stored.
- Presence: every new pilot input (`cycle`, `size`, `task-set`) rides on `pilot_only` actions; sessions cannot reach them.
- Phase gates: `launch_allowed` (`chantier.rs:302-319`) unchanged; Light needs the pilot and a proposal that allows it.
