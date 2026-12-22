//! ST-132 T-5 red tests: `law.compile` on a small git repository holding `laws/pricing.law` and crate `pricing`.

use std::path::{Path, PathBuf};
use std::process::Command;

use anvil_core::Value;

use super::*;

const LAW: &str = "\\domain pricing\n\\rigor Std\n\n\\refusal REF-01 \"No discount above half\"\n\\when discount > 50% \\and profile \\in [Employee, Management]\n\\reject \\with authorization_required\n";
const LIB: &str = "pub struct Quote { pub discount: u8 }\npub enum Profile { Employee, Management }\npub const AUTHORIZATION_REQUIRED: &str = \"authorization_required\";\n// CTDD: REF-01\n#[test]\nfn discount_above_half_is_refused() {}\n";

fn repo(tag: &str, law: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("anvil-law-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(d.join("src")).unwrap();
    std::fs::create_dir_all(d.join("laws")).unwrap();
    std::fs::write(
        d.join("Cargo.toml"),
        "[package]\nname = \"pricing\"\nversion = \"0.1.0\"\n",
    )
    .unwrap();
    std::fs::write(d.join("src/lib.rs"), LIB).unwrap();
    std::fs::write(d.join("laws/pricing.law"), law).unwrap();
    for args in [&["init", "-q"][..], &["add", "-A"]] {
        assert!(
            Command::new("git")
                .current_dir(&d)
                .args(args)
                .status()
                .unwrap()
                .success()
        );
    }
    d
}

fn compile(cwd: &Path, check: bool) -> Result<Value, ActionError> {
    let input = Value::Object(
        [("check".to_string(), Value::Bool(check))]
            .into_iter()
            .collect(),
    );
    run("law.compile", &input, cwd, Path::new(""))
}

#[test]
fn compile_writes_the_spec() {
    let d = repo("write", LAW);
    compile(&d, false).expect("compiles");
    let spec = std::fs::read_to_string(d.join("laws/pricing.spec")).expect("spec written");
    assert!(
        spec.starts_with("\\spec pricing \\rigor Std \\law_hash "),
        "{spec}"
    );
    compile(&d, false).expect("compiles again");
    assert_eq!(
        std::fs::read_to_string(d.join("laws/pricing.spec")).unwrap(),
        spec
    );
}

#[test]
fn fixture_tags_stay_out_of_the_scan() {
    let d = repo("fixture", LAW);
    std::fs::create_dir_all(d.join("fixtures/x")).unwrap();
    std::fs::write(
        d.join("fixtures/x/t.rs"),
        "// CTDD: REF-01\n#[test]\nfn sample_in_fixture() {}\n",
    )
    .unwrap();
    assert!(
        Command::new("git")
            .current_dir(&d)
            .args(["add", "-A"])
            .status()
            .unwrap()
            .success()
    );
    compile(&d, false).expect("compiles");
    let spec = std::fs::read_to_string(d.join("laws/pricing.spec")).unwrap();
    assert!(spec.contains("discount_above_half_is_refused"), "{spec}");
    assert!(!spec.contains("sample_in_fixture"), "{spec}");
}

#[test]
fn check_fails_on_drift_and_writes_nothing() {
    let d = repo("drift", LAW);
    compile(&d, false).expect("compiles");
    let before = std::fs::read(d.join("laws/pricing.spec")).expect("spec written");
    std::fs::write(d.join("laws/pricing.law"), LAW.replace("> 50%", "> 51%")).unwrap();
    let e = compile(&d, true).expect_err("drift refused");
    assert!(e.message().contains("spec_drift"), "{}", e.message());
    assert_eq!(std::fs::read(d.join("laws/pricing.spec")).unwrap(), before);
    // After a compile the check passes.
    compile(&d, false).expect("compiles");
    compile(&d, true).expect("no drift");
}

#[test]
fn errors_are_printed_with_line_and_column() {
    let d = repo("errors", "\\domain pricing\n\n\\foo bar\n");
    let e = compile(&d, false).expect_err("unknown keyword");
    assert!(
        e.message().contains("laws/pricing.law:3:1 unknown_keyword"),
        "{}",
        e.message()
    );
}

// ST-133 T-3 red tests: `law.verify` on a temp repository whose crate uses the runtime.

const FULL_LAW: &str = "\\domain pricing\n\\rigor Full\n\n\\refusal REF-01 \"No discount above half\"\n\\when discount > 50% \\and profile \\in [Employee, Management]\n\\reject \\with authorization_required\n";
const HEAD: &str = "pub struct Quote { pub discount: u8 }\npub enum Profile { Employee, Management }\npub const AUTHORIZATION_REQUIRED: &str = \"authorization_required\";\n";
const GOOD: &str = "// CTDD: REF-01\n#[test]\nfn discount_above_half_is_refused() {\n    for e in anvil_ctdd::rt::examples(\"REF-01\") {\n        e.get(\"discount\");\n    }\n    for _ in 0..10 {\n        anvil_ctdd::rt::when(\"REF-01\", true);\n    }\n}\n";
const IDLE: &str = "// CTDD: REF-01\n#[test]\nfn discount_above_half_is_refused() {\n    anvil_ctdd::rt::when(\"REF-01\", false);\n}\n";

/// A repository with the crate `pricing` (runtime on), the law and its compiled spec, committed.
fn rt_repo(tag: &str, test: &str) -> PathBuf {
    let d = repo(tag, FULL_LAW);
    let outer = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let ctdd = outer.join("crates/ctdd").canonicalize().unwrap();
    std::fs::write(
        d.join("Cargo.toml"),
        format!(
            "[package]\nname = \"pricing\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\nanvil-ctdd = {{ path = {:?}, features = [\"rt\"] }}\n",
            ctdd.display().to_string()
        ),
    )
    .unwrap();
    // The outer lock resolves the dependencies of `anvil-ctdd` without the network.
    std::fs::copy(outer.join("Cargo.lock"), d.join("Cargo.lock")).unwrap();
    std::fs::write(d.join("src/lib.rs"), format!("{HEAD}{test}")).unwrap();
    compile(&d, false).expect("compiles");
    d
}

fn verify(cwd: &Path) -> Result<Value, ActionError> {
    // The nested cargo builds in the outer target dir: building in the temp repository is too slow.
    let target = std::env::var("CARGO_TARGET_DIR")
        .unwrap_or_else(|_| format!("{}/../../target", env!("CARGO_MANIFEST_DIR")));
    let input = Value::Object(
        [("target_dir".to_string(), Value::Str(target))]
            .into_iter()
            .collect(),
    );
    run("law.verify", &input, cwd, Path::new(""))
}

fn lines(v: &Value) -> Vec<String> {
    let Value::Object(o) = v else {
        panic!("object")
    };
    let Some(Value::List(l)) = o.get("verdicts") else {
        panic!("verdicts")
    };
    l.iter()
        .map(|x| match x {
            Value::Str(s) => s.clone(),
            _ => panic!("string"),
        })
        .collect()
}

#[test]
fn verify_passes_a_rule_exercised_enough() {
    let d = rt_repo("verify-pass", GOOD);
    let v = verify(&d).expect("no blocking verdict");
    assert!(
        lines(&v).iter().any(|l| l.starts_with("REF-01 PASS")),
        "{:?}",
        lines(&v)
    );
}

#[test]
fn verify_blocks_a_vacuous_rule_in_full() {
    let d = rt_repo("verify-vacuous", IDLE);
    let e = verify(&d).expect_err("vacuous blocks in Full");
    assert!(e.message().contains("REF-01 VACUOUS"), "{}", e.message());
    assert!(e.message().contains("0 of 10"), "{}", e.message());
}

#[test]
fn outcome_maps_to_its_check() {
    let out = "\
     Running unittests src/lib.rs (target/debug/deps/x-1)\n\nrunning 2 tests\ntest tests::a ... ok\ntest tests::c ... FAILED\n\n\
     Running tests/b.rs (target/debug/deps/b-2)\n\nrunning 1 test\ntest a ... ok\n\n\
     Running tests/d.rs (target/debug/deps/d-3)\n\nrunning 1 test\ntest a ... FAILED\n";
    let got: Vec<(String, bool)> = outcomes("x", out)
        .into_iter()
        .map(|o| (o.test, o.passed))
        .collect();
    let want = [
        ("rust:x::tests::a", true),
        ("rust:x::tests::c", false),
        ("rust:x::tests::b::a", true),
        ("rust:x::tests::d::a", false),
    ];
    assert_eq!(
        got,
        want.iter()
            .map(|(t, p)| (t.to_string(), *p))
            .collect::<Vec<_>>()
    );
}

#[test]
fn verify_refuses_on_drift_before_running() {
    let d = rt_repo("verify-drift", GOOD);
    std::fs::write(
        d.join("laws/pricing.law"),
        FULL_LAW.replace("> 50%", "> 51%"),
    )
    .unwrap();
    let e = verify(&d).expect_err("drift refused");
    assert!(e.message().contains("REF-01 DRIFT"), "{}", e.message());
    let hits = d.join("target/law-hits");
    let n = std::fs::read_dir(&hits).map(|r| r.count()).unwrap_or(0);
    assert_eq!(n, 0, "no test must have run");
}

// ST-165 T-1 red tests: `law.status`, the verdict record of `law.verify`, the `repo` input.

fn obj(kv: &[(&str, Value)]) -> Value {
    Value::Object(kv.iter().map(|(k, v)| (k.to_string(), v.clone())).collect())
}

fn repo_input(d: &Path) -> Value {
    obj(&[("repo", Value::Str(d.display().to_string()))])
}

fn get<'a>(v: &'a Value, k: &str) -> &'a Value {
    match v {
        Value::Object(o) => o.get(k).unwrap_or_else(|| panic!("no {k} in {v:?}")),
        other => panic!("object expected, got {other:?}"),
    }
}

