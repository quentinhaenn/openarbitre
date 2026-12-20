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

## Second pass (revision 2 at `ce3d6d29`)

Separate Opus session, 2026-12-19, at the pilot's request. Verdict: **revise before approval**. The attempt identity holds against `CH` (entry kinds checked, `log_note` at `CH:323`); RA-T7, RA-S3 and RA-G4 did not, and the contract with B leaned on functions B does not offer in that shape. Revision 3 answers below. The first pass above names stories by their revision-2 labels; from revision 3 they are S-A1..S-A6 (DA-A25).

Two findings re-checked by the framing session: `launch` returns an error when `claude --bg` exited 0 but no reference was found (`claude_code.rs:383-403`), so the session may run; `resume` while in progress needs a session that ran (`ran`, `AC:1456-1458`).

Pilot decisions taken during this pass (2026-12-19): phase closing is a store transition, never a commit (already decided by ST-197); the MVP is one pilot and one device writing a project's store; one pilot on several devices (phone and computer sync) and several pilots (shared server) come later; no exclusion of `.ctdd/` from what a validation binds.

### First-pass objections after revision 2

| Id | Status | Why |
|---|---|---|
| A01 | partly | Identity holds; lease order, RA-S3, legacy records were open (A18–A20) |
| A02 | partly | `released` and terminal refusals were open (A21) |
| A03 | partly | B's functions are per decision; responder trust (A23); RA-B1 still read `report.published` |
| A04 | partly | Gap confirmed (`prs.rs:540-575`); the head rule broke normal merges (A17) and needed B's agreement (A22) |
| A05, A07, A10, A12, A14, A15, A16 | closed | — |
| A06, A08, A09, A11, A13 | partly | Through A24, A21, the restore drill's reach, A25, the `event` key of `finish(OutsideCycle)` |

### New objections and responses (revision 3)

| Id | Objection | Response | Where |
|---|---|---|---|
| DA-A17 | RA-T7 (PR head = last validated head) refuses normal merges: phase closing in `state.json`, merging main into the branch, grouped PRs; no event rebinds a head; a forge merge then `end` gives `ended` | Phase closing is a store transition (ST-197; the `AGENTS.md` line goes in S-A1). A validation binds the **patch identity** of the PR's whole diff (`git patch-id --stable` of `merge-base..head`), unchanged by a merge of main that keeps the change; a conflict resolution needs the pilot's `rebind`, which shows the difference. One work item per PR (AR-A14). `end` after a merge at another patch → `outside_cycle` | 03 §2, §3 RA-T7; 05 AR-A14 |
| DA-A18 | Lease order unfixed; a `lost` session may still run and act | Lease taken before the reserve write, released after the reference; `lost` counts toward the cap, is adopted when found by name or when it acts, and gives `session_lost` | RA-S1, RA-S2, S diagram |
| DA-A19 | RA-S3 deletes a session that started (exit 0, no reference) | Delete only on a non-zero exit or a spawn failure; exit 0 without a reference or a timeout → `lost`; G-E3 aligned | RA-S3, 02 G-E3, scenario 18 |
| DA-A20 | Legacy session records make live work owed again | A legacy record holds the current attempt when its `(phase, round)` matches | 03 §2, 04 §4 |
| DA-A21 | Terminal refusals have no exit; `resume` needs `ran`; `released` undefined | `extend_cap` on `resume`/`back-*` in W's table; idle = no live record holds the attempt (`ran` dropped); every stored record holds its attempt, `released` included | W table, RA-S1, RA-W5, 04 §6 |
| DA-A22 | The Cycle dimension is not in B's validated gate; A.1's files lack `prs.rs` | Q-B1 is a precondition; the `prs.merge` row and test are one joint task landing with B.3; S-A1 wires gesture merges and `close_merged` only | RA-T7, RA-B5, 04 §5.4, 05 |
| DA-A23 | Answering "as the session" is an identity hole; B's functions are per decision | The responder is always the caller's verified principal; the wiring calls B's answer function, no public action takes a responder. The wiring folds B's `state(d)`/`rejection(d)` per PR. Q-B5 asks B to update its `rejected` wording | RA-Q4, RA-Q5, RA-B1, 04 §5 |
| DA-A24 | RA-G4 locks all Rust tests, none of the TS or proptest tests; base undefined; no tests-first in Light; unmeasured | Locked set = test symbols of the base in the files the change touches; base = start of the code phase's first attempt since the previous phase's last validation; TS, `proptest!` and helpers listed as convention; `no_red_tests` shown when a Light sheet brings no test; measured with RA-G2 before it refuses | RA-G4, RA-G2, AR-A3, AR-A13 |
| DA-A25 | Conditions added after S-A3; mutual exits of A.6 and B.3; scenarios 6 and 13 split; label collision | RA-W2 now lists every condition; the B.3 round trip is the epic's shared rehearsal, not S-A6's exit; each part of scenarios 6 and 13 named in one exit; stories renamed S-A1..S-A6 with a mapping to the brief's A1–A5 | RA-W2, 05 |
| DA-A26 | A non-pilot submit now launches automatically, unstated | Stated: same as today's behaviour through the session's submit; in AR-A4 | 03 §2, AR-A4 |
| DA-A27 | Attempt off by one against `rev`; stale wording in G-E4, G-E5; empty history | Attempt = the value `rev` took when the entry was appended (1-based); empty history → attempt 0, launch owed; 02 aligned | 03 §2, 02 |

