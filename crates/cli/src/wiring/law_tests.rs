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
    for at in ["fixtures/x", "tests/fixtures/x"] {
        std::fs::create_dir_all(d.join(at)).unwrap();
        std::fs::write(
            d.join(at).join("t.rs"),
            "// CTDD: REF-01\n#[test]\nfn sample_in_fixture() {}\n",
        )
        .unwrap();
    }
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
const GOOD: &str = "// CTDD: REF-01\n#[test]\nfn discount_above_half_is_refused() {\n    for e in anvil_ctdd::rt::examples(\"REF-01\") {\n        e.get(\"discount\");\n    }\n    for i in 0..10 {\n        anvil_ctdd::rt::when(\"REF-01\", anvil_ctdd::rt::case(&i), true);\n    }\n}\n";
const IDLE: &str = "// CTDD: REF-01\n#[test]\nfn discount_above_half_is_refused() {\n    anvil_ctdd::rt::when(\"REF-01\", anvil_ctdd::rt::case(&0), false);\n}\n";

/// Rewrites the lock as the tests' cargo run would, so that the run leaves it alone.
pub(super) fn settle_lock(d: &Path) {
    let o = Command::new("cargo")
        .args(["metadata", "--offline", "--format-version", "1"])
        .current_dir(d)
        .output()
        .unwrap();
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
}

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
    std::fs::write(d.join("src/lib.rs"), format!("{HEAD}{test}")).unwrap();
    // The outer lock resolves the dependencies of `anvil-ctdd` without the network; cargo then keeps what this crate needs.
    std::fs::copy(outer.join("Cargo.lock"), d.join("Cargo.lock")).unwrap();
    settle_lock(&d);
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
        let draft = run(
            "law.check",
            &check_input("pricing", LAW, None),
            &d,
            Path::new(""),
        );
        // the pilot's store is never read
        unsafe { std::env::set_var("ANVIL_STORE", d.join(".git/no-store.db")) };
        let shown = run("law.status", &repo_input(&d), &d, Path::new(""));
        for r in [draft, shown, compile(&d, true), compile(&d, false)] {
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

/// A write stays in the repository that was checked: neither `laws/` nor a `.spec` is followed out of it.
#[test]
fn compile_follows_no_link_out_of_the_repository() {
    let elsewhere = repo("link-elsewhere", LAW);
    let theirs = elsewhere.join("laws/pricing.spec");
    std::fs::write(&theirs, "theirs\n").unwrap();
    for (tag, link) in [("link-spec", "laws/pricing.spec"), ("link-laws", "laws")] {
        let d = repo(tag, LAW);
        git(&d, &["add", "-A"]);
        if link == "laws" {
            std::fs::remove_dir_all(d.join("laws")).unwrap();
        }
        std::os::unix::fs::symlink(elsewhere.join(link), d.join(link)).unwrap();
        let e = compile(&d, false).expect_err("refused");
        assert_eq!(e.id(), "law_unwritable", "{link}: {e:?}");
        assert_eq!(std::fs::read_to_string(&theirs).unwrap(), "theirs\n");
    }
}

/// Without a law, hidden code changes nothing in what `law.status` says.
#[test]
fn status_of_a_partial_checkout_without_a_law_is_empty_not_refused() {
    let d = repo("sparse-no-law", LAW);
    std::fs::remove_dir_all(d.join("laws")).unwrap();
    git(&d, &["add", "-A"]);
    let who = ["-c", "user.name=t", "-c", "user.email=t@t"];
    let commit = ["-c", "commit.gpgsign=false", "commit", "-qm", "c"];
    git(&d, &[&who[..], &commit[..]].concat());
    git(
        &d,
        &["sparse-checkout", "set", "--no-cone", "/*", "!/src/lib.rs"],
    );
    assert!(!d.join("src/lib.rs").exists());
    assert!(items(get(&status(&d), "domains")).is_empty());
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
fn compile_takes_the_repository_of_its_input() {
    let d = repo("compile-repo", LAW);
    let input = obj(&[
        ("repo", Value::Str(d.display().to_string())),
        ("check", Value::Bool(false)),
    ]);
    run("law.compile", &input, &std::env::temp_dir(), Path::new("")).expect("compiles");
    assert!(d.join("laws/pricing.spec").is_file());
}

// ST-209 T-2, T-3a, T-10, T-11, T-18 red tests: records in the store, `stale`, the four words, law.status v2, law.check.
// Every call goes through `run_in` with a store and a pinned clock; the cache db sits in the test's own directory.

use crate::store::block_on;
use anvil_core::{
    Author, Change, Context, DeviceId, ModuleStore, Position, Principal, SimClock, SimStore, Store,
};

const SHA_LAW: fn(&str) -> String = |t| anvil_ctdd::revision::sha256_hex(t.as_bytes());

fn exec_on<S: Store>(
    store: &S,
    clock: &SimClock,
    action: &str,
    input: Value,
    db: &Path,
    cwd: &Path,
) -> Result<Value, ActionError> {
    let ctx = Context {
        projects: &[],
        author: Author::UiUser,
        clock,
        store: ModuleStore::new(store, "law", Author::UiUser, clock),
        ai: None,
        principal: Principal::Pilot,
    };
    block_on(run_in(action, &input, cwd, db, &ctx)).expect("ready")
}

struct Fx {
    dir: PathBuf,
    store: anvil_sqlite::SqliteStore,
    clock: SimClock,
}

fn fx(tag: &str) -> Fx {
    let dir = std::env::temp_dir().join(format!("anvil-lawfx-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    // nextest: one process per test; the ambient store is never read
    unsafe { std::env::set_var("ANVIL_STORE", dir.join("no-store.db")) };
    Fx {
        store: crate::store::open(&dir.join("s.db")).expect("store"),
        clock: SimClock::new(1_700_000_000),
        dir,
    }
}

impl Fx {
    fn exec(&self, action: &str, input: Value) -> Result<Value, ActionError> {
        self.exec_in(&std::env::temp_dir(), action, input)
    }

    /// From `cwd`, as the CLI does for an action with no `repo` input.
    fn exec_in(&self, cwd: &Path, action: &str, input: Value) -> Result<Value, ActionError> {
        exec_on(
            &self.store,
            &self.clock,
            action,
            input,
            &self.dir.join("cache.db"),
            cwd,
        )
    }

    fn status(&self, d: &Path) -> Value {
        self.exec("law.status", repo_input(d)).expect("status")
    }

    fn verify(&self, d: &Path) -> Result<Value, ActionError> {
        let target = std::env::var("CARGO_TARGET_DIR")
            .unwrap_or_else(|_| format!("{}/../../target", env!("CARGO_MANIFEST_DIR")));
        let input = obj(&[
            ("repo", Value::Str(d.display().to_string())),
            ("target_dir", Value::Str(target)),
        ]);
        self.exec("law.verify", input)
    }

    /// Plants a verdict record as `law.verify` would have stored it.
    fn plant(&self, d: &Path, domain: &str, record: &str) {
        let root = d.canonicalize().unwrap();
        let w = vec![(
            VERDICT_CATEGORY.to_string(),
            verdict_id(&root, domain),
            Change::field(VERDICT_FIELD, record.as_bytes()),
        )];
        let view = ModuleStore::new(&self.store, "law", Author::UiUser, &self.clock);
        block_on(view.apply(&w)).expect("ready").expect("applied");
    }
}

fn commit(d: &Path) {
    git(d, &["add", "-A"]);
    git(
        d,
        &[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "commit",
            "-qm",
            "x",
            "--allow-empty",
        ],
    );
}

fn head(d: &Path) -> String {
    git(d, &["rev-parse", "HEAD"])
}

/// A committed `rt_repo`: a verdict needs a clean named head.
fn committed_rt(tag: &str, test: &str) -> PathBuf {
    let d = rt_repo(tag, test);
    commit(&d);
    d
}

fn read_to(d: &Path, rel: &str) -> String {
    std::fs::read_to_string(d.join(rel)).unwrap()
}

fn record_json(d: &Path, rev_head: &str, clean: bool, law: &str, spec: &str) -> String {
    serde_json::json!({
        "repo": d.canonicalize().unwrap().display().to_string(), "domain": "pricing",
        "head": rev_head, "clean": clean, "law_hash": law, "spec_hash": spec,
        "at": 1_700_000_000, "action": "law.verify", "commands": ["cargo test -p pricing --no-fail-fast --color never"],
        "rows": [{"id": "REF-01", "verdict": "PASS", "detail": "14 distinct cases", "blocking": false, "cases": 14, "minimum": 10, "tests": 1}]
    })
    .to_string()
}

/// A committed, compiled repository with a planted record equal to its current revision, but for `tweak`.
fn planted(tag: &str, tweak: impl Fn(&mut serde_json::Value)) -> (Fx, PathBuf) {
    let f = fx(tag);
    let d = repo(tag, LAW);
    compile(&d, false).expect("compiles");
    commit(&d);
    let mut rec: serde_json::Value = serde_json::from_str(&record_json(
        &d,
        &head(&d),
        true,
        &SHA_LAW(LAW),
        &SHA_LAW(&read_to(&d, "laws/pricing.spec")),
    ))
    .unwrap();
    tweak(&mut rec);
    f.plant(&d, "pricing", &rec.to_string());
    (f, d)
}

fn first_verdict(out: &Value) -> &Value {
    &items(get(only_domain(out), "verdicts"))[0]
}

fn reasons_of(v: &Value) -> Vec<String> {
    items(get(v, "stale_reasons"))
        .iter()
        .map(|r| text(r).to_string())
        .collect()
}

// RG-209-8..11: records, stale, revision fields.

#[test]
fn verdict_id_is_per_repository_root_and_domain() {
    let a = verdict_id(Path::new("/tmp/a"), "pricing");
    let b = verdict_id(Path::new("/tmp/b"), "pricing");
    assert_ne!(a, b);
    let (hash, domain) = a.split_once('/').expect("<hash>/<domain>");
    assert_eq!((hash.len(), domain), (64, "pricing"));
}

#[test]
fn a_planted_record_equal_to_the_revision_is_fresh_and_shows_every_revision_field() {
    let (f, d) = planted("stale-fresh", |_| {});
    let out = f.status(&d);
    let v = first_verdict(&out);
    assert_eq!(get(v, "stale"), &Value::Bool(false));
    assert_eq!(reasons_of(v), Vec::<String>::new());
    assert_eq!(text(get(v, "head")), head(&d));
    assert_eq!(get(v, "clean"), &Value::Bool(true));
    assert_eq!(text(get(v, "law_hash")), SHA_LAW(LAW));
    assert_eq!(
        text(get(v, "spec_hash")),
        SHA_LAW(&read_to(&d, "laws/pricing.spec"))
    );
    assert_eq!(get(v, "at"), &Value::Int(1_700_000_000));
    assert_eq!(text(get(v, "detail")), "14 distinct cases");
    assert_eq!(get(v, "cases"), &Value::Int(14));
    assert_eq!(get(v, "minimum"), &Value::Int(10));
}

#[test]
fn stale_by_head() {
    let (f, d) = planted("stale-head", |r| r["head"] = "0".repeat(40).into());
    assert_eq!(reasons_of(first_verdict(&f.status(&d))), ["head"]);
}

#[test]
fn an_uncommitted_law_edit_is_stale_by_law_and_dirty() {
    let (f, d) = planted("stale-law", |_| {});
    std::fs::write(d.join("laws/pricing.law"), format!("{LAW}% edited\n")).unwrap();
    assert_eq!(reasons_of(first_verdict(&f.status(&d))), ["law", "dirty"]);
}

#[test]
fn a_dirty_tracked_file_is_stale_by_dirty_only() {
    let (f, d) = planted("stale-dirty", |_| {});
    std::fs::write(d.join("src/lib.rs"), format!("{LIB}// edited\n")).unwrap();
    assert_eq!(reasons_of(first_verdict(&f.status(&d))), ["dirty"]);
}

#[test]
fn a_record_computed_on_a_dirty_tree_is_never_fresh() {
    let (f, d) = planted("stale-recdirty", |r| r["clean"] = false.into());
    assert_eq!(reasons_of(first_verdict(&f.status(&d))), ["dirty"]);
}

/// D-1 third option: an untracked file under `laws/` or in a verified package is dirty; elsewhere it is not.
fn nested_repo(tag: &str) -> PathBuf {
    let d = repo(tag, LAW);
    std::fs::create_dir_all(d.join("pricing")).unwrap();
    for f in ["Cargo.toml", "src"] {
        std::fs::rename(d.join(f), d.join("pricing").join(f)).unwrap();
    }
    git(&d, &["add", "-A"]);
    d
}

fn planted_nested(tag: &str) -> (Fx, PathBuf) {
    let f = fx(tag);
    let d = nested_repo(tag);
    compile(&d, false).expect("compiles");
    commit(&d);
    let rec = record_json(
        &d,
        &head(&d),
        true,
        &SHA_LAW(LAW),
        &SHA_LAW(&read_to(&d, "laws/pricing.spec")),
    );
    f.plant(&d, "pricing", &rec);
    (f, d)
}

#[test]
fn untracked_file_outside_tested_crates_is_not_dirty() {
    let (f, d) = planted_nested("untracked-out");
    std::fs::create_dir_all(d.join("brand-inbox")).unwrap();
    std::fs::write(d.join("brand-inbox/x.md"), "x").unwrap();
    let out = f.status(&d);
    assert_eq!(get(first_verdict(&out), "stale"), &Value::Bool(false));
    assert_eq!(
        get(get(only_domain(&out), "revision"), "clean"),
        &Value::Bool(true)
    );
}

#[test]
fn untracked_file_under_laws_is_dirty() {
    let (f, d) = planted_nested("untracked-laws");
    std::fs::write(d.join("laws/notes.md"), "x").unwrap();
    assert_eq!(reasons_of(first_verdict(&f.status(&d))), ["dirty"]);
}

#[test]
fn untracked_file_in_a_verified_package_is_dirty() {
    let (f, d) = planted_nested("untracked-pkg");
    std::fs::write(d.join("pricing/src/extra.rs"), "x").unwrap();
    assert_eq!(reasons_of(first_verdict(&f.status(&d))), ["dirty"]);
}

#[test]
fn record_missing_revision_field_not_shown() {
    let (f, d) = planted("rec-norev", |r| {
        r.as_object_mut().unwrap().remove("head");
    });
    assert!(items(get(only_domain(&f.status(&d)), "verdicts")).is_empty());
}

#[test]
fn leftover_law_verdicts_json_ignored() {
    let f = fx("leftover");
    let d = repo("leftover", LAW);
    compile(&d, false).expect("compiles");
    commit(&d);
    let file = f.dir.join("law-verdicts.json");
    let body = format!(
        r#"{{"{}": {{"head": "h", "at": 1700000000, "verdicts": [{{"id": "REF-01", "verdict": "PASS", "detail": "x"}}]}}}}"#,
        d.display()
    );
    std::fs::write(&file, &body).unwrap();
    let before = std::fs::metadata(&file).unwrap().modified().unwrap();
    assert!(items(get(only_domain(&f.status(&d)), "verdicts")).is_empty());
    assert_eq!(std::fs::read_to_string(&file).unwrap(), body);
    assert_eq!(
        std::fs::metadata(&file).unwrap().modified().unwrap(),
        before
    );
}

#[test]
fn a_verdict_row_carries_the_four_words() {
    let (f, d) = planted("words", |_| {});
    let out = f.status(&d);
    let w = get(first_verdict(&out), "words");
    assert_eq!(text(get(w, "test_passed")), "passed");
    assert_eq!(text(get(get(w, "rule_exercised"), "state")), "met");
    assert_eq!(
        text(get(get(w, "rule_exercised"), "text")),
        "14 distinct cases reported by tests, minimum 10"
    );
    assert_eq!(text(get(w, "proof")), "none");
}

// RG-209-6, -8, -13, -35, T-18: `law.verify` (nested cargo runs).

#[test]
fn verify_writes_record_before_refusal() {
    let f = fx("rec-before");
    let d = committed_rt("rec-before", IDLE);
    let e = f.verify(&d).expect_err("vacuous blocks");
    assert_eq!(e.id(), "law_verify_failed");
    let out = f.status(&d);
    let v = first_verdict(&out);
    assert_eq!(
        (text(get(v, "verdict")), text(get(v, "detail"))),
        (
            "VACUOUS",
            "0 of 10; example 0 never read; example 1 never read"
        )
    );
    assert_eq!(text(get(v, "head")), head(&d));
    assert_eq!(get(v, "clean"), &Value::Bool(true));
    assert_eq!(get(v, "stale"), &Value::Bool(false));
}

// RG-209-7: the model word is the one computed for the domain, in the refusal's record and in `status`.
#[test]
fn the_model_word_of_a_verdict_is_the_domains_own() {
    let f = fx("model-word");
    let d = committed_rt("model-word", GOOD);
    let run = f.verify(&d).expect("passes");
    let out = f.status(&d);
    for row in [&items(get(&run, "rows"))[0], first_verdict(&out)] {
        let m = get(get(row, "words"), "model_checked");
        assert_eq!(
            (text(get(m, "state")), text(get(m, "reason"))),
            ("not_explored", "no_state_rules")
        );
    }
}

// RG-209-5, RG-209-7: a rule under its minimum only because an example was not read names that example once stored.
#[test]
fn a_stored_verdict_keeps_the_examples_never_read() {
    let f = fx("unread");
    let one = GOOD.replace(
        "examples(\"REF-01\")",
        "examples(\"REF-01\").into_iter().take(1)",
    );
    let d = committed_rt("unread", &one);
    let e = f.verify(&d).expect_err("an unread example blocks");
    assert!(
        e.message().contains("REF-01 VACUOUS example 1 never read"),
        "{}",
        e.message()
    );
    let out = f.status(&d);
    let x = get(get(first_verdict(&out), "words"), "rule_exercised");
    assert_eq!(text(get(x, "state")), "below_minimum");
    assert_eq!(get(x, "examples_unread"), &Value::List(vec![Value::Int(1)]));
}

#[test]
fn verify_output_has_rows_and_revisions_add_only() {
    let f = fx("rows");
    let d = committed_rt("rows", GOOD);
    let v = f.verify(&d).expect("passes");
    assert!(
        lines(&v)
            .iter()
            .any(|l| l == "REF-01 PASS 10 distinct cases"),
        "{:?}",
        lines(&v)
    );
    let row = &items(get(&v, "rows"))[0];
    assert_eq!(text(get(row, "domain")), "pricing");
    assert_eq!(
        (get(row, "cases"), get(row, "minimum"), get(row, "tests")),
        (&Value::Int(10), &Value::Int(10), &Value::Int(1))
    );
    let rev = &items(get(&v, "revisions"))[0];
    assert_eq!(text(get(rev, "head")), head(&d));
    assert_eq!(text(get(rev, "law_hash")), SHA_LAW(FULL_LAW));
}

#[test]
fn drifted_law_emits_drift_verdict_after_running_the_tests() {
    let f = fx("drift-run");
    let d = committed_rt("drift-run", GOOD);
    std::fs::write(
        d.join("laws/pricing.law"),
        FULL_LAW.replace("> 50%", "> 51%"),
    )
    .unwrap();
    let e = f.verify(&d).expect_err("drift blocks");
    assert_eq!(e.id(), "law_verify_failed");
    assert!(
        e.message()
            .contains("REF-01 DRIFT differs from the .spec; compile again"),
        "{}",
        e.message()
    );
    // the tests ran: the stored words say so
    let w = get(first_verdict(&f.status(&d)), "words").clone();
    assert_eq!(text(get(&w, "test_passed")), "passed");
    assert_eq!(
        text(get(get(&w, "rule_exercised"), "state")),
        "not_measured"
    );
}

#[test]
fn new_rule_absent_from_spec_is_a_blocking_drift_row() {
    let f = fx("new-rule");
    let d = committed_rt("new-rule", GOOD);
    let law = format!(
        "{FULL_LAW}\n\\refusal REF-02 \"No discount above 80\"\n\\when discount > 80%\n\\reject \\with authorization_required\n"
    );
    std::fs::write(d.join("laws/pricing.law"), law).unwrap();
    let lib = read_to(&d, "src/lib.rs")
        + "// CTDD: REF-02\n#[test]\nfn discount_above_80_is_refused() {}\n";
    std::fs::write(d.join("src/lib.rs"), lib).unwrap();
    let e = f.verify(&d).expect_err("a new rule never compiled blocks");
    assert_eq!(e.id(), "law_verify_failed");
    assert!(
        e.message()
            .contains("REF-02 DRIFT rule not in the .spec; compile again"),
        "{}",
        e.message()
    );
}

#[test]
fn ignored_check_is_missing_not_pass() {
    let f = fx("ignored");
    let ignored = GOOD.replace("#[test]", "#[test]\n#[ignore]") + "#[test]\nfn another() {}\n";
    let d = committed_rt("ignored", &ignored);
    let e = f.verify(&d).expect_err("a check that did not run blocks");
    assert!(
        e.message().contains(
            "REF-01 MISSING check rust:pricing::discount_above_half_is_refused did not run"
        ),
        "{}",
        e.message()
    );
}

#[test]
fn failing_store_gives_verdict_not_recorded() {
    let d = committed_rt("store-fail", GOOD);
    let store = SimStore::new(DeviceId::from_u128(1));
    store.unavailable(10_000);
    let clock = SimClock::new(1_700_000_000);
    let target = std::env::var("CARGO_TARGET_DIR")
        .unwrap_or_else(|_| format!("{}/../../target", env!("CARGO_MANIFEST_DIR")));
    let input = obj(&[
        ("repo", Value::Str(d.display().to_string())),
        ("target_dir", Value::Str(target)),
    ]);
    let db = std::env::temp_dir().join(format!("anvil-lawfx-sf-{}.db", std::process::id()));
    let e = exec_on(
        &store,
        &clock,
        "law.verify",
        input,
        &db,
        &std::env::temp_dir(),
    )
    .expect_err("not recorded");
    assert_eq!(e.id(), "verdict_not_recorded");
    assert!(
        e.message().contains("REF-01 PASS 10 distinct cases"),
        "{}",
        e.message()
    );
}

// Phase 8 review: a law whose `\domain` is not its file name escaped the drift check.
#[test]
fn a_law_whose_domain_is_not_its_file_name_blocks_every_action() {
    let f = fx("stem");
    let d = committed_rt("stem", GOOD);
    std::fs::rename(d.join("laws/pricing.law"), d.join("laws/foo.law")).unwrap();
    git(&d, &["add", "-A"]);
    let said = "laws/foo.law:1:9 domain_mismatch";
    for e in [
        compile(&d, false).expect_err("compile"),
        f.verify(&d).expect_err("verify"),
    ] {
        assert_eq!(e.id(), "law_invalid");
        assert!(e.message().contains(said), "{}", e.message());
    }
    let out = f.status(&d);
    let x = diag_of(only_domain(&out), "domain_mismatch");
    assert_eq!(
        (text(get(x, "file")), text(get(x, "source"))),
        ("laws/foo.law", "parse")
    );
}

#[test]
fn a_spec_without_its_law_is_refused() {
    let f = fx("orphan");
    let d = committed_rt("orphan", GOOD);
    std::fs::copy(d.join("laws/pricing.spec"), d.join("laws/old.spec")).unwrap();
    commit(&d);
    let e = f.verify(&d).expect_err("no law");
    assert_eq!(e.id(), "law_check_failed");
    assert!(e.message().contains("laws/old.spec"), "{}", e.message());
}

#[test]
fn a_spec_of_another_domain_than_its_file_is_a_diagnostic_and_blocks() {
    let f = fx("header");
    let d = committed_rt("header", GOOD);
    let spec = read_to(&d, "laws/pricing.spec").replace("\\spec pricing", "\\spec other");
    std::fs::write(d.join("laws/pricing.spec"), spec).unwrap();
    commit(&d);
    let said = "laws/pricing.spec:0:0 domain_mismatch";
    for e in [
        compile(&d, true).expect_err("check"),
        f.verify(&d).expect_err("verify"),
    ] {
        assert_eq!(e.id(), "law_check_failed");
        assert!(e.message().contains(said), "{}", e.message());
    }
    let out = f.status(&d);
    let x = diag_of(only_domain(&out), "domain_mismatch");
    assert_eq!(text(get(x, "file")), "laws/pricing.spec");
}

// Phase 8 review: the drift was read before the wait, the revision after it.
#[test]
fn a_law_edited_while_verify_waits_is_read_after_the_wait() {
    let d = committed_rt("waits", GOOD);
    let held = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let at = d.clone();
    let run = std::thread::spawn(move || verify(&at).map_err(|e| e.message().to_string()));
    std::thread::sleep(std::time::Duration::from_millis(1500));
    std::fs::write(
        d.join("laws/pricing.law"),
        FULL_LAW.replace("> 50%", "> 51%"),
    )
    .unwrap();
    commit(&d);
    drop(held);
    let said = run.join().unwrap().expect_err("the law drifted");
    assert!(said.contains("REF-01 DRIFT"), "{said}");
}

// Phase 8 review: a check, an example or a minimum the committed `.spec` does not carry.
#[test]
fn a_tagged_test_the_spec_does_not_list_is_drift() {
    let f = fx("newcheck");
    let d = committed_rt("newcheck", GOOD);
    let lib = read_to(&d, "src/lib.rs")
        + "// CTDD: REF-01\n#[test]\nfn a_second_check_fails() { panic!() }\n";
    std::fs::write(d.join("src/lib.rs"), lib).unwrap();
    commit(&d);
    let e = f.verify(&d).expect_err("the spec is out of date");
    assert!(e.message().contains("REF-01 DRIFT"), "{}", e.message());
    assert!(compile(&d, true).is_err());
    compile(&d, false).expect("compiles");
    let e = f.verify(&d).expect_err("the new check fails");
    assert!(e.message().contains("REF-01 FAIL"), "{}", e.message());
}

#[test]
fn an_edited_minimum_or_a_deleted_example_in_the_spec_is_drift() {
    let edits: [fn(&str) -> String; 2] = [
        |s| s.replace("\\min_activations 10", "\\min_activations 0"),
        |s| {
            let i = s.find("\\example").expect("an example");
            let end = i + s[i..].find('\n').unwrap() + 1;
            format!("{}{}", &s[..i], &s[end..])
        },
    ];
    for (n, edit) in edits.iter().enumerate() {
        let tag = format!("specedit{n}");
        let f = fx(&tag);
        let d = committed_rt(&tag, GOOD);
        let old = read_to(&d, "laws/pricing.spec");
        let new = edit(&old);
        assert_ne!(old, new);
        std::fs::write(d.join("laws/pricing.spec"), new).unwrap();
        commit(&d);
        let e = f.verify(&d).expect_err("the spec was edited by hand");
        assert!(e.message().contains("REF-01 DRIFT"), "{}", e.message());
        let out = f.status(&d);
        assert_eq!(
            text(get(diag_of(only_domain(&out), "spec_drift"), "source")),
            "trace"
        );
    }
}

#[test]
fn a_spec_that_cannot_be_read_is_a_diagnostic_and_fails_the_check() {
    for (tag, bytes) in [
        ("badspec", &b"<<<<<<< HEAD\n"[..]),
        ("binspec", &[0xff, 0xfe, 0x00][..]),
    ] {
        let d = repo(tag, LAW);
        compile(&d, false).expect("compiles");
        std::fs::write(d.join("laws/pricing.spec"), bytes).unwrap();
        let e = compile(&d, true).expect_err("not a spec");
        assert!(
            e.message().contains("laws/pricing.spec:"),
            "{}",
            e.message()
        );
        let out = status(&d);
        let found = items(get(only_domain(&out), "diagnostics"))
            .iter()
            .any(|x| {
                text(get(x, "file")) == "laws/pricing.spec" && text(get(x, "severity")) == "error"
            });
        assert!(found, "{out:?}");
        // a compile writes it again
        compile(&d, false).expect("compiles");
        compile(&d, true).expect("clean");
    }
}

#[test]
fn a_changed_cargo_lock_makes_a_verdict_stale() {
    let f = fx("lock");
    let d = committed_rt("lock", GOOD);
    f.verify(&d).expect("passes");
    assert_eq!(
        get(first_verdict(&f.status(&d)), "stale"),
        &Value::Bool(false)
    );
    let lock = read_to(&d, "Cargo.lock") + "\n# edited\n";
    std::fs::write(d.join("Cargo.lock"), lock).unwrap();
    assert_eq!(reasons_of(first_verdict(&f.status(&d))), ["dirty"]);
}

#[test]
fn hits_left_by_a_killed_run_are_not_counted() {
    let target = std::env::var("CARGO_TARGET_DIR")
        .unwrap_or_else(|_| format!("{}/../../target", env!("CARGO_MANIFEST_DIR")));
    let left: Vec<PathBuf> = (0..8)
        .map(|n| {
            Path::new(&target)
                .join("law-hits")
                .join(format!("{}-{n}", std::process::id()))
        })
        .collect();
    let hits: String = (0..10).map(|i| format!("hit\tREF-01\tk{i}\n")).collect();
    // under the lock, as a run of a neighbour in this process may use one of these names
    let held = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    for d in &left {
        std::fs::create_dir_all(d).unwrap();
        std::fs::write(d.join("hits.tsv"), &hits).unwrap();
    }
    drop(held);
    let d = committed_rt("lefthits", IDLE);
    let ended = verify(&d);
    let held = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    for d in &left {
        let _ = std::fs::remove_dir_all(d);
    }
    drop(held);
    let e = ended.expect_err("vacuous");
    assert!(
        e.message().contains("REF-01 VACUOUS 0 of 10"),
        "{}",
        e.message()
    );
}

/// A compiled repository without dependency, whose own `target/` is ignored.
fn plain_repo(tag: &str) -> PathBuf {
    let d = repo(tag, LAW);
    std::fs::write(d.join(".gitignore"), "/target\n").unwrap();
    settle_lock(&d);
    compile(&d, false).expect("compiles");
    d
}

fn verify_in(d: &Path, target: &Path) -> Result<Value, ActionError> {
    let target = Value::Str(target.display().to_string());
    let input = Value::Object([("target_dir".to_string(), target)].into_iter().collect());
    run("law.verify", &input, d, Path::new(""))
}

/// Replaces `to` by a file dated before any build, as `cp -p` does.
fn put_old(to: &Path, text: &str) {
    std::fs::write(to, text).unwrap();
    let old = std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_700_000_000);
    let f = std::fs::File::options().write(true).open(to).unwrap();
    f.set_modified(old).unwrap();
}

// docs/decisions/verify-stale-build.md: the same broken file, committed, once with today's date and once with an old one
#[test]
fn a_source_replaced_by_an_older_file_is_built_again() {
    let f = fx("old-file");
    let test = GOOD.replace(
        "    for i in 0..10 {",
        "    assert_eq!(limit(), 50);\n    for i in 0..10 {",
    );
    let code = |limit| format!("{HEAD}pub fn limit() -> u8 {{ {limit} }}\n{test}");
    let d = rt_repo(
        "old-file",
        &format!("pub fn limit() -> u8 {{ 50 }}\n{test}"),
    );
    std::fs::write(d.join(".gitignore"), "/target\n").unwrap();
    let lib = d.join("src/lib.rs");
    let recorded = || {
        commit(&d);
        // relative: an absolute path through a link is taken for a folder outside
        let input = obj(&[
            ("repo", Value::Str(d.display().to_string())),
            ("target_dir", Value::Str("target".into())),
        ]);
        let _ = f.exec("law.verify", input);
        let out = f.status(&d);
        let v = first_verdict(&out);
        assert_eq!(text(get(v, "head")), head(&d), "the verdict of this commit");
        format!("{} stale={:?}", text(get(v, "verdict")), get(v, "stale"))
    };
    let right = recorded();
    std::fs::write(&lib, code(51)).unwrap();
    let broken_today = recorded();
    std::fs::write(&lib, code(50)).unwrap();
    let right_again = recorded();
    put_old(&lib, &code(51));
    let broken_old = recorded();
    println!(
        "right code: {right}\nbroken, today's date: {broken_today}\nright again: {right_again}\nbroken, old date: {broken_old}"
    );
    let (pass, fail) = ("PASS stale=Bool(false)", "FAIL stale=Bool(false)");
    assert_eq!([&*right, &*broken_today, &*right_again], [pass, fail, pass]);
    assert_eq!(broken_old, fail, "the old program ran");
}

/// The verdict of the only rule: an answer, or the refusal a FAIL comes back as.
fn verdict_in(d: &Path, target: &Path) -> String {
    match verify_in(d, target) {
        Ok(v) => lines(&v)[0].clone(),
        Err(e) => {
            assert_eq!(e.id(), "law_verify_failed", "{}", e.message());
            e.message().to_string()
        }
    }
}

/// Dates every file under `dir` an hour ahead: a build newer than any source.
fn date_ahead(dir: &Path) {
    let ahead = std::time::SystemTime::now() + std::time::Duration::from_secs(3600);
    for e in std::fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() {
            date_ahead(&p);
        } else {
            let f = std::fs::File::open(&p).unwrap();
            f.set_modified(ahead).unwrap();
        }
    }
}

// docs/decisions/verify-stale-build.md: two checkouts give the same artefact name to the same crate
#[cfg(unix)]
#[test]
fn a_build_of_another_checkout_in_a_folder_outside_is_not_taken() {
    let code = |limit| {
        let test = LIB.replace("refused() {}", "refused() { assert_eq!(limit(), 50); }");
        format!("pub fn limit() -> u8 {{ {limit} }}\n{test}")
    };
    let (broken, right) = (plain_repo("shared-a"), plain_repo("shared-b"));
    std::fs::write(broken.join("src/lib.rs"), code(51)).unwrap();
    std::fs::write(right.join("src/lib.rs"), code(50)).unwrap();
    let target = std::env::temp_dir().join(format!("anvil-law-shared-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&target);
    let first = |d| verdict_in(d, &target);
    let other = first(&right);
    assert!(!other.contains("FAIL"), "{other}");
    date_ahead(&target);
    let ours = first(&broken);
    assert!(
        ours.contains("FAIL"),
        "the other checkout's program ran: {ours}"
    );
    // the same folder behind a link inside the checkout
    std::fs::remove_dir_all(broken.join("target")).ok();
    std::os::unix::fs::symlink(&target, broken.join("target")).unwrap();
    std::fs::write(broken.join(".gitignore"), "target\n").unwrap();
    let _ = first(&right);
    date_ahead(&target);
    let linked = verdict_in(&broken, Path::new("target"));
    assert!(linked.contains("FAIL"), "through a link: {linked}");
}

// the build folder is listed by git here: it is not a source
#[test]
fn a_build_folder_git_does_not_ignore_is_left_out() {
    let code = |limit| {
        let test = LIB.replace("refused() {}", "refused() { assert_eq!(limit(), 50); }");
        format!("pub fn limit() -> u8 {{ {limit} }}\n{test}")
    };
    let d = repo("not-ignored", LAW);
    std::fs::write(d.join("src/lib.rs"), code(50)).unwrap();
    settle_lock(&d);
    compile(&d, false).expect("compiles");
    let first = || verdict_in(&d, Path::new("target"));
    // the first build changes the tree by creating the folder
    let _ = verify_in(&d, Path::new("target"));
    let right = first();
    assert!(!right.contains("FAIL"), "{right}");
    put_old(&d.join("src/lib.rs"), &code(51));
    let broken = first();
    assert!(broken.contains("FAIL"), "the old program ran: {broken}");
}

#[test]
fn a_malformed_hit_line_is_located_even_when_the_run_is_refused() {
    let bad = "    { use std::io::Write; let p = std::path::Path::new(&std::env::var(\"LAW_HITS_DIR\").unwrap()).join(\"hits.tsv\"); writeln!(std::fs::OpenOptions::new().create(true).append(true).open(p).unwrap(), \"hit\\tREF-01\").unwrap(); }\n";
    let said = "target/law-hits/hits.tsv:1:1 record_malformed";
    let at = "fn discount_above_half_is_refused() {\n";
    let d = committed_rt("malformed-ok", &GOOD.replace(at, &format!("{at}{bad}")));
    let out = verify(&d).expect("passes");
    assert!(
        items(get(&out, "diagnostics"))
            .iter()
            .any(|x| text(x).contains(said)),
        "{out:?}"
    );
    let d = committed_rt("malformed-no", &IDLE.replace(at, &format!("{at}{bad}")));
    let e = verify(&d).expect_err("vacuous");
    assert!(e.message().contains(said), "{}", e.message());
}

// RG-209-8: what `law.verify` writes, read back from the store.
#[test]
fn the_stored_record_names_its_time_and_its_commands() {
    let f = fx("rec-fields");
    let d = committed_rt("rec-fields", GOOD);
    f.verify(&d).expect("passes");
    let all = block_on(f.store.records("law", VERDICT_CATEGORY))
        .unwrap()
        .unwrap();
    assert_eq!(all.len(), 1);
    let json = all[0]
        .1
        .text(VERDICT_FIELD)
        .expect("the record")
        .to_string();
    let r: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(r["at"], 1_700_000); // seconds; the clock is in ms
    assert_eq!(r["action"], "law.verify");
    assert_eq!(
        r["commands"],
        serde_json::json!([LIST, format!("{EXACT} discount_above_half_is_refused")])
    );
}

// Phase 8 review: `cargo test` names a test by its module path, the code index by its file.
#[test]
fn a_check_in_a_path_module_is_matched_to_its_outcome() {
    let f = fx("pathmod");
    let d = committed_rt(
        "pathmod",
        "#[cfg(test)]\n#[path = \"w/a_tests.rs\"]\nmod a;\n",
    );
    std::fs::create_dir_all(d.join("src/w")).unwrap();
    std::fs::write(d.join("src/w/a_tests.rs"), GOOD).unwrap();
    git(&d, &["add", "-A"]);
    compile(&d, false).expect("compiles");
    commit(&d);
    let spec = read_to(&d, "laws/pricing.spec");
    assert!(
        spec.contains("rust:pricing::w::a_tests::discount_above_half_is_refused"),
        "{spec}"
    );
    let out = f.verify(&d).expect("passes");
    assert_eq!(lines(&out), ["REF-01 PASS 10 distinct cases"]);
}

#[test]
fn align_renames_only_when_one_test_can_be_meant() {
    let ran = |ids: &[&str]| -> Vec<Outcome> {
        ids.iter()
            .map(|t| Outcome {
                test: t.to_string(),
                passed: true,
            })
            .collect()
    };
    let names = |got: Vec<Outcome>| -> Vec<String> { got.into_iter().map(|o| o.test).collect() };
    let index = |ids: &'static [&'static str]| {
        move |_: &str| ids.iter().map(|s| s.to_string()).collect::<Vec<_>>()
    };
    let checks = ["rust:x::w::a_tests::t".to_string()];
    let mounted = |c: &str| mounted_name(c, "src/w/a_tests.rs", "a");
    let one = index(&["rust:x::w::a_tests::t"]);
    let go = |ids: &[&str], skipped: &[&str], names_of: &dyn Fn(&str) -> Vec<String>| {
        let skipped: Vec<String> = skipped.iter().map(|s| s.to_string()).collect();
        names(align(ran(ids), &skipped, &checks, names_of, &mounted))
    };
    // one unknown outcome in the module the file is mounted as, one index id left: the same test
    assert_eq!(go(&["rust:x::a::t"], &[], &one), checks);
    assert_eq!(go(&["rust:x::deep::a::t"], &[], &one), checks);
    // same name in another module (a test made by a macro is unknown to the index too)
    assert_eq!(go(&["rust:x::props::t"], &[], &one), ["rust:x::props::t"]);
    assert_eq!(go(&["rust:x::ba::t"], &[], &one), ["rust:x::ba::t"]);
    // cargo named a second candidate and did not run it: it may be the check
    assert_eq!(
        go(&["rust:x::p::a::t"], &["rust:x::a::t"], &one),
        ["rust:x::p::a::t"]
    );
    // another test the index knows under its own id did run: the check did not
    let two = index(&["rust:x::w::a_tests::t", "rust:x::b::a::t"]);
    assert_eq!(go(&["rust:x::b::a::t"], &[], &two), ["rust:x::b::a::t"]);
    // two index ids left for one outcome: nobody knows which ran
    let left = index(&["rust:x::w::a_tests::t", "rust:x::v::a_tests::t"]);
    assert_eq!(go(&["rust:x::a::t"], &[], &left), ["rust:x::a::t"]);
    // two unknown outcomes for one index id
    assert_eq!(
        go(&["rust:x::a::t", "rust:x::b::a::t"], &[], &one),
        ["rust:x::a::t", "rust:x::b::a::t"]
    );
    // another crate, another name
    assert_eq!(
        go(&["rust:y::a::t", "rust:x::a::u"], &[], &one),
        ["rust:y::a::t", "rust:x::a::u"]
    );
    // a check outside any `#[path]` module is never matched by name
    let none = align(ran(&["rust:x::a::t"]), &[], &checks, &one, &|_| None);
    assert_eq!(names(none), ["rust:x::a::t"]);
}

#[test]
fn ignored_tests_are_named_apart_from_the_outcomes() {
    let out = "\
     Running unittests src/lib.rs (target/debug/deps/x-1)\n\nrunning 3 tests\ntest a::t ... ok\ntest a::u ... ignored\ntest a::v ... ignored, slow\n";
    assert_eq!(ignored("x", out), ["rust:x::a::u", "rust:x::a::v"]);
    assert_eq!(outcomes("x", out).len(), 1);
}

#[test]
fn a_file_mounted_twice_has_no_module_name() {
    let d = repo("mounts", LAW);
    std::fs::write(
        d.join("src/a.rs"),
        "#[cfg(test)]\n#[path = \"a_tests.rs\"]\n#[allow(dead_code)]\npub(super) mod tests;\n#[path = \"../up.rs\"]\nmod up;\n#[path = \"b.rs\"]\nmod b;\n",
    )
    .unwrap();
    std::fs::write(d.join("src/c.rs"), "#[path = \"b.rs\"]\nmod other;\n").unwrap();
    git(&d, &["add", "-A"]);
    let names = ["src/a.rs", "src/c.rs"].map(String::from);
    let want = [
        ("src/a_tests.rs", Some("tests")),
        ("src/b.rs", None),
        ("up.rs", Some("up")),
    ];
    let got = mounts(&d, &names);
    let got: Vec<(&str, Option<&str>)> = got
        .iter()
        .map(|(k, v)| (k.as_str(), v.as_deref()))
        .collect();
    assert_eq!(got, want);
}

// Phase 8 review, second pass: git does not list an ignored law, so nothing compared it with its spec.
#[test]
fn a_spec_whose_law_git_ignores_is_refused() {
    let f = fx("gitignored");
    let d = committed_rt("gitignored", GOOD);
    git(&d, &["rm", "-q", "--cached", "laws/pricing.law"]);
    std::fs::write(d.join(".gitignore"), "laws/pricing.law\n").unwrap();
    let lib = read_to(&d, "src/lib.rs").replace("// CTDD: REF-01\n", "");
    std::fs::write(d.join("src/lib.rs"), lib).unwrap();
    commit(&d);
    let e = f.verify(&d).expect_err("the law is not read");
    assert_eq!(e.id(), "law_check_failed");
    assert!(e.message().contains("laws/pricing.spec"), "{}", e.message());
}

#[test]
fn revision_moved_between_reads_writes_no_record() {
    let f = fx("moved");
    // the test itself edits the law while `law.verify` runs it
    let mover = GOOD.replace(
        "    for i in 0..10 {",
        "    std::fs::OpenOptions::new().append(true).open(concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/laws/pricing.law\")).unwrap().write_all(b\"% moved\\n\").unwrap();\n    for i in 0..10 {",
    );
    let mover = format!("use std::io::Write;\n{mover}");
    let d = committed_rt("moved", &mover);
    let e = f.verify(&d).expect_err("the revision moved");
    assert_eq!(e.id(), "revision_moved");
    assert!(items(get(only_domain(&f.status(&d)), "verdicts")).is_empty());
}

fn rigor_repo(tag: &str, from: &str, to: &str) -> PathBuf {
    let d = committed_rt(tag, GOOD);
    let compiled = FULL_LAW.replace("\\rigor Full", &format!("\\rigor {from}"));
    std::fs::write(d.join("laws/pricing.law"), compiled).unwrap();
    compile(&d, false).expect("compiles at the first rigor");
    commit(&d);
    std::fs::write(
        d.join("laws/pricing.law"),
        FULL_LAW.replace("\\rigor Full", &format!("\\rigor {to}")),
    )
    .unwrap();
    d
}

#[test]
fn rigor_lowered_in_the_law_blocks_verify_as_drift() {
    let f = fx("rigor-down");
    let d = rigor_repo("rigor-down", "Full", "Std");
    let e = f.verify(&d).expect_err("a lowered rigor is drift");
    assert_eq!(e.id(), "law_verify_failed");
    assert!(e.message().contains("REF-01 DRIFT"), "{}", e.message());
}

#[test]
fn rigor_raised_in_the_law_blocks_verify_as_drift() {
    let f = fx("rigor-up");
    let d = rigor_repo("rigor-up", "Std", "Full");
    let e = f.verify(&d).expect_err("a raised rigor is drift");
    assert_eq!(e.id(), "law_verify_failed");
    assert!(e.message().contains("REF-01 DRIFT"), "{}", e.message());
}

// RG-209-14..18, -20..23: law.status v2.

fn diag_of<'a>(dom: &'a Value, code: &str) -> &'a Value {
    items(get(dom, "diagnostics"))
        .iter()
        .find(|d| text(get(d, "code")) == code)
        .unwrap_or_else(|| panic!("no {code} in {dom:?}"))
}

#[test]
fn status_domain_v2_fields() {
    let f = fx("v2");
    let d = repo("v2", LAW);
    compile(&d, false).expect("compiles");
    commit(&d);
    let out = f.status(&d);
    let dom = only_domain(&out);
    assert_eq!(text(get(dom, "file")), "laws/pricing.law");
    assert_eq!(text(get(dom, "law_hash")), SHA_LAW(LAW));
    assert_eq!(
        text(get(dom, "spec_hash")),
        SHA_LAW(&read_to(&d, "laws/pricing.spec"))
    );
    let rev = get(dom, "revision");
    assert_eq!(
        (text(get(rev, "head")), get(rev, "clean")),
        (head(&d).as_str(), &Value::Bool(true))
    );
    // exactly one of explored and not_explored
    let Value::Object(o) = dom else { panic!() };
    assert!(
        o.contains_key("not_explored") ^ o.contains_key("explored"),
        "{o:?}"
    );
    assert_eq!(text(get(dom, "not_explored")), "no_state_rules");
    let rules = items(get(dom, "rules"));
    assert_eq!(rules.len(), 1);
    assert_eq!(text(get(&rules[0], "id")), "REF-01");
    assert_eq!(text(get(&rules[0], "hash")).len(), 64);
}

#[test]
fn status_edit_of_the_law_moves_law_hash_not_spec_hash() {
    let f = fx("v2-edit");
    let d = repo("v2-edit", LAW);
    compile(&d, false).expect("compiles");
    commit(&d);
    let before = f.status(&d);
    std::fs::write(d.join("laws/pricing.law"), format!("{LAW}% edit\n")).unwrap();
    let after = f.status(&d);
    let (b, a) = (only_domain(&before), only_domain(&after));
    assert_ne!(text(get(b, "law_hash")), text(get(a, "law_hash")));
    assert_eq!(text(get(b, "spec_hash")), text(get(a, "spec_hash")));
}

#[test]
fn status_no_spec_gives_empty_spec_and_spec_hash() {
    let f = fx("v2-nospec");
    let d = repo("v2-nospec", LAW);
    let out = f.status(&d);
    let dom = only_domain(&out);
    assert_eq!(
        (text(get(dom, "spec")), text(get(dom, "spec_hash"))),
        ("", "")
    );
}

#[test]
fn status_rule_facts_name_an_unresolved_term_as_missing() {
    let f = fx("v2-missing");
    let d = repo("v2-missing", &LAW.replace("discount", "nonexistent"));
    let out = f.status(&d);
    let rules = items(get(only_domain(&out), "rules"));
    let r = items(get(&rules[0], "resolves"))
        .iter()
        .find(|x| text(get(x, "term")) == "nonexistent")
        .expect("the term");
    assert_eq!(
        (text(get(r, "status")), items(get(r, "ids")).len()),
        ("missing", 0)
    );
}

#[test]
fn status_diagnostic_carries_file_severity_source_and_an_inclusive_end() {
    let f = fx("v2-diag");
    let d = repo("v2-diag", "\\domain pricing\n\n\\foo bar\n");
    let out = f.status(&d);
    let diag = diag_of(only_domain(&out), "unknown_keyword");
    assert_eq!(text(get(diag, "file")), "laws/pricing.law");
    assert_eq!(
        (text(get(diag, "severity")), text(get(diag, "source"))),
        ("error", "parse")
    );
    let r = get(diag, "range");
    assert_eq!(get(get(r, "start"), "line"), &Value::Int(3));
    assert_eq!(get(get(r, "end"), "col"), &Value::Int(1));
    assert_eq!(get(diag, "line"), &Value::Int(3));
}

#[test]
fn status_every_source_has_a_file_and_the_legacy_kind_is_unchanged() {
    let f = fx("v2-sources");
    let d = repo("v2-sources", LAW);
    std::fs::remove_file(d.join("laws/pricing.law")).unwrap();
    let laws = [
        ("parse", "\\domain parse\n\n\\foo bar\n"),
        (
            "sortd",
            "\\domain sortd\n\n\\refusal REF-11 \"a\"\n\\when d > 50%\n\\reject \\with x\n\n\\refusal REF-12 \"b\"\n\\when d > 2h\n\\reject \\with x\n",
        ),
        (
            "model",
            "\\domain model\n\\transition TR-21 \"t\"\n\\allow s A \\becomes B\n",
        ),
        (
            "res",
            "\\domain res\n\n\\refusal REF-31 \"r\"\n\\when nonexistent_thing > 1\n\\reject \\with x\n",
        ),
    ];
    for (name, src) in laws {
        std::fs::write(d.join(format!("laws/{name}.law")), src).unwrap();
    }
    git(&d, &["add", "-A"]);
    let out = f.status(&d);
    let mut seen: Vec<(String, String)> = Vec::new();
    for dom in items(get(&out, "domains")) {
        for diag in items(get(dom, "diagnostics")) {
            assert_eq!(text(get(diag, "file")), text(get(dom, "file")), "{diag:?}");
            seen.push((
                text(get(diag, "source")).into(),
                text(get(diag, "kind")).into(),
            ));
        }
    }
    for want in [
        ("parse", "syntax"),
        ("sort", "sort"),
        ("model", "model_check"),
        ("resolve", "resolve"),
        ("trace", "resolve"),
    ] {
        assert!(
            seen.iter().any(|s| (s.0.as_str(), s.1.as_str()) == want),
            "{want:?} in {seen:?}"
        );
    }
}

#[test]
fn status_whole_file_finding_has_no_range_and_reads_0_0() {
    let f = fx("v2-null");
    let d = repo(
        "v2-null",
        "\\domain pricing\n\\transition TR-21 \"t\"\n\\allow s A \\becomes B\n",
    );
    let out = f.status(&d);
    let diag = diag_of(only_domain(&out), "not_explored");
    let Value::Object(o) = diag else { panic!() };
    assert!(!o.contains_key("range"), "{o:?}");
    assert_eq!(
        (get(diag, "line"), get(diag, "col")),
        (&Value::Int(0), &Value::Int(0))
    );
    assert_eq!(text(get(diag, "source")), "model");
}

// RG-209-24..30: law.check.

fn check_input(domain: &str, text: &str, worktree: Option<&Path>) -> Value {
    let mut kv = vec![
        ("domain", Value::Str(domain.into())),
        ("text", Value::Str(text.into())),
    ];
    if let Some(w) = worktree {
        kv.push(("worktree", Value::Str(w.display().to_string())));
    }
    obj(&kv)
}

fn checked(tag: &str) -> (Fx, PathBuf) {
    let d = repo(tag, LAW);
    compile(&d, false).expect("compiles");
    commit(&d);
    (fx(tag), d)
}

#[test]
fn check_descriptor_is_not_pilot_only_not_mutating() {
    let a = Module::<anvil_sqlite::SqliteStore>::actions(&Law);
    let c = a.iter().find(|x| x.name == "law.check").expect("law.check");
    assert_eq!((c.pilot_only, c.mutating), (false, false));
}

#[test]
fn check_unknown_domain() {
    let (f, d) = checked("chk-domain");
    for bad in ["nope", "../x", ""] {
        let e = f
            .exec_in(&d, "law.check", check_input(bad, LAW, None))
            .expect_err(bad);
        assert_eq!(e.id(), "domain_unknown", "{bad:?}");
    }
}

#[test]
fn check_unknown_worktree_is_refused_before_the_domain() {
    let (f, d) = checked("chk-wt");
    let outside = std::env::temp_dir();
    for bad in [outside.as_path(), Path::new(""), Path::new("../x")] {
        let e = f
            .exec_in(&d, "law.check", check_input("nope", LAW, Some(bad)))
            .expect_err("refused");
        assert_eq!(e.id(), "worktree_unknown", "{bad:?}");
    }
}

// RG-209-24, P-2 of ST-205: `repo` names the repository, whatever the server's folder.
#[test]
fn check_repo_picks_the_repository_and_its_worktrees() {
    let (f, here) = checked("chk-repo-here");
    let (_, there) = checked("chk-repo-there");
    git(&here, &["rm", "-q", "laws/pricing.law"]);
    commit(&here);
    let ask = |repo: &str, worktree: Option<&Path>| {
        let Value::Object(mut o) = check_input("pricing", LAW, worktree) else {
            panic!()
        };
        o.insert("repo".into(), Value::Str(repo.into()));
        let input = Value::Object(o);
        let all = Module::<anvil_sqlite::SqliteStore>::actions(&Law);
        let c = all.iter().find(|x| x.name == "law.check").unwrap();
        assert_eq!(anvil_core::conforms(&c.input, &input), Ok(()));
        f.exec_in(&here, "law.check", input)
    };
    let there_s = there.display().to_string();
    assert_eq!(
        ask(&here.display().to_string(), None).unwrap_err().id(),
        "domain_unknown"
    );
    let out = ask(&there_s, None).expect("the other repository");
    assert_eq!(text(get(&out, "file")), "laws/pricing.law");
    ask(&there_s, Some(&there)).expect("its own checkout");
    let e = ask(&there_s, Some(&here)).expect_err("a folder of another repository");
    assert_eq!(e.id(), "worktree_unknown");
    let none = std::env::temp_dir().join("anvil-no-such-repository");
    let e = ask(&none.display().to_string(), None).expect_err("no repository");
    assert_eq!(e.id(), "repository_unreadable");
}

#[test]
fn check_domain_mismatch_is_one_parse_error_and_the_facts_come_back() {
    let (f, d) = checked("chk-mismatch");
    let draft = LAW.replace("\\domain pricing", "\\domain other");
    let out = f
        .exec_in(&d, "law.check", check_input("pricing", &draft, None))
        .expect("an answer");
    let diags = items(get(&out, "diagnostics"));
    let m: Vec<_> = diags
        .iter()
        .filter(|x| text(get(x, "code")) == "domain_mismatch")
        .collect();
    assert_eq!(m.len(), 1, "{diags:?}");
    assert_eq!(text(get(m[0], "source")), "parse");
    assert_eq!(items(get(&out, "rules")).len(), 1);
}

#[test]
fn check_empty_text_is_an_answer_with_a_syntax_error_at_1_1() {
    let (f, d) = checked("chk-empty");
    let out = f
        .exec_in(&d, "law.check", check_input("pricing", "", None))
        .expect("an answer");
    let diag = &items(get(&out, "diagnostics"))[0];
    assert_eq!(
        (text(get(diag, "code")), get(diag, "line"), get(diag, "col")),
        ("syntax", &Value::Int(1), &Value::Int(1))
    );
    assert!(items(get(&out, "rules")).is_empty());
    assert_eq!(text(get(&out, "spec_hash")), "");
}

#[test]
fn check_twice_gives_identical_results_and_hashes_the_text() {
    let (f, d) = checked("chk-twice");
    let a = f
        .exec_in(&d, "law.check", check_input("pricing", LAW, None))
        .unwrap();
    let b = f
        .exec_in(&d, "law.check", check_input("pricing", LAW, None))
        .unwrap();
    assert_eq!(a, b);
    assert_eq!(text(get(&a, "law_hash")), SHA_LAW(LAW));
    assert_eq!(text(get(&a, "file")), "laws/pricing.law");
}

#[test]
fn check_has_no_evaluation_field() {
    let (f, d) = checked("chk-noeval");
    let out = f
        .exec_in(&d, "law.check", check_input("pricing", LAW, None))
        .unwrap();
    let Value::Object(o) = &out else { panic!() };
    let mut keys: Vec<&str> = o
        .keys()
        .map(String::as_str)
        .filter(|k| !["explored", "not_explored"].contains(k))
        .collect();
    keys.sort();
    assert_eq!(
        keys,
        [
            "diagnostics",
            "domain",
            "file",
            "law_hash",
            "rules",
            "spec_hash"
        ]
    );
    assert!(o.contains_key("explored") ^ o.contains_key("not_explored"));
}

#[test]
fn check_uses_worktree_symbols_not_main() {
    let (f, d) = checked("chk-symbols");
    let wt = d
        .parent()
        .unwrap()
        .join(format!("{}-wt", d.file_name().unwrap().to_str().unwrap()));
    let _ = std::fs::remove_dir_all(&wt);
    git(
        &d,
        &["worktree", "add", "-q", "-b", "b", wt.to_str().unwrap()],
    );
    std::fs::write(
        wt.join("src/lib.rs"),
        LIB.replace("pub discount: u8", "pub discount: u8, pub grace: u8"),
    )
    .unwrap();
    let draft = LAW.replace("discount", "grace");
    let missing = |out: &Value| {
        items(get(out, "diagnostics"))
            .iter()
            .any(|x| text(get(x, "code")) == "missing")
    };
    let on_wt = f
        .exec_in(&d, "law.check", check_input("pricing", &draft, Some(&wt)))
        .unwrap();
    let on_main = f
        .exec_in(&d, "law.check", check_input("pricing", &draft, None))
        .unwrap();
    assert!(!missing(&on_wt), "{on_wt:?}");
    assert!(missing(&on_main), "{on_main:?}");
    // RG-209-27: no `worktree` is the main checkout, even from a linked one.
    let from_wt = f
        .exec_in(&wt, "law.check", check_input("pricing", &draft, None))
        .unwrap();
    assert!(missing(&from_wt), "{from_wt:?}");
    std::fs::remove_file(wt.join("laws/pricing.law")).unwrap();
    let gone = f
        .exec_in(&d, "law.check", check_input("pricing", LAW, Some(&wt)))
        .expect_err("no law file in that worktree");
    assert_eq!(gone.id(), "domain_unknown");
}

/// sha256 and mtime of every file of `root` but `.git/objects` and `target`, plus refs and status.
fn snapshot(root: &Path) -> Vec<String> {
    let mut out = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for e in std::fs::read_dir(&dir).unwrap().flatten() {
            let p = e.path();
            let rel = p.strip_prefix(root).unwrap().display().to_string();
            if rel == ".git/objects" || rel == "target" {
                continue;
            }
            if p.is_dir() {
                stack.push(p);
            } else {
                let m = std::fs::metadata(&p).unwrap().modified().unwrap();
                out.push(format!(
                    "{rel} {} {m:?}",
                    SHA_LAW(&String::from_utf8_lossy(&std::fs::read(&p).unwrap()))
                ));
            }
        }
    }
    out.sort();
    // Without it this very read would refresh `.git/index`.
    out.push(git(root, &["--no-optional-locks", "status", "--porcelain"]));
    out.push(git(root, &["for-each-ref"]));
    out
}

