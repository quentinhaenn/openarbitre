# ST-163: plan

Zone Full for `crates/ctdd` and the lock check (the gate against cheating is the product); CLI wiring Gen. Owner writes skeleton and red tests in one commit; one fresh coder. Order T-1 to T-3.

### T-1 Lock: build, red check, store (AC-1)
- Files: `crates/ctdd/src/lock.rs`, `tests/lock.rs`; `crates/cli/src/wiring/agents_chantier.rs` (skeleton submit, beside `precheck_sheet` ~l.1213), `agents_chantier_tests.rs`.
- Types: `Sealed { symbol: String, body_hash: String }`, `Lock { tests: Vec<Sealed>, files: Vec<(String /*path*/, String /*sha256*/)> }` (sorted; to and from JSON in the CLI with `serde_json`), `RunResult { test, outcome: Failed|Passed|NotCompiled }`, `fn seal(cited: &[String], tagged: &[(String /*rule*/, Sealed)], laws: &[(String, String)]) -> Lock`, `fn check_red(&Lock, &[RunResult]) -> Vec<Violation>`.
- RED (`tests/lock.rs`):
  - `seal_keeps_only_the_cited_rules_tests`: tags for `chantier/REF-04` and `chantier/REF-05`, story cites `chantier/REF-04`: one sealed test.
  - `seal_takes_law_and_spec_of_cited_domains`: files `laws/chantier.law`, `laws/chantier.spec` with their hashes, sorted; `laws/pricing.law` not cited, not taken.
  - `lock_round_trips_through_json` (CLI): written then read back from `state.json`, equal; written twice, the same bytes.
  - `a_passing_sealed_test_is_vacuous_red`, `a_non_compiling_one_is_refused`, `a_sealed_test_with_no_result_is_not_run` (a missing result never passes).
  - `cli`: a skeleton submit with one passing sealed test is refused `precheck_failed` naming `vacuous_red`; with all red, `state.json` gains `skeleton_lock`.

### T-2 Check at code submit (AC-2)
- Files: `crates/ctdd/src/lock.rs` (`fn verify(&Lock, now: &[Sealed]) -> Vec<Violation>`: sealed tests only), `tests/lock.rs`; `crates/cli/src/wiring/agents_chantier.rs` (code submit, beside `precheck_code` ~l.1257: calls `ctdd::lock::verify` and `arbitre_diff::bounds::verify_task_bounds` with the lock's files as `Locked::Bytes`, merges and sorts the violations).
- Reuse: `verify_task_bounds`, `Change`, `Locked::Bytes` (diff, unchanged); codegraph `body_hash`.
- RED:
  - `an_edited_sealed_test`: `sealed_changed` with both hashes; `a_removed_sealed_test`: `sealed_removed`.
  - `a_sealed_test_in_mod_tests_is_checked_by_body`: the code above it in the same file changes, the test body does not: no violation.
  - `the_law_is_locked` (CLI): a change to `laws/chantier.law` gives `law_locked`.
  - `outside_the_plan` (CLI): change to `crates/b/src/y.rs` with tasks' files `crates/a/src/x.rs` gives `file_outside`; the story folder and `Cargo.lock` never do.
  - `a_new_test_is_free`: an extra tagged test not in the lock gives nothing.
  - `violations_sorted`: mixed input gives a literal list in one order.

### T-3 Compiled contract and Decision-Diff (AC-3)
- Files: `crates/ctdd/src/contract.rs`, `tests/contract.rs`; `crates/diff/Cargo.toml` (dependency `arbitre-ctdd`), `crates/diff/src/report.rs` (`untested_rules`), `crates/diff/src/summary.rs` (read base and head `laws/*.spec`), `crates/diff/tests/` (new case).
- Types: `Contract { rules: Vec<RuleChange { id, change: Added|Changed|Removed, symbols, checks }> }`, `fn compile_contract(base: &Spec, head: &Spec) -> Contract`, `fn untested(&Contract, base_checks: &[Sealed], head_checks: &[Sealed]) -> Vec<String>`.
- RED:
  - `contract_lists_changed_rules_only`: base and head pricing, `REF-01` 50% to 51%, `PROP-01` added: `[PROP-01 Added, REF-01 Changed]`, sorted by id.
  - `a_changed_rule_with_unchanged_checks_is_untested`: `REF-01` changed, its test's body hash equal: `["pricing/REF-01"]`; its test edited or a new test tagged: `[]`.
  - `diff_reports_untested_rules_without_failing`: a summarize on a fixture branch gives `untested_rules == ["pricing/REF-01"]` and `failed() == false`.

Checks before push: `cargo fmt --check`, `make crate C=arbitre-ctdd`, `make diff`, `make cli`, `make graph`.

Files also: `scripts/lib/graph.py` (`arbitre-diff` may use `arbitre-ctdd`). Wrong case: let `verify` skip tests whose file is also changed; `an_edited_sealed_test` must fail.

Coder: Sonnet. Receives the red commit, this plan, `lang.md` 10.
