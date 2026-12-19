# A · Framing 2 — Gaps and contradictions

[Audit](01-audit.md) · Revision 3.4 (after three [devil's advocate](06-da-review.md) passes, the Codex review, the A × B cross-review and the A × B × C review: G-T8, G-T9 added in revision 2, G-T9 and G-E3 revised in revision 3; treatments of G-T1, T2, T7, E1, E2, Q1, Q2, P2, G4, G5 revised). Each gap cites its evidence in [01](01-audit.md). **MVP**: `required` blocks the brief's outcome ("failure or silence by an agent never counts as validation"; "the pilot knows who owes the next action"); `optional` can wait without a false claim, provided the limit is shown. Treatments are refined in [03](03-requirements.md) (requirement ids in the last column).

## G-T · Transitions and stale decisions

| Id | Gap | Impact | Evidence | Treatment | MVP | Req |
|---|---|---|---|---|---|---|
| G-T1 | `decide` carries no decision id, round or head: a `validate` sent from an old screen validates whatever phase is now `to_validate` (round 2 the pilot never saw). Only `validate` of `sheet` is bound (sheet digest) | A pilot approval can cover unseen work | 01 §3.1, `AC:892-900`, `CH:505` | Every pilot event names the revision `rev` it saw (and `validate` the submission digest); mismatch refused `rev_stale`; the same event replayed returns the recorded outcome | required | RA-T2, RA-T3 |
| G-T2 | `submit` accepts any verified session of the work item in a role of the current phase: an ended session or a session of an older round can hand the phase over | A stale or concurrent agent claims completion | `AC:1690`, `CH:392-405` | Only the session of the current attempt, still unreleased, may act on the work item; others refused `session_fenced` | required | RA-S4, RA-T4 |
| G-T3 | `launch_allowed` ignores the phase state: a hand launch is accepted while the phase waits for the pilot | Work restarts before the pilot decides | `CH:372-389` | Launch only on `in_progress`; `to_validate` refuses `phase_waiting` | required | RA-W3 |
| G-T4 | The skeleton lock is written into a file of the copy during the precheck, before the transition, and a failed write is ignored (`drop`) | The test-protection guarantee can silently not exist | `AC:1802` | The lock is part of the hand-over: written in the same apply as the `submitted` entry (ST-197 RG-197-11) | required | RA-G4 |
| G-T5 | `reopen` and `abandon` do not stop or fence sessions of the phases they close; a submitter keeps running after its hand-over | Commits on a stale base, cost, agents acting on closed phases | `CH:590-608`, 01 §3.1 | A transition that closes a phase **fences** its sessions (their phase actions are refused) and asks them to stop; the copy's later commits are ignored by the next phase and cannot merge (G-T9) | required (fence), optional (automatic stop) | RA-S4, RA-S6 |
| G-T6 | The `ph-` decision item and the record's `decision` field can diverge (`settle_end` clears the field; items are closed only through it) | A "needs you" item without a live decision, or the reverse | `AC:2040-2049` | One writer, same apply (kept); the reconciler reports any mismatch | optional | RA-R3 |
| G-T7 | Rule edits after the sheet is validated are detected only at code submit, only for domains cited by a sealed skeleton; validated phases and verdicts are never invalidated | A plan validated against a law that no longer holds | 01 §6 | The sheet validation records the law hashes it saw; a later change is shown as "law changed since the plan" and blocks code submit in Full until the sheet is reopened (`back-sheet` from a phase waiting for you, `reopen sheet` otherwise), where `law_locked` does not already refuse | required | RA-G5 |
| G-T8 | The launch key `(phase, round + 1)` repeats after `amend` (phases rebuilt with `round = 0`), so a re-added phase is refused `launch_exists` by old records and its old sessions are not told apart from new ones | A re-planned work item cannot launch, or a stale session acts on it | `CH:634-646`, `AC:1929-1932` | An attempt is identified by the `rev` of the entry that put the phase in progress | required | RA-T1, RA-E2 |
| G-T9 | `prs.merge` consults no cycle gate, and the gesture gates do not check the PR head against the last validated submission | A PR whose phases are not validated, or with code pushed after the hand-over, merges through Anvil | `prs.rs`; `agents_exec.rs:220-232` | A cycle-gate function (phases validated, PR patch identity = last validated or rebound patch) consulted by every Anvil merge path; for `prs.merge` through B's merge gate (Q-B1), merging through B's `merge_verdict` (joint task with B.3); an unchecked `prs.merge` leaves the MVP exit unmet | required | RA-T7, RA-B5 |

## G-E · Effects, interruption and recovery

| Id | Gap | Impact | Evidence | Treatment | MVP | Req |
|---|---|---|---|---|---|---|
| G-E1 | The launch owed after a pilot decision runs after the write, outside the lock; a crash, a refusal (cap, quota, escalation) or a failed copy leaves the decision stored and no session; nothing re-evaluates it | Silence: the pilot believes work resumed | `AC:1413-1437`, `machine.rs:30` | The owed launch is **derived**: phase in progress and no session record holds the current attempt (keyed `(work item, attempt)`); a reconciler (`agents.reconcile`, at `serve` start and per tick) drives it; its refusal is a visible blocking condition | required | RA-E1..E4 |
| G-E2 | A session reserved but never given a `tool_ref` (crash, failed write) stays `unknown`, counts as live forever, holds the cap and the `(phase, round)`, blocks `resume` | The work item is stuck with no actionable cause | `session.rs:374-376`, `:69-84`, `AS:763-764` | The launcher holds a lease from reserve to start; a reserved record whose lease is free is `lost`, not live (no timer) | required | RA-S2 |
| G-E3 | A `claude --bg` process that started while the launch call returned an error is deleted from Anvil and keeps running | Untracked agent spending budget in a deleted copy | `claude_code.rs:376-403` + `undo` (I) | Delete the record only when the tool proves nothing started (non-zero exit, spawn failure); otherwise record the session `lost` under its name and adopt it when a reconcile finds it | required | RA-S3 |
| G-E4 | Session death changes nothing: the phase stays `in_progress`; `ended without returning` is computed at list time only | The pilot must notice a stalled story by reading sessions | 01 §3.2 | A derived **blocking condition** `no_live_session` on the work item, owner pilot, actions `resume` | required | RA-W5 |
| G-E5 | No reconciliation at `serve` start (only gesture runs) | Restart leaves stale observations and lost obligations | `serve/refresh.rs:167` | One reconciliation pass at start, then each refresh tick: owed launches, reserved records whose launch lease is free, decision items | required | RA-R1..R3 |
| G-E6 | Observation unavailable (`claude agents` unreadable) turns every session `unknown`, all live: `resume` impossible | Provider or tool outage blocks recovery | `session.rs:69-84` | A global condition "observation unavailable since T"; after a deadline the pilot may declare a session lost (confirmation) | required | RA-S5 |
| G-E7 | Limit hit is recorded and alerted, nothing else; not treated as a blocking condition; no lift-time action | Silent stall until the pilot reads alerts | `agents_limit.rs:344-399` | Blocking condition `limit_until <t>` with owner "provider", action resume after the lift; automatic resume optional | required (shown), optional (auto) | RA-W5 |
| G-E8 | A push whose resume keeps failing retries forever without a count; a push to a released session is `skipped` | An answer silently never reaches an agent | `agents_wake.rs:733-761` | Bounded retries then `delivery_failed` shown; requests are routed to the work item, not to one session | required | RA-Q3 |

## G-Q · Requests between pilot and agents

| Id | Gap | Impact | Evidence | Treatment | MVP | Req |
|---|---|---|---|---|---|---|
| G-Q1 | No pilot → agent clarification object; B's `decision.clarification_requested` has no consumer | B5 and the integrated rehearsal cannot run | 01 §3.3; B 04 events | B owns the request; A keeps a delivery record keyed by B's request id, delivers to the current attempt's session, forwards answers to B | required | RA-Q1..Q4 |
| G-Q2 | No path from a rejected decision (B) to a rework round | A rejection is a dead end | B 04 `decision.reviewed` | The work item shows `rejection_outstanding` while B says so (RB-L6); the pilot's `back-code` carries the reason as the note | required | RA-Q5 |
| G-Q3 | The same question asked by a new session replays onto the old gesture, whose `session` still names the dead one | The new session may never be told the answer | `gesture.rs:569-607`, `agents.rs:433-446` | Answers are routed by work item and request id; the current session of the work item reads them | required | RA-Q3 |
| G-Q4 | No pilot notification: "needs you" exists only while the cockpit is open | Absent pilot = indefinite wait (accepted), but invisible | `App.tsx:278` | Out of A: C may add notifications; A guarantees nothing advances without the pilot | optional | RA-W6 |

## G-P · Prerequisites

| Id | Gap | Impact | Evidence | Treatment | MVP | Req |
|---|---|---|---|---|---|---|
| G-P1 | Epic `after` dependencies are checked in `agents.session.launch` only; machine launches skip them | A story runs before its prerequisite | `AS:722-797`, `AS:878-897` | One prerequisite check in the common launch path | required | RA-W4 |
| G-P2 | "Finished" comes from progress rows partly read from `state.json`; reopening a finished prerequisite changes nothing on its dependents | A story continues on a prerequisite under rework | 01 §3.5 | Finished = work item `ended` or `outside_cycle`; reopened, abandoned and not-in-the-store prerequisites each give a condition, and the next launch is refused | required | RA-W4 |

## G-S · Two sources of truth

| Id | Gap | Impact | Evidence | Treatment | MVP | Req |
|---|---|---|---|---|---|---|
| G-S1 | Phases in the record and in `state.json`; progress picks by name and mtime; unknown words read `validated`; the phase verdict checks the file, not the record | Two screens disagree; a verdict can be given on a phase the record does not hold | 01 §4 | Store only (ST-197 PR 1, PR 2 scope) | required | RA-K1, RA-K2 |
| G-S2 | Tasks and plan meta live in `state.json` of the newest copy; edited by hand | "N of M done" disagrees with the phase; a malformed file hides the row | `agents_progress.rs:402-426` | Tasks in the store with their machine (ST-197 T-1..T-5) | required | RA-K1 |
| G-S3 | Documents are markdown files in copies, newest mtime wins | The pilot validates a sheet that another copy contradicts | `agents_phase_docs.rs:198-231` | Revisions in the store (ST-197 PR 2) | required | RA-K2 |
| G-S4 | Allowed actions are computed by the UI (`stateOf`, `canReview`, Needs-you queue, card actions) | Buttons that the server refuses, or absent when allowed | 01 §4 | The server returns, per work item, its blocking condition and allowed actions | required | RA-C1 |
| G-S5 | The global lock is a file on one machine; the store syncs across devices | Two devices can transition the same work item | `AS:600-609` | One writing device per project, stated as a limit (`ponytail:`); detection on merge of two records is out of the MVP | optional | RA-T6 |

## G-G · Guarantees shown without sufficient proof

| Id | Gap | Impact | Evidence | Treatment | MVP | Req |
|---|---|---|---|---|---|---|
| G-G1 | The six `agents` laws are permanently `VACUOUS` and nothing runs `verify`: the language looks enforced, nothing is exercised | The flagship guarantee is decorative | 01 §6 (X) | Make the real laws exercised (distinct cases), and run `verify` at code submit for cited domains | required | RA-G1, RA-G2 |
| G-G2 | Hits are raw lines: repetition passes a Full rule | Forgeable activation counts | `verdict.rs:111` | Count distinct cases (#482's engine change, re-reviewed) | required | RA-G1 |
| G-G3 | Verdicts are one file keyed by repository path and HEAD, no law or spec hash, no dirty-tree mark, never compared to the current revision | A green verdict from another revision is displayed as current | `law.rs:337-498` | Verdicts in the store, keyed by `(head, tree clean, law hash, spec hash)`; `stale` computed at read | required | RA-G3 |
| G-G4 | Code submit does not run the tests; "tests green" and "wrong case tried" are conventions | An agent can hand over red or unexercised code | 01 §3.4 | Cited tests and `law verify` mandatory before merge; their measured cost decides whether they run at code submit or at the cycle gate; "wrong case tried" stays a convention, shown as such | required | RA-G2, RA-G6 |
| G-G5 | Light cycle: no phase writes the red tests apart from the coder, no lock; `codeur` and `skeleton` share one card | "Tests first, fresh coder" is a convention in Light | 01 §5 | At every code submit, tests present at the code phase's base must be unchanged, in both cycles (AR-A3) | required | RA-G4 |
| G-G6 | `da` and `review` submits have no check; `07_review.md`, the reviewer and `ponytail-review` are conventions | A review phase can be handed over empty | 01 §3.4 | Review submit requires a `review` document revision; the rest shown as convention | required | RA-G6 |
| G-G7 | Diagnostics lack ends, files or lines for several kinds | The native editor (C4) cannot place them | 01 §6 | A diagnostic contract with file and range; findings without position labelled `whole file` | required | RA-G7 |
| G-G8 | Model checking explores nothing for the current laws | "Model checked" would be an empty claim | `check.rs:202-242` | Show `not explored` explicitly; exploration of the cycle laws themselves is optional | optional | RA-G8 |

## G-D · Rules stated but not imposed, or contradicting the machine

| Id | Gap | Evidence | Treatment | MVP |
|---|---|---|---|---|
| G-D1 | `AGENTS.md` describes 8 phases, Light "in one session", `state.json` and phases closed in it; the machine has 5 or 3 phases, one session per phase, in the store | 01 §5 | Rewrite the three texts from the machine in the story that changes it | required |
| G-D2 | `machine.rs` sends agents to `01_story.md`, `arbitrations.md`, `05_da_review.md`, `07_review.md` | `machine.rs:63-79` | Launch messages name store documents (ST-197 RG-197-16) | required |
| G-D3 | `agents.chantier.end` is callable by a session | `AE:100-105` | Pilot or system only | optional |
| G-D4 | A forge merge (UI or executed gesture) never closes the work item and is not detected | 01 §3.1 | Detected from the PR snapshot as `merged_outside`; the pilot ends it (ST-197 DA-14 kept) | required (detect), optional (auto) |
| G-D5 | `Story.tsx` tells the pilot "the agent writes them in the story's state.json" | `Story.tsx:308` | Replaced with the store wording (C) | required |

## Counts

41 gaps: 36 required (three of them with an optional half: G-T5, G-E7, G-D4), 5 optional (G-T6, G-Q4, G-S5, G-G8, G-D3). No gap needs a new framework, a full event log or a new language.