// INV-209-6: a file touched with the same bytes is what makes `git status` rewrite the index.
#[test]
fn status_leaves_the_tree_and_the_index_as_they_are() {
    let (f, d) = checked("st-readonly");
    std::fs::File::options()
        .write(true)
        .open(d.join("src/lib.rs"))
        .unwrap()
        .set_modified(std::time::SystemTime::now() + std::time::Duration::from_secs(60))
        .unwrap();
    let tree = snapshot(&d);
    f.status(&d);
    assert_eq!(snapshot(&d), tree);
}

#[test]
fn check_is_read_only_tree_and_store_byte_identical() {
    let (f, d) = checked("chk-readonly");
    let dump = || {
        format!(
            "{:?}",
            block_on(f.store.writes_since(Position::START))
                .unwrap()
                .unwrap()
        )
    };
    let (tree, store) = (snapshot(&d), dump());
    f.exec_in(
        &d,
        "law.check",
        check_input("pricing", &LAW.replace("> 50%", "> 51%"), None),
    )
    .unwrap();
    assert_eq!(snapshot(&d), tree);
    assert_eq!(dump(), store);
}

// RG-209-8: a verdict row is keyed by law and rule, not by rule id alone.
#[test]
fn two_laws_sharing_a_rule_id_are_each_served_their_own_verdict() {
    let f = fx("two-laws");
    let d = repo("two-laws", LAW);
    let other = LAW.replace("\\domain pricing", "\\domain billing");
    std::fs::write(d.join("laws/billing.law"), other).unwrap();
    commit(&d);
    for (domain, verdict) in [("billing", "FAIL"), ("pricing", "PASS")] {
        let mut rec: serde_json::Value =
            serde_json::from_str(&record_json(&d, &head(&d), true, "l", "s")).unwrap();
        rec["domain"] = domain.into();
        rec["rows"][0]["verdict"] = verdict.into();
        f.plant(&d, domain, &rec.to_string());
    }
    let out = f.status(&d);
    let served: Vec<(&str, &str)> = items(get(&out, "domains"))
        .iter()
        .flat_map(|dom| {
            items(get(dom, "verdicts"))
                .iter()
                .map(|v| (text(get(dom, "domain")), text(get(v, "verdict"))))
        })
        .collect();
    assert_eq!(served, [("billing", "FAIL"), ("pricing", "PASS")]);
}

