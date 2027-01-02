//! ST-252 T-5: red tests of the wiring of the delegation (RG-252-1, 2, 5, 6, 7, 10). The domain
//! skeleton and its red tests are committed by another author (`crates/agents/tests/delegation.rs`);
//! these drive the wiring actions and the submit proofs. The cycle, reconciliation, continuation
//! and push tests live in another file. Red until the coder writes the rules; each test is tagged
//! `// CTDD: RG-252-<n>` directly above `#[test]`. Shared fixtures are `pub(super)` for that file.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use anvil_agents::adapters::docker::SimDocker;
use anvil_agents::chantier::{Actor, Chantier, Entry, State as P, builtin_full};
use anvil_agents::launcher::LaunchSpec;
use anvil_agents::provider::{RunEnd, RunReport};
use anvil_agents::view::{Expects, VerbRow};
use anvil_core::{
    Author, ItemOp, ItemType, Module, ModuleStore, Principal, Recipient, SimRepo, Status, Value,
    check_principal,
};
use anvil_ctdd::lock::Ran;

use super::super::chantier::tests::{Fx, Shared, fx_builtin, txt, val};
use super::super::chantier::{LIST, SHOW, SUBMIT, outcome_of, sealed_command, verb_value};
use super::super::pack::pack_for;
use super::super::reconcile::RECONCILE;
use super::super::session::token_digest;
use super::*;
use crate::store::block_on;

pub(super) fn obj(v: &Value) -> &BTreeMap<String, Value> {
    match v {
        Value::Object(o) => o,
        other => panic!("{other:?}"),
    }
}

/// A fixture whose simulated repository knows `/r`: machine launches can run.
pub(super) fn world(tag: &str) -> Fx {
    let mut f = fx_builtin(tag);
    let repo = SimRepo::default();
    repo.add("/r", "main", "h0");
    f.agents = Agents::new(repo, Shared(f.forge.clone()))
        .with_docker(SimDocker::default())
        .with_launcher(f.sim.clone())
        .with_data(f.dir.clone());
    f
}

/// `agents.reconcile` as the System, one millisecond after the clock.
pub(super) fn reconcile(f: &Fx) -> Value {
    let mut ctx = f.ctx(None);
    ctx.author = Author::System;
    ctx.principal = Principal::Agent { session: None };
    ctx.store = ModuleStore::new(&f.store, "agents", Author::System, &f.clock);
    let run = f.agents.execute(RECONCILE, val(&[], &[]), &ctx);
    block_on(run).expect("ready").expect("a report")
}

pub(super) fn delegate(f: &Fx, c: &str, on: bool, rev: u64) -> Result<Value, ActionError> {
    f.run_as(
        None,
        DELEGATE,
        object([
            ("chantier", Value::Str(c.into())),
            ("rev", Value::Int(rev as i64)),
            ("on", Value::Bool(on)),
        ]),
    )
}

pub(super) fn open(
    f: &Fx,
    caller: Option<&str>,
    c: &str,
    intention: &str,
) -> Result<Value, ActionError> {
    f.run_as(
        caller,
        OPEN,
        object([
            ("chantier", Value::Str(c.into())),
            ("intention", Value::Str(intention.into())),
            ("repo", Value::Str("/r".into())),
        ]),
    )
}

// ---- RG-252-1: the delegation ----

// CTDD: RG-252-1
#[test]
fn delegate_grants_then_withdraws_and_moves_nothing_else() {
    let f = fx_builtin("delegate-grant");
    f.open("c", "planner").unwrap();
    let before = f.get("c");
    let out = delegate(&f, "c", true, before.rev()).expect("granted");
    assert_eq!(txt(&out, "chantier"), "c");
    let rec = f.get("c");
    // one entry appended, by the pilot; phases, attempt and alert do not move
    assert_eq!(rec.history.len(), before.history.len() + 1);
    let e = rec.history.last().unwrap();
    assert_eq!((e.kind.as_str(), e.by.as_str()), ("delegated", "pilot"));
    assert_eq!(rec.phases, before.phases);
    assert_eq!(rec.attempt(), before.attempt());
    assert_eq!(rec.alert, before.alert);
    // show and list serve `delegated`
    let shown = f.run(SHOW, &[("chantier", "c")], &[]).unwrap();
    assert_eq!(obj(&shown).get("delegated"), Some(&Value::Bool(true)));
    let listed = f.run(LIST, &[], &[]).unwrap();
    let rows = match obj(&listed).get("chantiers") {
        Some(Value::List(l)) => l,
        other => panic!("{other:?}"),
    };
    let row = rows
        .iter()
        .find(|r| txt(r, "chantier") == "c")
        .expect("a row");
    assert_eq!(obj(row).get("delegated"), Some(&Value::Bool(true)));
    // withdraw: one `undelegated` entry, and `delegated` is false again
    let out = delegate(&f, "c", false, rec.rev()).expect("withdrawn");
    assert_eq!(txt(&out, "chantier"), "c");
    let rec = f.get("c");
    let e = rec.history.last().unwrap();
    assert_eq!((e.kind.as_str(), e.by.as_str()), ("undelegated", "pilot"));
    assert_eq!(rec.phases, before.phases);
    let shown = f.run(SHOW, &[("chantier", "c")], &[]).unwrap();
    assert_eq!(obj(&shown).get("delegated"), Some(&Value::Bool(false)));
}

// CTDD: RG-252-1
#[test]
fn delegate_is_refused_for_a_session_a_stale_rev_and_a_second_grant() {
    let f = fx_builtin("delegate-refused");
    f.open("c", "planner").unwrap();
    // the pilot_only door: the surface refuses a session before the handler. This half already
    // holds (the descriptor declares pilot_only); the handler's own refusals below are red.
    let all = Module::<anvil_sqlite::SqliteStore>::actions(&f.agents);
    let a = all.iter().find(|a| a.name == DELEGATE).expect("declared");
    assert!(a.pilot_only && a.mutating, "{a:?}");
    let who = Principal::Agent {
        session: Some("s-1".into()),
    };
    assert_eq!(check_principal(a, &who).unwrap_err().id(), "pilot_only");
    // a stale rev
    let e = delegate(&f, "c", true, 0).expect_err("stale");
    assert_eq!(e.id(), "rev_stale");
    // grant, then a second grant is refused; withdrawing without a grant too
    let rev = f.get("c").rev();
    delegate(&f, "c", true, rev).expect("granted");
    let e = delegate(&f, "c", true, rev + 1).expect_err("twice");
    assert_eq!(e.id(), "phase_transition_refused");
    f.open("d", "planner").unwrap();
    let e = delegate(&f, "d", false, f.get("d").rev()).expect_err("no grant");
    assert_eq!(e.id(), "phase_transition_refused");
}

// CTDD: RG-252-1
#[test]
fn the_delegate_verb_serves_on_as_a_boolean_on_the_wire() {
    // verb_value does not serve Expects.on yet: the wire must carry a boolean, not the word
    for (word, want) in [("true", true), ("false", false)] {
        let row = VerbRow {
            action: "delegate".into(),
            label: "Delegate".into(),
            name: DELEGATE,
            option: String::new(),
            enabled: true,
            reason: "",
            takes_note: false,
            confirm: false,
            expects: Expects {
                on: Some(word.into()),
                ..Expects::default()
            },
        };
        let v = verb_value(&row);
        let expects = match obj(&v).get("expects") {
            Some(Value::Object(o)) => o,
            other => panic!("{other:?}"),
        };
        assert_eq!(expects.get("on"), Some(&Value::Bool(want)), "{word}");
    }
}

