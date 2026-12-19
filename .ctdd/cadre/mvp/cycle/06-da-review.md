# A · Framing 6 — Devil's advocate and responses

First pass on PR #488 at `f0c3b83e` (base `225e5c23`), by a separate Opus session, 2026-12-19, at the pilot's request. Verdict: **revise before approval**; the audit holds, the identity everything derives from does not. Revision 2 answers each objection below. The independent review by Codex planned in the brief is still to come; it reviews revision 2.

## Fact checks by the reviewer

| Claim | Result |
|---|---|
| `decide` carries no decision id (`AC:892-900`); only `validate` of `sheet` is bound | Confirmed; the id exists (`CH:208-212`) but is never required |
| The owed launch runs after the write, one caller of `next_launch` | Confirmed (`AC:1427`) |
| A reserved session without a tool reference stays live forever | Confirmed, needs a crash between `reserve` and `started` (an error path calls `undo`, `AS:956,962`) |
| Machine launches skip prerequisites | Confirmed, **overstated**: the first launch is a hand launch and is checked; only a prerequisite reopened later bites |
| `law verify`: six rules `VACUOUS 0 of 10`; hits counted as lines; no gate runs `verify` | Consistent / confirmed |
| ST-197: only PR 3 delivered; laws removed in `e78871bb`, present in `3abf5d7a` | Confirmed |
| Submit by any session of the role; `launch_allowed` ignores state; `end` not pilot-only; prechecks outside the lock | Confirmed |
| B read at `d6d627a7` | **Outdated**: B rev 2.2 `a07d77b8`, validated by the pilot at `f9129cfa` (rejection lineage, RB-L6) |

The two most consequential findings were re-checked by the framing session: `amend` rebuilds phases with `round = 0` (`CH:634-646`); B's branch holds `a07d77b8` and `f9129cfa` after `d6d627a7`.

## Blocking