// RG-209-9: `law.status` reads any repository, so reading it runs no program its config names.
#[test]
fn status_runs_no_program_of_the_repository() {
    let f = fx("hostile");
    let d = repo("hostile", LAW);
    commit(&d);
    let marker = f.dir.join("ran");
    std::fs::write(d.join(".gitattributes"), "*.rs filter=mark\n").unwrap();
    let touch = format!("touch '{}'; cat", marker.display());
    git(&d, &["config", "filter.mark.clean", &touch]);
    git(&d, &["config", "core.fsmonitor", &touch]);
    // the date moves, the content does not: git must run the filter to tell
    let file = std::fs::File::options()
        .write(true)
        .open(d.join("src/lib.rs"))
        .unwrap();
    file.set_modified(std::time::SystemTime::UNIX_EPOCH)
        .unwrap();
    f.status(&d);
    assert!(!marker.exists(), "a program of the repository ran");
}

/// A partial clone whose HEAD tree is missing: git would fetch it, through a program the config names.
#[test]
fn status_fetches_nothing_in_a_partial_clone() {
    let f = fx("partial");
    let d = repo("partial", LAW);
    commit(&d);
    let first = |what: &str| {
        let out = std::process::Command::new("git")
            .args(["rev-parse", what])
            .current_dir(&d)
            .output()
            .unwrap();
        String::from_utf8(out.stdout).unwrap().trim().to_string()
    };
    let (old, tree) = (first("HEAD"), first("HEAD^{tree}"));
    std::fs::write(d.join("src/more.rs"), "").unwrap();
    commit(&d);
    git(&d, &["reset", "-q", "--soft", &old]);
    let marker = f.dir.join("ran");
    let pack = format!("touch '{}'; git-upload-pack", marker.display());
    let url = d.display().to_string();
    for (key, value) in [
        ("core.repositoryFormatVersion", "1"),
        ("extensions.partialClone", "origin"),
        ("remote.origin.promisor", "true"),
        ("remote.origin.url", &url),
        ("remote.origin.uploadpack", &pack),
    ] {
        git(&d, &["config", key, value]);
    }
    let object = d.join(".git/objects").join(&tree[..2]).join(&tree[2..]);
    std::fs::remove_file(object).unwrap();
    let got = f.status(&d);
    assert!(!marker.exists(), "a program of the repository ran");
    let revision = get(only_domain(&got), "revision");
    assert_eq!(text(get(revision, "head")), old);
    assert_eq!(get(revision, "clean"), &Value::Bool(false));
}