fn items(v: &Value) -> &[Value] {
    match v {
        Value::List(l) => l,
        other => panic!("list expected, got {other:?}"),
    }
}

fn text(v: &Value) -> &str {
    match v {
        Value::Str(s) => s,
        other => panic!("string expected, got {other:?}"),
    }
}

/// `law.status` of `d`, called from a directory that is no repository.
/// `status` on a store that does not exist: the pilot's store is never read.
fn status(d: &Path) -> Value {
    // nextest: one process per test
    unsafe { std::env::set_var("ANVIL_STORE", d.join(".git/no-store.db")) };
    status_of(d)
}

fn status_of(d: &Path) -> Value {
    run(
        "law.status",
        &repo_input(d),
        &std::env::temp_dir(),
        Path::new(""),
    )
    .expect("status")
}

fn only_domain(out: &Value) -> &Value {
    let domains = items(get(out, "domains"));
    assert_eq!(domains.len(), 1, "{domains:?}");
    &domains[0]
}

fn git(d: &Path, args: &[&str]) -> String {
    let o = Command::new("git")
        .current_dir(d)
        .args(args)
        .output()
        .unwrap();
    assert!(o.status.success(), "git {args:?}");
    String::from_utf8(o.stdout).unwrap().trim().to_string()
}

/// Something the law compiler reads is hidden by a sparse checkout: refused, not checked in part.
#[test]
fn a_sparse_checkout_that_hides_a_law_or_code_is_refused() {
    for (tag, file, refused) in [
        ("sparse-law", "laws/pricing.law", true),
        ("sparse-spec", "laws/pricing.spec", true),
        ("sparse-rust", "src/lib.rs", true),
        ("sparse-ts", "web/a.test.ts", true),
        ("sparse-manifest", "Cargo.toml", true),
        ("sparse-doc", "laws/README.md", false),
    ] {
        let d = repo(tag, LAW);
        std::fs::create_dir_all(d.join("web")).unwrap();
        std::fs::write(d.join("web/a.test.ts"), "export const a = 1;\n").unwrap();
        std::fs::write(d.join("laws/README.md"), "x\n").unwrap();
        compile(&d, false).expect("compiles");
        git(&d, &["add", "-A"]);
        let who = ["-c", "user.name=t", "-c", "user.email=t@t"];
        let commit = ["-c", "commit.gpgsign=false", "commit", "-qm", "c"];
        git(&d, &[&who[..], &commit[..]].concat());
        compile(&d, true).expect("checks");
        let hide = format!("!/{file}");
        git(&d, &["sparse-checkout", "set", "--no-cone", "/*", &hide]);
        assert!(!d.join(file).exists(), "{file}");
        if refused {
            assert_eq!(verify(&d).unwrap_err().id(), "repository_unreadable");
        }
        for r in [compile(&d, true), compile(&d, false)] {
            if refused {
                let e = r.unwrap_err();
                assert_eq!(e.id(), "repository_unreadable", "{e:?}");
                assert!(e.message().contains(file), "{e:?}");
            } else {
                r.expect("a document is not read");
            }
        }
    }
}

