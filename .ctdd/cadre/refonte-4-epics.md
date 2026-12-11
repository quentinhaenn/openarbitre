# Refonte, chantier 4: C-TDD compiler (`crates/ctdd`) and agent governance and router (`crates/agents`)

Source: `.ctdd/cadre/audit-2026-12-09.md` chapter 4 (4.1 to 4.3), Designs C and D, Part III chantier 4. Rules: `docs/decisions/engine-first-refonte.md`, `docs/decisions/tests-first-coder.md`. Planning only: ids ST-130 to ST-139 all used. Everything is revocable.

Method per epic: the owner session writes each story's skeleton and its red tests per task (named in each `04_plan.md`), in its own commit; then ONE fresh coder agent makes the whole epic green without touching a test; the owner runs `git diff --name-only <start>..HEAD` on return.

## Audit verdicts (chapter 4)
| Finding | Verdict | Story |
|---|---|---|
| 4.1.1 specs may omit RG/INV | confirmed for INV/CASE; RG already refused (`precheck.rs:34`) | ST-130, 131 |
| 4.1.2 plan may not cover 100% | confirmed for INV; RG partly false | ST-131 |
| 4.1.3 architecture/zones not compiled | confirmed | ST-133 |
| 4.1.4 skeleton to code black hole | confirmed | ST-132 |
| 4.1.5 keys unscoped | confirmed (4 categories) | ST-134 |
| 4.1.5 symlinks in `agents_story_docs.rs` | false: file absent, `agents_phase_docs.rs` already refuses symlinks (`agents_progress.rs:312-330`) | none |
| 4.2 static role mapping | confirmed (`role.rs`, `agents_session.rs:803-808`) | ST-137, 138 |
| 4.2 no quota use | confirmed; the file is `limit.rs` | ST-138 |
| 4.3.1 empty `ARBITRE_SESSION` skips gates | confirmed (`call.rs:16`, `mcp/call.rs:134`); residual for shell-holding roles by design | ST-136 |
| 4.3.2 `session.register` | false: no such action | none |
| 4.3.2 `session.send` `origin: "system"` | false: pilot only, origin literal `pilot` | none |
| Part III "add `ARBITRE_SESSION_TOKEN`" | already exists (`agents_session.rs:46`) | none |
| 4.3.3 env leak | confirmed (`claude_code.rs:38`) | ST-135 |
| 4.3.3 option injection | partly false (prompt after `--`, model validated); resume message confirmed | ST-135 |
| 4.3.3 kill without process group | false for the envelope (`agents_exec.rs:518`), confirmed for the adapter (`claude_code.rs:202`) | ST-135 |
| Part III pre-injection of the code pack | confirmed missing, blocked on chantiers 2 and 3 | ST-139 |