// ST-209 G2: `law.compile` writes files
#[test]
fn compile_is_mutating_and_not_pilot_only() {
    let a = Module::<anvil_sqlite::SqliteStore>::actions(&Law);
    let c = a
        .iter()
        .find(|x| x.name == "law.compile")
        .expect("law.compile");
    assert_eq!((c.pilot_only, c.mutating), (false, true));
}

// ST-238, docs/decisions/verify-stale-build.md: what `law.verify` builds, and what it then says.

/// The verdict of a fixture whose limit is 50 (green test, no case recorded: not blocking in Std), and of one whose limit is not.
const GREEN: &str = "REF-01 VACUOUS";
const FAIL: &str = "REF-01 FAIL";

/// A test that reads its limit from the dependency `dep`.
const USES_DEP: &str = "pub struct Quote { pub discount: u8 }\npub enum Profile { Employee, Management }\npub const AUTHORIZATION_REQUIRED: &str = \"authorization_required\";\n// CTDD: REF-01\n#[test]\nfn discount_above_half_is_refused() { assert_eq!(dep::limit(), 50); }\n";

fn limit(n: u8) -> String {
    format!("pub fn limit() -> u8 {{ {n} }}\n")
}

/// `base/repo` is the checkout; what is beside it in `base` is outside. `rustc.log` names each crate compiled.
struct Proj {
    base: PathBuf,
    repo: PathBuf,
}

