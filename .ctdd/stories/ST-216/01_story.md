# ST-216 (S-A2) - Recovery: owed launches and sessions cannot vanish

Full cycle, stream A, wave 2, size L. Phase 1 (story). Documents only: no code, no test. Framing sources: `.ctdd/cadre/mvp/cycle/05-breakdown.md` S-A2 and AR-A4, AR-A5, AR-A6; `cycle/03-requirements.md` (RA-E1..E3, RA-R1..R3, RA-S1..S3, RA-S5, RA-W4, RA-W6, INV-A1, A5, A8, scenarios 1, 2, 3, 8, 10, 11, 12, 13, 18); `cycle/04-architecture.md` section 6; `cross-review-abc.md` XR-13; `scenarios/S4-interrupted-orchestration.md` (demo R3). S-A3 is ST-217. Assumption "as S-A1 will be": S-A1 (ST-208, PR #505) has merged with `rev`, `attempt`, the fence and `launch_gate` keyed by `(work item, attempt)`; where this story's wording differs from the S-A1 branch, the S-A1 branch wins.

## Qualification

Full, no light cycle: it touches the executor and launch path (`agents_chantier.rs`, `agents_session.rs`, `agents_end.rs`), presence-gated pilot gestures (`declare-lost`, declare ended), the lease, and adds error ids and fields to the frozen contract (`docs/contract/ST-216.md`, signed by the pilot before merge). Zones per exact file in `zones.toml` (plan phase), checked against `scripts/full-paths.toml`. Mandatory stops of `execution.md` section 2 that apply: 1 (Full zones, authorization and presence, `docs/contract/`), 3 (contract rows), 4, 5.

## Need

Today a decision written followed by a failed or interrupted launch leaves the launch owed and nobody drives it: a `serve` restart forgets it, a launcher that dies between reserve and start leaves a record that blocks the key, a launcher that exits 0 without a tool reference gets its record deleted (a possible second session), and an unreadable tool list turns every session into a guess. S-A2 makes recovery mechanical and timer-free: an owed launch is derived from the record, driven idempotently by `(work item, attempt)`, refused with a class (transient retried, terminal waits for the pilot), protected by a launch lease, and a session that may still run is `lost`, never deleted.

## Actors

- **Pilot**: `agents.reconcile`, `declare-lost`, declare ended, `resume` (with `extend_cap`), `end` of a merged-outside item.
- **System**: the reconciler (`serve` start and each `P_SESSION` tick), the launching process holding the lease.
- **Session**: adopted when it acts while `lost`.
- **Stream C (consumer)**: reads the session words and `other_actions` (Q1); **S-A3** (ST-217) builds the blocking view over A's facts.

## Pilot decisions already taken (binding, requirements not options)

- **AR-A4**: the reconciler drives only a launch a committed entry owes, keyed by its attempt, on transient refusals only; terminal refusals wait for the pilot.
- **AR-A5**: fenced sessions are fenced always and stopped at their next idle (never mid-turn).
- **AR-A6**: a PR merged on the forge is shown `merged_outside`; the pilot ends it. No auto-end.
- **Q2 (S4 / R3 demos)**: run by stream A, on a scratch repository built from F-STORE or F-ATLAS, with the real `serve` restart (T-6).

## Acceptance criteria

Each criterion names its tests; every test is seen red against a wrong implementation ("wrong case tried"). Pure = `crates/agents`, no store; wiring = `crates/cli` with `SimStore`, the fault-injecting sim launcher (F-STORE), a pinned clock.

1. **AC-1 `owed` (RA-E1, INV-A6).** `owed(record, sessions)` is pure: a live item whose phase is `in_progress` and for which no record holds the current attempt owes a launch. Pure: one row per fact. Wrong case: a record of an older attempt counted as holding it.
2. **AC-2 Reconcile drives once (RA-E1, RA-E2, INV-A8, scenario 3).** Decision written then launch call fails (sim crash between apply and launch): the next reconcile launches once; two drivers give one session; `launch_exists` from a driver is success. Wiring.
3. **AC-3 Refusal classes (RA-E3, AR-A4, scenario 11).** Transient: `session_cap_reached`, `quota_economy`, `copy_failed`, `launch_failed`, `launcher_cannot_launch` (retried with backoff). Terminal: `escalation_exhausted`, `cycle_cap_reached`, `story_blocked`, `repo_not_trusted`, `permissions_not_accepted`, `quota_reserved` (never retried). The last refusal `{id, message, at}` is the work item's field `launch_refused`. Pure class table; wiring: cap retried when a slot frees, exhausted not retried.
4. **AC-4 `resume` after a terminal refusal.** `resume` with no session ever run is accepted; `extend_cap` on `escalation_exhausted` and `cycle_cap_reached` makes the launch owed again (scenario 13: new attempt, old session fenced).
5. **AC-5 Pure planner (RA-R2).** `plan_reconcile(facts) -> Vec<Action>`, table of facts to actions, no I/O; executor in wiring (the `plan_poll` pattern).
6. **AC-6 `agents.reconcile` entry points (RA-R1).** CLI, MCP, `serve` before serving, then each `P_SESSION` tick; pilot or system. No timeout validates, resumes, ends or declares lost (RA-W6, scenario 10; pure). Wiring: start with an owed launch and a dead launcher's record.
7. **AC-7 Report, never repair (RA-R3).** Item active with no record `decision`: warning on `show`, nothing changed.
8. **AC-8 Launch lease (RA-S2, INV-A1).** `lease::take` before the reserved record, released after the tool reference is written. The `launching` marker is persisted before the launcher call, and the call happens only if that write succeeds (amended RA-S2, PD-11). A reserved record with a free lease and the marker is `lost` (a launch was possible, never a second automatic launch), with no timer; one without the marker is undone (nothing started); a slow live launch is never marked; a reconcile between lease and reserve sees no record. Wiring: process dies after reserve.
9. **AC-9 Never delete a started session (RA-S3, scenario 18).** The record is deleted only when the tool exited non-zero or could not spawn (owed launch retried). Exit 0 without a reference, or a timeout, gives `lost`. Each reconcile looks a `lost` session up by name (`LaunchSpec.name`, `claude_code.rs` lookup): found gives `running` with its reference; a `lost` session that acts with a valid token is adopted. One session only. Wiring: sim exits 0 and lists late; sim exits 1.
10. **AC-10 Stored lifecycle and cap (RA-S1).** `reserved`, `running`, `ended` (`stopped`, `not_found`), `lost`, `released`; every record holds its attempt; `reserved`, `running`, `lost` count toward the cap; `lost` gives `session_lost` for any attempt and `resume` is refused until declared ended. Pure `live()` and cap tables.
11. **AC-11 Observation unavailable and declare-lost (RA-S5, scenario 12).** Tool list unreadable for `D_OBSERVE` (5 min): `observation_unavailable since T`; the pilot may declare a running session `lost`, then ended (presence, confirmation; named entry stopped if found); `resume` accepted afterwards. Wiring with a pinned clock.
12. **AC-12 Exits change nothing in W (INV-A5, scenarios 1, 2).** Session death or silence leaves phase and task unchanged and gives `no_live_session` with `resume`; ST-194 alert when no usable return. Pure: S events have no W effect.
13. **AC-13 Prerequisites on every launch (RA-W4, scenario 8).** `launch_of` checks prerequisites with the definition of finished; the three "not finished" cases (`prerequisite_open`, `_abandoned`, `_not_started`) refuse the launch; the decision item report states them.
14. **AC-14 Fenced sessions stopped at idle (AR-A5).** A fenced session is stopped at its next idle, never mid-turn. Wiring on the sim launcher.
15. **AC-15 `merged_outside` (AR-A6, scenario 15 part).** The PR snapshot shows `merged_outside`; no state changes until the pilot ends. Wiring.
16. **AC-16 `session.list` shape (Q1, RG-216-1..3).** See "Items the specs must settle".
17. **AC-17 Ignored live test.** Kill a real session and its launcher, restart `serve`, see the record handled and `resume` work; marked `#[ignore = "live agent, ST-216"]`, run by hand on the scratch repository, evidence recorded (command, the history entries and session records before and after, the S4 and R3 observations, date and head).
18. **AC-18 Contract, glossary, order.** `docs/contract/ST-216.md` adds the error ids, `launch_refused`, the actions `agents.reconcile`, `declare-lost`, `declare-ended`, the session fields of AC-16; add-only; the pilot signs before merge. Glossary: owed launch, lease, `lost`, reconcile. Merges after S-A1 on `agents_chantier.rs`; no test file changed by the fresh coder; small boy-scout fixes allowed.

## Items the specs must settle (stream C's questions, each a rule RG-216-n with a test)

- **Q1 `session.list`** (reconciles A's words with C's, XR-13: C is on A's words). Specs fix:
  - `lifecycle`: `reserved | running | ended | lost | released` (stored, RA-S1). C's `working`, `waiting_peer`, `silent`, `exited`, `failed` are not served.
  - `observation`: `active | waiting_permission | inactive | unknown` while `running`, apart from `lifecycle`, plus `unavailable since T` when the tool list is unreadable. Silence is an age, never a state.
  - `fenced`: boolean, derived (attempt not current or work item final).
  - `attempt`: whole number, 1-based; absent on a pre-S-A1 record.
  - `other_actions`: list of `{action, label, expects}` over the closed set `declare_lost`, `declare_ended`, `stop`, `reconcile_now`, `resume` (only when no live or lost record holds the attempt), each with a reason when disabled; the W actions stay in `actions` (S-A3).
- **Q2 Demo evidence.** Specs fix what the T-6 run records and where (the `07_review.md` evidence section, not the contract).
- **Q3 PR on `agents.chantier.list`.** Recommendation: yes, add `pr` (number, or null before a PR exists) to each row; it is a fact the item already holds, C needs it for "one PR, one state", and S-A3 builds its view on the same row (it confirms). Add-only.

## Pilot decisions open at story level

- **PD-1 Backoff of transient retries.** Recommendation: the reconcile tick is the retry; backoff is a per-item `not_before` kept on `launch_refused` (doubling from one tick to a cap of 5 min), no new timer. Alternative: retry at every tick.
- **PD-2 Stop at idle (AR-A5) mechanism.** Recommendation: the closing push already queued (RA-S6) plus a stop when the observation reads `inactive` for a fenced session; no force-kill. Alternative: stop only on pilot gesture.
- **PD-3 `lost` found by name but at another attempt.** Recommendation: adopt it as `running` of its own attempt and let the fence handle it. Alternative: stop it.
- **PD-4 Live test cost.** The ignored live test runs a real session (paid). Recommendation: run once by hand on the scratch repository, with the pilot's go, cheapest role.

## Out of scope

The blocking view, `blocking`, `actions` and `last_transition` (S-A3, ST-217); store documents and `task.set` (S-A4); mandatory checks and `law.save` (S-A5; its leftover intents join the reconcile later); delivery of B's requests (S-A6); any UI beyond what C reads; timers or lease expiry; several devices (RA-T6); a reopening of the frozen framing (gaps go to the pilot as an amendment).

## Dependencies

S-A1 / ST-208 merged (PR 1 at least: `attempt`, fence, `launch_gate` by attempt); F-STORE (ST-202: fault-injecting launcher, profiles `s2`, `s4`) and F-ATLAS (ST-201) on `main`; `lease.rs` reused; `claude_code.rs` lookup by name. Order on `agents_chantier.rs`: S-A1, then this story, then S-A3.

## Risks

- **Double launch** under a race between gesture and reconciler: mitigated by the `(work item, attempt)` key and the lease (AC-2, AC-8).
- **A `lost` session still running and spending**: shown to the pilot, adopted or stopped by name, never deleted (AC-9, AC-11).
- **Lease on one device only**: a free `flock` means its holder exited (RA-T6 scope); named in a `ponytail:` comment.
- **Retry storms** on a transient refusal: bounded by PD-1 and the cap.
- **Size L with shared files**: conflicts with S-A3 and S-A4 PR 1; merge order fixed.
- **Live test is paid and flaky**: ignored, by hand, PD-4.
