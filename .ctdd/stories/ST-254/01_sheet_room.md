# Sheet st-2541 — Room on the machine: when a session may start, and what is given back

Why: several work items advance without the pilot sharing out the machine. A start must need room, owed launches must not starve, a finished session's build folder must be given back, and a stopped session must stay stopped. Rules continue the ST-254 contract series at RG-254-20: seven rules, one delivery. Read first: docs/contract/ST-253.md, docs/contract/ST-254.md, crates/agents/src/reconcile.rs.

Architecture in one paragraph: all rule logic is pure functions in a new module crates/agents/src/room.rs (crates/agents/src/machine.rs is taken by the launch planning of ST-76 and is always Full); the one exception is RG-254-26, which the intention puts in the shared observation of crates/agents/src/session.rs. The machine is read by one adapter, crates/cli/src/wiring/agents_machine.rs (macOS and Linux, cfg-gated in that one file), injected into Agents like the launcher, with a #[cfg(test)] seam: tests give the facts, never the real machine. The existing reconciliation tick is the only poll: no daemon, no new dependency, no new loop. forecast.rs and pilot.rs stay unrelated. No screen change. Records written before stay readable: the new settings fields read as defaults when absent, and no record format changes.

## Rules

**RG-254-20** — The machine facts and the pilot's limits. One adapter reads the facts of the machine with what macOS and Linux already offer — total memory, free disk of the data volume, processor load per core, and the memory pressure normalized to a level among normal, high, critical — no daemon, no new dependency; the existing reconciliation tick is the only poll. A fact that cannot be read is unknown and never blocks a start. The limits are a pilot setting, stored as text fields of the pilot settings record settings/pilot by the pilot-only action agents.settings.machine-limits (listed in crates/cli/tests/pilot_only/ST-254.txt): memory_share_pct (default 50), session_memory_gb (default 4), disk_free_floor_gb (default 20), load_per_core_max (default 1.5), pressure_max (default high, the worst level a start still fits under). Pure MachineLimits::from_texts (crates/agents/src/settings.rs, beside RunLimits and TurnSettings) reads them; an absent or invalid value reads as the default. The facts, the limits and the Machine port live in the new module crates/agents/src/room.rs; the one adapter lives in crates/cli/src/wiring/agents_machine.rs and is constructed in Agents::new like the launcher, with a #[cfg(test)] with_machine seam in crates/cli/src/wiring/agents.rs.

**RG-254-21** — No room, no start. Pure room::fits(facts, limits, running, one_more) in crates/agents/src/room.rs answers Ok or Err(reason), reason one of memory, disk, processor, pressure, the first failing check in that order: the memory of the running sessions plus one more (running = the live session records of the store, each estimated at session_memory_gb) within memory_share_pct % of the total memory; free disk at or above the floor; load per core at or under the ceiling; pressure at or under pressure_max. A fact unknown passes its check. Every path that starts a session, run or continuation checks the gate first, through the production path: the hand launch and every machine launch at reserve (crates/cli/src/wiring/agents_session.rs), refused with the new id machine_full naming the reason, a hand launch storing no refusal; the hand resume and the delivery of a pending push at reserve_resume (crates/cli/src/wiring/agents_wake.rs), refused machine_full, the push staying pending and raising no late alert; the continuation of an ended run at continue_ended (crates/cli/src/wiring/agents_delegation.rs), no push queued; the owed launch of the reconciliation at gather (crates/cli/src/wiring/agents_reconcile.rs), not planned and reported in skipped with why machine_full. machine_full is never stored against the item (store_refusal excludes it, crates/cli/src/wiring/agents_chantier.rs), so once there is room the next tick plans the owed launch, queues the continuation and delivers the pending push by itself. A resume of a session the pilot asks for by hand follows the same rule.

**RG-254-22** — The hold word and its reason. While an item waits for a start (an owed launch, a queued continuation or a pending push) and the gate answers no room, agents.chantier.show and .list serve hold = machine and a new member hold_reason (the reason of RG-254-21), like hold_request names the question wait (RG-253-13). The hold is derived at read time from the current facts, never stored; it sits after budget and before question in the hold order, and after_run (crates/agents/src/delegation.rs) gains the machine row in the same position, the verdict passed in as a fact the way budget_spent is. No screen change.

