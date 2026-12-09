# ST-132: plan

Full cycle. Owner writes skeleton and red tests; one fresh coder; devil's advocate on this plan (the gate against cheating is the product).

## T-1 Locks and bounds types
- Rules: RG-132-1, RG-132-4, INV-132-1
- Files: `crates/ctdd/src/lock.rs`, `crates/ctdd/tests/lock.rs`
- Reuse: none (new). Types: `TestFn { path, name, body_hash }`, `Locks(BTreeMap<String,String>)`, `fn seal(&[TestFn]) -> Locks`, `fn print(&Locks) -> String`, `fn parse(&str) -> Result<Locks, LockError>`.
- Red tests:
  - `seal_keys_a_test_by_path_and_name`: one `TestFn{path:"crates/a/tests/x.rs",name:"t1",body_hash:"h1"}` gives `{"crates/a/tests/x.rs::t1":"h1"}`.
  - `print_is_sorted_and_single_line`: two tests given in reverse order print `{"a::t1":"h1","b::t2":"h2"}` with no newline.
  - `locks_round_trip`: `parse(print(l)) == l`.
  - `malformed_locks_name_the_position`: `parse("{\"a\":")` is `Err(LockError{at:5})`; `parse("[]")` is `Err`; a non-string value is `Err`.

## T-2 Seal at the end of skeleton
- Rules: RG-132-1, RG-132-2
- Files: `crates/ctdd/src/lock.rs` (`check_red`), `crates/ctdd/tests/lock.rs`
- Reuse: T-1. Types: `RunResult { test: String, outcome: Outcome }`, `Outcome { Failed, Passed, NotCompiled }`; `fn check_red(&[TestFn], &[RunResult]) -> Vec<Violation>`.
- Red tests:
  - `a_failing_new_test_is_accepted`: `[]`.
  - `a_passing_new_test_is_vacuous_red`: `[Violation::VacuousRed("crates/a/tests/x.rs::t1")]`.
  - `a_test_that_does_not_compile_is_refused`: `[Violation::NotCompiling(..)]`.
  - `a_test_with_no_run_result_is_refused_as_not_run`: `[Violation::NotRun("..::t1")]` (a missing result must never pass).

## T-3 Verify in the code phase
- Rules: RG-132-3
- Files: `crates/ctdd/src/lock.rs` (`verify`), `crates/ctdd/tests/lock.rs`
- Reuse: T-1, `Contract` tasks' `files` (ST-130). `fn verify(&Locks, &[TestFn] /*now*/, changed: &[String], allowed: &[String]) -> Vec<Violation>`.
- Red tests:
  - `an_edited_sealed_test_is_sealed_changed`: sealed `h1`, now `h9` gives `SealedChanged{test:"..::t1",sealed:"h1",now:"h9"}`.
  - `a_deleted_sealed_test_is_sealed_removed`.
  - `a_new_test_is_allowed`: extra `TestFn` not in locks gives `[]`.
  - `a_file_outside_every_task_is_refused`: changed `crates/b/src/y.rs`, allowed `["crates/a/src/x.rs"]` gives `FileOutside("crates/b/src/y.rs")`.
  - `the_story_dir_the_lockfile_and_cargo_lock_are_never_outside`: changed `.ctdd/stories/ST-9/state.json`, `Cargo.lock` give `[]`.
  - `violations_are_sorted_by_test_then_path`: mixed input prints in one fixed order (literal list).
  - `an_empty_lock_with_changed_files_still_checks_bounds`.

## T-4 Wire into submit
- Rules: AC-1, AC-2
- Files: `crates/cli/src/wiring/agents_chantier.rs` (skeleton and code submits, next to `precheck_code` ~l.1144), `crates/cli/src/wiring/agents_chantier_tests.rs`, `crates/agents/src/precheck.rs` (a `skeleton` rule list), `docs/contract/ST-132.md`.
- Reuse: the existing `precheck_failed` path, the local git diff already used by `precheck_code`.
- Red tests (wiring, with the simulated launcher and a temp git repo):
  - `a_skeleton_submit_with_a_passing_test_is_precheck_failed_vacuous_red`.
  - `a_skeleton_submit_writes_locks_json_sorted`.
  - `a_code_submit_that_edits_a_sealed_assert_is_precheck_failed_sealed_changed`.
  - `a_code_submit_that_adds_a_test_passes`.
  - `a_light_cycle_has_no_seal_and_no_violation` (light has no skeleton phase, `locks.json` absent means no check).

Order T-1, T-2, T-3, T-4. When chantier 2 lands `verify_task_bounds`, T-3's `verify` becomes a call to it with the same tests.

Closing line for epic E4.1 is in ST-131's plan; this story's coder receives T-1..T-4 tests plus the wrong case: hash only the test name, `an_edited_sealed_test_is_sealed_changed` must fail.
