# st-2532 · da round 1 · devil's advocate review of sheet revision 3

Sheet revision 3 read from the store; every claim checked against the code of this worktree (branch an/st-2532/s-cc3cfafb3d47). Read only; nothing committed. Contract ST-252 read first, as the intention asks.

## Verdict

Validate with amendments. No rule is removed and no file new to the plan is needed: every amendment corrects, tightens or clarifies inside files the tasks already name. A2 adds crates/cli/src/wiring/agents_chantier.rs to T-1's brief — a file already in the plan through T-4/T-5/T-6, so the plan gains no file.

## Amendments

**A1 — RG-253-10, correction: the setting action refuses the word today.** tier_set (crates/cli/src/wiring/agents_session.rs:2385) gates the model on validate_model and refuses on error; validate_model (crates/agents/src/role.rs:66) requires an alphanumeric first character, so the word `-` is refused model_invalid and the pilot can never store it. The rule's own justification ("a word validate_model refuses") cites the very gate that blocks it. Amend the rule: tier_set accepts the single word `-` as the model and stores it; every other invalid text is still refused at the setting, and a stored invalid text still reads as the tier's default. agents_session.rs is already in T-3.

**A2 — RG-253-8, correction: T-1's brief omits the file the rule names.** The machine-launch row requires store_refusal to exclude provider_not_allowed; store_refusal is defined in crates/cli/src/wiring/agents_chantier.rs:3322 with its exclusion list (BUDGET_SPENT | LAUNCH_EXISTS | PHASE_CHANGED | PHASE_WAITING | CHANTIER_ENDED), and that file is not in T-1's Files. The bound at the code hand-over reads the files named in the sheet's task bullets (code_violations → verify_task_bounds, agents_chantier.rs:2323 and :3915); whether that bound is per task or story-wide, the T-1 coder's brief must name the file its own rule requires. Amend: T-1 lists crates/cli/src/wiring/agents_chantier.rs. Also pin the class: class_of (crates/agents/src/reconcile.rs:130) is a closed table, any unlisted id Terminal; with the store exclusion the class only labels the reconciliation report row, so state that provider_not_allowed reads Terminal. (A Transient row would need crates/agents/src/reconcile.rs added to the plan; it is not needed.)

**A3 — RG-253-14, correction: the first line of stderr is not an error line.** sealed_command (agents_chantier.rs:2374) runs cargo test without -q ("Without -q the sealed test's own line is in the output"); cargo prints status lines (Compiling, Finished, Running) and warnings to stderr, and run_sealed (agents_chantier.rs:2526) today reads only res.stdout. "The first line of stderr" would usually capture a status or warning line, not why cargo failed — the intention asks for the first error line. Amend: first_error_line takes the first line of stderr that starts with `error`, else the first line of stdout that starts with `error`, cut at ERROR_LINE_MAX with the cut marked.

**A4 — RG-253-8, tightening: the hand-launch check sits after the lease is taken.** In reserve (agents_session.rs:1502) lease::take runs before pick.route, and the only lease cleanup today is on store.apply error. A provider_not_allowed refusal returned after Pick::route would leak the lease file. Amend: the refusal releases the lease (the apply-error remove_file pattern), or the check sits before lease::take.

**A5 — RG-253-11, tightening: classify's row order is only partly pinned.** The sheet pins Permission before Reasoning and Red before Reasoning, but not the order between the end-based classes (Transport, Quota, Budget) and the fact-based ones (Permission, Red): an end Failed with a needed denial, or an end Quota with a refused hand-over, is unpinned. It also never says that end Interrupted or Undetermined reads Unknown. Amend: pin the full row order in the rule (the red tests then pin it) and state Interrupted/Undetermined → Unknown.

**A6 — RG-253-8, clarification: the blocked continuation's visible state is unnamed.** When no push is queued because the provider is disallowed, after_run still answers Continue and no hold stands: what does agents.chantier.show serve meanwhile, and does the reconciliation retry the queueing on each pass so the continuation fires once the provider is allowed again? Amend: name the condition word and the retry.

**A7 — RG-253-8, clarification: the local model's provider read is unpinned.** provider_of (crates/agents/src/provider.rs) is name-prefix based (mistral- → vibe, else claude); the record's tool word (agents_session.rs:1615) and the quota gate both use it. A local model declared in the Vibe configuration under a name without the mistral- prefix reads claude, and the RG-253-8 check would refuse or allow it wrongly. Amend: state the assumption (a local model's name carries the mistral- prefix) or say how the provider of a declared local model is read; if the answer changes the check itself, that comes back to the pilot.

**A8 — RG-253-12, clarification: old records stop counting as failed passes.** failed_passes_of (agents_chantier.rs:1827) today counts every ended code session without hand-over (less limit_hit and pilot_stop); after the change only kept class Reasoning or Red count, and a record written before the change has no class → Unknown → never escalates. That is per the intention, but it is a behaviour change for pre-existing records beyond "readable without a migration"; say it in one line so the review does not re-litigate it.

## Verified as the sheet claims (no amendment)

- validate_model refuses `-` (role.rs:66) — but see A1: tier_set gates on it.
- key::scoped (crates/agents/src/key.rs), the RunLimits::from_texts pattern (crates/agents/src/settings.rs), BUDGET_SPENT (crates/agents/src/refusal.rs).
- after_run, Continued, MAX_CONTINUED = 2 (crates/agents/src/delegation.rs:9,29); RunEnd and RunReport.denied (crates/agents/src/provider.rs:33,68,83).
- ended_of and continue_ended (crates/cli/src/wiring/agents_delegation.rs:190,284), Answer::Waiting read at :258; reserve_resume (crates/cli/src/wiring/agents_wake.rs:301).
- Alert and alert_transition (crates/agents/src/session.rs:120,154); the view's working condition yields to After::Hold (crates/agents/src/view.rs:339,349,394); the "Resume with a higher cap" row keys on the stored refusal id escalation_exhausted (view.rs:664).
- failed_passes_of and passes_of (agents_chantier.rs:1827,1842); run_sealed, outcome_of, sealed_command (agents_chantier.rs:2526,2485,2374); precheck.rs keeps its inline test module (:172).
- pack.rs CAPS (:7) and pack_tests.rs exists; rights() and its fixed prefix list with the git -C forms (crates/agents/src/adapters/vibe.rs:136).
- crates/cli/tests/pilot_only/ST-253.txt exists with the first part's two actions; launch_machine and launch_of are in agents_session.rs:1254,1277; shown is in agents_chantier.rs:2709; store_refusal in agents_chantier.rs:3322.

## What can be undone

All of it. Every new field is optional and every new setting defaults to today's behaviour; the `-` tier word and the provider list are pilot-set store values the pilot can reset or clear; the why line, the kept class, the refusal id, the stored head and the new Alert word are additive record fields old readers ignore; the cherry-pick allowlist prefix is one line in rights() and can be removed. Nothing irreversible, no spend, no migration.
