//! ST-255 skeleton: the pure rules of the sealed run, red until the code phase writes them.
//! The four outcome tests move from `crates/cli/src/wiring/agents_delegation_tests.rs` with the
//! same expected values, none weakened, none lost (RG-255-2; they keep their RG-252-7 tags, and
//! the should-panic test gains RG-255-2). The program-choice and argument tests are new, pure
//! (RG-255-3, RG-255-4); the six on-disk `sealed_command` tests stay in the wiring, unchanged.

use anvil_ctdd::lock::Ran;
use anvil_ctdd::run::{Program, Target, outcome_of, program_of, sealed_args};

fn strs(x: &[&str]) -> Vec<String> {
    x.iter().map(|s| s.to_string()).collect()
}

fn target(name: &str, kinds: &[&str], src_path: &str) -> Target {
    Target {
        name: name.into(),
        kinds: strs(kinds),
        src_path: src_path.into(),
    }
}

// ---- RG-255-2: reading the outcome of a sealed run (moved unchanged) ----

// CTDD: RG-252-7, RG-255-2
#[test]
fn outcome_of_reads_the_sealed_tests_own_line_not_the_whole_run() {
    // the sealed test passed while a same-named neighbour failed: the neighbour does not decide
    // (red today: the whole run decides; the reverse, none run and not compiled already hold)
    let stdout = "running 2 tests\ntest a::discount ... ok\ntest a::discount_v2 ... FAILED\n\ntest result: FAILED. 1 passed; 1 failed\n";
    assert_eq!(outcome_of(stdout, false, "discount"), Some(Ran::Passed));
    // the reverse: the sealed test failed, the neighbour passed
    let stdout = "running 2 tests\ntest a::discount ... FAILED\ntest a::discount_v2 ... ok\n\ntest result: FAILED. 1 passed; 1 failed\n";
    assert_eq!(outcome_of(stdout, false, "discount"), Some(Ran::Failed));
    // none run
    assert_eq!(outcome_of("running 0 tests\n", true, "discount"), None);
    // not compiled
    assert_eq!(
        outcome_of("error: could not compile `a`\n", false, "discount"),
        Some(Ran::NotCompiled)
    );
}

// CTDD: RG-255-2
#[test]
fn outcome_of_reads_the_should_panic_line_and_one_failure_among_the_same_named() {
    // a `should panic` test prints `test a::t - should panic ... ok`: passed for `t`
    let stdout = "running 1 test\ntest a::t - should panic ... ok\n\ntest result: ok. 1 passed\n";
    assert_eq!(outcome_of(stdout, true, "t"), Some(Ran::Passed));
    // two tests with the same last segment: one failure among the matching lines is Failed
    let stdout = "running 2 tests\ntest a::t ... ok\ntest b::t ... FAILED\n\ntest result: FAILED. 1 passed; 1 failed\n";
    assert_eq!(outcome_of(stdout, false, "t"), Some(Ran::Failed));
    // an ignored test did not run
    let stdout = "running 1 test\ntest a::t ... ignored\n\ntest result: ok. 0 passed; 1 ignored\n";
    assert_eq!(outcome_of(stdout, true, "t"), None);
}

// CTDD: RG-252-7, RG-255-2
#[test]
fn outcome_of_lets_no_neighbour_answer_for_an_ignored_test() {
    // the sealed test is ignored and a same-named neighbour passes: the neighbour does not
    // answer for it (red today: the neighbour's `ok` makes the outcome Passed)
    let stdout = "running 2 tests\ntest a::t ... ignored\ntest b::t ... ok\n\ntest result: ok. 1 passed; 1 ignored\n";
    assert_eq!(outcome_of(stdout, true, "t"), None);
}

// CTDD: RG-252-7, RG-255-2
#[test]
fn outcome_of_reads_a_sealed_test_of_an_inner_module() {
    // the code graph names a test of `mod tests` by its path in the file, `tests::t`
    let line = |r: &str| format!("running 2 tests\ntest a::tests::t ... {r}\ntest a::t ... ok\n");
    assert_eq!(outcome_of(&line("ok"), true, "tests::t"), Some(Ran::Passed));
    assert_eq!(
        outcome_of(&line("FAILED"), false, "tests::t"),
        Some(Ran::Failed)
    );
    // a module whose name only ends the same is another test; a root test has no prefix
    let other = "running 1 test\ntest a::my_tests::t ... ok\n";
    assert_eq!(outcome_of(other, true, "tests::t"), None);
    let root = "running 1 test\ntest tests::t ... ok\n";
    assert_eq!(outcome_of(root, true, "tests::t"), Some(Ran::Passed));
}

// ---- RG-255-3: choosing the program over plain data ----

// CTDD: RG-255-3
#[test]
fn program_of_answers_the_first_holding_target_by_its_kind() {
    // the target whose resolved src_path is the resolved file decides, the first in order
    let integration = target("integration", &["test"], "/w/crates/a/tests/t.rs");
    assert_eq!(
        program_of(
            &[integration],
            "crates/a/tests/t.rs",
            "/w/crates/a/tests/t.rs"
        ),
        Program::Test("integration".into())
    );
    let lib = || target("a", &["lib"], "/w/crates/a/src/lib.rs");
    assert_eq!(
        program_of(&[lib()], "crates/a/src/lib.rs", "/w/crates/a/src/lib.rs"),
        Program::Lib
    );
    // a holding target that is neither test nor lib answers Bins
    let bin = target("a", &["bin"], "/w/crates/a/src/main.rs");
    assert_eq!(
        program_of(&[bin], "crates/a/src/main.rs", "/w/crates/a/src/main.rs"),
        Program::Bins
    );
    // two targets hold the file: the first in the order given decides
    let later = target("late", &["test"], "/w/crates/a/src/lib.rs");
    assert_eq!(
        program_of(
            &[lib(), later],
            "crates/a/src/lib.rs",
            "/w/crates/a/src/lib.rs"
        ),
        Program::Lib
    );
}

