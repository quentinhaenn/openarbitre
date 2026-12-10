# ST-133: plan

Zone Full for `crates/ctdd`; CLI wiring Gen. Owner writes skeleton and red tests in one commit; one fresh coder (Haiku is enough for T-3 wiring once T-1 and T-2 are green; one coder for the story anyway). Order T-1 to T-3.

### T-1 Runtime (AC-1)
- Files: `crates/ctdd/Cargo.toml` (`rt` feature: `std`), `src/rt.rs`, `tests/rt.rs` (`required-features = ["rt"]`), fixture `tests/laws/pricing.spec` (ST-132's golden).
- Types: `Example { index: usize, kind: In | Out, values: Vec<(String, String)> }` with `fn get(&self, path) -> &str` that records the read.
- RED (`tests/rt.rs`: one directory for the binary, set once by `law::record_to` under `CARGO_TARGET_TMPDIR`; each test uses its own rule ids and reads only its lines, so parallel tests never mix; no `set_var`):
  - `when_returns_the_guard_and_records`: three calls `when("pricing/REF-01", b)` with `true, false, true` return the same values; the file holds 3 `call` and 2 `hit` lines for that id, tab-separated.
  - `unset_dir_records_nothing` (in its own test binary `tests/rt_off.rs`): no `record_to`, no `LAW_HITS_DIR`: `when` returns its guard and no file appears.
  - `examples_come_from_the_spec`: `examples("pricing/REF-01")` gives 2 examples, `in discount=51%` and `out discount=50%`, in that order.
  - `reading_an_example_records_it`: reading example 1 only gives one `example` line with index 1.
  - `an_unknown_id_gives_no_example`: `examples("pricing/REF-99")` is empty (the verdict then reports it).

### T-2 Verdicts (AC-2)
- Files: `src/verdict.rs`, `tests/verdict.rs`.
- Types: `Outcome { test: String, passed: bool }`, `Record` (parsed line), `Verdict { rule, kind: Pass|Fail|Vacuous|Missing|Drift, blocking: bool, detail }`, `fn verdicts(&Spec, &[Record], &[Outcome], drift: &[String]) -> Vec<Verdict>`.
- RED (`tests/verdict.rs`, pricing `Full`, min 10):
  - `ten_hits_and_both_examples_pass`: `PASS`, not blocking.
  - `nine_hits_is_vacuous_and_blocks_in_full`: `VACUOUS`, blocking, detail `9 of 10`; the same in a `Std` law (min 3, 2 hits) is `VACUOUS` not blocking.
  - `an_example_never_read_is_vacuous`: 10 hits, example 0 read, example 1 not: `VACUOUS`, detail names example 1.
  - `a_failed_test_is_fail_even_with_hits`: `FAIL` before `VACUOUS`.
  - `no_tagged_test_is_missing`; `a_drifted_rule_is_drift_whatever_the_rest`.
  - `records_of_other_domains_do_not_count`: hits for `chantier/REF-01` do not count for `pricing/REF-01`.
  - `a_malformed_record_line_is_skipped_and_reported`: one garbage line among good ones: verdicts unchanged, one diagnostic `record_malformed`.

### T-3 `arbitre law verify` (AC-3)
- Files: `crates/cli/src/wiring/law.rs`, `law_tests.rs`.
- Reuse: ST-132 `compile --check`; the process launch pattern of `crates/cli` (no new dependency); test outcomes from the plain `cargo test` lines `test <name> ... ok|FAILED`, mapped to checks as AC-3 says. The nested `cargo test` of `law_tests.rs` uses the caller's `CARGO_TARGET_DIR`.
- RED (`law_tests.rs`, temp repository with a tiny crate depending on `arbitre-ctdd` with `rt`, one tagged test):
  - `verify_passes_a_rule_exercised_enough`: exit 0, line `pricing/REF-01 PASS`.
  - `verify_blocks_a_vacuous_rule_in_full`: the test calls `when` with `false` only: non-zero, `VACUOUS 0 of 10`.
  - `outcome_maps_to_its_check`: unit test `tests::a` in crate `x` and integration test `a` in `tests/b.rs` map to `rust:x::tests::a` and the `tests/b.rs` symbol; two tests named `a` in two binaries are not mixed.
  - `verify_refuses_on_drift_before_running`: law edited: non-zero, no test run (the hits directory stays empty).

Checks before push: `cargo fmt --check`, `make crate C=arbitre-ctdd`, `make cli`. Wrong case: count a call as a hit; `when_returns_the_guard_and_records` must fail.

Coder: Sonnet. Receives the red commit, this plan, `lang.md` 7.2, 9.2.
