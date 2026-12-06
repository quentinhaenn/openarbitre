# Functional specifications: ST-38a, Sessions

## Traceability
- Source: `01_story.md`; frame `.ctdd/cadre/02_specs.md` RG-26.1 to 26.6, RG-29.1, RG-21.8, RG-21.10, INV-124, 125, 133, 161, 162, PROP-35, 36, AMB-35, N-19; `s7_replay.md`; `.ctdd/spikes/S7.md`. Code read at `7d54ff7`: `Repo` port (worktree methods are stubs in `Git`), `wiring/agents.rs` (deposit takes `ctx.caller` as session, `verified` always false), `serve/refresh.rs` (30 s source loop).
- Date: 2026-12-06. Status: DRAFT v2 (folds DA iteration 1, F-1 to F-5; v1 in `history/`). Defaults hold until `arbitrations.md` is answered.
- Skill note: the `specificateur` skill returned instructions only; applied by hand, in the ST-37 file layout.

## Glossary
| Term | Definition |
|---|---|
| session | Record `agents/session/<id>` for one agent started by OpenArbitre: chantier, role, models, copy, branch, tool reference, identity digest, sandbox flag, last report, alert flags. |
| report | One observation of a session by the launcher: `(state or none, models?, observed_at)`. `observed_at` = our reading time. |
| `A_session` | Maximum age of a report. Setting, default 30 s. |
| `P_session` | Period of the poll, default 10 s. |
| poll | One run of `agents.session.refresh`: one launcher read for all sessions. |
| live session | A session whose state is not stopped or not found. `unknown` counts as live. |
| held / watched | A rule is held when the tool prevents the violation; watched when it can only report it (RG-26.5). |
| identity | Random 128-bit token given to the session at start; only its digest is stored. |
| capabilities | Subset of `{launch, read_state, send_reply, restrict, stop, resume}` a launcher declares. ST-38a implements `launch`, `read_state`, `restrict`, `stop`. |

## SPEC-US-1: Start a session

**RG-ST38a-1.1 : Start order `@Property`** (RG-26.5, 29.1, 21.10; AC-1.1 to 1.5)
- **External state:** store, git repository, launcher, clock. **Simulators:** real temporary git repo; `SimLauncher` (scripted: accept, refuse, untrusted, hang).
- **Formal:** `start(chantier, repo, role, model?, effort?, sandbox)` does, stopping at the first refusal, with nothing left behind:
  1. `launch ∈ capabilities`; else `launcher_cannot_launch`.
  2. `sandbox = yes ⇒ restrict ∈ capabilities`; else `sandbox_unsupported` (matrix 8 of SPEC-US-26).
  3. under an exclusive lock file `<data>/sessions.lock` (std `File::lock`, held from the count to the insert, **not** across the tool launch): live sessions of the chantier `< N_sessions`, then the record is inserted (state absent, no tool reference); two concurrent starts: one wins; else `session_cap_reached`.
  4. copy and branch created from `base` (input, default the repository's head at launch, stored on the session) by `Repo::worktree_add`; failure: delete the record, refuse `copy_failed`.
  5. identity created, digest stored; per-session files written under `<data>/sessions/<id>/` (mode 0600, outside the copy): the tool-server config (identity in its `env`) and the settings (identity in `env`). Removed with the copy by ST-39.
  6. `Launcher::launch`; refusal or error: remove the copy (`worktree_remove`), delete the record, answer with the tool's reason (`launch_refused`; `repo_not_trusted` when the tool says so). **A refused start is never listed.**
  7. success: tool reference stored, watched rules recorded, answer.
- A crash between 4 and 7 leaves a record without tool reference and a copy: shown `unknown`, handled by the ST-39 inventory. `ponytail:` ceiling named in the code; no recovery here.
- **Input:** `chantier`, `repo` (path), `role` (free text until ST-38b), `model?`, `effort?`, `sandbox` (default: setting, else no), `prompt?`. Not `pilot_only` (launching is not on the RG-25.12 closed list).

**RG-ST38a-1.2 : One copy per session `@Invariant`** (INV-133, RG-29.1)
- **Formal:** `copy(s) = <data>/worktrees/<chantier>/<session>`, `branch(s) = oa/<chantier>/<session>`, `session` unique and generated; `∀ s1 ≠ s2 : copy(s1) ≠ copy(s2) ∧ branch(s1) ≠ branch(s2)`; a copy path is never given to a second session, even after the first ended. Chantier and session names match `[a-z0-9-]+` (path safety).

**RG-ST38a-1.3 : Cap `N_sessions` `@Property`** (INV-161, N-19)
- **Formal:** `|live(chantier)| ≥ N_sessions ⇒ start refused`; default `N_sessions = 4`, a setting changed by a pilot-only action. Unknown sessions count as live. A session starting another is under the same cap.

**RG-ST38a-1.4 : Identity and verified deposit `@Property`** (RG-21.10)
- **Formal:** the session environment carries `ARBITRE_SESSION = <session id>` (plain, as today: the core hands it on as the opaque caller) and `ARBITRE_SESSION_TOKEN = <token>`, read by the agents wiring only; the token is never stored nor echoed (DA F-1); the store keeps `H(token)`. `identify(id, token?)` = the session when the digest matches, else none. At deposit: matching ⇒ `verified = true`; `ARBITRE_SESSION` naming a started session with a wrong or missing token ⇒ refuse `identity_mismatch`; an id naming no started session ⇒ unverified depositor (unchanged, RG-21.10).

**RG-ST38a-1.5 : What the session gets `@Invariant`** (RG-26.5; memory wiring RG-26.7 is ST-42)
- **Formal:** the launched session has OpenArbitre's tool server configured for it alone (the user's other servers excluded), its identity, the chosen model and effort, its copy as working directory, and permission mode `default`, never a bypass mode. Sandbox yes ⇒ the tool's sandbox is on for this session only and its card shows the known limit (writes under `/tmp` allowed, accepted 2026-12-05). A session starting another with the sandbox off while its own is on is refused `sandbox_downgrade` [A7].

