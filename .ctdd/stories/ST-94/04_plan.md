# ST-94: plan

Cycle: full (authorization). Three PRs in order, one fresh agent per task (Sonnet; Opus medium only for the devil's-advocate pass on PR 2). Checks per AGENTS.md on touched crates, `npm test` for the UI, `arbitre diff summarize` before each push, CI green gates the merge. Size M to L overall, about 4 h with agents.

## PR 1: inbox module (propose, accept, dismiss, delete, triage pilot-only)

### T-1 Triage and edit pilot-only, callers fixed (Full)
- Rules: RG-94-6, D-1.
- Files: `crates/inbox/src/lib.rs` (flag on `inbox.triage` and `inbox.edit`), `crates/cli/tests/inbox.rs`, `crates/inbox/tests/inbox.rs`, `crates/cli/tests/pilot_only/ST-94.txt` (new, one action per line), `crates/cli/tests/pilot_only/` listing if a base file names it.
- First: `grep -rn "inbox.triage\|inbox triage"` over `crates`, `scripts`, `docs` and list every caller in the PR body.
- Reuse: the pilot-surface helpers used by other `pilot_only` tests (`Surface::pilot()`, `agents_pilot.rs` pattern); the session refusal `not_pilot_action`.
- Tests: a session call is refused and the item unchanged; the pilot call behaves as before (ST-91 refusals).

### T-2 Proposal fields and `inbox.propose` (Full)
- Rules: RG-94-1, RG-94-2, D-2.
- Files: `crates/inbox/src/lib.rs`, `crates/inbox/tests/inbox.rs`.
- Reuse: `arg`, `decode`/`to_value` (add the three fields next to `CONTEXT`), `entry_props`, `edit` as the model for refusals and `Change::field`; `agents_dates.rs` for how an empty value reads as absent (check the store's `Change` set first: a cleared field is written empty and `decode` filters empty).
- Tests: the AC list; status, text, ref unchanged; non-`new` refused; `to: done` refused; control characters stripped.

### T-3 `accept` (text and ref, stamp check), `dismiss`, `delete {ids}` (Full)
- Rules: RG-94-3 to RG-94-5, D-3, D-4.
- Files: `crates/inbox/src/lib.rs`, tests, `crates/cli/tests/pilot_only/ST-94.txt`.
- Reuse: `triage`'s transition rules (same refusals), `Change::Delete` as in `agents_dates.rs` (`records()` must stop returning a deleted item: test it; `all()` may need the `Status::Present` filter used in `agents_dates.rs`), the `ids` list schema (`list(...)`).
- Tests: the AC lists; bulk with a mix (partial result); one atomic write per id (a failing id leaves the others applied); delete then list.
- Wrong cases to try: listed in `02_specs.md`.

### T-4 Contract text (Gen)
- Files: `docs/contract/ST-94.md` (add-only entries and the one tightening, dated), `docs/glossary.md` (proposal, triager, origin).

## PR 2: the triager role and its launch (Full; devil's advocate done: `05_devil.md`)

### T-5 `triage.rs`, generalised confinement (Full)
- Rules: RG-94-7, RG-94-9, D-5.
- Files: new `crates/agents/src/triage.rs` (+ `lib.rs` mod), `crates/agents/src/setup.rs` (leave `ALLOWED`, `allow_rules` as they are), `crates/cli/src/mcp/call.rs` (`setup_gate` uses `confined`; `inbox.propose` only for the triager and the pilot; catalogue test gets a triager twin), `crates/cli/src/wiring/agents_session.rs` (`make_copy` allow rules by role; `is_setup` untouched), their tests.
- Reuse: `setup::allow_rules` pattern and its no-drift test (`agents_setup_tests.rs:232`, `agents_limit_tests.rs:377`); `check_allowed` refusal shape; `strip_control`.
- Tests: exactly two allowed names; settings file has exactly two rules and `dontAsk`; every other role's settings file unchanged; the prompt names only allowed actions.

### T-6 `agents.inbox.triage` and its launch (Full)
- Rules: RG-94-8, D-6.
- Files: `crates/cli/src/wiring/agents_session.rs` (`launch_triage`, reserved-prefix refusal next to `setup::reserved`), `agents.rs` (descriptor, dispatch), `crates/cli/src/serve/gate.rs` (`with_declared_repo`), `crates/cli/tests/pilot_only/ST-94.txt`, tests.
- Reuse: `launch_story` and `launch_setup` (call shape), setup's liveness check in `reserve` (keyed on the role, no `orchestrates`), `launch_of` untouched; `agents_role.rs` needs no change unless role names are enumerated (check `validate_role`).
- Tests: the AC list; reserved chantier refused to `session.start`; role undeclared still launches (alert).

## PR 3: interface and story frame

### T-7 Story frame with `## Origin` (Full, prompt text)
- Rules: RG-94-11. Files: `crates/agents/src/story.rs` (frame text and its exact-frame test).

### T-8 Inbox UI (Gen)
- Rules: RG-94-10, D-7, D-8.
- Files: `crates/web/ui/src/inbox.ts`, `screens/Inbox.tsx`, `inbox.test.ts` (and a screen test beside the existing ones).
- Reuse: `SetupPanel.tsx` (`ticked`, `tick`, group ticking, one validation call), `setup.ts` `groups` shape, the keyboard-triage `sel` and `targetsOf`, `useStore().run` and `needsWindow`, `Modal` (Edit box like `RefineBox`), `HandBox`.
- Do: replace every `post('inbox.triage')` and `post('inbox.edit')` by `run(...)` (check one presence window covers N calls in the keyboard bulk, or use one bulk call); proposal line on rows; bulk bar; Edit box; "Triage with an agent" button with its disabled reasons; `HandBox` keeps `inbox.triage {to: story}`; a bulk "Delete ticked" (`inbox.delete {ids}`).
- Tests: the RG-94-10 list.

### T-9 Checks and close (Gen)
- Local checks of AGENTS.md, wrong cases listed in each PR body, `state.json` tasks closed in the merging PR.