#[test]
fn status_gives_source_spec_and_no_diagnostic_for_a_clean_domain() {
    let d = repo("status-clean", LAW);
    compile(&d, false).expect("compiles");
    let out = status(&d);
    let dom = only_domain(&out);
    assert_eq!(text(get(dom, "domain")), "pricing");
    assert_eq!(text(get(dom, "law")), LAW);
    assert_eq!(
        text(get(dom, "spec")),
        std::fs::read_to_string(d.join("laws/pricing.spec")).unwrap()
    );
    assert!(items(get(dom, "diagnostics")).is_empty(), "{dom:?}");
    assert_eq!(text(get(dom, "skeleton_lock")), "free");
    assert!(items(get(dom, "verdicts")).is_empty());
}

#[test]
fn status_writes_nothing_even_when_the_spec_is_missing() {
    let d = repo("status-readonly", LAW);
    let out = status(&d);
    assert_eq!(text(get(only_domain(&out), "spec")), "");
    assert!(!d.join("laws/pricing.spec").exists());
}

#[test]
fn status_types_a_syntax_error_with_its_position() {
    let d = repo("status-syntax", "\\domain pricing\n\n\\foo bar\n");
    let out = status(&d);
    let diags = items(get(only_domain(&out), "diagnostics"));
    let first = &diags[0];
    assert_eq!(
        (
            get(first, "line"),
            get(first, "col"),
            text(get(first, "code")),
            text(get(first, "kind"))
        ),
        (&Value::Int(3), &Value::Int(1), "unknown_keyword", "syntax")
    );
    assert!(!text(get(first, "message")).is_empty());
}