## Epics, stories, tasks
### E4.1 The compiler (`crates/ctdd`, new pure crate; audit order 1)
Replanned on 2026-12-10 from the language design `.ctdd/cadre/ctdd-lang/lang.md` (decisions L-1 to L-25, two spikes in `ctdd-lang/spike/`). The old markdown extractor plan (ST-130 to ST-133 of PR #384) is withdrawn; its ids are reused, ST-163 is new.
- ST-130 the `.law` front end: T-1 crate and lexer, T-2 parser and tree, T-3 canonical form and hashes.
- ST-131 static checks: T-1 sorts, T-2 model and steps, T-3 exploration and findings (model checking).
- ST-132 binding and `.spec`: T-1 codegraph members and law tags, T-2 port and resolution, T-3 traceability and drift (story task parsing moves from `agents/sheet.rs`), T-4 `.spec` printer and boundary examples, T-5 `arbitre law compile` and the agents sheet precheck.
- ST-133 runtime and verdicts: T-1 `law::when` / `law::examples` (feature `rt`), T-2 verdicts, T-3 `arbitre law verify`.
- ST-163 lock and contract: T-1 `skeleton_lock` (sealed tests by codegraph `body_hash`, law files by hash, red check), T-2 check at code submit (`verify_task_bounds` for files), T-3 compiled contract and `rule_untested` in Decision-Diff.
- Method (as chantier 3): one owner session writes every skeleton and red test of the epic, story by story, in red commits; then one fresh coder per story, in order 130, 131, 132, 133, 163, each reading only its plan, its red commit and the `lang.md` sections its plan names. One PR for the epic.

### E4.2 Governance and confinement (`crates/agents`, audit order 2)
- ST-134 store keys scoped by project (light, size L): T-1 key helpers and project seam, T-2 chantier and its readers (end, progress, wake, worktree path), T-3 epic, milestone and verdict, T-4 legacy adoption. Rewritten 2026-12-10 after the devil's advocate.
- ST-135 launcher and process hardening (full): T-1 env sanitiser (no `ARBITRE_SESSION_TOKEN` in the keep list), T-2 dash-led resume message (one-space prefix, no `--`), T-3 process group kill (reuses `lease.rs` `signal`, no `libc`).
- ST-136 confinement gate in the dispatcher (full, size S): T-1 gate moves into `Dispatcher::call`, T-2 `agents.orchestrator.thread` becomes `pilot_only`. `Principal` unchanged; no principal-from-token task (wrong claims already refused `identity_mismatch`).
- Closing: the coder receives the three skeletons, the red tests of ST-134..136, order 134, 135, 136; chantier 1 (`Principal`, `Dispatcher`) is on `main`.

### E4.3 Difficulty router (`crates/agents/src/router.rs`, audit order 3)
Rewritten 2026-12-11 against `main` 326169d2 after the devil's advocate (15 findings) and the pilot decisions below.
- ST-137 three-tier router, pure (light): T-1 task, base tier, escalation (Opus only for a devil's-advocate or review pass in `Full`; a `codeur` rises one tier per 3 failed passes, exhausted after 9 from Tier 1), T-2 tier to declaration, pins and `ModelSource::Router`.
- ST-138 quota mode, router inputs, launch wiring (full): T-1 quota mode and gate (pure), T-2 tier settings (`agents.settings.tier`, stored `tierN_model`/`tierN_effort`), T-3 `agents.role.unset`, T-4 router inputs read in `launch_gate` (failed passes derived from history and sessions, sheet zone, skeleton lock, fan-in by distinct crates), T-5 launch wiring after `launch_gate` (no `machine.rs` change; `tier` on the session record and list).
- Closing: the coder receives `router.rs` and wiring skeletons and all red tests of ST-137 and ST-138; reads those only.

### E4.4 Context pack (audit chantier 4 item 2, last bullet)
- ST-139 one code pack per codeur code-phase launch (full), replanned 2026-12-11 after the devil's advocate: T-1 `pack::render` (pure; caps tests 5000, code 4000, spec 2000, memory 1000; per-line strip; fencing), T-2 assembler in cli (sealed test bodies, cited `.spec` rules, signatures from the base tree, memory inputs), T-3 real sources and attach in `launch_of` (machine and hand launches; the reviewer gets no pack, it queries the knowledge graph itself). No machine change, no new action.
- Closing: the coder receives the `pack.rs` and `agents_pack.rs` skeletons and the red tests.

## Dependencies on other chantiers
| Story | Needs | Kind |
|---|---|---|
| ST-130, 131 | nothing | free to start now |
| ST-132 | ST-130, 131; codegraph (chantier 2) | hard |
| ST-133 | ST-132 | hard |
| ST-163 | ST-132; chantier 2 `verify_task_bounds`, `body_hash` (on `main`) | hard |
| ST-135 | nothing | free to start now |
| ST-137 | nothing (`fan_in` is a plain number) | free to start now |
| ST-134 | nothing in chantiers; Open question 1 of its story (where `agents` learns the project list) | pilot decision before the skeleton |
| ST-136 | chantier 1 `Principal` and `Dispatcher` (on `main`) | satisfied |
| ST-138 | ST-137; chantier 2 `arbitre_diff::radius`, `checkout::read_tree` (on `main`); chantier 1 `Principal` (on `main`) | satisfied; `fan_in` `None` gives Tier 2 |
| ST-139 | ST-163 (lock), chantier 2 `code.slice`, chantier 3 `memory.context_for`, ST-138 launch wiring | satisfied (all on `main`); plan rewritten 2026-12-11 |

Suggested order: E4.1 (130, 131, 132, 133, 163), then 135, 134, 137, 138, 136, 139.

## Open questions for the pilot
1. `crates/ctdd` is a pure foundation-level crate used by `agents`, `cli` and `diff` (ST-163): acceptable under "modules depend on the foundation only"? (Plan assumes yes, a foundation amendment; it depends on `sha2` only.)
2. Resolved 2026-12-11: Tier 3 is `opus/medium` (standing rule), settable; Opus only for a devil's-advocate or review pass in `Full` (`AGENTS.md` "Model per role").
3. Resolved 2026-12-10: no `libc`; the group kill reuses `lease.rs` `kill_args`/`signal`.
4. Resolved 2026-12-10: no `--`; a dash-led resume message gets a one-space prefix (S7 shows no evidence `--` works there).
5. Resolved 2026-12-10: the pilot's no-session terminal stays `LocalCli` until chantier 5 (it already is); with the thread `pilot_only` (ST-136) it reads threads through the interface only until then.
6. Resolved 2026-12-11: no fan-in threshold (fan-in only keeps a `codeur` out of Tier 1); Tier 1 allows `Std` with no caller in another crate.
7. Resolved: `verify_task_bounds` stays in `crates/diff` (chantier 2, on `main`); ST-163 calls it.
8. Resolved: the language is `lang.md`; tasks keep `Files` and cite law ids.

## E4.1: for the pilot at the end (2026-12-10)
- Decisions taken while coding, recorded in `lang.md`: `from_code` kind for an equality with no evidence (no `sort_unknown` in pass 2); `\rigor` in the `.spec` header; `\at` for absolute deadlines (L-21, 45 keywords); path deadlines have no static probes (lang 8).
- `\unless` after an invariant's scope canonicalizes as `\except`: the two give one hash (lang 4.4 gives them one meaning).
- `law compile` writes the `.spec` despite name or trace errors and prints them; `--check` refuses on any error, drift or missing `.spec`.
- `law verify` runs `cargo clean -p <crate>` when the target directory lies outside the repository (a same-named test binary is otherwise reused across repositories); it slows a shared target directory.
- `skeleton_lock` is written to the copy's `state.json`; the skeleton session must commit it, since the code submit reads it at the skeleton's base commit. `run_sealed` (one `cargo test` per sealed test) has no end-to-end test yet.
- `rule_untested` matches a check to its symbol by suffix in `diff/summary.rs` (`ponytail:`): two tests with the same local path in two crates would collide.
- ST-139 (prompt pack) still cites the old ST-130/132 and must be planned again.

## E4.2: pilot decisions (2026-12-10)
- Group kill without `libc`, reusing `lease.rs`; the no-session terminal stays `LocalCli` until chantier 5 (it already is on main).
- ST-134: the project list reaches `agents` as a field of `Context`, filled by the CLI at each call from the chantier 3 registry (contract change, thawed). Legacy records with two or more projects stay read-only and listed, refused `legacy_unscoped` on write, no adoption gesture. One story, one coder.
- Accepted planner choices: optional `project` input with `name_ambiguous` on a bare name held by two projects; new worktree paths gain a `p-<hex>` first segment.

## E4.2: for the pilot at the end (2026-12-11)
- `agents.orchestrator.thread` is declared `mutating` although it reads: the catalogue rule makes every `pilot_only` action mutating. Fixing the declaration means relaxing that rule in `core` (later, with chantier 6).
- The confinement gate in `Dispatcher::call` lets `identity_mismatch` through for `agents.*` actions: the action refuses and records it, as before.
- The pilot's thread read was removed from the CLI tests (no pilot surface there); the in-crate tests keep the content.
- ST-134: about 200 existing tests had no project in their setup; the owner registered the test repo's project in the shared helpers (no assertion changed), then rewrote 6 expectations the design changes (scoped keys, `p-<hex>` worktree segment, `project` in show, `project_required` for an epic on an unowned repo).
- ST-134 coder: `merge_gate` keeps a two-argument wrapper for tests only; `epic open` resolves a dependency in the project first, then in the others.

## E4.3: pilot decisions (2026-12-11)
- The tier table follows `AGENTS.md` "Model per role": Opus (Tier 3) only for the devil's-advocate and review passes in zone `Full`; plans and implementation stay Sonnet (Tier 2); mechanical work Haiku (Tier 1). A `codeur` reaches Opus only by escalation. Tier 3 effort is `medium` (standing rule); the tiers stay settable.
- New pilot-only action `agents.role.unset`: a pin stays first while it exists; unsetting it returns the role to the router.
- `setup` stays Sonnet (today's hard-coded behaviour, not routed).

## E4.3: pilot amendments (2026-12-11)
- Tier 1 default is `haiku/medium` (all Tier 1 launches), settable.
- Codeur escalation: a failed pass is a code session that ends without its submit clearing the prechecks (ST-163 lock check, code precheck) or a code phase reopened by the review (`back-code`); a quota-stall resume does not count. The tier rises by one per 3 failed passes at the same tier (`min(3, base + failed / 3)`); after 3 failed passes at Tier 3 the launch is refused `escalation_exhausted` and the work item raises `cap_reached` (existing alert path) for the pilot's arbitration and cause analysis. The count is derived from history entries and session records, nothing new is stored.
- Tier 1 for a `codeur` no longer limits the file count: sealed skeleton, zone not `Full`, `fan_in == Some(0)`.
- Owner amendment: a code session the pilot stops by hand is not a failed pass (a pilot decision). The session record gains `stopped_by` (`pilot` or `agent`), written by `agents.session.stop`.
- Decision 2026-12-11: for phase `code` the launch cap is replaced by the escalation: a `codeur` goes one tier up every 3 failed passes and is refused `escalation_exhausted` (alert `cap_reached`) only after 3 failed passes at Tier 3. ST-138 removes the code arm of the cap and `cap_code`; the count restarts from the base tier at the pilot's decision after exhaustion (stored `failed_base`). The `da` cap is unchanged.

## E4.3: for the pilot at the end (2026-12-11)
- The code-phase launch cap is replaced by the escalation (`escalation_exhausted` raises `cap_reached`); the `da` cap is unchanged.
- Fan-in reads the tree at each codeur launch (`ponytail:`, cache by base sha later); with no diff base, every symbol of the sheet's files counts as changed.
- codegraph does not follow `pub use` re-exports: callers through a re-export are not counted, so fan-in may under-count (a codeur may start at Tier 1 where Tier 2 fits; escalation corrects).
- Four old tests expected an undeclared role on the tool default with a `RoleUndeclared` alert; the owner rewrote them to the routed model with no alert.
- Economy lowers a closed codeur even when fan-in is unknown (quota first; escalation corrects).

## ST-139: pilot orientations for the replan (2026-12-11)
- The pack carries the `.spec` (canonical rules, sorts, resolutions, boundary examples, checks), not the `.law`.
- One pack per phase, not per task: the machine starts one codeur per code phase; when a pack is too big or a task too hard, the answer is shorter stories, not a machine change.
- Inputs that now exist: `skeleton_lock` (ST-163) for the sealed tests, `code.slice` (chantier 2), `memory.context_for` (chantier 3). Rediscussed with the pilot when planned.

## ST-139: pilot decisions and for the pilot (2026-12-11)
- Caps tests 5000, code 4000, spec 2000, memory 1000, total 12000; cut order memory, spec, code, tests last. The caps add up to 12000, so the total is never exceeded and the cut order is vacuous: the plan keeps per-block caps only. Raise a cap and a total mechanism becomes needed.
- The reviewer gets no pack. Checked: `arbitre.kg.read`, `.search`, `.context-for` (`kg.rs:346-349`) check no role and reviewer sessions are not tool-confined (`--tools` only for setup and triage), so no follow-up is needed.
- The sheet the machine parses is `01_story.md` (`route_in`), not `04_plan.md`: tasks of a full-cycle plan live there only if the sheet lists them.
