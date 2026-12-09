# ST-116: plan

## T-1 Exact cfg(test)
Brief: AC-1. Files: `crates/diff/src/rust/structure.rs` (use codegraph's `is_test`), tests in `crates/diff/tests/rust_reader.rs`. Reuse: ST-110 `FileIndex`.
RED TESTS: `cfg_all_test_module_is_hidden_from_public_api`: `#[cfg(all(test, unix))] pub mod t { pub fn a() {} }` yields no public item. `cfg_not_test_module_is_kept`: `#[cfg(not(test))] pub mod v { pub fn c() {} }` yields `v` and `v::c`. `doc_text_is_not_a_cfg`: `#[doc = "cfg(test)"] pub fn f() {}` yields `f`. `cfg_any_test_is_kept`: `#[cfg(any(test, unix))] pub fn d() {}` yields `d`.

## T-2 macro_rules bodies
Brief: AC-2. File: `crates/codegraph/src/rust/parse.rs` (ST-110 may already do it: then this task is only the reader test). RED TESTS: `forbidden_call_in_a_macro_body_is_a_violation`: invariants `from = "rust:fx"`, `never_calls = ["rust:std::process::exit"]`, file `macro_rules! die { () => { std::process::exit(1) } }` gives 1 violation at line 1. `metavariable_call_is_no_violation`: `macro_rules! m { ($x:expr) => { $x() } }` gives 0. `unused_macro_still_counts`: the macro is never invoked; still 1 violation.
Wrong case: skip `macro_definition`; `forbidden_call_in_a_macro_body_is_a_violation` fails.

The coder receives: this plan, `rust_reader.rs` new tests, and the instruction to run `cargo run -p arbitre-cli -- diff check` at the end and list new violations.