**RG-ST38a-1.6 : Stop `@Property`** (capability `stop`; DA F-3)
- **Formal:** `stop(s)` allowed to the pilot or a session of the same chantier; calls `Launcher::stop`; the record stays (state read back as stopped); **the copy and its branch are not removed** (ST-39). Refused `copy_in_use` while a gesture `Authorized` or `Running` references the copy (ST-37 AC-4.3). Stopping an unknown or already stopped session: refused `session_not_live`. Not `pilot_only` (not on the closed list) [A7 covers the same-chantier choice].

#### Case matrix: US-1
| # | Case | Type | State | Expected | Rule |
|---|---|---|---|---|---|
| 1 | Two sessions, one repo | Nominal | — | two copies, two branches | 1.2 |
| 2 | Start at cap | Error | 4 live, `N=4` | refused, nothing created | 1.3 |
| 3 | Two concurrent starts at `N-1` | Edge | 3 live | exactly one succeeds | 1.1(3) |
| 4 | Tool refuses | Error | sim refuses | error; record and copy gone; not listed | 1.1(6) |
| 5 | Repo untrusted | Error | tool says so | `repo_not_trusted` with the one-time instruction; nothing left | 1.1(6) |
| 6 | Sandbox asked, no `restrict` | Error | sim without it | refused | 1.1(2) |
| 7 | No sandbox | Nominal | — | listed "no sandbox" | 1.5 |
| 8 | Deposit with identity | Nominal | started s1 | verified, session s1 | 1.4 |
| 9 | s2 deposits as s1 | Error | both started | `identity_mismatch` | 1.4 |
| 10 | Deposit with no identity | Edge | — | unverified, accepted | 1.4 |
| 11 | Copy path already exists | Error | stale dir | `copy_failed`, record deleted | 1.1(4) |
| 12 | Sandbox turned off by a sandboxed session | Error | s1 sandboxed | `sandbox_downgrade` | 1.5 |
| 13 | Stop a session whose copy has a running gesture | Error | Running | `copy_in_use`, session keeps running | 1.6 |
| 14 | Stop by a session of another chantier | Error | | refused | 1.6 |
| 15 | Token in the store | Error | any deposit | no stored field contains the token | 1.4 |
| 16 | `base` omitted, repo detached | Edge | | copy at the repo head, base stored | 1.1(4) |

## SPEC-US-2: Real state

**RG-ST38a-2.1 : State is a function of the report `@Invariant`** (INV-124, RG-26.1)
- **Formal:** `state(s, now) = report.state if a report exists ∧ now − report.observed_at ≤ A_session, else unknown`; `state ∈ {active, waiting_permission, inactive, stopped, not_found, unknown}`; any state may follow any other; no report ⇒ unknown, never active; age exactly `A_session` is fresh.
- **Mapping** (adapter, from S7): `waitingFor = "permission prompt"` ⇒ waiting_permission; `status busy` ⇒ active; `status idle`, or `state done|blocked` with a live process ⇒ inactive; `state stopped|failed` ⇒ stopped; anything else or an unparsable entry ⇒ unknown **and the rule "state vocabulary" is watched**.

**RG-ST38a-2.2 : Permission wait alerted in under 60 s `@Property`** (PROP-35, RG-26.2)
- **Simulator:** `SimLauncher` + clock; the sim moves a session to waiting_permission at `t`.
- **Formal:** with `P_session + T_read < 60 s`, the alert is raised at the first poll after `t`, so `≤ t + 60 s`; exactly one alert per entry into waiting_permission (re-armed by leaving it); background sessions included. The alert is a field on the session record written in the poll's transaction, readable by `agents.session.list` and the existing alert surface (A5).

**RG-ST38a-2.3 : Stopped and not found `@Property`** (PROP-36, RG-26.4, RG-21.8)
- **Formal:** a successful read where the session is `stopped|failed` ⇒ listed stopped; a successful read where a started session with a tool reference is absent ⇒ `not_found` and alert `session introuvable` (once); **a failed or unparsable read changes nothing except the age of reports** (AC-2.6). A `not_found` session stays listed while a gesture references it; **no gesture, answer or copy is deleted by this rule** (RG-G7). The "answer not delivered" alert of RG-21.8 belongs to ST-38b/ST-44.

