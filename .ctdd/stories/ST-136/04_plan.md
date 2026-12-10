# ST-136: plan

Full cycle (confinement). Owner writes the red tests; one fresh coder makes them green without touching a test (`docs/decisions/tests-first-coder.md`).

## T-1 The gate moves into `Dispatcher::call`
- Rules: RG-136-1, INV-136-1
- Files: `crates/cli/src/dispatch.rs` (new private `confined(&self, action, principal)` called in `call` right after `prepare_action`, `:153`), `crates/cli/src/mcp/call.rs` (delete `setup_gate` `:130-154` and its call `:119`; the catalogue tests `:194-240` stay, they use `setup`/`triage` directly), `crates/cli/src/dispatch_tests.rs`, `crates/cli/tests/agents_triage.rs`
- Reuse: the body of `setup_gate` moved as is: `modules::ids(self.modules).contains(&"agents")`, `ModuleStore::new(self.store, "agents", Author::Assistant, self.clock)`, `modules::is_setup`, `modules::role_of`, `setup::check_allowed`, `triage::check_confined`; maps to `DispatchError::Action(ActionError::refusal(r.id, r.message))`. It returns early without a session (`principal.session()`).
- Check first: MCP prepares twice after the move (`mcp/call.rs:113` then `Dispatcher::call`): `fill_defaults` and `conforms` are idempotent, and the first prepare must stay (P-11: a refusal writes nothing and opens no store). The existing P-11 tests are the net.
- Red tests (only those that fail on `main`):
  - `dispatch_tests.rs` `a_setup_session_is_refused_outside_its_list_by_the_dispatcher`: a started session `s-1` of role `setup` (record seeded as `kg_tests.rs:200-215` does, digest of the token that `kg_tests.rs:25,101-107` sets once in the process: reuse that constant, never a second `set_var`); `Dispatcher::call(&agent("s-1"), "inbox.add", {"text":"x"})` is `Err(DispatchError::Action(e))` with `e.id() == "setup_forbidden"`.
  - same file, `a_triager_is_refused_outside_its_four_by_the_dispatcher`: role `inbox-triager`; `inbox.add` gives `triage_forbidden`; `inbox.list` with `{}` is `Ok`.
  - `tests/agents_triage.rs` `the_cli_confines_a_session_like_mcp`: same session through the binary (`on(&f.c.store, &who, &["inbox","add","--text","x","--json"])`, `who` = `ARBITRE_SESSION` and `ARBITRE_SESSION_TOKEN`): exit 1, id `triage_forbidden` for the triager, `setup_forbidden` for a setup session; no session: exit 0.
  - The MCP leg (`a_triager_reaches_four_actions_and_no_other_session_proposes`, same file) passes on `main` and stays green: it is the INV-136-1 net, not a new test.

## T-2 The thread is `pilot_only`
- Rules: RG-136-3
- Files: `crates/cli/src/wiring/agents_orchestrator.rs` (wrap `THREAD` in `pilot(...)` `:178`; delete the check `:348-353`), `crates/agents/src/refusal.rs:43` (delete `THREAD_FORBIDDEN`), `crates/cli/tests/pilot_only/ST-136.txt` (one line `agents.orchestrator.thread`; `tests/pilot.rs:108-127` compares it with the catalogue)
- Reuse: the local `pilot` closure of `descriptors()` (`:33-36`).
- Red tests:
  - `pilot.rs::the_test_action_lists_the_pilot_only_names_of_the_catalogue` goes red by the new file alone (it passes today): it is the guard of this task.
  - `tests/agents_orchestrator.rs` `no_session_and_sessions_are_refused_the_thread_row_42` (replaces `no_proven_session_reads_the_thread_row_42`): the orchestrator's own session, a story session and no session each get `(1, "pilot_only")` on `agents orchestrator thread --project acme`.
  - `agents_orchestrator_tests.rs:358` becomes `only_the_pilot_has_start_retire_and_thread`: `pilot_only("agents.orchestrator.thread")` true, `say` and `list` false.
  - The pilot's read: `agents_orchestrator_tests.rs` helper `thread()` (`:188`, `Principal::Pilot` context) keeps returning the rows; `tests/agents_orchestrator.rs:155` drops `thread` from the help list, `:196-199` reads through the pilot surface or is deleted if none exists in a test (owner decides which, writes why in the commit).

## Checks before push
`cargo fmt --check`; `cargo clippy -p arbitre-cli -p arbitre-agents --all-targets --all-features -- -D warnings`; `cargo test -p arbitre-cli --all-features -q`; `cargo test -p arbitre-agents --all-features -q`.

## Wrong case to try
Remove the call to the gate in `Dispatcher::call`: the two dispatcher tests and the CLI test must fail. Remove `pilot(...)` from `THREAD`: `pilot_only/ST-136.txt` test and the row 42 test must fail.

## Coder
Fresh Haiku makes green; the owner checks `git diff --name-only <start>..HEAD` for test files. Closing line for epic E4.2: the coder receives the three skeletons and every red test, order 134, 135, 136, "make green, touch no test".