**RG-254-23** — Nobody starves. Owed launches are tried longest-waiting first, whatever the item name: ItemFacts of plan_reconcile (crates/agents/src/reconcile.rs) gains owed_since (when the current attempt's launch became owed, read from the record; absent sorts last), and the pure order room::by_wait (ascending owed_since, ties by key) replaces the order of the item names. An item that cannot start for its own reason (budget, provider, sandbox, no room) does not hold back the next one: it is reported in skipped or refused, and the launch slot — spent only by a launch that reaches the tool (launch_owed answers true only then) — stays free, so the next owed item in wait order is tried in the same tick.

**RG-254-24** — The disk is given back. Pure room::freed_candidates in crates/agents/src/room.rs answers the copies whose build folder may be deleted, from per-session facts: the session has handed its phase over, or its run has ended and it is stopped; its run lease is free; no session of the same item is still running; git ignores target at the root of the copy. The wiring (crates/cli/src/wiring/agents_reconcile.rs, beside sweep_orphans) deletes <copy>/target at the tick — the folder only, never the copy, its branch, or any file git knows or would show, and nothing outside the copies Anvil created; the copies of items still running are never touched. What was freed (the copy and the bytes) is reported in the reconciliation's report in a new freed field. Tests give the facts (a simulated ignore answer, a temporary folder), never the real machine.

**RG-254-25** — agents.machine.show. A read open to the same callers as agents.chantier.show (neither pilot-only nor mutating), registered in the action registry crates/cli/src/wiring/agents.rs (module declaration, descriptors chain, dispatch arm) and served by crates/cli/src/wiring/agents_machine.rs: the facts (each unknown marked), the limits, what they allow now (the verdict of room::fits for one more session, with the reason when no room), and what each held item waits for (the item, hold = machine, the reason). The aggregation is pure in crates/agents/src/room.rs; the wiring only reads records and the adapter.

**RG-254-26** — A stopped session stays stopped. One rule in the shared observation (map_observation and plan_poll, crates/agents/src/session.rs, the mapping both tools use): a session whose stored state is stopped by Anvil reads stopped when the tool observes it idle — never inactive again, so the poll writes no update and no stop is re-issued at every tick — and reads working when the tool observes it working (a hand resume that works again reads live). The shared mapping gains the stored state as an input and every caller passes it: plan_poll, the two poll sites of crates/cli/src/wiring/agents_wake.rs, and the readers in the test files. Both adapters keep calling the one shared mapping.

## Tasks

**T-1** The facts, the adapter and the pilot's limits
- Rules: RG-254-20
- Files: crates/agents/src/room.rs, crates/agents/src/settings.rs, crates/agents/src/lib.rs, crates/cli/src/wiring/agents_machine.rs, crates/cli/src/wiring/agents.rs, crates/cli/tests/pilot_only/ST-254.txt, crates/agents/tests/room.rs, crates/cli/src/wiring/agents_machine_tests.rs
- Reuse: TurnSettings::from_texts and the pilot settings record pattern (crates/agents/src/settings.rs); turn_lanes_set (crates/cli/src/wiring/agents_pilot.rs) for the pilot-only settings action and its pilot_only descriptor flag; the with_launcher seam pattern (crates/cli/src/wiring/agents.rs)
- Brief: room.rs is new and holds the facts, limits and the Machine port; settings.rs gains MachineLimits::from_texts; agents_machine.rs is new and holds the one macOS/Linux adapter (cfg-gated in that file) and the pilot-only action agents.settings.machine-limits; agents.rs gains the module declaration, the descriptors chain, the dispatch arm, the adapter in Agents::new and the #[cfg(test)] with_machine seam; ST-254.txt lists the new action; the two test files are new.

**T-2** The room gate on every start path
- Rules: RG-254-21
- Files: crates/agents/src/room.rs, crates/cli/src/wiring/agents_session.rs, crates/cli/src/wiring/agents_wake.rs, crates/cli/src/wiring/agents_delegation.rs, crates/cli/src/wiring/agents_reconcile.rs, crates/cli/src/wiring/agents_chantier.rs, crates/agents/tests/room.rs, crates/cli/src/wiring/agents_machine_tests.rs
- Reuse: the budget_spent gate sites (agents_session.rs reserve, agents_wake.rs reserve_resume, agents_delegation.rs continue_ended, agents_reconcile.rs gather) and the never-stored refusal pattern of RG-253-5 (store_refusal, agents_chantier.rs)
- Brief: room.rs gains fits and Reason; the gate sits at reserve (hand launch and every machine launch, refusal id machine_full naming the reason), at reserve_resume (hand resume and pending push delivery, the push staying pending with no late alert), at continue_ended (no push queued) and at gather (owed launch not planned, skipped why machine_full); store_refusal excludes machine_full so nothing is stored against the item.

**T-3** The hold word and its reason
- Rules: RG-254-22
- Files: crates/agents/src/room.rs, crates/agents/src/delegation.rs, crates/cli/src/wiring/agents_delegation.rs, crates/cli/src/wiring/agents_chantier.rs, crates/cli/src/wiring/agents_machine_tests.rs
- Reuse: the budget hold derivation in show and list (agents_chantier.rs) and hold_request (RG-253-13); the budget_spent input of after_run (crates/agents/src/delegation.rs)
- Brief: room.rs gains the derived hold; after_run gains the machine row after budget and before question, the verdict passed in like budget_spent; ended_of passes it; show and list serve hold = machine with the new member hold_reason, derived at read time, never stored.

**T-4** Nobody starves
- Rules: RG-254-23
- Files: crates/agents/src/room.rs, crates/agents/src/reconcile.rs, crates/cli/src/wiring/agents_reconcile.rs, crates/agents/tests/room.rs, crates/cli/src/wiring/agents_recovery_reconcile_launch_tests.rs
- Reuse: the slot semantics of launch_owed (agents_reconcile.rs: true only when the launch reached the tool); the owed fact of plan_reconcile (crates/agents/src/reconcile.rs)
- Brief: room.rs gains by_wait (ascending owed_since, ties by key); ItemFacts gains owed_since and plan_reconcile emits Launch actions in wait order instead of name order; gather reads owed_since from the record; the executor tries the next owed item in the same tick when one is refused for its own reason, the slot staying free.

**T-5** The disk is given back
- Rules: RG-254-24
- Files: crates/agents/src/room.rs, crates/cli/src/wiring/agents_reconcile.rs, crates/agents/tests/room.rs, crates/cli/src/wiring/agents_machine_tests.rs
- Reuse: sweep_orphans (agents_reconcile.rs) for the tick site and the report pattern; the lease facts of crates/agents/src/lease.rs (read, unmodified); git check-ignore for the ignore fact
- Brief: room.rs gains freed_candidates (handed over, or run ended and stopped; lease free; no session of the item still running; git ignores target); the wiring deletes <copy>/target at the tick beside sweep_orphans, the folder only, and reports the copy and bytes in a new freed field of the reconciliation report.

**T-6** agents.machine.show
- Rules: RG-254-25
- Files: crates/agents/src/room.rs, crates/cli/src/wiring/agents_machine.rs, crates/cli/src/wiring/agents.rs, crates/cli/src/wiring/agents_machine_tests.rs, crates/cli/tests/conformance.rs
- Reuse: the read-action pattern of agents.chantier.cost (RG-253-6); the descriptors chain and dispatch of crates/cli/src/wiring/agents.rs
- Brief: room.rs gains the pure aggregation; agents_machine.rs serves the read action (facts with unknown marked, limits, the current verdict with reason, each held item's wait); agents.rs registers it; conformance.rs gains the parity rows of the new action if the catalogue checks require them.

**T-7** A stopped session stays stopped
- Rules: RG-254-26
- Files: crates/agents/src/session.rs, crates/cli/src/wiring/agents_wake.rs, crates/agents/tests/session.rs, crates/agents/tests/adapter_vibe.rs, crates/agents/tests/claude_code.rs, crates/cli/tests/agents_setup_live.rs, crates/cli/tests/mvp_store_snapshot.rs
- Reuse: map_observation, the one mapping both adapters' reads go through; state_now (an ended session stays ended)
- Brief: the shared mapping gains the stored state as an input — stopped by Anvil and observed idle reads stopped, observed working reads working — and every caller passes it: plan_poll, the two poll sites of agents_wake.rs, and the readers in the named test files; the poll writes no update and re-issues no stop for a session that reads stopped.

## Acceptance, observable by the pilot

1. With the defaults, a start is refused machine_full with its reason when the facts cross a limit; nothing is stored against the item; the item reads hold = machine with hold_reason; a later tick starts it by itself once there is room; a hand resume is refused the same way; an unreadable fact reads unknown and blocks nothing (RG-254-20, RG-254-21, RG-254-22).
2. Two owed items start in wait order, not name order; an item refused for its own reason does not spend the tick (RG-254-23).
3. After a hand-over, the target folder of the session's copy disappears at a tick and the reconciliation report says what was freed; the copy, the branch and every git-known file remain (RG-254-24).
4. agents.machine.show serves the facts, the limits, the current verdict and each held item's reason (RG-254-25).
5. A session Anvil stopped whose tool reports idle reads stopped at every tick and is not re-stopped; observed working reads working, for both tools (RG-254-26).

## Watch

- The code submit refuses file_not_planned for a touched file no task names: the skeleton names every test declaration site it adds, and the da may amend the Files bullets.
- New settings are listed in crates/cli/tests/pilot_only/ST-254.txt (the pilot_only catalogue test reads it).
- The deletion of RG-254-24 is the only destructive act of the story: bounded to <copy>/target of copies Anvil created, only when git ignores it, never while the item runs. Everything else is reversible (defaults, derived holds, order).