// ---- RG-252-10: the opening ----

// CTDD: RG-252-10
#[test]
fn open_creates_the_item_with_its_intention_and_the_reconciliation_starts_the_first_session() {
    let f = world("open");
    let out = open(&f, None, "st-9", "Run the cycle alone.\nCheck it.").expect("opened");
    assert_eq!(txt(&out, "chantier"), "st-9");
    assert_eq!(txt(&out, "project"), "p");
    assert_eq!(txt(&out, "state"), "opened");
    let rec = f.get("st-9");
    assert_eq!(rec.intent, "Run the cycle alone.\nCheck it.");
    assert_eq!(rec.attempt(), 1);
    assert_eq!(f.session_ids().len(), 0, "no session yet");
    // show serves the intention
    let shown = f.run(SHOW, &[("chantier", "st-9")], &[]).unwrap();
    assert_eq!(txt(&shown, "intention"), "Run the cycle alone.\nCheck it.");
    // the next System reconciliation starts the first session, whose prompt holds the intention
    let out = reconcile(&f);
    let launched = match obj(&out).get("launched") {
        Some(Value::List(l)) => l.clone(),
        other => panic!("{other:?}"),
    };
    assert_eq!(launched.len(), 1, "{out:?}");
    assert_eq!(txt(&launched[0], "chantier"), "st-9");
    let spec = f.sim.launched().pop().expect("a launch");
    let prompt = spec.prompt.expect("a prompt");
    assert!(prompt.contains("Run the cycle alone."), "{prompt}");
    // twice is launch_exists
    let e = open(&f, None, "st-9", "again").expect_err("twice");
    assert_eq!(e.id(), "launch_exists");
}

// CTDD: RG-252-10
#[test]
fn open_refuses_a_session_a_non_story_name_and_a_bad_intention() {
    let f = world("open-refused");
    // a session is refused not_pilot_action
    let e = open(&f, Some("s-1"), "st-9", "x").expect_err("a session");
    assert_eq!(e.id(), "not_pilot_action");
    // a name that is not a story
    let e = open(&f, None, "c", "x").expect_err("a name");
    assert_eq!(e.id(), "input_invalid");
    // an empty and a 4001-character intention
    let long = "a".repeat(4001);
    for bad in ["", long.as_str()] {
        let e = open(&f, None, "st-9", bad).expect_err("an intention");
        assert_eq!(e.id(), "input_invalid", "{bad:.20}");
    }
    assert_eq!(f.session_ids().len(), 0, "nothing started");
    // line breaks kept, other control characters gone
    let out = open(&f, None, "st-9", "a\nb\u{7}c\td").expect("opened");
    assert_eq!(txt(&out, "state"), "opened");
    assert_eq!(f.get("st-9").intent, "a\nbcd");
}

// CTDD: RG-252-10
#[test]
fn open_refuses_an_intention_of_only_spaces_and_line_breaks() {
    let f = world("open-blank");
    // red today: the character count sees the spaces and accepts the blank intention
    let e = open(&f, None, "st-9", "  \n \n  ").expect_err("a blank intention");
    assert_eq!(e.id(), "input_invalid");
    assert_eq!(f.session_ids().len(), 0, "nothing started");
    // nothing was written: the same name still opens with a real intention
    let out = open(&f, None, "st-9", "Run the cycle alone.").expect("opened");
    assert_eq!(txt(&out, "state"), "opened");
}

// ---- RG-252-7: running a sealed test ----