### The remaining question, answered

> What exactly does a pilot validation bind: a commit, or a change?

A change: the patch identity of the PR's whole diff against its merge base. The pilot's `rebind` is the only way to accept a different change without a new attempt.

## Third pass (revision 3 at `0201ac59`)

Separate Opus session, 2026-12-19, at the pilot's request, final pass. Verdict: **approve with targeted corrections**, no new full pass. Attempt identity, lease order, `lost` instead of delete, responder from the principal and coverage hold; B's `state(d, log)` and `rejection(d)` exist at `f9129cfa` (B 04 l.127-133); adoption by name cannot pick the wrong attempt (`tool_name(&rec.id)`, `AS:1206`). Revision 3.1 applies the corrections below; the pilot approved them in the session.

Re-checked by the framing session: every built-in phase is pilot-gated (`CH:89-102`); `git patch-id` over a diff with context lines moves when main changes a line near the PR's change, and does not with `-U0` (scratch repository: `e54cab87` → `36fde952` with context, `c98c2afd` kept with `-U0`).

### Second-pass objections after revision 3

| Id | Status | Why |
|---|---|---|
| A17 | partly → closed in 3.1 | Patch identity adopted; the "merge without conflict" claim and the command fixed by A28 |
| A18 | partly → closed in 3.1 | `lost` pile-up fixed by A30 |
| A19, A21, A23, A26, A27 | closed | — |
| A20 | partly → closed in 3.1 | Legacy mapping cut (A31) |
| A22 | partly → closed in 3.1 | S-A1's goal and the epic exit fixed by A34 |
| A24 | partly → closed in 3.1 | Attributes and range fixed by A29 |
| A25 | partly → closed in 3.1 | Order fixed by A32, S-A5 exit by A36 |

### New objections and corrections (revision 3.1)

