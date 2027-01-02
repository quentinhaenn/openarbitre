# DA st-2541, round 1 — devil's advocate

Read: the sheet (revision 2), docs/contract/ST-253.md and ST-254.md, crates/agents/src/reconcile.rs, session.rs, settings.rs, chantier.rs, crates/cli/src/wiring/agents_reconcile.rs, agents_session.rs, agents_wake.rs, agents_delegation.rs, agents_chantier.rs, agents.rs, crates/cli/tests/pilot.rs and conformance.rs, docs/decisions/build-dirs.md.

## Verified against the code — the sheet's claims hold

1. The gate sites of RG-254-21 all exist as named: reserve (agents_session.rs, budget gate beside it), reserve_resume (agents_wake.rs), continue_ended (agents_delegation.rs), gather (agents_reconcile.rs), and store_refusal's exclusion list (agents_chantier.rs) where machine_full must be added. launch_next (agents_chantier.rs) calls launch_machine → launch_of → reserve: every start path funnels through reserve, so the gate has no hole.
2. "Owed launches are tried today in the order of the item names": plan_reconcile sorts items by key — accurate.
3. The slot semantics of RG-254-23 already exist: reconcile() spends the slot only when launch_owed answers true, and launch_owed (agents_reconcile.rs) returns Ok(true) only when the launch reached the tool; any refusal leaves the slot free and the next owed item is tried in the same tick. Only the order changes.
4. RG-254-26's defect is real: map_observation (session.rs) maps a tool "idle" to Inactive whatever the stored state, and plan_reconcile's StopFenced row fires on observation == Inactive — a session Anvil stopped and observed idle is re-stopped at every tick today.
5. The two map_observation poll sites of agents_wake.rs exist, as named.
6. The settings patterns exist (RunLimits::from_texts, TurnSettings::from_texts in settings.rs). The pilot_only catalogue test (crates/cli/tests/pilot.rs) compares the exact sorted list of pilot_only action names against tests/pilot_only/*.txt, which today lists agents.settings.turn-lanes: agents.settings.machine-limits must be added to ST-254.txt, and T-1 names the file.
7. crates/agents/src/machine.rs exists (ST-76, imported by agents_reconcile.rs): the room.rs naming is justified. The #[path] module plus #[cfg(test)] tests pairing pattern exists in agents.rs.
8. Every file named in T-7 exists (crates/agents/tests/session.rs, adapter_vibe.rs, claude_code.rs; crates/cli/tests/agents_setup_live.rs, mvp_store_snapshot.rs).

## Amendments — correct, tighten, clarify; no rule removed, no file added

**A1 (RG-254-23 / T-4, correct): pin the source of owed_since.** No existing field answers "when the current attempt's launch became owed": the Chantier history kinds are created, submitted, validated, resumed, reopened, amended, cycle_bypassed, ended, abandoned, rebound, delegated/undelegated — none marks a launch becoming owed. Name the exact derivation (for example the at of the last history entry of the current phase, or launch_refused_at of a valid refusal, absent sorts last), or name the new stored field and the file that writes it in T-4's Files. As written, the skeleton and the coder can implement two different orders.

**A2 (RG-254-20 / T-1, tighten): name the OS source of each fact in the T-1 brief** — macOS (hw.memsize, vm.loadavg with hw.ncpu, statvfs on the data volume, and the memory-pressure source) and Linux (/proc/meminfo, /proc/loadavg, statvfs, /proc/pressure/memory with the named thresholds that normalize it to normal/high/critical; Linux offers no ready-made level). "What macOS and Linux already offer" is otherwise unpinned.

**A3 (architecture, correct): the cfg(test) default of the machine port must not be the real adapter.** Followed literally, the with_launcher pattern leaves the real adapter as the default in tests — but unlike the launcher, the machine is read on paths most existing tests exercise (gather, reserve, and show's derived hold of RG-254-22), so existing tests would read the real machine and could flake, against "tests give the facts, never the real machine". State in RG-254-20 / T-1: in cfg(test) the default is a stub with fixed facts (unknown, or generous), with_machine injects the facts a test needs; the real adapter is constructed only in non-test builds.

**A4 (RG-254-24, clarify): name the override of docs/decisions/build-dirs.md.** That accepted decision states build-folder release is "one mechanism" (the release pass of session-resource-lifecycle.md) and that an automatic cleaning script was "written and dropped" as a second mechanism. RG-254-24 is a second, automatic mechanism; the pilot's intention commands it, so say in RG-254-24 that it overrides that clause for <copy>/target of the copies Anvil created only. Updating the decision record itself would add docs/decisions/build-dirs.md to the Files — not requested here; if the pilot wants it, that needs back-sheet.

**A5 (RG-254-26, tighten): pin the truth table of the shared mapping** for stored stopped × tool reading: idle → stopped and working → working (named), plus unknown vocabulary → stopped (never reactivate on an unreadable word) and absent from the listing → as today (plan_poll already leaves an ended session ended). Otherwise each caller can pick a different row.

**A6 (RG-254-21, tighten): name machine_full's class.** class_of (reconcile.rs) is a closed table reading any unlisted id Terminal; if the facts change between gather and reserve, launch_owed's report row would label machine_full "terminal" though the condition is transient. Either state that gather's gate makes the reserve refusal unreachable for owed launches, or list machine_full as transient so the report row reads right. store_refusal excludes it per T-2, so nothing is stored either way.

**A7 (RG-254-22, clarify): say the derived hold flickers.** Derived at read time, show and list read the machine facts on every read and the word can move with load between ticks; state that unknown facts serve no machine hold (unknown never blocks). This matches "reads as held" and "never stored"; the pilot should expect a moving word, not a latched one.

## Watch (no amendment)

- RG-254-24 runs git check-ignore per candidate copy per tick; bound the candidates to copies whose target folder exists (implied; say it in the skeleton).
- docs/contract/ST-254.md gains RG-254-20..26 the way RG-254-1..7 were recorded (a separate docs work item, the st-2543 pattern); no task here names it, which matches that pattern.

## Reversibility (asked in the intention)

Reversible: the limits (pilot settings, defaults when absent), the derived hold (never stored), the wait order (a pure function). Irreversible but bounded: the deletion of <copy>/target — only when git ignores it, only copies Anvil created, never while the item runs; the copy, its branch and every git-known file are untouched. Record formats unchanged: new fields read as absent or default, so records written before stay readable. No screen change.

## Denied calls (reported, not retried)

Four calls were denied by the approval callback during this review: a jq read of the session's saved tool-result file, a compound sed+grep on agents_chantier.rs, a recursive grep on chantier.rs, and a recursive grep for pilot_only under crates/cli/tests. Each was replaced by read_file or a single-file grep; none was retried.

Verdict: validate with amendments A1 to A7.