#[test]
fn status_types_a_symbol_that_resolves_to_nothing_as_resolve() {
    let d = repo("status-resolve", &LAW.replace("discount", "nonexistent"));
    let out = status(&d);
    let diags = items(get(only_domain(&out), "diagnostics"));
    assert!(
        diags.iter().any(|x| text(get(x, "kind")) == "resolve"),
        "{diags:?}"
    );
}

/// A store with project `p` over `d` and `q` over `other`; `status_of` reads it (`ANVIL_STORE`).
fn lock_store(d: &Path, other: &Path) -> anvil_sqlite::SqliteStore {
    let path = d.join(".git/anvil-test.db");
    let store = crate::store::open(&path).expect("store");
    for (name, repo) in [("p", d), ("q", other)] {
        let repos = Value::List(vec![Value::Str(repo.display().to_string())]);
        let input = obj(&[
            ("name", Value::Str(name.into())),
            ("environment", Value::Str("employer".into())),
            ("repos", repos),
        ]);
        let modules = crate::modules::all();
        let who = anvil_core::Principal::Pilot;
        crate::dispatch::Dispatcher {
            modules: &modules,
            store: &store,
            clock: &crate::clock::SystemClock,
            author: who.author(),
        }
        .call(&who, "anvil.memory.project.set", input)
        .expect("project");
    }
    // nextest: one process per test
    unsafe { std::env::set_var("ANVIL_STORE", &path) };
    store
}