| Id | Objection | Correction | Where |
|---|---|---|---|
| DA-A28 | Patch-id hashes context lines, so a main edit near the PR's lines moves it; command, target and empty patch unspecified | `git diff -U0 --no-ext-diff --no-textconv --no-renames --binary` from the merge-base with the fetched remote base ref, one diff, `patch-id --stable`; `empty` for an empty diff; claim narrowed to "main changes that do not touch the PR's lines" | 03 §2, RA-T7, AR-A14 |
| DA-A29 | `body_hash` ignores attributes (`#[ignore]` passes); `cfg(test)` constants unhashed; base..head counts main's merged changes | Attributes enter the hash in S-A5; constants, statics and types listed as convention; the touched files come from the PR's own `-U0` diff | RA-G4, S-A5 exit |
| DA-A30 | `lost` records of superseded attempts fill the cap unseen; `resume` while `lost` can start a second agent; `lost` on `end`/`abandon` undefined; no `declare-ended` | `session_lost` for any attempt while it counts toward the cap; `resume` needs no live **or lost** record; `end`/`abandon` stop `lost` sessions by name, then `ended`; `declare-ended` in S-A2's contract | RA-S1, W table, 04 §4, §6 |
| DA-A31 | The legacy `(phase, round)` mapping brings DA-A01 back after an `amend` | Cut: S-A1 deploys with no live session, records without `attempt` hold nothing (nothing to save before users; ST-197 D-14) | 03 §2, 04 §4, S-A1 |
| DA-A32 | Priority puts `waiting_pilot` above `rejection_outstanding`, though every built-in phase is pilot-gated; `merged_outside` near last; `unrouted` is not per work item; no condition for `outside_cycle`/`abandoned` | New order with conditions the pilot needs while deciding first; lower conditions listed in `detail`; `unrouted` a global list; `ended` has `outside_cycle` and `abandoned` variants | RA-W2, RA-Q2, 04 §6 |
| DA-A33 | `rebind` becomes a habit; what it shows is unspecified | Context noise removed by A28; `rebind` shows the difference between the two `-U0` diffs and the commits since, each marked merge or ordinary, a fenced session's commit flagged | W table, 04 §6 |
| DA-A34 | Required gap G-T9 depends on Q-B1; S-A1's goal claims it | S-A1's goal limited to Anvil's gesture merges and close at merge; epic exit: the joint task, or `prs.merge` shown ungated in `gates` | G-T9, 05 |
| DA-A35 | Grouped PRs' consequence unstated | AR-A14 states it: the grouped stories run as one work item | AR-A14 |
| DA-A36 | S-A5 PR 1's exit needs laws from S-A1 and S-A4 | Exit split per PR | S-A5 |
| DA-A37 | `da`/`skeleton` cited as non-pilot phases | Corrected: custom cycles only; every built-in phase is pilot-gated | 03 §2, AR-A4 |
| DA-A38 | `agents/submitted` repeats W's entries | Cut: B reads submissions from W's history through A's wiring | RA-B2, 04 §5 |

### For the cross-workstream review with B and C

