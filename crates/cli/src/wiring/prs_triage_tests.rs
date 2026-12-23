//! ST-181: the rows of `prs.list` through `call::execute`, on a real clone and store.

use std::path::{Path, PathBuf};
use std::process::Command;

use anvil_core::{Author, Change, ModuleStore, Principal, SimClock, Value};
use anvil_diff::extract::{Category, Coverage, Risk};
use anvil_diff::summary::{Summary, SummaryDecision};
use anvil_prs::sim::SimPullForge;
use anvil_prs::{CheckState, Listing, Mergeable, Pr, PrState, Role};
use anvil_sqlite::SqliteStore;

use crate::modules::{self, Modules};
use crate::store::block_on;

const HEAD: &str = "0123456789abcdef0123456789abcdef01234567";

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .current_dir(dir)
        .args([
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "-c",
            "commit.gpgsign=false",
        ])
        .args(args)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
        .output()
        .expect("git runs");
    assert!(out.status.success(), "git {args:?}");
    String::from_utf8(out.stdout).unwrap().trim().to_string()
}

fn write(root: &Path, path: &str, text: &str) {
    let p = root.join(path);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, text).unwrap();
}

/// A clone of `acme/app` with zones; returns its root and base commit.
fn clone_at(dir: &Path) -> (PathBuf, String) {
    let root = dir.join("app");
    std::fs::create_dir_all(&root).unwrap();
    git(&root, &["init", "-q"]);
    git(
        &root,
        &["remote", "add", "origin", "git@github.com:acme/app.git"],
    );
    write(
        &root,
        ".ctdd/stories/ST-1/zones.toml",
        "Full = [\"crates/core/src/hlc.rs\"]\nGen = [\"crates/cli/src/x.rs\"]\n",
    );
    write(
        &root,
        "scripts/full-paths.toml",
        "Full = [\"scripts/guard.sh\"]\n",
    );
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-q", "-m", "base"]);
    let base = git(&root, &["rev-parse", "HEAD"]);
    (root.canonicalize().unwrap(), base)
}

fn pr(locator: &str, base: &str, files: &[&str]) -> Pr {
    Pr {
        locator: locator.into(),
        title: "t".into(),
        author: "agent".into(),
        base: "main".into(),
        head_ref: "x".into(),
        head: "f".repeat(40),
        state: PrState::Open,
        draft: false,
        cross_repo: false,
        mergeable: Mergeable::Mergeable,
        merge_state: "clean".into(),
        checks: CheckState::Success,
        items: vec![],
        review: String::new(),
        roles: vec![Role::ReviewRequested],
        additions: 1,
        deletions: 0,
        updated_at: "2026-12-07T10:00:00Z".into(),
        merge_sha: None,
        files: files.iter().map(|f| f.to_string()).collect(),
        changed_files: files.len() as u64,
        paths_truncated: false,
        base_oid: base.into(),
        body_hash: String::new(),
    }
}

struct Fixture {
    dir: PathBuf,
    root: PathBuf,
    base: String,
    store: SqliteStore,
    clock: SimClock,
}

fn fixture(tag: &str) -> Fixture {
    let dir = std::env::temp_dir().join(format!("anvil-triage-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let (root, base) = clone_at(&dir);
    let store = crate::store::open(&dir.join("s.db")).expect("store");
    Fixture {
        dir,
        root,
        base,
        store,
        clock: SimClock::new(5_000),
    }
}

fn text(s: &str) -> Value {
    Value::Str(s.into())
}

fn field<'a>(v: &'a Value, k: &str) -> Option<&'a Value> {
    match v {
        Value::Object(m) => m.get(k),
        _ => None,
    }
}

impl Fixture {
    /// Writes a record of module `diff`, as `diff.summarize` does.
    fn diff_record(&self, category: &str, id: &str, name: &str, value: &[u8]) {
        let view = ModuleStore::new(&self.store, "diff", Author::UiUser, &self.clock);
        let change = (category.into(), id.into(), Change::field(name, value));
        block_on(view.apply(&[change]))
            .expect("store")
            .expect("written");
    }

    fn register(&self) {
        let path = self.root.to_string_lossy().into_owned();
        self.diff_record("clone", "acme/app", "path", path.as_bytes());
    }

    fn call(&self, modules: &Modules, name: &str, input: &[(&str, &str)]) -> Value {
        let action = modules::catalog(modules, |_| true)
            .expect("catalogue")
            .actions()
            .iter()
            .find(|a| a.name == name)
            .expect("action")
            .clone();
        let input = Value::Object(
            input
                .iter()
                .map(|(k, v)| (k.to_string(), text(v)))
                .collect(),
        );
        crate::call::execute(
            &action,
            input,
            Author::UiUser,
            Principal::Pilot,
            modules,
            &self.store,
            &self.clock,
        )
        .expect("action")
    }

    /// The rows `prs.list` answers once these pull requests are refreshed.
    fn rows(&self, prs: Vec<Pr>) -> Vec<Value> {
        let sim = SimPullForge::default();
        sim.sign_in("emp");
        let listing = Listing {
            viewer: "emp".into(),
            prs,
            truncated: false,
        };
        sim.set_listing("emp", listing);
        let modules: Modules = vec![Box::new(crate::modules::prs::Prs::new(sim))];
        let env = [("environment", "employer")];
        self.call(&modules, "prs.account.set", &[env[0], ("login", "emp")]);
        self.call(&modules, "prs.refresh", &env);
        match field(&self.call(&modules, "prs.list", &env), "prs") {
            Some(Value::List(rows)) => rows.clone(),
            other => panic!("no rows: {other:?}"),
        }
    }
}