**RG-ST38a-2.4 : Listing `@Invariant`** (INV-125, RG-26.3)
- **Formal:** each listed session exposes `chantier, role, model_assigned, model_effective (unknown if unreported), state, sandbox, watched[], alert, tool`. `agents.session.list` is read-only.

**RG-ST38a-2.5 : The poll is bounded and never overlaps `@Invariant`**
- **Formal:** the launcher read is killed after `T_read` (default 8 s); one poll at a time; a failure is logged and the loop goes on (as `refresh.rs`); a poll writes only what changed.

#### Case matrix: US-2
| # | Case | Type | Input | Expected | Rule |
|---|---|---|---|---|---|
| 1 | Permission wait | Nominal | report at t | alert ≤ t+60 s, once | 2.2 |
| 2 | Silent tool | Edge | no report | unknown | 2.1 |
| 3 | "Active" 3 h old | Edge | age > A | unknown | 2.1 |
| 4 | Age = `A_session` | Boundary | | fresh | 2.1 |
| 5 | Permission to inactive | Edge | jump | inactive | 2.1 |
| 6 | Stopped, present | Edge | | stopped | 2.3 |
| 7 | Vanished | Edge | absent in a good read | not_found + alert, gestures kept | 2.3 |
| 8 | Read fails | Error | tool errors | unchanged, ages to unknown, not `not_found` | 2.3 |
| 9 | Unknown vocabulary | Error | new value | unknown + watched | 2.1 |
| 10 | Wait seen over 3 polls | Edge | | one alert | 2.2 |
| 11 | Wait, active, wait | Edge | | two alerts | 2.2 |
| 12 | Read hangs | Error | sim hang | killed at `T_read`, next poll runs | 2.5 |
| 13 | `serve` not running for a while | Edge | no poll | states age to unknown, nothing else changes | 2.1 |

## SPEC-US-3: Held or watched

**RG-ST38a-3.1 : A capability gap marks the rule `@Invariant`** (INV-161, RG-26.5)
- **Formal:** `∀ rule ρ requiring κ, κ ∉ capabilities(tool) ⇒ ρ ∈ watched(session)` with a reason. For Claude Code now: `reply to a running session` (no path, S7), `resume with link` (ST-38b), `freshness of the tool's own report` (A4), `model_effective` (not reported), and `state vocabulary` only while a value is unknown. No rule or display names a tool (RG-G10): the tool is a field, capabilities come from the launcher.

#### Case matrix: US-3
| # | Case | Expected |
|---|---|---|
| 1 | Sim launcher without `send_reply` | reply rule watched on each session, with reason |
| 2 | Sim launcher with every capability | no watched rule |
| 3 | Unknown state value read | "state vocabulary" watched appears, clears when a known value returns |

## Dependencies
| Dependency | Type | Impact |
|---|---|---|
| `Repo::worktree_*` real implementation in `Git` (stubs today) | Internal, this story | blocking |
| ST-07 MCP config (`arbitre mcp`, `ARBITRE_SESSION`) | Internal, merged | blocking |
| Refresh seam in `serve/refresh.rs` (ST-36) | Internal | one registration line |
| `claude` CLI, login, trusted repo | External | adapter contract test local only |

## Conflicts and ambiguities
| # | Description | Proposed resolution |
|---|---|---|
| [CONFLICT-1] | RG-26.1 `A_session` 30 s vs the 30 s `PACE` of `refresh.rs`: states would age to unknown between polls | own loop, `P_session = 10 s` (minor point M1) |
| [CONFLICT-2] | AMB-35 (a) "role in the current phase" needs chantiers and phases (ST-39) | A1 |
| [AMBIGUITY-1] | "fresh" = our reading time; a hung session the tool still calls busy stays active | A4 |

## Candidate invariants
### @Invariant
- `INV-ST38a-1` : state = fresh report else unknown, never active by default (2.1)
- `INV-ST38a-2` : copy and branch unique per session (1.2)
- `INV-ST38a-3` : a rule whose capability is missing is watched and displayed (3.1)
- `INV-ST38a-4` : never a bypass permission mode; sandbox downgrade refused (1.5)
- `INV-ST38a-5` : a failed read never yields not_found (2.3)
- `INV-ST38a-6` : the identity token appears in no stored field and no output (1.4)
### @Property
- `PROP-ST38a-1` : permission wait alerted ≤ 60 s, once per wait; `SimLauncher` + clock (2.2; PROP-35)
- `PROP-ST38a-2` : at most `N_sessions` live per chantier under concurrent starts; real store (1.3; INV-161)
- `PROP-ST38a-3` : a refused start leaves no record, no copy, no listed session; `SimLauncher` refusals at every step (1.1)
- `PROP-ST38a-4` : stopped-present listed; vanished keeps its gestures (2.3; PROP-36)
- `PROP-ST38a-5` : identity of s1 used by s2 is refused (1.4; RG-21.10)