/// A package layout on disk (no git, no build): `sealed_command` only reads paths.
pub(super) fn pkg(tag: &str, files: &[(&str, &str)]) -> PathBuf {
    let d = std::env::temp_dir().join(format!("anvil-st252-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    for (rel, text) in files {
        let p = d.join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }
    d
}

/// The program selector of a command: `("--lib", "")`, `("--bins", "")` or `("--test", name)`.
pub(super) fn selector(args: &[String]) -> (String, String) {
    for (i, a) in args.iter().enumerate() {
        match a.as_str() {
            "--lib" => return ("--lib".into(), String::new()),
            "--bins" => return ("--bins".into(), String::new()),
            "--test" => return ("--test".into(), args[i + 1].clone()),
            _ => {}
        }
    }
    panic!("no selector in {args:?}");
}

pub(super) fn all_features(args: &[String]) {
    assert!(
        args.iter().any(|a| a == "--all-features"),
        "--all-features missing in {args:?}"
    );
    let n = args.len();
    assert_eq!(args[n - 2], "--", "{args:?}");
}

// CTDD: RG-252-7
#[test]
fn sealed_command_runs_a_src_test_of_a_lib_package_with_all_features_and_the_lib() {
    let copy = pkg(
        "src-lib",
        &[
            (
                "crates/a/Cargo.toml",
                "[package]\nname = \"a\"\nversion = \"0.0.0\"\n",
            ),
            ("crates/a/src/lib.rs", ""),
            ("crates/a/src/x.rs", "#[test]\nfn t() {}\n"),
        ],
    );
    let (manifest, args) = sealed_command(&copy, "crates/a/src/x.rs#t").expect("a command");
    assert_eq!(manifest, copy.join("crates/a/Cargo.toml"));
    all_features(&args);
    assert_eq!(selector(&args), ("--lib".into(), String::new()));
    assert_eq!(args.last().unwrap(), "t");
    std::fs::remove_dir_all(&copy).unwrap();
}

// CTDD: RG-252-7
#[test]
fn sealed_command_runs_a_src_test_of_a_bin_only_package_with_the_bins() {
    let copy = pkg(
        "src-bin",
        &[
            (
                "crates/a/Cargo.toml",
                "[package]\nname = \"a\"\nversion = \"0.0.0\"\n",
            ),
            ("crates/a/src/main.rs", "fn main() {}\n"),
        ],
    );
    let (manifest, args) = sealed_command(&copy, "crates/a/src/main.rs#t").expect("a command");
    assert_eq!(manifest, copy.join("crates/a/Cargo.toml"));
    all_features(&args);
    assert_eq!(selector(&args), ("--bins".into(), String::new()));
    std::fs::remove_dir_all(&copy).unwrap();
}

// CTDD: RG-252-7
#[test]
fn sealed_command_reads_the_targets_of_its_own_package_in_a_workspace() {
    // `cargo metadata` lists every member: `a` has a lib, `b` only a program
    let copy = pkg(
        "workspace",
        &[
            (
                "Cargo.toml",
                "[workspace]\nresolver = \"2\"\nmembers = [\"crates/a\", \"crates/b\"]\n",
            ),
            (
                "crates/a/Cargo.toml",
                "[package]\nname = \"a\"\nversion = \"0.0.0\"\n",
            ),
            ("crates/a/src/lib.rs", ""),
            ("crates/a/src/x.rs", "#[test]\nfn t() {}\n"),
            (
                "crates/b/Cargo.toml",
                "[package]\nname = \"b\"\nversion = \"0.0.0\"\n",
            ),
            ("crates/b/src/main.rs", "mod x;\nfn main() {}\n"),
            ("crates/b/src/x.rs", "#[test]\nfn t() {}\n"),
        ],
    );
    let (_, args) = sealed_command(&copy, "crates/b/src/x.rs#t").expect("a command");
    assert_eq!(selector(&args), ("--bins".into(), String::new()));
    let (_, args) = sealed_command(&copy, "crates/a/src/x.rs#t").expect("a command");
    assert_eq!(selector(&args), ("--lib".into(), String::new()));
    std::fs::remove_dir_all(&copy).unwrap();
}

// CTDD: RG-252-7
#[test]
fn sealed_command_runs_a_tests_file_with_its_own_program_under_its_target_name() {
    let copy = pkg(
        "own-test",
        &[
            (
                "crates/a/Cargo.toml",
                "[package]\nname = \"a\"\nversion = \"0.0.0\"\n\n[[test]]\nname = \"integration\"\npath = \"tests/t.rs\"\n",
            ),
            ("crates/a/src/lib.rs", ""),
            ("crates/a/tests/t.rs", "#[test]\nfn t() {}\n"),
        ],
    );
    let (_, args) = sealed_command(&copy, "crates/a/tests/t.rs#t").expect("a command");
    all_features(&args);
    assert_eq!(selector(&args), ("--test".into(), "integration".into()));
    std::fs::remove_dir_all(&copy).unwrap();
}

// CTDD: RG-252-7
#[test]
fn sealed_command_runs_a_tests_file_of_a_grouped_package_as_the_all_program() {
    let copy = pkg(
        "grouped",
        &[
            (
                "crates/a/Cargo.toml",
                "[package]\nname = \"a\"\nversion = \"0.0.0\"\nautotests = false\n",
            ),
            ("crates/a/src/lib.rs", ""),
            ("crates/a/tests/all.rs", "mod t;\n"),
            ("crates/a/tests/t.rs", "#[test]\nfn t() {}\n"),
        ],
    );
    let (_, args) = sealed_command(&copy, "crates/a/tests/t.rs#t").expect("a command");
    all_features(&args);
    assert_eq!(selector(&args), ("--test".into(), "all".into()));
    std::fs::remove_dir_all(&copy).unwrap();
}

// CTDD: RG-252-7
#[test]
fn sealed_command_runs_a_tests_file_of_a_plain_package_under_its_own_stem() {
    let copy = pkg(
        "plain",
        &[
            (
                "crates/a/Cargo.toml",
                "[package]\nname = \"a\"\nversion = \"0.0.0\"\n",
            ),
            ("crates/a/src/lib.rs", ""),
            ("crates/a/tests/t.rs", "#[test]\nfn t() {}\n"),
        ],
    );
    let (_, args) = sealed_command(&copy, "crates/a/tests/t.rs#t").expect("a command");
    all_features(&args);
    assert_eq!(selector(&args), ("--test".into(), "t".into()));
    std::fs::remove_dir_all(&copy).unwrap();
}

// CTDD: RG-252-7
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

// CTDD: RG-252-7
#[test]
fn outcome_of_lets_no_neighbour_answer_for_an_ignored_test() {
    // the sealed test is ignored and a same-named neighbour passes: the neighbour does not
    // answer for it (red today: the neighbour's `ok` makes the outcome Passed)
    let stdout = "running 2 tests\ntest a::t ... ignored\ntest b::t ... ok\n\ntest result: ok. 1 passed; 1 ignored\n";
    assert_eq!(outcome_of(stdout, true, "t"), None);
}

// CTDD: RG-252-7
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

// ---- the submit proofs: real tiny cargo packages in temporary git repositories ----

pub(super) fn git(dir: &Path, args: &[&str]) {
    let cfg = [
        "-c",
        "user.name=t",
        "-c",
        "user.email=t@t",
        "-c",
        "commit.gpgsign=false",
    ];
    let out = std::process::Command::new("git")
        .current_dir(dir)
        .env("GIT_AUTHOR_DATE", "2026-01-01T00:00:00Z")
        .env("GIT_COMMITTER_DATE", "2026-01-01T00:00:00Z")
        .args(cfg)
        .args(args)
        .output()
        .unwrap();
    assert!(out.status.success(), "git {args:?}");
}

pub(super) fn rev(dir: &Path) -> String {
    let out = std::process::Command::new("git")
        .current_dir(dir)
        .args(["rev-parse", "HEAD"])
        .output()
        .unwrap();
    String::from_utf8(out.stdout).unwrap().trim().into()
}

/// A real git repository holding a tiny cargo package, commit by commit.
pub(super) struct Copy {
    pub(super) dir: PathBuf,
}

impl Copy {
    pub(super) fn new(tag: &str) -> Self {
        let dir =
            std::env::temp_dir().join(format!("anvil-st252-copy-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        git(&dir, &["init", "-q", "-b", "main"]);
        Self { dir }
    }

    /// Write the files, commit everything, return the new head.
    pub(super) fn commit(&self, files: &[(&str, &str)], msg: &str) -> String {
        for (rel, text) in files {
            self.write(rel, text);
        }
        git(&self.dir, &["add", "-A"]);
        git(&self.dir, &["commit", "-q", "-m", msg]);
        rev(&self.dir)
    }

    /// An uncommitted write.
    pub(super) fn write(&self, rel: &str, text: &str) {
        let p = self.dir.join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }

    /// Delete a tracked file and commit the deletion; returns the new head.
    pub(super) fn remove(&self, rel: &str, msg: &str) -> String {
        std::fs::remove_file(self.dir.join(rel)).unwrap();
        git(&self.dir, &["add", "-A"]);
        git(&self.dir, &["commit", "-q", "-m", msg]);
        rev(&self.dir)
    }
}

impl Drop for Copy {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

pub(super) const MANIFEST: &str =
    "[package]\nname = \"a\"\nversion = \"0.0.0\"\nedition = \"2021\"\n\n[workspace]\n";
pub(super) const LIB_STUB: &str = "pub fn f() -> bool { false }\n";
pub(super) const LIB_OK: &str = "pub fn f() -> bool { true }\n";
/// The head of the red proof: the lib still returns false, but the commit is not a no-op.
pub(super) const LIB_RED: &str = "pub fn f() -> bool { false }\n// the fix is not in yet\n";
/// The sealed test of RG-9-1: red while the lib is the stub, green once it returns true.
pub(super) const TEST_TAGGED: &str =
    "// CTDD: RG-9-1\n#[test]\nfn t1() {\n    assert!(a::f());\n}\n";
pub(super) const TEST_UNTAGGED: &str = "#[test]\nfn t1() {\n    assert!(a::f());\n}\n";
/// target/, Cargo.lock and *.log never make a copy dirty.
pub(super) const GITIGNORE: &str = "target/\nCargo.lock\n*.log\n";
/// The sheet of st-9: one task citing RG-9-1 and naming the lib of the tiny package.
pub(super) const SHEET_252: &str =
    "**RG-9-1 x**\n**T-1 t**\n- Rules: RG-9-1\n- Files: crates/a/src/lib.rs\n- Reuse: y\n";
/// The sheet of st-9 when the manifest itself is a planned file (RG-252-6: no manifest).
pub(super) const SHEET_252_MANIFEST: &str = "**RG-9-1 x**\n**T-1 t**\n- Rules: RG-9-1\n- Files: crates/a/src/lib.rs, crates/a/Cargo.toml\n- Reuse: y\n";
/// The files of the tiny package at the skeleton commit.
pub(super) const PKG_AT_SKELETON: [(&str, &str); 4] = [
    ("crates/a/Cargo.toml", MANIFEST),
    ("crates/a/src/lib.rs", LIB_STUB),
    ("crates/a/tests/t.rs", TEST_TAGGED),
    (".gitignore", GITIGNORE),
];

pub(super) fn entry(kind: &str, phase: &str, by: &str, base: &str, at: u64) -> Entry {
    Entry {
        at,
        kind: kind.into(),
        phase: phase.into(),
        by: by.into(),
        base: base.into(),
        actor: Actor::of_by(by),
        ..Entry::default()
    }
}

/// A `story_doc` revision of st-9 (the fields `latest_docs` reads).
pub(super) fn doc(f: &Fx, kind: &str, text: &str) {
    let key = |n: u32| anvil_agents::key::scoped("p", &format!("st-9.{kind}.{n}"));
    let n = (1..)
        .find(|n| f.field("story_doc", &key(*n), "n").is_empty())
        .unwrap();
    let digest = anvil_codegraph::rust::items::sha256_hex(text.as_bytes());
    for (k, v) in [
        ("project", "p".to_string()),
        ("story", "st-9".to_string()),
        ("kind", kind.to_string()),
        ("n", n.to_string()),
        ("author", "s-1".to_string()),
        ("role", "planner".to_string()),
        ("at", "1".to_string()),
        ("digest", digest),
        ("text", text.to_string()),
    ] {
        f.put_field("story_doc", &key(n), k, &v);
    }
}

/// A `story_task` record of st-9 in project `p`.
pub(super) fn task(f: &Fx, id: &str, status: &str) {
    let key = anvil_agents::key::scoped("p", &format!("st-9.{id}"));
    for (k, v) in [
        ("project", "p"),
        ("story", "st-9"),
        ("task", id),
        ("status", status),
        ("note", "n"),
        ("at", "1"),
        ("started", "1"),
        ("order", "1"),
    ] {
        f.put_field("story_task", &key, k, v);
    }
}

/// Presents the token of session `id`: the env the surface would give it, and its digest.
pub(super) fn as_session(f: &Fx, id: &str) {
    unsafe { std::env::set_var("ANVIL_SESSION_TOKEN", "tok-252") };
    f.put_field("session", id, "digest", &token_digest("tok-252"));
}

/// st-9 at `code` (attempt 7) on the builtin cycle, the skeleton handed over at `skel`.
pub(super) fn code_record(skel: &str) -> Chantier {
    let mut rec = Chantier::create(&builtin_full(), "system", 1);
    for p in &mut rec.phases {
        p.state = match p.name.as_str() {
            "code" => P::InProgress,
            "review" => P::Closed,
            _ => P::Validated,
        };
    }
    let mut at = 2;
    let mut push = |kind: &str, phase: &str, by: &str, base: &str| {
        rec.history.push(entry(kind, phase, by, base, at));
        at += 1;
    };
    push("submitted", "sheet", "s-1", "");
    push("validated", "sheet", "pilot", "");
    push("submitted", "da", "s-da", "");
    push("validated", "da", "pilot", "");
    push("submitted", "skeleton", "s-sk", skel);
    push("validated", "skeleton", "pilot", "");
    rec
}

/// st-9 at `code` with a real copy: the skeleton commit and the head, the sheet document, the
/// code session `s-code` (attempt 7, base the skeleton commit) presenting its token.
/// Returns the fixture, the copy, the skeleton commit and the head.
pub(super) fn code_world(tag: &str, lib_head: &str) -> (Fx, Copy, String, String) {
    code_world_sheet(tag, lib_head, SHEET_252)
}

/// `code_world` with another sheet document: the files it names are the planned ones.
pub(super) fn code_world_sheet(
    tag: &str,
    lib_head: &str,
    sheet: &str,
) -> (Fx, Copy, String, String) {
    code_world_of(tag, lib_head, sheet, &PKG_AT_SKELETON)
}

/// `code_world_sheet` with other files at the skeleton commit.
fn code_world_of(
    tag: &str,
    lib_head: &str,
    sheet: &str,
    skeleton: &[(&str, &str)],
) -> (Fx, Copy, String, String) {
    let f = fx_builtin(tag);
    let copy = Copy::new(tag);
    let s = copy.commit(skeleton, "skeleton");
    let h = copy.commit(&[("crates/a/src/lib.rs", lib_head)], "code");
    let dir = copy.dir.to_string_lossy().into_owned();
    f.agents.repo.add(&dir, "main", &h);
    f.open("st-9", "planner").unwrap();
    f.put("st-9", &code_record(&s));
    doc(&f, "sheet", sheet);
    task(&f, "T-1", "done");
    f.session("s-code", "st-9", "codeur");
    for (k, v) in [
        ("attempt", "7".to_string()),
        ("tool_ref", "t".to_string()),
        ("copy", dir),
        ("base", s.clone()),
    ] {
        f.put_field("session", "s-code", k, &v);
    }
    as_session(&f, "s-code");
    (f, copy, s, h)
}

pub(super) fn submit_code(f: &Fx) -> Result<Value, ActionError> {
    f.run_as(Some("s-code"), SUBMIT, val(&[("chantier", "st-9")], &[]))
}

/// st-9 at `skeleton` (attempt 5) with a real copy whose test carries no CTDD tag: the cited
/// rule seals no test. The session `s-sk` presents its token.
pub(super) fn skeleton_world(tag: &str, delegated: bool) -> (Fx, Copy) {
    let f = fx_builtin(tag);
    let copy = Copy::new(tag);
    let s = copy.commit(
        &[
            ("crates/a/Cargo.toml", MANIFEST),
            ("crates/a/src/lib.rs", LIB_STUB),
            ("crates/a/tests/t.rs", TEST_UNTAGGED),
            (".gitignore", GITIGNORE),
        ],
        "skeleton",
    );
    let dir = copy.dir.to_string_lossy().into_owned();
    f.agents.repo.add(&dir, "main", &s);
    f.open("st-9", "planner").unwrap();
    let mut rec = Chantier::create(&builtin_full(), "system", 1);
    for p in &mut rec.phases {
        p.state = match p.name.as_str() {
            "skeleton" => P::InProgress,
            "code" | "review" => P::Closed,
            _ => P::Validated,
        };
    }
    let mut at = 2;
    let mut push = |kind: &str, phase: &str, by: &str| {
        rec.history.push(entry(kind, phase, by, "", at));
        at += 1;
    };
    push("submitted", "sheet", "s-1");
    push("validated", "sheet", "pilot");
    push("submitted", "da", "s-da");
    push("validated", "da", "pilot");
    if delegated {
        rec.history.push(entry("delegated", "", "pilot", "", at));
    }
    f.put("st-9", &rec);
    doc(&f, "sheet", SHEET_252);
    f.session("s-sk", "st-9", "skeleton");
    for (k, v) in [
        ("attempt", "5".to_string()),
        ("tool_ref", "t".to_string()),
        ("copy", dir),
        ("base", s),
    ] {
        f.put_field("session", "s-sk", k, &v);
    }
    as_session(&f, "s-sk");
    (f, copy)
}

fn submit_sk(f: &Fx) -> Result<Value, ActionError> {
    f.run_as(Some("s-sk"), SUBMIT, val(&[("chantier", "st-9")], &[]))
}

/// ST-254 RG-254-3: the sealed tests run at the hand-over hold the lane, and their cargo
/// carries the marker, so a nested cargo takes no second turn.
#[test]
fn the_sealed_tests_of_the_hand_over_hold_the_lane() {
    const PROBE: &str = r#"// CTDD: RG-9-1
#[test]
fn t1() {
    assert!(a::f());
    assert!(std::env::var_os("TURN_LANE_HELD").is_some(), "no marker");
    let lane = std::fs::File::open(std::env::var_os("TEST_LANE").unwrap()).expect("a lane file");
    let busy = std::fs::TryLockError::WouldBlock;
    assert_eq!(format!("{:?}", lane.try_lock()), format!("{:?}", Err::<(), _>(busy)));
}
"#;
    let files = PKG_AT_SKELETON.map(|(p, t)| match p {
        "crates/a/tests/t.rs" => (p, PROBE),
        _ => (p, t),
    });
    let (f, _copy, _, _) = code_world_of("lane", LIB_OK, SHEET_252, &files);
    unsafe {
        std::env::remove_var("TURN_LANE_HELD");
        std::env::set_var("TEST_LANE", f.dir.join("turn/locks/0.lock"));
    }
    submit_code(&f).expect("the sealed test ran under the lane");
}

// ---- RG-252-2: the verdict at the submit ----

// CTDD: RG-252-2
#[test]
fn a_da_submit_without_a_verdict_under_a_delegation_is_input_invalid() {
    let f = fx_builtin("da-verdict");
    f.open("c", "planner").unwrap();
    let mut rec = Chantier::create(&builtin_full(), "system", 1);
    rec = rec.submit("planner", "s-1", 2).unwrap().next;
    rec = rec.decide("validate", 3).unwrap().next;
    rec.history.push(entry("delegated", "", "pilot", "", 4));
    f.put("c", &rec);
    f.session("s-da", "c", "devil-advocate");
    f.put_field("session", "s-da", "attempt", "3");
    f.put_field("session", "s-da", "tool_ref", "t");
    as_session(&f, "s-da");
    let e = f
        .run_as(Some("s-da"), SUBMIT, val(&[("chantier", "c")], &[]))
        .expect_err("no verdict under a delegation");
    assert_eq!(e.id(), "input_invalid");
    let field = e
        .data()
        .and_then(|d| obj(d).get("field"))
        .and_then(|v| match v {
            Value::Str(s) => Some(s.as_str()),
            _ => None,
        });
    assert_eq!(field, Some("verdict"));
    // nothing moved
    assert_eq!(f.get("c").phases[1].state, P::InProgress);
    assert_eq!(f.get("c").history.len(), 4);
}

// ---- RG-252-6: the proof at the code and skeleton submits ----

// CTDD: RG-252-6
#[test]
fn a_code_submit_runs_the_sealed_tests_and_refuses_a_red_one() {
    let (f, copy, _s, _h) = code_world("proof-red", LIB_RED);
    // the sealed test fails at the head: refused test_not_green, naming the test
    let e = submit_code(&f).expect_err("a red sealed test");
    assert_eq!(e.id(), "test_not_green", "{}", e.message());
    assert!(
        e.message().contains("crates/a/tests/t.rs#t1"),
        "{} names the test",
        e.message()
    );
    assert_eq!(
        f.get("st-9").phases[3].state,
        P::InProgress,
        "nothing moved"
    );
    // make the test green and submit again: accepted (this half already holds today)
    let h2 = copy.commit(&[("crates/a/src/lib.rs", LIB_OK)], "fix");
    f.agents.repo.set_head(&copy.dir.to_string_lossy(), &h2);
    let out = submit_code(&f).expect("green");
    assert_eq!(txt(&out, "state"), "to_validate");
}

// CTDD: RG-252-6
#[test]
fn a_code_submit_refuses_an_attribute_added_above_a_sealed_test() {
    let (f, copy, _s, _h) = code_world("proof-ignore", LIB_OK);
    let history = f.get("st-9").history.len();
    // the coder adds `#[ignore]` above the sealed test, its body untouched: the seal hashes the
    // body only, so the lock check sees no change (red until the seal covers the whole item)
    let ignored = TEST_TAGGED.replace("#[test]", "#[ignore]\n#[test]");
    let h2 = copy.commit(
        &[("crates/a/tests/t.rs", &ignored)],
        "ignore the sealed test",
    );
    f.agents.repo.set_head(&copy.dir.to_string_lossy(), &h2);
    let e = submit_code(&f).expect_err("an attribute above a sealed test");
    assert!(
        e.message().contains("sealed_changed"),
        "{} refuses sealed_changed",
        e.message()
    );
    assert!(
        e.message().contains("crates/a/tests/t.rs#t1"),
        "{} names the test",
        e.message()
    );
    assert_eq!(
        f.get("st-9").phases[3].state,
        P::InProgress,
        "nothing moved"
    );
    assert_eq!(f.get("st-9").history.len(), history, "nothing moved");
}

#[test]
fn a_file_out_of_the_plan_is_asked_to_the_pilot_in_a_full_cycle_too() {
    let (f, copy, _s, _h) = code_world("asks-full", LIB_OK);
    let commit = |files: &[(&str, &str)]| {
        let h = copy.commit(files, "more");
        f.agents.repo.set_head(&copy.dir.to_string_lossy(), &h);
    };
    let said = |verdict: &str| {
        let args = [("chantier", "st-9"), ("verdict", verdict), ("note", "why")];
        f.run_as(Some("s-code"), SUBMIT, val(&args, &[]))
    };
    commit(&[("crates/a/src/extra.rs", "")]);
    assert_eq!(said("").expect_err("unplanned").id(), "precheck_failed");
    // asking the pilot opens nothing else: a sealed test stays sealed
    let ignored = TEST_TAGGED.replace("#[test]", "#[ignore]\n#[test]");
    commit(&[("crates/a/tests/t.rs", &ignored)]);
    let e = said("pilot").expect_err("a sealed test was changed");
    assert!(e.message().contains("sealed_changed"), "{}", e.message());
    commit(&[("crates/a/tests/t.rs", TEST_TAGGED)]);
    let out = said("pilot").expect("handed to the pilot");
    assert_eq!(txt(&out, "state"), "to_validate");
    let last = f.get("st-9").history.last().unwrap().warnings.clone();
    assert_eq!(last, ["file_not_planned crates/a/src/extra.rs:0"]);
}

// CTDD: RG-252-6
#[test]
fn a_code_submit_refuses_a_sealed_test_whose_package_has_no_manifest() {
    // the sheet plans the manifest itself, so its deletion is not an unplanned change
    let (f, copy, _s, _h) = code_world_sheet("proof-nomanifest", LIB_OK, SHEET_252_MANIFEST);
    let history = f.get("st-9").history.len();
    // the package's Cargo.toml is deleted and the deletion committed at the head
    let h2 = copy.remove("crates/a/Cargo.toml", "drop the manifest");
    f.agents.repo.set_head(&copy.dir.to_string_lossy(), &h2);
    // the sealed test cannot run in the copy: refused not_run, naming the test
    // (red today: the submit skips it and is accepted)
    let e = submit_code(&f).expect_err("no manifest, no proof");
    assert_eq!(e.id(), "not_run", "{}", e.message());
    assert!(
        e.message().contains("crates/a/tests/t.rs#t1"),
        "{} names the test",
        e.message()
    );
    assert_eq!(
        f.get("st-9").phases[3].state,
        P::InProgress,
        "nothing moved"
    );
    assert_eq!(f.get("st-9").history.len(), history, "nothing moved");
}

// CTDD: RG-252-6
#[test]
fn a_code_submit_refuses_a_dirty_or_untracked_copy_but_not_an_ignored_file() {
    // an uncommitted change to a tracked file (still green if built)
    let (f, copy, _s, _h) = code_world("proof-dirty", LIB_OK);
    copy.write(
        "crates/a/src/lib.rs",
        "pub fn f() -> bool { true }\n// edited since the commit\n",
    );
    let e = submit_code(&f).expect_err("a dirty copy");
    assert_eq!(e.id(), "copy_not_clean", "{}", e.message());
    // an untracked file
    let (f, copy, _s, _h) = code_world("proof-untracked", LIB_OK);
    copy.write("crates/a/src/extra.rs", "pub fn g() {}\n");
    let e = submit_code(&f).expect_err("an untracked file");
    assert_eq!(e.id(), "copy_not_clean", "{}", e.message());
    // a session that may not delete files reads how to take one away with what it may run
    let message = e.message().to_string();
    for remedy in [
        "crates/a/src/extra.rs",
        "git add <path>",
        "git rm -f <path>",
    ] {
        assert!(message.contains(remedy), "{remedy}: {message}");
    }
    for args in [
        &["add", "crates/a/src/extra.rs"][..],
        &["rm", "-q", "-f", "crates/a/src/extra.rs"][..],
    ] {
        let out = std::process::Command::new("git")
            .args(args)
            .current_dir(&copy.dir)
            .status();
        assert!(out.expect("git runs").success());
    }
    submit_code(&f).expect("the remedy makes the copy clean");
    // an ignored file is accepted (already holds today: no clean check exists yet)
    let (f, copy, _s, _h) = code_world("proof-ignored", LIB_OK);
    copy.write("debug.log", "x\n");
    let out = submit_code(&f).expect("an ignored file is clean");
    assert_eq!(txt(&out, "state"), "to_validate");
}

// CTDD: RG-252-6
#[test]
fn a_skeleton_sealing_no_test_is_refused_under_a_delegation_only() {
    // under a delegation: refused nothing_sealed (red today: accepted)
    let (f, _copy) = skeleton_world("sk-none-delegated", true);
    let e = submit_sk(&f).expect_err("nothing sealed under a delegation");
    assert_eq!(e.id(), "nothing_sealed");
    // the refusal carries its own remedy: which tags, and where they are read
    for part in ["// CTDD: RG-9-1", "on the line right above `#[test]`"] {
        assert!(e.message().contains(part), "{part}: {}", e.message());
    }
    assert_eq!(
        f.get("st-9").phases[2].state,
        P::InProgress,
        "nothing moved"
    );
    // without a delegation: accepted (already holds today: no such check exists)
    let (f, _copy) = skeleton_world("sk-none-plain", false);
    let out = submit_sk(&f).expect("accepted without a delegation");
    assert_eq!(txt(&out, "state"), "to_validate");
}

// ---- RG-252-5: the contested test ----

// CTDD: RG-252-5
#[test]
fn a_contested_test_skips_the_prechecks_and_stores_no_commit() {
    let (f, copy, s, h) = code_world("contest", LIB_OK);
    // an earlier code round handed over `h`; the pilot sent the work back to code (attempt 9)
    let mut rec = f.get("st-9");
    rec.history
        .push(entry("submitted", "code", "s-code", &h, 8));
    rec.history.push(entry("reopened", "code", "pilot", "", 9));
    // the delegation the system's decision needs (RG-252-3); not a STARTS kind: attempt stays 9
    rec.history.push(entry("delegated", "", "pilot", "", 10));
    f.put("st-9", &rec);
    f.put_field("session", "s-code", "attempt", "9");
    f.put_field("session", "s-code", "base", &h);
    // a dirty copy and an open task: the contest skips both checks
    copy.write(
        "crates/a/src/lib.rs",
        "pub fn f() -> bool { true }\n// edited since the commit\n",
    );
    task(&f, "T-1", "todo");
    let out = f
        .run_as(
            Some("s-code"),
            SUBMIT,
            val(
                &[
                    ("chantier", "st-9"),
                    ("verdict", "back-skeleton"),
                    ("note", "the sealed test is wrong"),
                ],
                &[],
            ),
        )
        .expect("a contest is accepted");
    assert_eq!(txt(&out, "phase"), "code");
    let rec = f.get("st-9");
    let n = rec.history.len();
    // the submitted entry stores no commit
    let sub = &rec.history[n - 2];
    assert_eq!(
        (sub.kind.as_str(), sub.phase.as_str()),
        ("submitted", "code")
    );
    assert_eq!((sub.base.as_str(), sub.head.as_str()), ("", ""));
    // the system's decision right after it, in the same write, with the verdict's note
    let dec = &rec.history[n - 1];
    assert_eq!(
        (dec.kind.as_str(), dec.phase.as_str(), dec.by.as_str()),
        ("reopened", "skeleton", "system")
    );
    assert_eq!(dec.note, "the sealed test is wrong");
    assert_eq!(rec.phases[2].state, P::InProgress);
    assert_eq!(rec.phases[3].state, P::Closed);
    // the next launch is a skeleton on the skeleton's own commit, not the branch tip
    let l =
        anvil_agents::machine::owed_launch(&rec, "st-9", Some("ST-9")).expect("a launch is owed");
    assert_eq!(l.role, "skeleton");
    assert_eq!(l.base, s);
    assert_ne!(l.base, h, "the branch tip is not the skeleton's own commit");
}

// ---- ST-253 second part: wiring red tests (RG-253-8, 11 to 15) ----

/// The pilot's allowed-providers setting of project `p` (RG-253-8): the canonical-JSON list
/// in the field `allowed` of `settings` keyed `scoped(p, "providers")`.
fn allow_providers(f: &Fx, json: &str) {
    let ctx = f.ctx(None);
    let key = anvil_agents::key::scoped("p", "providers");
    let w = record("settings", &key, vec![("allowed", json.to_string())]);
    block_on(ctx.store.apply(&w)).unwrap().unwrap();
}

/// The delegation granted on `c` (RG-252-1), written through the domain.
fn grant(f: &Fx, c: &str) {
    let mut rec = f.get(c);
    let at = rec.history.last().map_or(1, |e| e.at + 1);
    rec.history.push(Entry {
        at,
        kind: "delegated".into(),
        phase: String::new(),
        by: "pilot".into(),
        actor: Actor::Pilot,
        ..Entry::default()
    });
    f.put(c, &rec);
}

/// A planted ended code session `id` of `c` on `tool` with `model`, its tool listing
/// `an-<id>` as stopped; returns its tool reference.
fn plant_end(f: &Fx, id: &str, c: &str, tool: &str, model: &str) -> String {
    let name = format!("an-{id}");
    let copy = f.dir.join("copy").join(id);
    std::fs::create_dir_all(&copy).unwrap();
    let spec = LaunchSpec {
        name: name.clone(),
        copy: copy.to_string_lossy().into_owned(),
        ..LaunchSpec::default()
    };
    let tool_ref = f.sim.launch(&spec).expect("the tool accepts");
    f.sim.script(&name, 0, "", "stopped", "");
    let attempt = f.get(c).attempt().to_string();
    for (k, v) in [
        ("chantier", c.to_string()),
        ("repo", "/r".to_string()),
        ("role", "codeur".to_string()),
        ("phase", "code".to_string()),
        ("attempt", attempt),
        ("state", "stopped".to_string()),
        ("tool", tool.to_string()),
        ("model", model.to_string()),
        ("tool_ref", tool_ref.clone()),
        ("copy", copy.to_string_lossy().into_owned()),
    ] {
        f.put_field("session", id, k, &v);
    }
    tool_ref
}

/// A report with `end`, `runs` and `denied`, no figures.
fn report(end: RunEnd, runs: u32, denied: Vec<String>) -> RunReport {
    RunReport {
        end,
        detail: String::new(),
        answer: String::new(),
        model: String::new(),
        runs,
        tokens: None,
        cost_usd: None,
        ran_ms: None,
        denied,
    }
}

/// The present push records of `session`: `(id, kind, state)`, sorted by id.
fn pushes(f: &Fx, session: &str) -> Vec<(String, String, String)> {
    let ctx = f.ctx(None);
    let rows = block_on(ctx.store.records("push"))
        .expect("ready")
        .expect("loads");
    let mut out: Vec<(String, String, String)> = rows
        .into_iter()
        .filter(|(_, st)| st.status == Status::Present)
        .filter(|(_, st)| st.text("session").as_deref() == Some(session))
        .map(|(id, st)| {
            (
                id,
                st.text("kind").unwrap_or_default(),
                st.text("state").unwrap_or_default(),
            )
        })
        .collect();
    out.sort();
    out
}

fn show(f: &Fx, c: &str) -> Value {
    f.run(SHOW, &[("chantier", c)], &[]).expect("show")
}

// CTDD: RG-253-8
#[test]
fn a_continuation_towards_a_disallowed_provider_waits_and_goes_once_allowed() {
    let f = world("rg253-continue");
    f.up_to("c", 3); // code in progress, attempt 4
    grant(&f, "c");
    plant_end(&f, "s-1", "c", "vibe", "mistral-large");
    f.sim
        .set_report("an-s-1", report(RunEnd::Finished, 1, vec![]));
    allow_providers(&f, "[\"claude\"]");
    // red against the stub: the continuation is queued whatever the setting
    reconcile(&f);
    assert!(
        pushes(&f, "s-1").is_empty(),
        "no push while disallowed: {:?}",
        pushes(&f, "s-1")
    );
    // da A6: meanwhile the item serves no hold; the reconciliation retries the
    // queueing on each pass, so the continuation fires once the provider is allowed
    assert_eq!(txt(&show(&f, "c"), "hold"), "");
    allow_providers(&f, "[\"claude\",\"vibe\"]");
    reconcile(&f);
    let ps = pushes(&f, "s-1");
    assert_eq!(ps.len(), 1, "{ps:?}");
    assert_eq!(ps[0].1, "continue");
    assert_eq!(ps[0].2, "pending");
}

// CTDD: RG-253-11
// CTDD: RG-253-12
#[test]
fn an_ended_run_keeps_its_class_and_only_reasoning_and_red_count() {
    let f = world("rg253-class");
    f.up_to("c", 3);
    grant(&f, "c");
    plant_end(&f, "s-1", "c", "vibe", "mistral-large");
    f.sim
        .set_report("an-s-1", report(RunEnd::Finished, 1, vec![]));
    reconcile(&f);
    // red against the stub: no class is kept in the record
    assert_eq!(f.field("session", "s-1", "class"), "reasoning");
    // the failed passes of the item count only the kept classes reasoning and red
    for (id, class) in [
        ("s-2", "transport"),
        ("s-3", "red"),
        ("s-4", ""), // an old record: no class, reads Unknown
        ("s-5", "quota"),
    ] {
        plant_end(&f, id, "c", "vibe", "mistral-large");
        if !class.is_empty() {
            f.put_field("session", id, "class", class);
        }
    }
    // passes of earlier attempts: a session of the current one would hold it
    for id in ["s-1", "s-2", "s-3", "s-4", "s-5"] {
        f.put_field("session", id, "attempt", "3");
    }
    let ctx = f.ctx(None);
    let gate = block_on(f.agents.launch_gate(&ctx, "c", "/r", "codeur", None))
        .expect("ready")
        .expect("the gate");
    // red against the stub: every ended code session without a hand-over counts
    assert_eq!(gate.route.failed_passes, 2);
}

// CTDD: RG-253-12
#[test]
fn an_ended_session_still_holds_its_attempt_under_a_delegation() {
    let f = world("rg253-one-holder");
    f.up_to("c", 3);
    grant(&f, "c");
    plant_end(&f, "s-1", "c", "vibe", "mistral-large");
    // continued by a push, or held by the pilot's stop: never doubled by another launch
    for by in ["", "pilot"] {
        f.put_field("session", "s-1", "stopped_by", by);
        let ctx = f.ctx(None);
        let gate = block_on(f.agents.launch_gate(&ctx, "c", "/r", "codeur", None));
        let e = gate.expect("ready").err().expect("one session per attempt");
        assert_eq!(e.id(), "launch_exists", "stopped by {by:?}");
    }
}

// CTDD: RG-253-12
#[test]
fn a_run_whose_mandate_was_denied_holds_permission() {
    let f = world("rg253-permission");
    f.up_to("c", 3);
    grant(&f, "c");
    plant_end(&f, "s-1", "c", "vibe", "mistral-large");
    f.sim.set_report(
        "an-s-1",
        report(
            RunEnd::Finished,
            1,
            vec!["Tool call denied: mcp__anvil__agents_chantier_submit (needs approval)".into()],
        ),
    );
    reconcile(&f);
    // red against the stub: the run continues and no hold stands
    assert!(
        pushes(&f, "s-1").is_empty(),
        "no continuation while permission holds: {:?}",
        pushes(&f, "s-1")
    );
    assert_eq!(txt(&show(&f, "c"), "hold"), "permission");
    // a denied shell call changes nothing: the run continues (guard)
    let f = world("rg253-shell");
    f.up_to("c", 3);
    grant(&f, "c");
    plant_end(&f, "s-1", "c", "vibe", "mistral-large");
    f.sim.set_report(
        "an-s-1",
        report(
            RunEnd::Finished,
            1,
            vec!["Tool call denied: file_system.bash (needs approval, which a headless run cannot give)".into()],
        ),
    );
    reconcile(&f);
    assert_eq!(pushes(&f, "s-1").len(), 1, "{:?}", pushes(&f, "s-1"));
    assert_eq!(txt(&show(&f, "c"), "hold"), "");
}

// CTDD: RG-253-13
#[test]
fn the_ended_session_waiting_for_an_answer_says_so() {
    let f = world("rg253-question");
    f.up_to("c", 3);
    grant(&f, "c");
    plant_end(&f, "s-1", "c", "vibe", "mistral-large");
    f.sim
        .set_report("an-s-1", report(RunEnd::Finished, 1, vec![]));
    ask_pilot(&f, "s-1", "g-1");
    reconcile(&f);
    reconcile(&f);
    // no continuation is queued while the question waits (guard: true today too)
    assert!(pushes(&f, "s-1").is_empty(), "{:?}", pushes(&f, "s-1"));
    // red against the stub: the wait folds into `waiting` and no hold stands
    let out = show(&f, "c");
    assert_eq!(txt(&out, "hold"), "question");
    assert_eq!(txt(&out, "hold_request"), "g-1");
    // the pilot's notice fires once for the wait, not once per pass
    let alerts = f.field("session", "s-1", "alerts");
    assert_eq!(
        alerts.matches("question waiting").count(),
        1,
        "one alert after two passes: {alerts}"
    );
    // the working condition never leads while this hold stands
    let blocking = obj(&out).get("blocking").expect("a blocking condition");
    assert_ne!(txt(blocking, "condition"), "working", "{out:?}");
}

/// A decision request of `session`, waiting for the pilot's answer.
fn ask_pilot(f: &Fx, session: &str, id: &str) {
    f.put_field("gesture", id, "verified", "1");
    f.put_field("gesture", id, "session", session);
    let ctx = f.ctx(None);
    block_on(ctx.store.apply_items(
        &[],
        &[ItemOp::Create {
            id: Some(id.into()),
            kind: ItemType::PendingDecision,
            title: "Answer the question".into(),
            recipient: Recipient::Pilot,
            origin_object: None,
            parent: None,
            due: None,
            on_behalf_of_user: false,
            options: vec![("a".into(), "A".into())],
        }],
    ))
    .expect("ready")
    .expect("the item is created");
}

// CTDD: RG-253-8
#[test]
fn a_late_push_towards_a_disallowed_provider_raises_no_alert() {
    let f = world("rg253-late-push");
    f.up_to("c", 3);
    grant(&f, "c");
    plant_end(&f, "s-1", "c", "vibe", "mistral-large");
    f.sim
        .set_report("an-s-1", report(RunEnd::Finished, 1, vec![]));
    reconcile(&f);
    let key = pushes(&f, "s-1")[0].0.clone();
    allow_providers(&f, "[\"claude\"]");
    f.clock.advance(700_000); // older than D_PUSH_MS (ten minutes)
    f.run(super::super::session::REFRESH, &[], &[])
        .expect("refresh");
    assert_eq!(pushes(&f, "s-1")[0].2, "pending");
    assert_eq!(f.field("push", &key, "alerted"), "");
    assert_eq!(f.field("session", "s-1", "alerts"), "");
    // allowed again, the same push goes
    allow_providers(&f, "[\"claude\",\"vibe\"]");
    f.run(super::super::session::REFRESH, &[], &[])
        .expect("refresh");
    assert_eq!(pushes(&f, "s-1")[0].2, "delivered");
}

// CTDD: RG-253-12
#[test]
fn the_kept_class_is_the_one_of_the_last_ended_run() {
    let f = world("rg253-last-class");
    f.up_to("c", 3);
    grant(&f, "c");
    plant_end(&f, "s-1", "c", "vibe", "mistral-large");
    for (end, runs, kept) in [
        (RunEnd::Finished, 1, "reasoning"),
        (RunEnd::Working, 2, "reasoning"), // not ended: the last ended run still stands
        (RunEnd::Interrupted, 2, "unknown"),
    ] {
        f.sim.set_report("an-s-1", report(end, runs, vec![]));
        reconcile(&f);
        assert_eq!(f.field("session", "s-1", "class"), kept, "{end:?}");
    }
}

// CTDD: RG-253-13
#[test]
fn the_question_notice_waits_for_the_end_of_the_run() {
    let f = world("rg253-early-question");
    f.up_to("c", 3);
    grant(&f, "c");
    plant_end(&f, "s-1", "c", "vibe", "mistral-large");
    ask_pilot(&f, "s-1", "g-1");
    for (end, notices) in [(RunEnd::Working, 0), (RunEnd::Finished, 1)] {
        f.sim.set_report("an-s-1", report(end, 1, vec![]));
        reconcile(&f);
        let alerts = f.field("session", "s-1", "alerts");
        assert_eq!(
            alerts.matches("question waiting").count(),
            notices,
            "{end:?}: {alerts}"
        );
    }
}

// CTDD: RG-253-14
#[test]
fn a_refused_hand_over_carries_cargos_first_error_line() {
    const LIB_BROKEN: &str = "pub fn f() -> bool { fals }\n";
    let (f, _copy, _s, _h) = code_world("rg253-error", LIB_BROKEN);
    let e = submit_code(&f).expect_err("a sealed test that does not compile");
    assert_eq!(e.id(), "not_compiling");
    let msg = e.message().to_string();
    assert!(
        msg.contains("crates/a/tests/t.rs#t1"),
        "names the test: {msg}"
    );
    // red against the stub: the message names the test, not why cargo failed
    assert!(msg.contains("error"), "carries cargo's error line: {msg}");
    assert!(msg.chars().count() <= 300, "bounded: {msg}");
    // test_not_green keeps today's message: the failing test names say why (guard)
    let (f, _copy, _s, _h) = code_world("rg253-red", LIB_RED);
    let e = submit_code(&f).expect_err("a red sealed test");
    assert_eq!(e.id(), "test_not_green");
    assert_eq!(
        e.message(),
        "sealed tests not green: crates/a/tests/t.rs#t1"
    );
}

// CTDD: RG-253-15
#[test]
fn a_reopened_code_phase_pack_names_the_previous_range() {
    fn submitted(phase: &str, base: &str, head: &str, verdict: &str, at: u64) -> Entry {
        Entry {
            at,
            kind: "submitted".into(),
            phase: phase.into(),
            by: "s-1".into(),
            base: base.into(),
            head: head.into(),
            verdict: verdict.into(),
            actor: Actor::of_by("s-1"),
            ..Entry::default()
        }
    }
    let copy = Copy::new("rg253-pack");
    let c0 = copy.commit(
        &[
            ("crates/a/Cargo.toml", MANIFEST),
            ("crates/a/src/lib.rs", LIB_STUB),
            ("crates/a/tests/t.rs", TEST_TAGGED),
            (".gitignore", GITIGNORE),
        ],
        "base",
    );
    let s1 = copy.commit(&[("crates/a/src/lib.rs", LIB_RED)], "skeleton");
    let c2 = copy.commit(&[("crates/a/src/lib.rs", LIB_OK)], "code");
    let s3 = copy.commit(&[("crates/a/src/lib.rs", LIB_STUB)], "skeleton again");
    let dir = copy.dir.to_string_lossy().into_owned();
    // the item: sheet and skeleton validated, code in progress again after the new round
    let rec_of = |code_entry: Entry| {
        let mut rec = Chantier::create(&builtin_full(), "system", 1);
        for p in &mut rec.phases {
            p.state = match p.name.as_str() {
                "code" => P::InProgress,
                "review" => P::Closed,
                _ => P::Validated,
            };
        }
        rec.history = vec![
            submitted("sheet", &c0, &c0, "", 2),
            submitted("skeleton", &s1, &s1, "", 3),
            code_entry,
            submitted("skeleton", &s3, &s3, "", 5),
        ];
        rec
    };
    let store = Path::new("/nonexistent-store");
    let sentence = format!(
        "Code was handed over before at commits {s1}..{c2}. Take it back first (git cherry-pick {s1}..{c2}), then make the new sealed tests green."
    );
    // red against the stub: the pack names no previous work
    let rec = rec_of(submitted("code", &c2, &c2, "", 4));
    let out = pack_for(
        Path::new(&dir),
        "st-9",
        &rec,
        Some(SHEET_252),
        &s3,
        store,
        None,
    );
    assert!(out.contains("Previous work"), "{out}");
    assert!(out.contains(&sentence), "{out}");
    // a contest stores no commit: the fallback head stored on the session record is taken
    let rec = rec_of(submitted("code", "", "", "back-skeleton", 4));
    let out = pack_for(
        Path::new(&dir),
        "st-9",
        &rec,
        Some(SHEET_252),
        &s3,
        store,
        Some(&c2),
    );
    assert!(out.contains(&sentence), "{out}");
}