| Id | Objection | Response in revision 2 | Where |
|---|---|---|---|
| DA-A01 | The key `(phase name, round)` repeats after `amend` and stays held by a `lost` record; a 120 s deadline can mark a launch in flight `lost` | **Attempt = the `rev` of the history entry that put the phase in progress.** Unique for the life of the record (history is append-only and `amend` appends), never reused, released by the next such entry. A launching process holds a lease (`lease::take`, the `exec recover` pattern) from `reserve` to `started`; the reconciler marks a session `lost` only when that lease is free, so no deadline races a live launch. A launch error that finds no process deletes the record (today's `undo`, frees the key); a lookup that cannot run keeps `lost`, which needs a pilot decision (new attempt) | 03 §2, §4, §5; INV-A1 |
| DA-A02 | INV-A6 false after `amend` and after a non-pilot phase validated by its session: no session, no owed launch, no condition | Owed launch no longer depends on "last entry by the pilot": the phase is in progress and **no session record holds the current attempt**. Hand and machine launches use the same key. INV-A6 is now a case split on records of the attempt (none → owed; some, none live → `no_live_session`; refused → `launch_refused`), true by construction, tested over the whole W table | 03 §3, §4, §8 |
| DA-A03 | Contract with B built on a superseded revision: clears rework on non-current revisions (B: a rejection survives stale and withdrawn, RB-L6); two owners of a clarification; integrator of `call.rs` disputed; `report.published` gate disputed | Re-read at `f9129cfa`. **B owns requests, answers and rejections.** A stores only delivery (`agents/delivery/<request id>`) and derives `rejection_outstanding` from B's state function, cleared only when B says so. A session answers through A's fenced forwarder to B's answer action. B integrates `call.rs`; A delivers its one hook line to B's integrator. No phase gate on `report.published` in the MVP (B's "may" left unused) | 04 §5; 03 §6 |

## Major

| Id | Objection | Response | Where |
|---|---|---|---|
| DA-A04 | Fencing stops store actions, not `git push` to the PR branch | The cycle gate also requires **the PR head to equal the head of the last validated submission** (`pr_head_not_submitted`); a push after the hand-over cannot merge through Anvil; a forge merge stays `merged_outside` | RA-T7 |
| DA-A05 | Distinct-case counting is forgeable; "production code paths" contradicts a dev-dependency | Claim downgraded: an activation count measures **test breadth declared by tests**, never domain coverage. What is checked is that every `\example` of the `.spec` is read and that case keys are hashes of the inputs (`rt::case(&input)`), not free strings. Calls live in tests (dev-dependency), said so | RA-G1, RA-G9, exit |
| DA-A06 | AR-A3 seals only when rules are cited, and sealing at validation runs cargo under the global lock | AR-A3 replaced: at code submit (outside the lock, with the other prechecks), **every Rust test item present at the base of the code phase must be unchanged** (sealed at the base by codegraph `body_hash`, checked by `lock::verify`: "a test added since is free"), in both cycles, cited rules or not. No sealing step, no cargo run | RA-G4, AR-A3 |
| DA-A07 | Running tests and `verify` per submit is a full build; `law_changed_since_plan` redundant with `law_locked` in Full; `acknowledge` not in W | RA-G2 starts with a measurement task; until measured, `verify` is a listed pre-PR check shown as convention. RA-G5 scoped to where `law_locked` does not apply (Light, and Full before the skeleton). `acknowledge` dropped: the remedy is `back-sheet` in Full, a warning in Light | RA-G2, RA-G5, AR-A7 |
| DA-A08 | "Listed ⇔ accepted" cannot hold: acceptance depends on facts outside the view | Restated: for the facts the view read, a listed action is accepted unless a named external fact changed (presence, cap, quota, limit time, liveness), then refused with that fact's id; an unlisted W action is refused. Hand launch, attach, send are outside the view | RA-C2 |
| DA-A09 | Brief requirements dropped silently: task "awaiting verification" with evidence, concurrent tasks, clarification back "to the correct task", backup restore before changing authority | Concurrent tasks within a story: cut: work too big for one session is split into stories, the answer ST-139 gave to an oversized pack. Task verification: the code submit prechecks plus the pilot's validation of the phase; a per-task state is cut (AR-A12). Clarification: delivered to the work item's session with the tasks whose files intersect the decision's fragments. Restore drill added to A.4's exit | 03 §6, 05 |
| DA-A10 | "Finished = ended" blocks dependents of abandoned, outside-cycle and pre-store stories | Finished = `ended` or `outside_cycle`; `abandoned` → `prerequisite_abandoned` (pilot edits the epic); no record → `prerequisite_not_started` (pilot removes a dependency done before the store) | RA-W4 |
| DA-A11 | A.2 is XL; view conditions spread over three stories; A.4 PR 2 needs A.3 PR 2; parallelism overstated | A.2 split into **recovery** and **view**; the view ships the full condition list once, each later story adds one fact and one row test, the property test is generic; dependencies corrected; parallelism stated honestly (serial on `agents_chantier.rs`) | 05 |

## Minor

| Id | Objection | Response |
|---|---|---|
| DA-A12 | Decision id and `rev`: two staleness schemes; `seen {version}` precedent not cited | One scheme: every pilot event on W expects `rev` (plus the submission digest for `validate`), the W analogue of `seen.version` in `serve/gate.rs:205-208`. Replay detected by the entry's `event` = `<rev>:<option>` |
| DA-A13 | `finish(OutsideCycle)` logs two entries; alert, review locator, `launch_refused` change without entries; K and Q traces in W's history would churn `rev` | `rev` = history length, at least one entry per transition; fields that are not W transitions (alert, review, `launch_refused`) are never guarded by `rev`, said so; K writes its own records, never W's history |
| DA-A14 | RA-E4 needs `launch_gate` to take the expected key | Task added to A.1 |
| DA-A15 | No reconciler without `serve` | `agents.reconcile` action (pilot or system), callable from the CLI; `serve` calls it per tick |
| DA-A16 | `session_stale` vs `session_fenced`; INV-A3 is only reported | One name, `session_fenced`; INV-A3 moved to a reported check (RA-R3) |

## The fundamental question

> What is the identity of an attempt, and what releases it?

The `rev` of the history entry that put the phase in progress. It is unique because history is append-only, including across `amend`; nothing releases it, a later entry supersedes it. A session record holds an attempt; a launch is owed while no record holds the current one; a session is fenced when it holds another. Holding is ended only by deleting a record whose process is proven absent (lease free and no named entry), never by a timer.