// CTDD: RG-255-3
#[test]
fn program_of_answers_test_all_when_no_target_holds_a_tests_path() {
    let lib = || target("a", &["lib"], "/w/crates/a/src/lib.rs");
    // a relative path starting with tests/
    assert_eq!(
        program_of(&[lib()], "tests/t.rs", "/w/tests/t.rs"),
        Program::Test("all".into())
    );
    // a relative path containing /tests/
    assert_eq!(
        program_of(&[lib()], "crates/a/tests/t.rs", "/w/crates/a/tests/t.rs"),
        Program::Test("all".into())
    );
    // unreadable metadata: no target read at all, the same branch answers (known limit)
    assert_eq!(
        program_of(&[], "crates/a/tests/t.rs", "/w/crates/a/tests/t.rs"),
        Program::Test("all".into())
    );
}

// CTDD: RG-255-3
#[test]
fn program_of_falls_to_lib_then_bins_when_no_target_holds_the_file() {
    // the file is a module of another target: a lib target exists, Lib
    let lib = target("a", &["lib"], "/w/crates/a/src/lib.rs");
    assert_eq!(
        program_of(&[lib], "crates/a/src/x.rs", "/w/crates/a/src/x.rs"),
        Program::Lib
    );
    // no lib target: Bins
    let bin = target("b", &["bin"], "/w/crates/b/src/main.rs");
    assert_eq!(
        program_of(&[bin], "crates/b/src/x.rs", "/w/crates/b/src/x.rs"),
        Program::Bins
    );
    // unreadable metadata, no tests path: Bins (known limit)
    assert_eq!(
        program_of(&[], "crates/a/src/x.rs", "/w/crates/a/src/x.rs"),
        Program::Bins
    );
}

// ---- RG-255-4: the arguments of the command ----

// CTDD: RG-255-4
#[test]
fn sealed_args_builds_the_exact_vector_for_lib_and_bins() {
    let m = "/w/crates/a/Cargo.toml";
    assert_eq!(
        sealed_args(m, &Program::Lib, "t"),
        strs(&[
            "test",
            "--all-features",
            "--target-dir",
            "target",
            "--manifest-path",
            m,
            "--lib",
            "--",
            "t"
        ])
    );
    assert_eq!(
        sealed_args(m, &Program::Bins, "t"),
        strs(&[
            "test",
            "--all-features",
            "--target-dir",
            "target",
            "--manifest-path",
            m,
            "--bins",
            "--",
            "t"
        ])
    );
}

// CTDD: RG-255-4
#[test]
fn sealed_args_builds_the_exact_vector_for_a_test_target_and_all() {
    let m = "/w/crates/a/Cargo.toml";
    assert_eq!(
        sealed_args(m, &Program::Test("integration".into()), "t"),
        strs(&[
            "test",
            "--all-features",
            "--target-dir",
            "target",
            "--manifest-path",
            m,
            "--test",
            "integration",
            "--",
            "t"
        ])
    );
    // the grouped package selector: --test all
    assert_eq!(
        sealed_args(m, &Program::Test("all".into()), "t"),
        strs(&[
            "test",
            "--all-features",
            "--target-dir",
            "target",
            "--manifest-path",
            m,
            "--test",
            "all",
            "--",
            "t"
        ])
    );
}

// ---- RG-255-1: one pure module holds the rules ----

// CTDD: RG-255-1
#[test]
fn one_pure_module_holds_and_composes_the_three_rules() {
    // the wiring's outside work reduced to plain data: the outcome read, the program choice
    // and the command's arguments, all answered by this one module
    let stdout = "running 1 test\ntest a::t ... ok\n\ntest result: ok. 1 passed\n";
    assert_eq!(outcome_of(stdout, true, "t"), Some(Ran::Passed));
    let targets = [target("a", &["lib"], "/w/crates/a/src/lib.rs")];
    let program = program_of(&targets, "crates/a/src/x.rs", "/w/crates/a/src/x.rs");
    assert_eq!(program, Program::Lib);
    assert_eq!(
        sealed_args("/w/crates/a/Cargo.toml", &program, "t"),
        strs(&[
            "test",
            "--all-features",
            "--target-dir",
            "target",
            "--manifest-path",
            "/w/crates/a/Cargo.toml",
            "--lib",
            "--",
            "t"
        ])
    );
}

// ---- RG-255-5: behaviour strictly the same, known limits included ----

// CTDD: RG-255-5
#[test]
fn the_known_limits_of_the_outcome_reading_keep_todays_answers() {
    // a run that started without the sealed test's line leaves it unrun, the run failed or not
    let stdout =
        "running 1 test\ntest a::other ... FAILED\n\ntest result: FAILED. 0 passed; 1 failed\n";
    assert_eq!(outcome_of(stdout, false, "t"), None);
    assert_eq!(outcome_of("running 0 tests\n", false, "t"), None);
}