/// Plants the `story_lock` record of `story` in `project`, holding `file` (RG-197-1).
fn plant_lock(store: &anvil_sqlite::SqliteStore, project: &str, story: &str, file: &str) {
    let clock = anvil_core::SimClock::new(1);
    let view = anvil_core::ModuleStore::new(store, "agents", anvil_core::Author::UiUser, &clock);
    let key = anvil_agents::key::scoped(project, story);
    let lock = format!(r#"{{"tests":[],"files":[["{file}","abc"]]}}"#);
    let changes: Vec<_> = [("project", project), ("story", story), ("lock", &lock)]
        .iter()
        .map(|(k, v)| {
            let change = anvil_core::Change::field(k, v.as_bytes());
            ("story_lock".to_string(), key.clone(), change)
        })
        .collect();
    crate::store::block_on(view.apply(&changes))
        .unwrap()
        .unwrap();
}

// CTDD: RG-197-11, RG-197-26
#[test]
fn status_names_the_stories_of_the_project_whose_story_lock_holds_the_domain() {
    let d = repo("status-lock", LAW);
    let other = repo("status-lock-other", LAW);
    let store = lock_store(&d, &other);
    plant_lock(&store, "p", "st-4", "laws/pricing.spec");
    plant_lock(&store, "p", "st-1", "laws/pricing.law");
    plant_lock(&store, "p", "st-3", "laws/other.law");
    plant_lock(&store, "q", "st-2", "laws/pricing.law");
    let out = status_of(&d);
    let dom = only_domain(&out);
    assert_eq!(text(get(dom, "skeleton_lock")), "locked");
    assert_eq!(
        items(get(dom, "locked_by")),
        [Value::Str("st-1".into()), Value::Str("st-4".into())]
    );
}

// CTDD: RG-197-11
#[test]
fn status_ignores_an_ended_work_item_and_refuses_a_lock_that_does_not_decode() {
    let d = repo("status-lock-end", LAW);
    let other = repo("status-lock-end-other", LAW);
    let store = lock_store(&d, &other);
    plant_lock(&store, "p", "st-1", "laws/pricing.law");
    let put = |category: &str, key: &str, field: &str, value: &str| {
        let clock = anvil_core::SimClock::new(2);
        let who = anvil_core::Author::UiUser;
        let view = anvil_core::ModuleStore::new(&store, "agents", who, &clock);
        let key = anvil_agents::key::scoped("p", key);
        let change = anvil_core::Change::field(field, value.as_bytes());
        crate::store::block_on(view.apply(&[(category.to_string(), key, change)]))
            .unwrap()
            .unwrap();
    };
    put("chantier", "st-1", "end", "abandoned");
    assert_eq!(
        text(get(only_domain(&status_of(&d)), "skeleton_lock")),
        "free"
    );
    plant_lock(&store, "p", "st-2", "laws/pricing.law");
    put("story_lock", "st-2", "lock", "{}");
    let input = repo_input(&d);
    let why = run("law.status", &input, &std::env::temp_dir(), Path::new("")).unwrap_err();
    assert_eq!(why.id(), "storage_corrupted");
}

// CTDD: RG-197-11
#[test]
fn status_from_a_linked_worktree_sees_the_locks_of_its_repository() {
    let d = repo("status-lock-linked", LAW);
    let other = repo("status-lock-linked-other", LAW);
    let store = lock_store(&d, &other);
    plant_lock(&store, "p", "st-1", "laws/pricing.law");
    let copy = std::env::temp_dir().join(format!("anvil-law-linked-copy-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&copy);
    let who = ["-c", "user.name=t", "-c", "user.email=t@t"];
    let to = copy.to_str().unwrap();
    for args in [
        &["commit", "-qm", "base"][..],
        &["worktree", "add", "-q", "--detach", to],
    ] {
        let git = Command::new("git")
            .current_dir(&d)
            .args(who)
            .args(args)
            .status();
        assert!(git.unwrap().success(), "{args:?}");
    }
    let out = status_of(&copy);
    let dom = only_domain(&out);
    assert_eq!(text(get(dom, "skeleton_lock")), "locked");
    assert_eq!(items(get(dom, "locked_by")), [Value::Str("st-1".into())]);
}

// CTDD: RG-197-11
#[test]
fn a_state_json_lock_locks_nothing() {
    let d = repo("status-lock-file", LAW);
    let story = d.join(".ctdd/stories/ST-1");
    std::fs::create_dir_all(&story).unwrap();
    std::fs::write(
        story.join("state.json"),
        r#"{"skeleton_lock":{"tests":[],"files":[["laws/pricing.law","abc"]]}}"#,
    )
    .unwrap();
    let out = status(&d);
    let dom = only_domain(&out);
    assert_eq!(text(get(dom, "skeleton_lock")), "free");
    assert_eq!(items(get(dom, "locked_by")), []);
}

// CTDD: RG-197-26
#[test]
fn status_without_a_store_locks_nothing_and_creates_none() {
    let d = repo("status-no-store", LAW);
    let out = status(&d);
    assert_eq!(text(get(only_domain(&out), "skeleton_lock")), "free");
    assert!(!d.join(".git/no-store.db").exists());
}

#[test]
fn verify_stores_its_verdicts_per_repository_and_status_reads_them() {
    let d = rt_repo("status-verdict", GOOD);
    git(
        &d,
        &[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "commit",
            "-qm",
            "x",
        ],
    );
    let head = git(&d, &["rev-parse", "HEAD"]);
    let other = repo("status-other", LAW);
    let target = std::env::var("CARGO_TARGET_DIR")
        .unwrap_or_else(|_| format!("{}/../../target", env!("CARGO_MANIFEST_DIR")));
    // From a directory that is no repository: the `repo` input decides.
    let input = obj(&[
        ("repo", Value::Str(d.display().to_string())),
        ("target_dir", Value::Str(target)),
    ]);
    run("law.verify", &input, &std::env::temp_dir(), Path::new("")).expect("verified");
    let out = status(&d);
    let v = &items(get(only_domain(&out), "verdicts"))[0];
    assert_eq!(text(get(v, "id")), "REF-01");
    assert_eq!(text(get(v, "verdict")), "PASS");
    assert_eq!(text(get(v, "head")), head);
    assert!(
        matches!(get(v, "at"), Value::Int(t) if *t > 1_700_000_000),
        "{v:?}"
    );
    assert!(text(get(v, "detail")).len() < 200);
    // Another repository keeps its own record.
    let out = status(&other);
    assert!(items(get(only_domain(&out), "verdicts")).is_empty());
}

#[test]
fn a_blocking_verdict_is_stored_too() {
    let d = rt_repo("status-blocked", IDLE);
    let target = std::env::var("CARGO_TARGET_DIR")
        .unwrap_or_else(|_| format!("{}/../../target", env!("CARGO_MANIFEST_DIR")));
    let input = obj(&[
        ("repo", Value::Str(d.display().to_string())),
        ("target_dir", Value::Str(target)),
    ]);
    run("law.verify", &input, &std::env::temp_dir(), Path::new("")).expect_err("vacuous blocks");
    let out = status(&d);
    let v = &items(get(only_domain(&out), "verdicts"))[0];
    assert_eq!(text(get(v, "verdict")), "VACUOUS");
}

#[test]
fn compile_takes_the_repository_of_its_input() {
    let d = repo("compile-repo", LAW);
    let input = obj(&[
        ("repo", Value::Str(d.display().to_string())),
        ("check", Value::Bool(false)),
    ]);
    run("law.compile", &input, &std::env::temp_dir(), Path::new("")).expect("compiles");
    assert!(d.join("laws/pricing.spec").is_file());
}