/// `(locator, zone, impact)` of each row, in answer order.
fn zones(rows: &[Value]) -> Vec<(String, String, String)> {
    let get = |r: &Value, k: &str| match field(r, k) {
        Some(Value::Str(s)) => s.clone(),
        other => panic!("{k}: {other:?}"),
    };
    rows.iter()
        .map(|r| (get(r, "locator"), get(r, "zone"), get(r, "impact")))
        .collect()
}

fn row(l: &str, z: &str, i: &str) -> (String, String, String) {
    (l.into(), z.into(), i.into())
}

#[test]
fn zones_of_the_base_tree_give_the_impact_and_the_order() {
    let f = fixture("zones");
    f.register();
    let b = f.base.as_str();
    let rows = f.rows(vec![
        pr("acme/app#1", b, &["crates/cli/src/x.rs"]),
        pr(
            "acme/app#2",
            b,
            &["crates/cli/src/x.rs", "crates/core/src/hlc.rs"],
        ),
        pr("acme/app#3", b, &["crates/cli/src/x.rs", "docs/a.md"]),
        pr("acme/app#4", b, &["scripts/guard.sh"]),
        pr("acme/other#5", b, &["crates/core/src/hlc.rs"]),
        pr("acme/app#6", &"a".repeat(40), &["crates/core/src/hlc.rs"]),
    ]);
    assert_eq!(
        zones(&rows),
        [
            row("acme/app#2", "full", "high"),
            row("acme/app#4", "full", "high"),
            row("acme/app#3", "unknown", "unknown"),
            row("acme/app#6", "unknown", "unknown"),
            row("acme/other#5", "unknown", "unknown"),
            row("acme/app#1", "gen", "low"),
        ]
    );
    // A list read never fetched the missing base commit.
    assert!(!f.root.join(".git/FETCH_HEAD").exists());
    let _ = std::fs::remove_dir_all(&f.dir);
}

#[test]
fn without_a_registered_clone_every_row_is_unknown() {
    let f = fixture("noclone");
    let rows = f.rows(vec![pr("acme/app#1", &f.base, &["crates/core/src/hlc.rs"])]);
    assert_eq!(zones(&rows), [row("acme/app#1", "unknown", "unknown")]);
    assert_eq!(field(&rows[0], "decisions"), None);
    let _ = std::fs::remove_dir_all(&f.dir);
}

#[test]
fn a_row_carries_group_difficulty_crates_and_the_stored_decision_count() {
    let f = fixture("row");
    let decision = |n: u32| SummaryDecision {
        id: format!("d{n}"),
        category: Category::Config,
        summary: format!("s{n}"),
        files: vec!["a.toml".into()],
        locations: vec![],
        risk: Risk::Low,
        coverage: Coverage::Uncovered,
    };
    let summary = Summary {
        head: HEAD.into(),
        base: f.base.clone(),
        rules: vec![],
        zones: vec![],
        zones_lowered: vec![],
        decisions: Some((0..7).map(decision).collect()),
        decisions_error: None,
        impact: None,
        base_refused: Some(false),
        analysis: Some(anvil_diff::analyzers::indexed_version().into()),
    };
    f.diff_record("summary", HEAD, "body", &summary.to_body());
    let big = Pr {
        head: HEAD.into(),
        roles: vec![Role::Authored],
        additions: 200,
        deletions: 51,
        ..pr("acme/app#1", &f.base, &["crates/a/x.rs", "crates/b/y.rs"])
    };
    let rows = f.rows(vec![big.clone()]);
    let want = [
        ("group", Value::Int(2)),
        ("decisions", Value::Int(7)),
        ("difficulty", text("L")),
        ("crates_touched", Value::Int(2)),
    ];
    for (k, v) in want {
        assert_eq!(field(&rows[0], k), Some(&v), "{k}");
    }
    // a summary of another analysis, or one that does not say, gives no count (ST-225)
    for analysis in [Some("1+extractor-0".to_string()), None] {
        let old = Summary {
            analysis,
            ..summary.clone()
        };
        f.diff_record("summary", HEAD, "body", &old.to_body());
        let rows = f.rows(vec![big.clone()]);
        assert_eq!(field(&rows[0], "decisions"), None, "{:?}", old.analysis);
    }
    let _ = std::fs::remove_dir_all(&f.dir);
}

#[test]
fn red_ci_comes_first_among_my_pull_requests() {
    let f = fixture("red");
    let mine = |l: &str, checks: CheckState, updated: &str| Pr {
        roles: vec![Role::Authored],
        checks,
        updated_at: updated.into(),
        ..pr(l, &f.base, &[])
    };
    let rows = f.rows(vec![
        mine("acme/app#1", CheckState::Success, "2026-12-09T00:00:00Z"),
        mine("acme/app#2", CheckState::Failure, "2026-12-01T00:00:00Z"),
    ]);
    let order: Vec<_> = rows.iter().map(|r| field(r, "locator").cloned()).collect();
    assert_eq!(order, [Some(text("acme/app#2")), Some(text("acme/app#1"))]);
    let _ = std::fs::remove_dir_all(&f.dir);
}
