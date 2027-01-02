# ST-2542 da, round 1 — devil's advocate review of sheet revision 5 (st-2542.sheet.5)

Verdict: validate with amendments. No amendment removes a rule or adds a repository file; two name a back-sheet trigger if the pilot chooses the wider option. Read-only review; nothing committed.

## Premises verified against the repository (all hold)

- RG-254-6's premise: deliver_questions -> all_reviews -> review_of per pull request, each through review_port::with -> open_existing (store.rs), so the store is reopened and integrity-checked per PR today (agents_delivery.rs, review_port.rs).
- RG-254-3/T-5's premise: run_sealed exists (agents_chantier.rs:2526) and runs each sealed test alone via std::process::Command::new("cargo") at code submit (:3911, :3946); it also runs cargo metadata (:2414), which is in the fast list — coherent with RG-254-2.
- T-2's pattern: EXEC_LIMIT_SET = "agents.settings.exec-limit" (agents_pilot.rs:28) writing the settings/pilot record; crates/cli/tests/pilot_only/ST-253.txt exists.
- T-1's pattern: RunLimits::from_texts over the settings/pilot record (crates/agents/src/settings.rs).
- T-3's pattern: the hidden first word exec_envelope_if_asked (modules.rs:70).
- STOP_GRACE_SECS = 5 (crates/agents/src/exec.rs:18); lease.rs take/probe/stop_group as described.
- zones.toml and scripts/full-paths.toml are consistent with the Full cycle claim (launcher.rs, agents_session.rs, agents_chantier.rs, agents_pilot.rs are always Full).
- libc is already a direct dependency of the anvil crate (crates/cli/Cargo.toml); crates/agents has none.

## Amendments (correct, tighten, clarify)

A1 — T-7's stop mechanism contradicts RG-254-4 and RG-254-5 (correct). lease::stop_group refuses to signal when the probed lease is Free (lease.rs: "if probe(path) == Probe::Free { return Stop::NotHeld; }"), but RG-254-4 defines an orphan by a free lease: as briefed, the sweep can never stop anything. And stop_group signals the whole process group (-pgid), which would signal ReportOnly group-mates, contradicting RG-254-5's "never signalled". Amend the brief: stop the classified pid only (SIGTERM, STOP_GRACE_SECS grace, SIGKILL), re-verify command line and cwd immediately before each signal, never signal the group. lease.rs gains a pub per-pid helper on the stop_group pattern but without the lease-held guard (signal and kill_args are pub(crate), unreachable from the cli wiring); update zones.toml's "lease.rs reused unmodified" note and the T-6/T-7 reuse lines accordingly.

A2 — RG-254-4/T-6/T-7 must name the sources they rely on (correct). The store's session record (Rec, agents_session.rs) holds no pgid; the recorded process group lives in the adapter's state.json (Vibe: <data>/sessions/<id>/vibe/state.json, field group, vibe.rs) — last run only, earlier runs' groups are unrecorded (name that ceiling), and the Claude Code adapter records none (claude --bg, no group). The liveness lease is the adapter's run lease (Vibe: run.log, probed in vibe.rs session_end), not session_lease_path: verified that <data>/sessions/<id>.lease is a launch-window mutex only (taken in reserve, held to the end of launch_of, try-taken in gather and adopt_if_lost for Reserved records, removed in undo) — it reads Free even while the session runs, so T-7's briefed probe on it proves nothing and would let a drifted "ended" record expose a live run.

A3 — T-4's brief and the constraints disagree (clarify, back-sheet trigger). The constraints stay out of router.rs, delegation.rs, machine.rs only; T-4's brief additionally excludes the claude_code adapter, claiming ST-2532 owns it — the intention names no adapter. Either state the ceiling in RG-254-1 and RG-254-4 (the turn and the sweep cover sessions whose launcher records a process group and receives the shim — Vibe today; others take no turn and are never swept), or, if Claude Code sessions must be covered, that adds crates/agents/src/adapters/claude_code.rs to the tasks: back-sheet.

A4 — "Machine-wide" locks are per-store (clarify). data_dir is the store file's parent (agents_exec.rs data_dir), so <data>/turn/locks/<n>.lock is one lock set per store. The default deployment has one store per user (machine-wide in practice); sessions on another --store/ANVIL_STORE do not queue together. Say "wide across the sessions of one store" and name the ceiling, or move the lock directory off the store-derived path.

A5 — T-3 must name the CLOEXEC step and the store path (tighten; prevents a predictable failure). std opens every file with O_CLOEXEC, so the lock descriptor dies at exec unless cleared: clear it with libc::fcntl(F_SETFD, 0) before CommandExt::exec — libc is already a dependency of the anvil crate, so keep the fcntl in the wiring (crates/agents has no libc). Also name how anvil turn learns the store path to read turn_lanes: the shim embeds --store <path> (it is written per <data>), and run_sealed passes it, on the exec-envelope pattern (ST-37 decision 2).

A6 — CARGO_BUILD_JOBS as briefed is vacuous for Vibe and absent for the sealed tests (tighten). vibe's kept_env is a fixed 26-name list without CARGO_BUILD_JOBS and run_env strips every other ambient variable, so "unless already present in the kept environment" can never hold; and the sealed tests (T-5) run in the anvil process's environment, not the session's, so they would get no bound at all while holding a lane. Amend: set CARGO_BUILD_JOBS in anvil turn at exec time when absent (covers session cargo and sealed tests alike), and add the name to kept_env so a pilot-set value passes through.

A7 — RG-254-2 needs a default (tighten). Only an exact first-argument match (fmt, metadata, --version, tree) is fast; every other shape — flags before the subcommand, aliases, unknown words — takes a turn. The safe side.

A8 — RG-254-7's counting test needs exact numbers (tighten). Pin them: a quiet tick makes 0 open_existing calls; a tick with facts makes 1 for the whole run. Name what "noticing" reads: the run's own store connection — no open_existing, no tool read, no forge read. And state that "an open pull request" is a store fact (a live work item with a review), not a live forge read — gather reads the forge per live item for pilot callers (agents_reconcile.rs), so otherwise the quiet tick cannot stay quiet.

A9 — T-7 must name the observation mechanism (clarify, back-sheet trigger). Listing a group's processes and reading another process's cwd on macOS needs ps and lsof output parsed in the wiring (no new dependency); name them in the brief. If the cwd read is judged not worth it, dropping the cwd alternative from condition (b) weakens RG-254-4: back-sheet.

## What can be undone (my judgment, for the note)

Reversible: the shim folder and PATH prefix, the marker variable, the turn_lanes setting and its pilot-only action, the store-once and quiet-tick changes, and every orphan report. Irreversible: orphan signals — a wrongly classified orphan is killed, as the sheet already says. A1 is what makes that acceptable: per-pid signalling, re-verification immediately before each signal, and never a group signal keep the blast radius at one classified process; RG-254-5's report-only class stays untouched. The pgid-recycle risk that stop_group's lease-held guard exists for (ST-37 decision 7) returns in the sweep because the lease is free by definition; the two-condition rule plus A1's re-verification is the only protection, and the sheet should say so in "What can be undone".

## Scope notes

- Seven rules, one delivery: within the pilot's cap.
- The marker name must not start with ANVIL_ (lease.rs launch scrubs ANVIL_*): T-1 already says so — kept.
- run_sealed runs one cargo per sealed test; under T-5 each takes a turn, which is the intent.
- A waiting anvil turn polls at the lease tick with no timeout of its own; the session's run limits and group stops bound it. Acceptable ceiling; no amendment.