Q-B1 (precondition: the "Cycle" row of B's merge gate, and the `gates` fallback); **Q-B6, new**: A binds the patch and accepts a merge of main, B's Freshness refuses when the head differs from the head shown, so the two must agree on one rule; Q-B2 (who checks the session token on an answer); Q-B3 (who answers from the UI); Q-B4 (`law_verdict` granularity); Q-B5 (B's `rejected` wording). With C: the order of RA-W2, the global `unrouted` list and where `lost` sessions of superseded attempts appear. With B and the pilot: grouped PRs.

## Independent review by Codex (revision 3.1 at `271c1231`)

Relayed by the pilot, 2026-12-19. Favourable to the six-story breakdown; AR-A12 and AR-A14 acceptable in principle. A targeted revision was asked before final validation, without reopening the breakdown; revision 3.2 answers it.

| Id | Objection | Response in revision 3.2 | Where |
|---|---|---|---|
| DA-A39 | `git patch-id --stable` ignores significant whitespace (`a b` and `ab` give one id) | Patch identity = sha256 of the `-U0` diff with `index` lines removed and hunk headers reduced to `@@`: every changed byte kept, absolute positions dropped. Reproduced on a scratch repository: `patch-id` gave `574e6d6d` for both; the normalised hash gives `43466999` vs `99349cff`, and stays `43466999` after a merge of main elsewhere and after a two-line shift | 03 §2, RA-T7, AR-A14 |
| DA-A40 | The test lock must catch the coder deleting a test file the sheet added, even though the file leaves the final diff | Locked files = files of the PR's own diff at the code phase's base **or** at the head; a sealed test missing at the head refuses `test_removed` | RA-G4, S-A5 |
| DA-A41 | The actions shown to C must match W's guards (`back-code`, `resume`, `lost`, `delivery_failed`, transient refusals) | W actions are computed by a dry run of W's `step` on the view's facts, never listed by hand; actions outside W are a separate `other_actions` list. The table of 04 §6 is corrected: `rejection_outstanding` depends on the phase (resume, back-code or reopen code); `law_changed_since_plan` and `pr_patch_changed` use `reopen`; `resume` is not listed while a live or lost record holds the attempt; `delivery_failed` lists answer and stop; transient refusals list no W action | RA-C1, RA-C2, 04 §6 |
| DA-A42 | Cost decides when a check runs, not whether it is mandatory; RA-G2 and the epic exit disagreed | Cited tests, `law verify` and the test lock are mandatory in both cycles; the measurement decides only whether they run at code submit or at the cycle gate before merge, which runs them when no result exists for the current patch. `gates` shows them `enforced` with `at: submit | merge`. Epic exit, AR-A13, G-G4 and S-A5 aligned | RA-G2, RA-G4, RA-T7, AR-A13, 05 |

**Positions for the cross-workstream review** (from the pilot): Q-B1 proposed as mandatory for every PR attached to a work item; Q-B6 keeps both mechanisms, A validating the change, B checking the freshness of the context and evidence.

## Cross-workstream review A × B (revision 3.2 at `68760df7`)

Reference: `.ctdd/cadre/mvp/cross-review-ab.md` on branch `docs/mvp-cross-review` (PR #487, `dd9f44e4`), by the general orchestrator, 2026-12-19; B applied its side in revision 2.3 (#486, `6ed3ae72`). Revision 3.3 applies column A; the breakdown S-A1..S-A6 is unchanged. **The arbitrations of the A × B review (Q-B1..Q-B6, the common merge matrix) were validated by the pilot on 2026-12-19**, as recorded in `cross-review-ab.md` at `766f543f`.

**Verification by the framing session**, on `225e5c23` and B at `6ed3ae72`, before applying:
- `agents_setup_tests.rs` l.794 and l.804 hold the same line, `assert_eq!(f.ids_of(), ["e1"]);`: an edit moved from one to the other gives the same normalised `-U0` patch by construction (hunk numbers dropped). DA-AB01 holds.
- `merge_gate_in` is called at `agents_pilot.rs` l.320 and `agents_exec.rs` l.228; `serve/gate.rs` l.472 injects B's decision only into `prs.merge`; `crates/prs/src/rules.rs` l.137 merges with no verdict (`None => Ok(Checked::NotAvailable)`). DA-AB04 holds.
- B 2.3 serves `open_requests(pr)`, `outstanding_rejections(pr) -> known | unknown`, `answer(request, pr, responder, answer)`, `merge_verdict(pr, head)` (B 04, functions B serves), and its answer function refuses a request of another PR (RB-L3). The contract A consumes exists.
- No fact of the reference was found not to hold.

| Id | Objection | Response in revision 3.3 | Where |
|---|---|---|---|
| DA-AB01 | The patch keeps an edit moved between two identical occurrences | Each submission also records base-side change anchors; at the gate they are carried to the current merge-base by `line_map` (pure, shared with B, in `anvil-core`, place and fixture AB-04 fixed by the contract task); same patch but anchors not carried exactly → `pr_patch_changed`; a line shift after merging main stays valid | 03 §2, RA-T7, S-A1 |
| DA-AB02 | A fold over the current report loses rejections when the report is `unavailable` | RA-Q5 consumes `outstanding_rejections(pr)`; `unknown` gives `rejection_unknown`, shown, merge refused | RA-Q5, RA-W2, 04 §5.2, §5.3, §6 |
| DA-AB03 | Change validity and guarantee validity were merged | Three identities (validated change, execution revision, review revision); a head change makes every execution result of the old head out of date, no reuse across heads in the MVP | 03 §2, RA-G2, RA-G3 |
| DA-AB04 | Merge paths apply different rules | One verdict, B's `merge_verdict(pr, head)`, composing A's cycle gate, on `prs.merge` and on gesture merges of a tracked PR; joint task Q-B1 with B.3 using S-A1's function | RA-T7, RA-B5, 04 §5.4 |
| DA-AB05 | A clarification may reach the wrong attempt or story | Answers check session → current attempt → work item → PR → request (`session_fenced`, `request_other_story`); delivery only of the PR's own requests; integration test with two stories active (AB-09, AB-10) | RA-Q3, RA-Q4 |
| DA-AB06 | `report.published` was said to do nothing | A reads B's functions at read time and caches nothing; a new report is seen at the next view and the next merge | RA-B1, 04 §5.2 |
| DA-AB07 | Story exits not aligned | S-A6 validates transport on the common fixtures; the real integration and the merge matrix on every path are joint exits of both epics; an unchecked `prs.merge` is an incomplete MVP exit | S-A6, epic exit |

Adopted from the cross-review: the recommended answers Q-B1..Q-B6 (Q-B3: the pilot can answer at any time, even with a live session, and A delivers that answer; Q-B5: a rejection never relaunches an agent, the pilot chooses), the common merge matrix, and scenarios AB-01..AB-14 (A's share: AB-02 and AB-04 and AB-14 in S-A1, AB-02's reruns in S-A5, AB-01, 05, 07, 08, 09, 10 in S-A6).

**Remarks for the pilot** (not disagreements with the reference):
- With results tied to the head (DA-AB03) and the checks mandatory (RA-G2), every merge of main reruns the mandatory checks before merge, even when the validated change is unchanged. The measurement of S-A5 T-9 should include that cost.
- `line_map` and fixture AB-04 are work outside the six stories, owned by the A × B contract task, which must land before S-A1 and B.1.
- Q-B3 adds one behaviour to S-A6: delivering the pilot's answer to a live session.

## A × B × C review (revision 3.3 at `c3a773aa`)

Reference: `.ctdd/cadre/mvp/cross-review-abc.md`, `contracts.md` and `scenarios/S1-expiry-grace.md` on branch `docs/mvp-cross-review` (PR #487, `5ce23353`), requested by the general orchestrator on 2026-12-19. Revision 3.4 applies the three items sent to A; nothing else in A's breakdown changes.

**Verification by the framing session**, on `225e5c23`:
- The only law actions are `law.status`, `law.compile` and `law.verify` (`card.rs:96-197`, `law.rs:285-286`); no `law.check`, no `law.save`, no file-write action. XR-01 holds, and so does the error in A 04 §6 ("existing file writes").
- The catalog refuses `pilot_only` on an action that does not mutate (`core/tests/catalog.rs:748`): `law.check`, read-only, cannot be pilot-only, which answers C-AR-10 (no presence).
- Presence refusals exist (`presence_required`, `presence_secret`, `serve/routes.rs:440`): `law.save` reuses them.
- XR-02 holds for A's documented contract, but the code is further along: `law.status` already returns per domain the source texts (`law`, `spec`) and `locked_by` (`law.rs:470-494`), and the compiler already builds per rule `resolves`, `checks` and `examples` marked `in`, `out` or `probe` (`spec.rs:80-110`). The work is exposing them structured, plus the law hashes: no new engine logic.

| Id | Request | Response in revision 3.4 | Where |
|---|---|---|---|
| XR-01 | `law.check` and `law.save` owned by A in S-A5 (pilot's decision); correct 04 §6 | `law.check {domain, text, worktree?}` read-only, no presence; `law.save {repo, worktree, path, base, text}` pilot-only with presence, never `main` (`save_to_main`), `path_invalid`, `conflict {theirs}` on a changed base, atomic write under a lock per path, no commit; RA-G3 and RA-G5 react through the law hash. S-A5 PR 1, T-11 and T-12; tests S1-V1, S1-V2, S1-V3 | RA-G11, RA-G12, 04 §4, §6, S-A5 |
| XR-02 | `.spec` facts per rule for the Bench and go-to-definition | `law.status` adds `law_hash`, `spec_hash` and per rule `{id, hash, range, resolves, checks, examples with mark}`; S-A5 PR 1, T-10 | RA-G10, 04 §4, S-A5 |
| XR-05 | Structured citations distinguish a correction request from a B question or rejection | `cites: [{pr, decision} \| {pr, path, lines}]` on `resume`, `back-<q>`, `reopen`; `cite_invalid`; stored by S-A1, decision ids checked against B's `state(d)` and delivered in the launch message by S-A6 | RA-T8, 04 §4, §6, S-A1, S-A6 |

**Choices made here the reference leaves open** (for the orchestrator and the pilot):
- `law.check` takes an optional `worktree`: resolving a draft's names depends on the Rust items of the branch being edited (S1 step 3 runs on `atlas/at-12-grace`).
- `law.save` writes the file and does not commit; the branch's next commit carries it. A commit by Anvil inside a worktree where an agent may be working would race with that agent's index.
- Before S-A6, a cited decision id is stored unchecked; S-A1 checks only the PR and the line range.
- S-A5 stays L, its PR 1 heavier by three tasks (T-10..T-12).

## XR-19 (revision 3.4 at `a14819f2`, merged)

Reference: row XR-19 of `.ctdd/cadre/mvp/cross-review-abc.md` on PR #487 (`3c5cc580`), raised by C at `03ea9aeb`; sent by the general orchestrator on 2026-12-20 as approved by the pilot that day. The reference itself lists it as an action for the pilot ("send XR-19 to A"), not as approved: the approval is the orchestrator's relay.

**The contradiction holds** in A's text: 04 §6 gave `rejection_outstanding` to the pilot with actions only at `to_validate` or after validation, and RA-W2 ranked it above `working`. After S4 step 4 (resume citing the rejection), the rejection stays outstanding until a human verdict (RB-L6), so the item sat under *Yours* with no allowed action while the coder worked on that correction.

| Change | Where |
|---|---|
| A rejection cited (RA-T8) by the event that opened the current attempt is *under correction* while the phase is `in_progress` with a live session or an owed launch: skipped in the ranking (usually `working` leads, owned by the session), kept in `detail`, still refused by the merge gate | RA-W2 |
| It leads again, owned by the pilot, at `to_validate`, when the attempt has no live session (`session_lost`, `no_live_session`) or when the item ends; an uncited rejection keeps its rank; matched on the rejected decision id from `outstanding_rejections(pr)` | RA-W2 |
| New row "Agent correcting a rejection the pilot cited"; the rejection row gains actions for `in_progress` (stop then resume, declare ended then resume, all with `cites`) and B's re-review as another action | 04 §6, §5.2 |
| Tests: S4 steps 4 and 7, the lost session, an uncited second rejection; in S-A6 (it adds the condition), T-5 | RA-W2, S-A6 |

Stories, order and sizes unchanged. Nothing changes for B.

**Remarks** (no disagreement):
- An owed launch counts as "running": if that launch is refused, `launch_refused` leads, not the rejection, since the pilot's next move is on the launch.
- S4 step 3 (session lost, rejection from step 1 not yet cited) shows `session_lost`. By RA-W2 the leading condition there is `rejection_outstanding`, with `session_lost` in `detail` and "declare ended" among its actions: the pilot sees both. C may want to align the wording of that step.

## Independent Codex review of A × B × C: CX-04, CX-05, CX-06 (revision 3.5 at `43781002`)

Reference: the three points the general orchestrator relayed on 2026-12-20 from an independent Codex review the pilot shared, each checked by the orchestrator against A 3.4; scenarios at `3aae97c5` on PR #487 (S1 steps 7, 8, 10 and S1-V11 rely on CX-06).

| Id | Point | Response in revision 3.6 | Where |
|---|---|---|---|
| CX-04 | RA-Q4 checked membership in the PR's *open* requests, so an answer to a request that became historical never reached B | A checks the chain and the PR (through B's `answer` with the verified PR; B's refusal of another PR's request → `request_other_story`); B decides open, answered or historical; replay idempotent by event id | RA-Q4, S-A6 |
| CX-05 | A line citation named "the PR's head" without the head the pilot read | `{pr, head, path, side, lines}` and `{pr, decision, review_revision}`; `cite_stale` with the current values when either moved (as RB-L5) | RA-T8, 04 §4, S-A1, S-A6 |
| CX-06 | Continuity between `law.save` and execution | RA-G5 reads the hashes at the commit the next copy starts from; at every code submit and at the cycle gate the law at the head is compared with them (`law_changed_since_plan` before the seal, `law_locked` after), restart-safe; `law.save` commits (decided by the pilot, below) | RA-G5, RA-G12, S-A5 |

**Disagreement backed by code (CX-06, point 2).** The relayed correction has RA-G5 read the worktree "committed or not" and the next phase's launch message name the uncommitted law for that session to commit. That cannot work on the launcher as it is:
- each session gets its own copy and its own branch (`copy_path(dir, name, id)`, `branch_name(chantier, id)`, `agents_session.rs:943-947`);
- the next phase's copy starts at a stored commit: the head stored on the `submitted` entry as "the head the next copy starts at" (`chantier.rs:425-446`), and the sheet confirmation's `base` (`chantier.rs:254-261`, `:577`).

An uncommitted file in the sheet session's copy, or in any other worktree, is absent from the skeleton session's copy, so that session cannot commit it. Revision 3.4's own "no commit" in RA-G12 had the same flaw. **Recommended, then decided by the pilot on 2026-12-20 (as relayed by the general orchestrator, who checked the code facts above):** `law.save` commits the file alone in the named copy (the pilot as author; `copy_busy` while a live session works there), and when that copy holds the work item's latest submission, the new commit becomes the work item's next base; RA-G5 then reads committed files only. Alternative: keep the file uncommitted and change the launcher so a phase continues in the previous phase's copy, a larger change to S-A2's machine and the copy lifecycle. S1 step 10 would then read "the skeleton's copy starts from the law commit" rather than "the skeleton commits the saved law".

Points 1 and 3 of CX-06, CX-04 and CX-05 are applied as relayed. Stories, order and sizes unchanged.

**Decision recorded (2026-12-20).** The pilot adopted the recommendation: `law.save` commits the law file alone in the named copy with the pilot as author, refuses `copy_busy` while a live session works in that copy, and moves the work item's next base to the new commit when that copy holds the latest submission; RA-G5 reads committed files only. S-A5 PR 1 tests: one commit by the pilot touching only the file, `copy_busy`, the next base moved, S1-V2 and S1-V3 unchanged (nothing written or committed). The orchestrator updates S1 step 10 and S1-V11 on #487.

## Final Codex pass: DA-F02, DA-F03 (revision 3.6, merged; main at `d6efa771`)

Reference: the pilot's final Codex pass on `main` (`d6efa771`), two points for A relayed by the general orchestrator on 2026-12-20, checked by it against 03 (RA-S1, RA-G12). Both are side effects of `law.save` committing.

| Id | Point | Response in revision 3.7 | Where |
|---|---|---|---|
| DA-F02 | A validation could cover a base the pilot did not see (tab 1 shows `D1`/`L0`, tab 2 saves `L1` into the latest submission's copy, tab 1 validates) | The next base changes only through a history entry: a moving `law.save` appends `law_saved {path, hash, commit}` in the same transition, so `rev` grows and tab 1 gets `rev_stale`; the entry starts no attempt. Recovery: intent record first, then commit, then transition; the reconciler binds a leftover commit that matches the intent, or drops the intent; launches wait meanwhile. Result `{hash, commit, next_base: moved \| unchanged, rev}` | RA-G13, INV-A11, RA-R1, RA-G12 |
| DA-F03 | A `lost` session may still write into its copy, and RA-G12 refused only for live sessions | `copy_busy {session, state}` for `reserved`, `running` or `lost`, until declared ended or released; one lock per copy, not per path; two simultaneous saves of different files commit one after the other | RA-G12 |

**Consequence on the breakdown.** `law.save` now reads session states (`lost` comes with S-A2) and grows `rev` (S-A1's convention), so it moves from S-A5 PR 1, which ran beside S-A1, to S-A5 PR 2, which already follows S-A3 and S-A4 PR 2 and edits `agents_chantier.rs`. C's law editor can check drafts after PR 1 and save after PR 2. Stories and sizes unchanged.

**Choice made here:** when the reconciler finds a matching commit but `rev` has moved since the intent (another event in between), it binds nothing and reports the unbound commit for the pilot rather than moving a base under a newer confirmation.

**DA-F08 (Codex review of #493 at `07b691c2`, relayed 2026-12-20; DA-F02 and DA-F03 validated there).** An interrupted intent could race with the next save on the same work item (same key). Applied in RA-G13 and INV-A11:
- an intent is create-only, never overwritten;
- `law.save` and the reconciler share one lock per work item (`lease::take` keyed by the work item), taken before the copy lock;
- a new save settles a pending intent first by the reconciler's rule, then proceeds. Chosen over refusing `save_pending`: the rule exists already, and the pilot has nothing to do;
- settling is idempotent: a commit already recorded by a `law_saved` entry only deletes the intent, with no second transition and no alert; settling always ends with no intent (an unmatched `rev` leaves the fact `law_save_unbound {commit}`).

Tests added: a second save after the first was interrupted after its commit; an interruption between the transition and the intent's deletion; the reconciler and a save started together.