/// The crate `pricing` with `lib` and `files` (paths from `repo`), compiled law, nothing built.
/// `deps` follows `[dependencies]`, `config` follows the rustc wrapper in `.cargo/config.toml`.
fn proj(tag: &str, deps: &str, lib: &str, files: &[(&str, &str)], config: &str) -> Proj {
    let base = std::env::temp_dir().join(format!("anvil-fresh-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();
    let base = base.canonicalize().unwrap();
    let repo = base.join("repo");
    let manifest = format!(
        "[package]\nname = \"pricing\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\n{deps}"
    );
    let log = base.join("rustc.log");
    let wrapper = format!(
        "#!/bin/sh\np=\nfor a; do [ \"$p\" = --crate-name ] && echo \"$a\" >> '{}'; p=$a; done\nexec \"$@\"\n",
        log.display()
    );
    std::fs::write(base.join("wrap.sh"), wrapper).unwrap();
    assert!(
        Command::new("chmod")
            .arg("+x")
            .arg(base.join("wrap.sh"))
            .status()
            .unwrap()
            .success()
    );
    let config = format!(
        "[build]\nrustc-wrapper = \"{}\"\n{config}",
        base.join("wrap.sh").display()
    );
    let own = [
        ("repo/Cargo.toml", manifest.as_str()),
        ("repo/.cargo/config.toml", config.as_str()),
        ("repo/.gitignore", "/target\n/src/generated.rs\n"),
        ("repo/laws/pricing.law", LAW),
        ("repo/src/lib.rs", lib),
    ];
    for (rel, text) in own {
        put(&base.join(rel), text);
    }
    for (rel, text) in files {
        put(&repo.join(rel), text);
    }
    git(&repo, &["init", "-q"]);
    settle_lock(&repo);
    git(&repo, &["add", "-A"]);
    compile(&repo, false).expect("compiles");
    commit(&repo);
    Proj { base, repo }
}

fn put(to: &Path, text: &str) {
    std::fs::create_dir_all(to.parent().unwrap()).unwrap();
    std::fs::write(to, text).unwrap();
}

/// The crate `dep` at `at` (from the checkout), its limit 50.
fn with_dep(tag: &str, at: &str) -> Proj {
    let manifest = format!("{at}/Cargo.toml");
    let source = format!("{at}/src/lib.rs");
    proj(
        tag,
        &format!("dep = {{ path = \"{at}\" }}\n"),
        USES_DEP,
        &[(&manifest, DEP), (&source, &limit(50))],
        "",
    )
}

const DEP: &str = "[package]\nname = \"dep\"\nversion = \"0.1.0\"\nedition = \"2024\"\n";

impl Proj {
    fn at(&self, rel: &str) -> PathBuf {
        self.repo.join(rel)
    }

    /// `law.verify` with the user's build folder `target`: rule and verdict word, of the answer or of the refusal.
    fn said(&self) -> String {
        let said = verdict_in(&self.repo, Path::new("target"));
        said.split_whitespace()
            .take(2)
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// The crates compiled since the last call, by anyone.
    fn built(&self) -> Vec<String> {
        let log = self.base.join("rustc.log");
        let text = std::fs::read_to_string(&log).unwrap_or_default();
        let _ = std::fs::remove_file(&log);
        let names: std::collections::BTreeSet<String> = text
            .lines()
            .filter(|n| *n != "___")
            .map(str::to_string)
            .collect();
        names.into_iter().collect()
    }

    /// `law.verify`, and the crates it compiled.
    fn run(&self) -> (String, Vec<String>) {
        self.built();
        let said = self.said();
        (said, self.built())
    }
}

fn ran(said: &str, built: &[&str]) -> (String, Vec<String>) {
    (
        said.to_string(),
        built.iter().map(|s| s.to_string()).collect(),
    )
}

fn date(p: &Path) -> std::time::SystemTime {
    std::fs::metadata(p).unwrap().modified().unwrap()
}

#[test]
fn an_unchanged_tree_is_not_built_again_and_keeps_its_dates() {
    let p = with_dep("unchanged", "../dep");
    let files = [
        p.at("Cargo.toml"),
        p.at("src/lib.rs"),
        p.at("laws/pricing.law"),
        p.base.join("dep/src/lib.rs"),
    ];
    let before: Vec<_> = files.iter().map(|f| date(f)).collect();
    assert_eq!(p.run(), ran(GREEN, &["dep", "pricing"]));
    assert_eq!(p.run(), ran(GREEN, &[]));
    assert_eq!(p.run(), ran(GREEN, &[]));
    assert_eq!(files.iter().map(|f| date(f)).collect::<Vec<_>>(), before);
    assert!(!p.at("target/debug").exists(), "the user's folder is used");
}

#[test]
fn any_difference_builds_every_crate_again() {
    let p = with_dep("edit", "dep");
    assert_eq!(p.run(), ran(GREEN, &["dep", "pricing"]));
    put(&p.at("src/lib.rs"), &format!("{USES_DEP}// edited\n"));
    assert_eq!(p.run(), ran(GREEN, &["dep", "pricing"]), "an ordinary edit");
    put(&p.at("dep/src/lib.rs"), &limit(51));
    assert_eq!(p.run(), ran(FAIL, &["dep", "pricing"]));
}

#[test]
fn the_same_bytes_with_an_older_date_are_a_change_and_with_a_newer_one_are_not() {
    let p = with_dep("same-bytes", "dep");
    assert_eq!(p.said(), GREEN);
    put_old(&p.at("dep/src/lib.rs"), &limit(50));
    assert_eq!(p.run(), ran(GREEN, &["dep", "pricing"]), "older");
    assert_eq!(p.run(), ran(GREEN, &[]));
    // newer: cargo builds the crate it touches; Verify ages nothing, so `dep` is left
    put(&p.at("src/lib.rs"), USES_DEP);
    let (said, built) = p.run();
    assert_eq!(said, GREEN);
    assert!(!built.contains(&"dep".to_string()), "newer: {built:?}");
}

/// Another content with an older date, and back: each is built, and then left as it is.
fn older_content_is_built(p: &Proj, source: &Path) {
    assert_eq!(p.run(), ran(GREEN, &["dep", "pricing"]));
    for (n, said) in [(51, FAIL), (50, GREEN)] {
        put_old(source, &limit(n));
        // the second replacement has the very date of the first
        let (got, built) = p.run();
        assert_eq!(got, said, "the old program ran");
        assert!(built.contains(&"dep".to_string()), "{built:?}");
        assert_eq!(p.run(), ran(said, &[]));
    }
}

#[test]
fn a_dependency_in_the_repository_is_built_again() {
    let p = with_dep("older-inside", "dep");
    older_content_is_built(&p, &p.at("dep/src/lib.rs"));
}

#[test]
fn a_dependency_outside_the_repository_is_built_again() {
    let p = with_dep("older-outside", "../dep");
    older_content_is_built(&p, &p.base.join("dep/src/lib.rs"));
}

#[test]
fn a_vendored_dependency_is_built_again() {
    let checksum = format!("{{\"files\":{{}},\"package\":\"{}\"}}", "0".repeat(64));
    let p = proj(
        "vendored",
        "dep = \"0.1.0\"\n",
        USES_DEP,
        &[
            ("vendor/dep/Cargo.toml", DEP),
            ("vendor/dep/src/lib.rs", &limit(50)),
            ("vendor/dep/.cargo-checksum.json", &checksum),
        ],
        "[source.crates-io]\nreplace-with = \"here\"\n[source.here]\ndirectory = \"vendor\"\n",
    );
    let source = p.at("vendor/dep/src/lib.rs");
    older_content_is_built(&p, &source);
    // cargo takes a vendored package as immutable, whatever its date
    put(&source, &limit(51));
    assert_eq!(p.said(), FAIL, "the old program ran");
}

#[cfg(unix)]
#[test]
fn a_source_git_ignores_or_one_outside_the_checkout_is_built_again() {
    let lib = USES_DEP.replace(
        "assert_eq!(dep::limit(), 50);",
        "assert_eq!((generated::limit(), far::limit()), (50, 50));",
    ) + "mod generated;\nmod far;\n";
    let p = proj(
        "ignored",
        "",
        &lib,
        &[("src/generated.rs", &limit(50)), ("../far.rs", &limit(50))],
        "",
    );
    std::os::unix::fs::symlink(p.base.join("far.rs"), p.at("src/far.rs")).unwrap();
    assert_eq!(p.said(), GREEN);
    for source in [p.at("src/generated.rs"), p.base.join("far.rs")] {
        put_old(&source, &limit(51));
        assert_eq!(p.said(), FAIL, "the old {} ran", source.display());
        put_old(&source, &limit(50));
        assert_eq!(p.said(), GREEN, "the old {} ran", source.display());
    }
}

#[test]
fn a_file_a_build_script_reads_without_saying_so_is_seen() {
    let build = "fn main() {\n    println!(\"cargo::rerun-if-changed=build.rs\");\n    let v = std::fs::read_to_string(\"limit.txt\").unwrap_or(\"50\".into());\n    println!(\"cargo::rustc-env=LIMIT={}\", v.trim());\n}\n";
    let lib = USES_DEP.replace("dep::limit(), 50", "env!(\"LIMIT\"), \"50\"");
    let p = proj("script", "", &lib, &[("build.rs", build)], "");
    let file = p.at("limit.txt");
    assert_eq!(p.said(), GREEN);
    put(&file, "51");
    assert_eq!(p.said(), FAIL, "added");
    put_old(&file, "50");
    assert_eq!(p.said(), GREEN, "older");
    put_old(&file, "51");
    assert_eq!(p.said(), FAIL, "older");
    std::fs::remove_file(&file).unwrap();
    assert_eq!(p.said(), GREEN, "removed");
    assert_eq!(p.run(), ran(GREEN, &[]));
}

#[test]
fn a_file_a_macro_of_ours_reads_without_saying_so_is_seen() {
    let manifest = "[package]\nname = \"mac\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[lib]\nproc-macro = true\n";
    let mac = "#[proc_macro]\npub fn limit(_: proc_macro::TokenStream) -> proc_macro::TokenStream {\n    std::fs::read_to_string(concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/../limit.txt\")).unwrap().trim().parse().unwrap()\n}\n";
    let lib = USES_DEP.replace("dep::limit()", "mac::limit!()");
    let p = proj(
        "macro",
        "mac = { path = \"mac\" }\n",
        &lib,
        &[
            ("mac/Cargo.toml", manifest),
            ("mac/src/lib.rs", mac),
            ("limit.txt", "50"),
        ],
        "",
    );
    assert_eq!(p.said(), GREEN);
    put(&p.at("limit.txt"), "51");
    assert_eq!(p.said(), FAIL, "the old expansion ran");
}

#[test]
fn a_second_file_for_the_same_module_stops_the_verify() {
    let lib = USES_DEP.replace("dep::limit()", "m::limit()") + "mod m;\n";
    let p = proj("two-files", "", &lib, &[("src/m.rs", &limit(50))], "");
    assert_eq!(p.said(), GREEN);
    put(&p.at("src/m/mod.rs"), &limit(51));
    let e = verify_in(&p.repo, Path::new("target")).expect_err("rustc refuses the two files");
    assert_eq!(e.id(), "law_test_run_failed");
    assert!(e.message().contains("E0761"), "{}", e.message());
}

/// `cargo test` run by hand in `folder`.
fn by_hand(p: &Proj, folder: &str) {
    let o = Command::new("cargo")
        .args(["test", "--offline", "-p", "pricing"])
        .current_dir(&p.repo)
        .env("CARGO_TARGET_DIR", p.at(folder))
        .env_remove("LAW_HITS_DIR")
        .output()
        .unwrap();
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
}

#[test]
fn a_build_by_hand_between_two_verifies_is_not_taken() {
    let p = with_dep("by-hand", "dep");
    let source = p.at("dep/src/lib.rs");
    for folder in ["target", "target/law-verify"] {
        put(&source, &limit(51));
        assert_eq!(p.said(), FAIL);
        assert!(p.at("target/law-verify").is_dir(), "Verify's own folder");
        put(&source, &limit(50));
        by_hand(&p, folder);
        put_old(&source, &limit(51));
        assert_eq!(p.said(), FAIL, "the program built by hand in {folder} ran");
    }
}

#[test]
fn a_missing_or_damaged_record_builds_again() {
    let p = with_dep("record", "dep");
    assert_eq!(p.run(), ran(GREEN, &["dep", "pricing"]));
    let damages: [fn(&Path); 2] = [
        |f| std::fs::remove_file(f).unwrap(),
        |f| std::fs::write(f, b"\xff{garbage").unwrap(),
    ];
    for damage in damages {
        // the record and the lock are the files beside the folder
        let beside: Vec<PathBuf> = std::fs::read_dir(p.at("target"))
            .unwrap()
            .map(|e| e.unwrap().path())
            .filter(|f| f.is_file())
            .collect();
        assert!(!beside.is_empty(), "no record beside the folder");
        beside.iter().for_each(|f| damage(f));
        assert_eq!(p.run(), ran(GREEN, &["dep", "pricing"]));
        assert_eq!(p.run(), ran(GREEN, &[]));
    }
}

#[test]
fn a_failed_build_and_a_source_dated_1970_do_not_hide_a_change() {
    let p = with_dep("epoch", "dep");
    let source = p.at("dep/src/lib.rs");
    assert_eq!(p.said(), GREEN);
    put(&source, "not rust\n");
    let e = verify_in(&p.repo, Path::new("target")).expect_err("does not compile");
    assert_eq!(e.id(), "law_test_run_failed");
    for (n, said) in [(51, FAIL), (50, GREEN)] {
        put(&source, &limit(n));
        std::fs::File::options()
            .write(true)
            .open(&source)
            .unwrap()
            .set_modified(std::time::SystemTime::UNIX_EPOCH)
            .unwrap();
        assert_eq!(p.said(), said, "the old program ran");
    }
}

#[cfg(unix)]
#[test]
fn a_file_that_cannot_be_read_builds_again_each_time() {
    use std::os::unix::fs::PermissionsExt;
    let p = with_dep("unreadable", "dep");
    let held = p.at("notes.txt");
    put(&held, "x");
    assert_eq!(p.said(), GREEN);
    std::fs::set_permissions(&held, std::fs::Permissions::from_mode(0o000)).unwrap();
    for _ in 0..2 {
        assert_eq!(p.run(), ran(GREEN, &["dep", "pricing"]));
    }
    std::fs::set_permissions(&held, std::fs::Permissions::from_mode(0o644)).unwrap();
}

#[test]
fn a_build_dir_set_by_a_config_is_not_used() {
    let p = proj(
        "build-dir",
        "",
        &USES_DEP.replace("dep::limit()", "50"),
        &[],
        "build-dir = \"../elsewhere\"\n",
    );
    assert_eq!(p.run(), ran(GREEN, &["pricing"]));
    assert!(
        !p.base.join("elsewhere").exists(),
        "built in the config's folder"
    );
    assert_eq!(p.run(), ran(GREEN, &[]));
}

#[test]
fn a_folder_that_cannot_be_prepared_refuses_and_builds_nothing() {
    let p = with_dep("no-folder", "dep");
    put(&p.at("target/law-verify"), "a file where the folder goes");
    p.built();
    let e = verify_in(&p.repo, Path::new("target")).expect_err("no folder to build in");
    assert_eq!(e.id(), "law_unwritable", "{}", e.message());
    assert!(p.built().is_empty(), "something was built");
}

/// The limit test, which first does `during` to the sources; `mod other` is a file the compiler reads.
fn moving(during: &str) -> String {
    USES_DEP.replace(
        "assert_eq!(dep::limit(), 50);",
        &format!("{during} assert_eq!(dep::limit(), 50);"),
    ) + "mod other;\n"
}

/// `law.verify` on a real store: the error id, and how many verdicts the store then holds.
fn recorded(p: &Proj, tag: &str) -> (Option<String>, usize) {
    let f = fx(tag);
    let input = obj(&[
        ("repo", Value::Str(p.repo.display().to_string())),
        ("target_dir", Value::Str("target".into())),
    ]);
    let ended = f.exec("law.verify", input);
    let out = f.status(&p.repo);
    (
        ended.err().map(|e| e.id().to_string()),
        items(get(only_domain(&out), "verdicts")).len(),
    )
}

#[test]
fn a_source_written_while_the_tests_run_records_nothing() {
    let append = |file: &str| {
        format!(
            "use std::io::Write; std::fs::OpenOptions::new().append(true).open(concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/{file}\")).unwrap().write_all(b\"// moved\\n\").unwrap();"
        )
    };
    let cases = [
        ("in", "dep", append("src/other.rs")),
        ("out", "../dep", append("../dep/src/lib.rs")),
    ];
    let mut got = Vec::new();
    for (tag, at, during) in cases {
        let manifest = format!("{at}/Cargo.toml");
        let source = format!("{at}/src/lib.rs");
        let p = proj(
            &format!("moving-{tag}"),
            &format!("dep = {{ path = \"{at}\" }}\n"),
            &moving(&during),
            &[
                (&manifest, DEP),
                (&source, &limit(50)),
                ("src/other.rs", ""),
            ],
            "",
        );
        // the tree already has a change when the run begins
        put(&p.at("notes.txt"), "x");
        let (error, verdicts) = recorded(&p, &format!("moving-{tag}"));
        got.push((tag, error, verdicts));
    }
    let moved = Some("revision_moved".to_string());
    assert_eq!(got, [("in", moved.clone(), 0), ("out", moved, 0)]);
}

/// Run twice: by the harness, and by itself as a second process while the first Verify runs.
#[test]
fn a_second_verify_at_once_takes_the_next_folder() {
    if let Ok(repo) = std::env::var("ANVIL_SECOND_VERIFY") {
        let said = verdict_in(Path::new(&repo), Path::new("target"));
        assert!(said.starts_with(GREEN), "{said}");
        return;
    }
    // the first test run to create `running` waits while `hold` exists
    let wait = "let d = concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/..\"); if std::fs::File::create_new(format!(\"{d}/running\")).is_ok() { let mut n = 0; while std::path::Path::new(&format!(\"{d}/hold\")).exists() && n < 6000 { std::thread::sleep(std::time::Duration::from_millis(50)); n += 1; } std::fs::write(format!(\"{d}/released\"), \"\").unwrap(); }";
    let lib = USES_DEP.replace(
        "assert_eq!(dep::limit(), 50);",
        &format!("{wait} assert_eq!(dep::limit(), 50);"),
    );
    let p = proj(
        "at-once",
        "dep = { path = \"dep\" }\n",
        &lib,
        &[("dep/Cargo.toml", DEP), ("dep/src/lib.rs", &limit(50))],
        "",
    );
    put(&p.base.join("hold"), "");
    std::thread::scope(|s| {
        let first = s.spawn(|| p.said());
        let started = std::time::Instant::now();
        while !p.base.join("running").exists() {
            assert!(!first.is_finished(), "the first run ran no test");
            assert!(started.elapsed().as_secs() < 200, "the first run never ran");
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        let name = format!(
            "{}::a_second_verify_at_once_takes_the_next_folder",
            module_path!().split_once("::").unwrap().1
        );
        let second = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", &name, "--nocapture"])
            .env("ANVIL_SECOND_VERIFY", &p.repo)
            .output()
            .unwrap();
        let first_still_held = !p.base.join("released").exists();
        std::fs::remove_file(p.base.join("hold")).unwrap();
        let out = String::from_utf8_lossy(&second.stdout);
        assert!(second.status.success(), "{out}");
        assert!(out.contains("1 passed"), "the second run is missing: {out}");
        assert!(first_still_held, "the second run waited for the first");
        assert_eq!(first.join().unwrap(), GREEN);
    });
    assert!(p.at("target/law-verify-2").is_dir(), "no second folder");
}

/// `ln -sfn to at`: `to` is read from the folder of `at`.
#[cfg(unix)]
fn link(to: &str, at: &Path) {
    let mut ln = Command::new("ln");
    assert!(ln.args(["-sfn", to]).arg(at).status().unwrap().success());
}

#[cfg(unix)]
#[test]
fn a_link_pointed_at_another_file_or_folder_runs_the_new_program() {
    let lib = USES_DEP.replace("dep::limit()", "m::limit()") + "mod m;\n";
    for (tag, at, inside) in [
        ("link-file", "src/m.rs", ""),
        ("link-folder", "src/m", "/mod.rs"),
    ] {
        let p = proj(tag, "", &lib, &[], "");
        // `v` is `variants/v.rs`, or the folder `variants/v` holding `mod.rs`
        let name = |v: &str| {
            if inside.is_empty() {
                format!("{v}.rs")
            } else {
                v.to_string()
            }
        };
        let source = |v: &str| p.at(&format!("variants/{}{inside}", name(v)));
        let to = |v: &str| link(&format!("../variants/{}", name(v)), &p.at(at));
        put(&source("v1"), &limit(50));
        put(&source("old"), "");
        put_old(&source("old"), &limit(51));
        to("v1");
        assert_eq!(p.said(), GREEN, "{tag}");
        to("old");
        assert_eq!(p.said(), FAIL, "{tag}: older than the last run");
        to("v1");
        assert_eq!(p.said(), GREEN, "{tag}: back");
        put(&source("new"), &limit(51));
        // written before the run below: its date alone would not show it
        put(&source("twin"), &limit(51));
        to("new");
        assert_eq!(p.said(), FAIL, "{tag}: newer than the last run");
        to("twin");
        assert_eq!(
            p.run(),
            ran(FAIL, &["pricing"]),
            "{tag}: same content elsewhere"
        );
        std::fs::remove_file(p.at(at)).unwrap();
        let plain = p.at(&format!("{at}{inside}"));
        std::fs::create_dir_all(plain.parent().unwrap()).unwrap();
        put_old(&plain, &limit(50));
        assert_eq!(p.said(), GREEN, "{tag}: the link replaced by a file");
    }
}

#[test]
fn two_checkouts_sharing_a_folder_each_get_the_verdict_of_their_data() {
    let lib = USES_DEP.replace(
        "dep::limit(), 50",
        "std::fs::read_to_string(concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/laws/limit.txt\")).unwrap(), \"50\"",
    );
    let p = proj("two-checkouts", "", &lib, &[("laws/limit.txt", "50")], "");
    let (other, shared) = (p.base.join("other"), p.base.join("shared"));
    // the same files with the same dates
    let mut cp = Command::new("cp");
    assert!(
        cp.arg("-Rp")
            .args([&p.repo, &other])
            .status()
            .unwrap()
            .success()
    );
    put(&other.join("laws/limit.txt"), "51");
    let said = |repo: &Path| {
        let said = verdict_in(repo, &shared);
        said.split_whitespace()
            .take(2)
            .collect::<Vec<_>>()
            .join(" ")
    };
    for _ in 0..2 {
        assert_eq!(said(&p.repo), GREEN);
        assert_eq!(said(&other), FAIL, "the program of the other checkout ran");
    }
}

#[test]
fn an_edit_is_built_after_a_clock_set_back() {
    let p = with_dep("clock", "dep");
    assert_eq!(p.said(), GREEN);
    // as built under a clock one hour ahead, since corrected
    date_ahead(&p.at("target/law-verify"));
    assert_eq!(p.said(), GREEN);
    put(&p.at("dep/src/lib.rs"), &limit(51));
    assert_eq!(p.said(), FAIL, "the old program ran");
}

#[test]
fn a_test_that_writes_in_its_member_is_not_refused() {
    let member = "[package]\nname = \"pricing\"\nversion = \"0.1.0\"\nedition = \"2024\"\n";
    // a scratch file made and removed, and a file git ignores
    let lib = USES_DEP.replace(
        "assert_eq!(dep::limit(), 50);",
        "let d = env!(\"CARGO_MANIFEST_DIR\"); std::fs::write(format!(\"{d}/scratch\"), \"x\").unwrap(); std::fs::remove_file(format!(\"{d}/scratch\")).unwrap(); std::fs::write(format!(\"{d}/out.txt\"), \"x\").unwrap();",
    );
    let p = proj(
        "member",
        "",
        "",
        &[
            (
                "Cargo.toml",
                "[workspace]\nmembers = [\"member\"]\nresolver = \"3\"\n",
            ),
            (".gitignore", "/target\n/member/out.txt\n"),
            ("member/Cargo.toml", member),
            ("member/src/lib.rs", &lib),
        ],
        "",
    );
    assert_eq!(p.run(), ran(GREEN, &["pricing"]));
    assert_eq!(p.run(), ran(GREEN, &[]));
    assert_eq!(p.run(), ran(GREEN, &[]));
}

#[cfg(unix)]
#[test]
fn a_law_verify_folder_that_is_not_ours_is_refused_and_left_as_it_is() {
    // a folder of someone else; a link, to what even looks like a build folder
    for (tag, linked) in [("foreign", false), ("foreign-link", true)] {
        let p = with_dep(tag, "dep");
        let folder = p.at("target/law-verify");
        let theirs = if linked {
            p.base.join("theirs")
        } else {
            folder.clone()
        };
        std::fs::create_dir_all(&theirs).unwrap();
        put_old(&theirs.join("keep.txt"), "theirs");
        if linked {
            put_old(
                &theirs.join("CACHEDIR.TAG"),
                "Signature: 8a477f597d28d172789f06886806bc55\n",
            );
            std::fs::create_dir_all(p.at("target")).unwrap();
            link(theirs.to_str().unwrap(), &folder);
        }
        let held = || {
            let mut all: Vec<_> = std::fs::read_dir(&theirs)
                .unwrap()
                .map(|e| e.unwrap().path())
                .map(|f| (f.clone(), std::fs::read_to_string(&f).unwrap(), date(&f)))
                .collect();
            all.sort();
            (all, date(&theirs))
        };
        let before = held();
        p.built();
        let e = verify_in(&p.repo, Path::new("target")).expect_err(tag);
        assert_eq!(e.id(), "law_unwritable", "{tag}: {}", e.message());
        assert_eq!(p.built(), [""; 0], "{tag}");
        assert_eq!(held(), before, "{tag}: touched");
    }
}

#[cfg(unix)]
#[test]
fn an_unreadable_folder_left_in_the_tests_tmp_does_not_stop_the_next_verify() {
    use std::os::unix::fs::PermissionsExt;
    // only an integration test is given CARGO_TARGET_TMPDIR
    let leaves = "// CTDD: REF-01\n#[test]\nfn leaves_a_locked_folder() {\n    use std::os::unix::fs::PermissionsExt;\n    let d = std::path::Path::new(env!(\"CARGO_TARGET_TMPDIR\")).join(\"locked\");\n    if std::fs::create_dir(&d).is_ok() {\n        std::fs::write(d.join(\"f\"), \"x\").unwrap();\n        std::fs::set_permissions(&d, std::fs::Permissions::from_mode(0o000)).unwrap();\n    }\n}\n";
    let p = proj(
        "locked",
        "dep = { path = \"dep\" }\n",
        USES_DEP,
        &[
            ("dep/Cargo.toml", DEP),
            ("dep/src/lib.rs", &limit(50)),
            ("tests/leaves.rs", leaves),
        ],
        "",
    );
    assert_eq!(p.said(), GREEN);
    let locked = p.at("target/law-verify/tmp/locked");
    assert!(
        std::fs::read_dir(&locked).is_err(),
        "no unreadable folder left"
    );
    assert_eq!(p.said(), GREEN, "unchanged");
    // a change makes Verify go through its folder
    put(&p.at("dep/src/lib.rs"), &limit(51));
    let said = p.said();
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(said, FAIL);
}

#[test]
fn a_file_deleted_or_renamed_ages_the_artefacts_and_keeps_the_folder() {
    let lib = |mods: &str| format!("{USES_DEP}{mods}");
    let p = proj(
        "deleted",
        "dep = { path = \"dep\" }\n",
        &lib("mod extra;\nmod keep;\n"),
        &[
            ("dep/Cargo.toml", DEP),
            ("dep/src/lib.rs", &limit(50)),
            ("src/extra.rs", ""),
            ("src/keep.rs", ""),
            ("tests/x.rs", "#[test]\nfn x() {}\n"),
        ],
        "",
    );
    assert_eq!(p.run(), ran(GREEN, &["dep", "pricing", "x"]));
    let marker = p.at("target/law-verify/marker");
    put(&marker, "");
    let kept = |what: &str, built: &[&str]| {
        assert_eq!(p.run(), ran(GREEN, built), "{what}");
        assert!(marker.exists(), "{what}: the folder was removed");
        assert_eq!(p.run(), ran(GREEN, &[]), "{what}: the run after");
    };
    std::fs::remove_file(p.at("src/extra.rs")).unwrap();
    put(&p.at("src/lib.rs"), &lib("mod keep;\n"));
    kept("a module deleted", &["dep", "pricing", "x"]);
    std::fs::remove_file(p.at("tests/x.rs")).unwrap();
    kept("a test file deleted", &["dep", "pricing"]);
    std::fs::rename(p.at("src/keep.rs"), p.at("src/kept.rs")).unwrap();
    put(&p.at("src/lib.rs"), &lib("mod kept;\n"));
    kept("a file renamed", &["dep", "pricing"]);
}

/// A crate whose test first does `during`, with `files`; `d` is its folder.
fn during(tag: &str, during: &str, mods: &str, files: &[(&str, &str)]) -> Proj {
    let lib = USES_DEP.replace(
        "assert_eq!(dep::limit(), 50);",
        &format!("let d = env!(\"CARGO_MANIFEST_DIR\"); {during} assert_eq!(dep::limit(), 50);"),
    ) + mods;
    let mut all = vec![("dep/Cargo.toml", DEP)];
    let source = limit(50);
    all.push(("dep/src/lib.rs", &source));
    all.extend_from_slice(files);
    proj(tag, "dep = { path = \"dep\" }\n", &lib, &all, "")
}

#[test]
fn a_test_that_rewrites_its_files_with_the_same_bytes_gets_its_verdict() {
    // a source the compiler reads, and a file it does not
    let rewrite = "for f in [\"src/other.rs\", \"data.txt\"] { let f = format!(\"{d}/{f}\"); std::fs::write(&f, std::fs::read(&f).unwrap()).unwrap(); }";
    let p = during(
        "rewrite",
        rewrite,
        "mod other;\n",
        &[("src/other.rs", "// same\n"), ("data.txt", "same\n")],
    );
    assert_eq!(p.run(), ran(GREEN, &["dep", "pricing"]));
    // what was touched is not in the record: built again
    assert_eq!(p.run(), ran(GREEN, &["dep", "pricing"]));
}

#[test]
fn a_test_that_leaves_a_new_file_in_its_crate_gets_its_verdict() {
    let p = during(
        "new-file",
        "std::fs::write(format!(\"{d}/out.txt\"), \"x\").unwrap();",
        "",
        &[],
    );
    // a file git does not ignore moves the revision once, then it is there
    let first = verify_in(&p.repo, Path::new("target")).unwrap_err();
    assert_eq!(first.id(), "revision_moved");
    for run in 2..=3 {
        assert_eq!(p.said(), GREEN, "run {run}");
    }
}

#[test]
fn a_source_a_build_script_generates_in_src_does_not_refuse_for_ever() {
    let build = "fn main() {\n    println!(\"cargo::rerun-if-changed=build.rs\");\n    std::fs::write(\"src/made.rs\", \"pub fn limit() -> u8 { 50 }\\n\").unwrap();\n}\n";
    let lib = USES_DEP.replace("dep::limit()", "made::limit()") + "mod made;\n";
    let p = proj("made", "", &lib, &[("build.rs", build)], "");
    // the first run may say the source appeared under it
    if let Err(e) = verify_in(&p.repo, Path::new("target")) {
        assert_eq!(e.id(), "revision_moved", "{}", e.message());
    }
    for run in 2..=4 {
        assert_eq!(p.said(), GREEN, "run {run}");
    }
}

#[cfg(unix)]
#[test]
fn an_ignored_link_repointed_during_its_first_run_records_nothing() {
    // once: the link the compiler has just read goes to an older file
    let repoint = "if std::fs::File::create_new(format!(\"{d}/../once\")).is_ok() { let link = format!(\"{d}/src/generated.rs\"); std::fs::remove_file(&link).unwrap(); std::os::unix::fs::symlink(format!(\"{d}/../old.rs\"), &link).unwrap(); }";
    let p = during(
        "repoint",
        &format!("{repoint} assert_eq!(generated::limit(), 50);"),
        "mod generated;\n",
        &[("../first.rs", &limit(50))],
    );
    put_old(&p.base.join("old.rs"), &limit(51));
    // `src/generated.rs` is ignored by git
    link("../../first.rs", &p.at("src/generated.rs"));
    assert_eq!(
        recorded(&p, "repoint"),
        (Some("revision_moved".to_string()), 0)
    );
    assert_eq!(p.said(), FAIL, "the old program ran");
}

#[cfg(unix)]
#[test]
fn a_check_that_cannot_be_done_after_the_tests_records_nothing() {
    use std::os::unix::fs::PermissionsExt;
    // ignored by git, so that only the compiler's reading of it is at stake
    let lock = "{ use std::os::unix::fs::PermissionsExt; std::fs::set_permissions(format!(\"{d}/src/generated.rs\"), std::fs::Permissions::from_mode(0o000)).unwrap(); }";
    let p = during(
        "no-check",
        lock,
        "mod generated;\n",
        &[("src/generated.rs", "")],
    );
    let got = recorded(&p, "no-check");
    let held = p.at("src/generated.rs");
    std::fs::set_permissions(held, std::fs::Permissions::from_mode(0o644)).unwrap();
    assert_eq!(got, (Some("revision_moved".to_string()), 0));
}

// ST-238 §9 (fast/01_sheet.md): cargo lists every test, then runs only those a law names.

const LIST: &str = "cargo test -p pricing --no-fail-fast --color never -- --list";
const EXACT: &str = "cargo test -p pricing --no-fail-fast --color never -- --exact";
const MISSING: &str = "REF-01 MISSING";
const NAMED: &str = "// CTDD: REF-01\n#[test]\nfn discount_above_half_is_refused() {}\n";

/// A test no law names: it leaves `<base>/ran` and fails.
const UNNAMED: &str = "#[test]\nfn unnamed_fails() { std::fs::write(concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/../ran\"), \"\").unwrap(); panic!() }\n";

/// The crate `pricing`: the types the law names, then `tests`.
fn lib_of(tests: &str) -> String {
    format!("{HEAD}{tests}")
}

/// `law.verify` on a real store: the first two words of its answer (else the error id), and the recorded commands.
fn asked(p: &Proj, tag: &str) -> (String, Vec<String>) {
    let f = fx(tag);
    let input = obj(&[
        ("repo", Value::Str(p.repo.display().to_string())),
        ("target_dir", Value::Str("target".into())),
    ]);
    let said = match f.exec("law.verify", input) {
        Ok(v) => lines(&v)[0].clone(),
        Err(e) if e.id() == "law_verify_failed" => e.message().to_string(),
        Err(e) => e.id().to_string(),
    };
    let said = said
        .split_whitespace()
        .take(2)
        .collect::<Vec<_>>()
        .join(" ");
    (said, stored_commands(&f))
}

fn stored_commands(f: &Fx) -> Vec<String> {
    let all = block_on(f.store.records("law", VERDICT_CATEGORY))
        .unwrap()
        .unwrap();
    let Some((_, record)) = all.first() else {
        return Vec::new();
    };
    let json = record.text(VERDICT_FIELD).expect("the record");
    let r: serde_json::Value = serde_json::from_str(&json).unwrap();
    serde_json::from_value(r["commands"].clone()).unwrap()
}

#[test]
fn only_the_tests_a_law_names_are_run_and_the_commands_say_so() {
    // one check in the library, one in an integration test: its runtime name has no `tests::b::`
    let other = "// CTDD: REF-01\n#[test]\nfn z_is_refused() {}\n";
    let p = proj(
        "named-only",
        "",
        &lib_of(&format!("{NAMED}{UNNAMED}")),
        &[("tests/b.rs", other)],
        "",
    );
    let both = format!("{EXACT} discount_above_half_is_refused z_is_refused");
    assert_eq!(
        asked(&p, "named-only"),
        (GREEN.to_string(), vec![LIST.to_string(), both])
    );
    assert!(!p.base.join("ran").exists(), "a test no law names ran");
}

#[test]
fn the_commands_keep_the_declared_features() {
    let p = proj(
        "named-features",
        "\n[features]\nextra = []\n\n[package.metadata.law]\nfeatures = [\"extra\"]\n",
        &lib_of(NAMED),
        &[],
        "",
    );
    let with = |end: &str| {
        format!("cargo test -p pricing --no-fail-fast --color never --features extra -- {end}")
    };
    assert_eq!(
        asked(&p, "named-features").1,
        [
            with("--list"),
            with("--exact discount_above_half_is_refused")
        ]
    );
}

#[test]
fn a_named_test_cargo_does_not_list_is_missing_and_nothing_is_run() {
    let gone = NAMED.replace("#[test]", "#[cfg(any())]\n#[test]");
    for (tag, rest) in [("gone", UNNAMED), ("gone-alone", "")] {
        let p = proj(tag, "", &lib_of(&format!("{gone}{rest}")), &[], "");
        assert_eq!(
            asked(&p, tag),
            (MISSING.to_string(), vec![LIST.to_string()]),
            "{tag}"
        );
        assert!(!p.base.join("ran").exists(), "{tag}: every test ran");
    }
}

#[test]
fn an_ignored_named_test_alone_is_missing() {
    let test = NAMED.replace("#[test]", "#[test]\n#[ignore]");
    let p = proj("ignored-alone", "", &lib_of(&test), &[], "");
    let run = format!("{EXACT} discount_above_half_is_refused");
    assert_eq!(
        asked(&p, "ignored-alone"),
        (MISSING.to_string(), vec![LIST.to_string(), run])
    );
}

// Guard, green before the change.
#[test]
fn a_name_in_two_programs_fails_when_one_of_them_fails() {
    // one check id, in the library's test program and in the binary's
    let main = "fn main() {}\n// CTDD: REF-01\n#[test]\nfn discount_above_half_is_refused() { panic!() }\n";
    let p = proj(
        "two-programs",
        "",
        &lib_of(NAMED),
        &[("src/main.rs", main)],
        "",
    );
    assert_eq!(p.said(), FAIL);
}

// Guard, green before the change.
#[test]
fn a_test_no_law_names_that_does_not_compile_stops_the_verify() {
    let p = proj(
        "broken-other",
        "",
        &lib_of(NAMED),
        &[("tests/broken.rs", "#[test]\nfn x() { not rust }\n")],
        "",
    );
    let e = verify_in(&p.repo, Path::new("target")).expect_err("does not compile");
    assert_eq!(e.id(), "law_test_run_failed", "{}", e.message());
}

#[test]
fn a_trace_of_a_test_no_law_names_is_not_counted() {
    let other = GOOD
        .replace("// CTDD: REF-01\n", "")
        .replace("discount_above_half_is_refused", "unnamed_records");
    let f = fx("unnamed-trace");
    let d = committed_rt("unnamed-trace", &format!("{IDLE}{other}"));
    let e = f.verify(&d).expect_err("the named test records no case");
    assert_eq!(e.id(), "law_verify_failed", "{}", e.message());
    assert!(
        e.message()
            .contains("REF-01 VACUOUS 0 of 10; example 0 never read; example 1 never read"),
        "{}",
        e.message()
    );
}

/// `src/generated.rs` is read by the compiler and ignored by git; the runner writes it after the list.
#[cfg(unix)]
#[test]
fn a_source_changed_between_the_list_and_the_run_records_nothing() {
    let runner = "\"$@\"; s=$?\ncase \"$*\" in *--list*) [ -e ../moved ] || { : > ../moved; echo '// moved' >> src/generated.rs; };; esac\nexit $s\n";
    let p = proj(
        "list-then-run",
        "",
        &lib_of(&format!("{NAMED}mod generated;\n")),
        &[("src/generated.rs", ""), ("runner.sh", runner)],
        "[target.'cfg(all())']\nrunner = [\"sh\", \"runner.sh\"]\n",
    );
    assert_eq!(
        recorded(&p, "list-then-run"),
        (Some("revision_moved".to_string()), 0)
    );
    assert!(p.base.join("moved").exists(), "no list was asked");
}

/// A check in a `#[path]` module, `rust:pricing::w::a_tests::…`, which cargo calls `a::…`.
fn mounted(tag: &str, lib: &str, files: &[(&str, &str)]) -> Proj {
    let lib = lib_of(&format!(
        "#[cfg(test)]\n#[path = \"w/a_tests.rs\"]\nmod a;\n{lib}"
    ));
    let mut all = vec![("src/w/a_tests.rs", NAMED)];
    all.extend_from_slice(files);
    proj(tag, "", &lib, &all, "")
}

/// The refusal names the mounted check, so no other check is the missing one.
fn assert_mounted_missing(p: &Proj) {
    let said = verdict_in(&p.repo, Path::new("target"));
    let want =
        "REF-01 MISSING check rust:pricing::w::a_tests::discount_above_half_is_refused did not run";
    assert!(said.contains(want), "{said}");
}

const SAME_NAME: &str =
    "#[cfg(test)]\nmod other {\n    #[test]\n    fn discount_above_half_is_refused() {}\n}\n";

// Guards, green before the change: the verdict of a mounted check depends on the tests with its name.
#[test]
fn a_mounted_check_with_a_namesake_the_code_index_knows_keeps_its_verdict() {
    // the namesake ran: the one other test is the check
    let p = mounted("near-ran", SAME_NAME, &[]);
    assert_eq!(p.said(), GREEN);
    // the namesake is ignored: nobody knows which the outcome is
    let ignored = SAME_NAME.replace("#[test]", "#[test]\n    #[ignore]");
    assert_mounted_missing(&mounted("near-ignored", &ignored, &[]));
}

#[test]
fn a_mounted_name_that_could_mean_two_tests_stays_missing() {
    // made by a macro, so unknown to the code index: cargo lists `a::…` and `props::a::…`
    let made = "#[cfg(test)]\nmod props {\n    pub mod a {\n        macro_rules! t { ($n:ident) => { #[test] fn $n() {} }; }\n        t!(discount_above_half_is_refused);\n    }\n}\n";
    // a second check whose runtime name is `a::…`: running it also runs the first of the two
    let other = format!("mod a {{\n{NAMED}}}\n");
    assert_mounted_missing(&mounted("two-meant", made, &[("tests/other.rs", &other)]));
}
