//! ST-225 step B: one comparison per merge base (`docs/decisions/review-precompute.md`). The forge facts go
//! through the real `with_forge`, on snapshots written as `prs.refresh` leaves them.

use std::path::{Path, PathBuf};
use std::process::Command;

use anvil_codegraph::extract_rust;
use anvil_core::{
    ActionError, Author, Change, Context, Module, ModuleStore, Position, Principal, SimClock,
    Store, Value, encode,
};
use anvil_diff::analyzers;
use anvil_diff::comparison::{self, Outcome, Versions, build_with};
use anvil_diff::model::{Comparison, Limit};
use anvil_sqlite::SqliteStore;
use anvil_sqlite::prepared::Prepared;

use super::diff_prepared::{FILE, Kept, listed, versions_text};
use super::{Diff, with_forge};
use crate::store::{block_on, wait};

const PR: &str = "o/r#7";
const PLANTED: &str = "planted by the test";

fn git(dir: &Path, args: &[&str]) -> String {
    let o = Command::new("git")
        .current_dir(dir)
        .args(["-c", "user.name=t", "-c", "user.email=t@t"])
        .args(["-c", "commit.gpgsign=false", "-c", "gc.auto=0"])
        .args(args)
        .output()
        .unwrap();
    assert!(o.status.success(), "git {args:?}: {o:?}");
    String::from_utf8_lossy(&o.stdout).trim().to_string()
}

fn commit(dir: &Path, files: &[(&str, &str)]) -> String {
    for (p, text) in files {
        let p = dir.join(p);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-q", "--allow-empty", "-m", "c"]);
    git(dir, &["rev-parse", "HEAD"])
}

fn s(x: &str) -> Value {
    Value::Str(x.into())
}

fn obj(kv: &[(&str, Value)]) -> Value {
    Value::Object(kv.iter().map(|(k, v)| (k.to_string(), v.clone())).collect())
}

fn at<'a>(v: &'a Value, path: &str) -> Option<&'a Value> {
    path.split('.').try_fold(v, |v, k| match v {
        Value::Object(m) => m.get(k),
        _ => None,
    })
}

fn open(dir: &Path, name: &str) -> SqliteStore {
    crate::store::open(&dir.join(name)).unwrap()
}

/// `main` at `base`; the pull request adds `mid`, then `head`.
struct Fx {
    dir: PathBuf,
    repo: PathBuf,
    store: SqliteStore,
    clock: SimClock,
    base: String,
    mid: String,
    head: String,
}

fn fixture(tag: &str) -> Fx {
    let dir = std::env::temp_dir().join(format!("anvil-kept-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let repo = dir.join("clone");
    std::fs::create_dir_all(&repo).unwrap();
    let repo = repo.canonicalize().unwrap();
    git(&repo, &["init", "-q", "-b", "main"]);
    git(
        &repo,
        &["remote", "add", "origin", "https://github.com/o/r"],
    );
    let base = commit(
        &repo,
        &[
            (
                "Cargo.toml",
                "[package]\nname = \"x\"\nversion = \"0.1.0\"\n",
            ),
            ("src/lib.rs", "pub mod a;\npub mod b;\n"),
            ("src/a.rs", "pub fn one() -> u32 {\n    1\n}\n"),
            (
                "src/b.rs",
                "pub fn uses() -> u32 {\n    crate::a::one()\n}\n",
            ),
        ],
    );
    git(&repo, &["switch", "-q", "-c", "feat"]);
    let mid = commit(&repo, &[("src/a.rs", "pub fn one() -> u32 {\n    2\n}\n")]);
    let two = "pub fn one() -> u32 {\n    2\n}\n\npub fn two() {}\n";
    let head = commit(&repo, &[("src/a.rs", two), ("notes.md", "a note\n")]);
    let store = open(&dir, "s.db");
    let fx = Fx {
        clock: SimClock::new(1_000_000),
        dir,
        repo,
        store,
        base,
        mid,
        head,
    };
    fx.clone_in(&fx.store);
    fx.lists(&[(PR, &fx.head, "open")], false);
    fx
}

impl Fx {
    fn clone_in(&self, store: &SqliteStore) {
        let view = ModuleStore::new(store, "diff", Author::UiUser, &self.clock);
        let path = Change::field("path", self.repo.to_string_lossy().as_bytes());
        block_on(view.apply(&[("clone".into(), "o/r".into(), path)]))
            .unwrap()
            .unwrap();
    }

    /// The snapshot of `personal`: `(locator, head, state)` rows on `main`.
    fn lists(&self, rows: &[(&str, &str, &str)], truncated: bool) {
        self.lists_in(&self.store, rows, truncated);
    }

    fn lists_in(&self, store: &SqliteStore, rows: &[(&str, &str, &str)], truncated: bool) {
        self.lists_of(store, "personal", "5000", rows, truncated);
    }

    fn lists_of(
        &self,
        store: &SqliteStore,
        environment: &str,
        fetched_at: &str,
        rows: &[(&str, &str, &str)],
        truncated: bool,
    ) {
        let rows = rows.iter().map(|(locator, head, state)| {
            obj(&[
                ("locator", s(locator)),
                ("head", s(head)),
                ("base", s("main")),
                ("base_oid", s(&self.base)),
                ("state", s(state)),
            ])
        });
        let body = encode(&obj(&[
            ("prs", Value::List(rows.collect())),
            ("truncated", Value::Bool(truncated)),
        ]));
        let put = |category: &str, field: &str, text: &str| {
            let change = Change::field(field, text.as_bytes());
            (category.to_string(), environment.to_string(), change)
        };
        let view = ModuleStore::new(store, "prs", Author::System, &self.clock);
        block_on(view.apply(&[
            put("account", "login", "me"),
            put("snapshot", "account", "me"),
            put("snapshot", "body", &body),
            put("snapshot", "fetched_at", fetched_at),
        ]))
        .unwrap()
        .unwrap();
    }

    /// `diff.report` as the dispatcher runs it.
    fn report_in(&self, store: &SqliteStore, pr: &str, head: &str) -> Value {
        self.asked(store, obj(&[("pr", s(pr)), ("head", s(head))]))
            .unwrap()
    }

    fn asked(&self, store: &SqliteStore, asked: Value) -> Result<Value, ActionError> {
        let ctx = Context {
            author: Author::UiUser,
            clock: &self.clock,
            store: ModuleStore::new(store, "diff", Author::UiUser, &self.clock),
            ai: None,
            principal: Principal::Pilot,
            projects: &[],
        };
        let input = with_forge("diff.report", asked, store);
        block_on(Diff.execute("diff.report", input, &ctx)).unwrap()
    }

    fn report(&self) -> Value {
        self.report_in(&self.store, PR, &self.head)
    }

    fn kept_by(&self, store: &SqliteStore, pr: &str, merge_base: &str, head: &str) -> Option<Kept> {
        let input = obj(&[("prepared", listed(store)?)]);
        Kept::of(&input, &self.dir, pr, &versions(), merge_base, head)
    }

    fn kept(&self, pr: &str, merge_base: &str, head: &str) -> Kept {
        self.kept_by(&self.store, pr, merge_base, head)
            .expect("a place in the file")
    }

    fn entry(&self, pr: &str, merge_base: &str, head: &str) -> Option<Outcome> {
        self.kept(pr, merge_base, head).read(&self.base)
    }

    /// Alters the entry of the pull request in a way no build does, under a valid fingerprint.
    fn plant(&self) {
        let Some(Outcome::Built(mut c)) = self.entry(PR, &self.base, &self.head) else {
            panic!("the comparison was kept")
        };
        c.analyzers[0].limits.push(Limit {
            code: "test".into(),
            text: PLANTED.into(),
        });
        self.kept(PR, &self.base, &self.head)
            .write(&Outcome::Built(c));
    }

    fn main_at(&self, commit: &str) {
        git(&self.repo, &["update-ref", "refs/heads/main", commit]);
    }

    /// A commit of `main` alone, on top of where it is: the merge base stays.
    fn main_moves(&self) -> String {
        let tree = git(&self.repo, &["rev-parse", "main^{tree}"]);
        let next = git(
            &self.repo,
            &["commit-tree", &tree, "-p", "main", "-m", "side"],
        );
        self.main_at(&next);
        next
    }

    /// Every write of the store.
    fn log(&self) -> Vec<String> {
        let all = wait(self.store.writes_since(Position::START)).unwrap();
        all.iter().map(|w| format!("{w:?}")).collect()
    }

    fn file(&self) -> PathBuf {
        self.dir.join(FILE)
    }
}

fn versions() -> Versions {
    let all = analyzers::all();
    let refs: Vec<&dyn comparison::Analyzer> = all.iter().map(|a| a.as_ref()).collect();
    Versions::of(&refs)
}

fn comparison_in(report: &Value) -> Comparison {
    Comparison::from_value(at(report, "comparison").expect("a comparison")).unwrap()
}

fn planted(report: &Value) -> bool {
    encode(report).contains(PLANTED)
}

#[test]
fn when_only_main_moved_the_kept_comparison_is_served_and_nothing_is_analysed() {
    let f = fixture("moved");
    assert!(!planted(&f.report()));
    f.plant();
    let main = f.main_moves();
    let r = f.report();
    assert!(planted(&r), "it came from the entry");
    assert!(at(&r, "id").is_some(), "it is the current report");
    let c = comparison_in(&r);
    assert_eq!(
        (c.base.requested_oid.as_str(), c.base.resolved.as_str()),
        (main.as_str(), f.base.as_str())
    );
    assert_eq!(c.key, comparison::key(&versions(), &main, &f.head));
    // and again after another move
    f.main_moves();
    assert!(planted(&f.report()));
}

#[test]
fn a_comparison_from_an_entry_is_a_fresh_one_byte_for_byte() {
    let f = fixture("bytes");
    f.report();
    let main = f.main_moves();
    let served = comparison::encode(&comparison_in(&f.report()));
    let all = analyzers::all();
    let refs: Vec<&dyn comparison::Analyzer> = all.iter().map(|a| a.as_ref()).collect();
    let fresh = build_with(&f.repo, &main, &f.head, &refs, &extract_rust).unwrap();
    let Outcome::Built(fresh) = fresh else {
        panic!("built")
    };
    assert_eq!(served, comparison::encode(&fresh));
    assert!(
        !fresh.observations.is_empty(),
        "the analyzers had something to say"
    );
    let Some(Outcome::Built(kept)) = f.kept(PR, &f.base, &f.head).read(&main) else {
        panic!("kept")
    };
    assert_eq!(comparison::encode(&kept), comparison::encode(&fresh));
}

#[test]
fn another_merge_base_is_another_analysis_and_replaces_the_entry() {
    let f = fixture("merge-base");
    f.report();
    f.plant();
    f.main_at(&f.mid);
    let r = f.report();
    assert!(!planted(&r));
    assert_eq!(comparison_in(&r).base.resolved, f.mid);
    assert_eq!(f.entry(PR, &f.base, &f.head), None);
    assert!(f.entry(PR, &f.mid, &f.head).is_some());
}

#[test]
fn an_entry_of_other_versions_is_not_served() {
    let v = versions();
    let now = versions_text(&v);
    let mut other = v.clone();
    other.analyzers.insert("rules".into(), "0".into());
    assert_ne!(now, versions_text(&other));
    let mut other = v.clone();
    other.segmentation = "canon-0".into();
    assert_ne!(now, versions_text(&other));
    // the row on disk names the extractor: the same row under another one is a miss
    let f = fixture("versions");
    f.report();
    let owner = f.owner();
    let db = Prepared::open(&f.file(), &owner).unwrap();
    let row = db
        .get(PR, &now, &f.base, &f.head)
        .expect("under these versions");
    let mut other = v.clone();
    other
        .analyzers
        .insert("structural".into(), "1+extractor-3".into());
    let older = versions_text(&other);
    let moved = anvil_sqlite::prepared::Row {
        versions: older,
        ..row
    };
    assert!(db.put(&moved, u64::MAX, &|_, _| true));
    drop(db);
    assert_eq!(f.entry(PR, &f.base, &f.head), None);
}

impl Fx {
    fn owner(&self) -> String {
        match at(&listed(&self.store).expect("listed"), "store") {
            Some(Value::Str(x)) => x.clone(),
            other => panic!("store: {other:?}"),
        }
    }
}

#[test]
fn a_result_made_while_a_git_read_failed_is_not_kept() {
    let f = fixture("passing");
    // `src/b.rs` is unchanged: only the analyzers read it
    let oid = git(&f.repo, &["rev-parse", "HEAD:src/b.rs"]);
    let object = f.repo.join(".git/objects").join(&oid[..2]).join(&oid[2..]);
    let away = f.dir.join("away");
    std::fs::rename(&object, &away).unwrap();
    f.report();
    assert_eq!(f.entry(PR, &f.base, &f.head), None);
    std::fs::rename(&away, &object).unwrap();
    f.main_moves();
    f.report();
    assert!(f.entry(PR, &f.base, &f.head).is_some());
}

#[test]
fn a_new_head_replaces_the_entry_and_an_old_one_is_neither_read_nor_kept() {
    let f = fixture("head");
    f.report();
    f.plant();
    let head = {
        git(&f.repo, &["switch", "-q", "feat"]);
        commit(&f.repo, &[("notes.md", "another note\n")])
    };
    // the forge still says the former head: this one is not current
    f.report_in(&f.store, PR, &head);
    assert!(f.entry(PR, &f.base, &f.head).is_some());
    f.lists(&[(PR, &head, "open")], false);
    // served under its signed key until `main` moves: nothing is written before
    f.main_moves();
    f.report_in(&f.store, PR, &head);
    assert_eq!(f.entry(PR, &f.base, &f.head), None);
    assert!(f.entry(PR, &f.base, &head).is_some());
    f.main_moves();
    assert!(!planted(&f.report()), "the former head is no longer kept");
    assert!(f.entry(PR, &f.base, &head).is_some());
}

#[test]
fn the_file_can_be_deleted_or_damaged_and_the_store_keeps_everything() {
    let f = fixture("deleted");
    let first = f.report();
    let decision = obj(&[("pr", s(PR))]);
    let view = ModuleStore::new(&f.store, "diff", Author::UiUser, &f.clock);
    let body = Change::field("body", encode(&decision).as_bytes());
    block_on(view.apply(&[("review".into(), format!("{PR}/d1"), body)]))
        .unwrap()
        .unwrap();
    let before = f.log();
    std::fs::remove_file(f.file()).unwrap();
    // nothing moved: the same report, and not one write, comparisons included
    assert_eq!(f.report(), first);
    assert_eq!(f.log(), before);
    for damage in [
        None,
        Some(&b"not a database, and long enough to be read as one"[..]),
    ] {
        match damage {
            None => {
                let _ = std::fs::remove_file(f.file());
            }
            Some(bytes) => std::fs::write(f.file(), bytes).unwrap(),
        }
        let before = f.log();
        f.main_moves();
        let r = f.report();
        assert!(at(&r, "id").is_some() && !planted(&r));
        assert_eq!(
            f.log()[..before.len()],
            before[..],
            "nothing already stored moved"
        );
        assert!(f.entry(PR, &f.base, &f.head).is_some(), "made again");
    }
}

#[test]
fn an_entry_that_does_not_hold_together_is_dropped() {
    let f = fixture("sum");
    f.report();
    f.plant();
    let db = Prepared::open(&f.file(), &f.owner()).unwrap();
    let now = versions_text(&versions());
    let good = db.get(PR, &now, &f.base, &f.head).unwrap();
    let altered = |row: anvil_sqlite::prepared::Row| {
        assert!(db.put(&row, u64::MAX, &|_, _| true));
        assert_eq!(f.kept(PR, &row.merge_base, &row.head).read(&f.base), None);
        let left = db.get(PR, &now, &row.merge_base, &row.head);
        assert_eq!(left, None, "dropped, not only skipped");
    };
    let mut bad = good.clone();
    bad.body = bad.body.replace(PLANTED, "altered on disk");
    altered(bad);
    // the text of one place under the name of another
    let mut bad = good.clone();
    bad.merge_base = f.mid.clone();
    altered(bad);
    let mut bad = good.clone();
    bad.sum = String::new();
    altered(bad);
    assert!(db.put(&good, u64::MAX, &|_, _| true));
    assert!(f.entry(PR, &f.base, &f.head).is_some());
}

#[test]
fn a_pull_request_leaves_the_file_when_its_head_moved_or_a_whole_list_no_longer_has_it() {
    let f = fixture("retention");
    let other = "o/r#8";
    f.report();
    let Some(done) = f.entry(PR, &f.base, &f.head) else {
        panic!("kept")
    };
    // `(rows of the list, truncated, is #8 still kept once #7 is written)`
    let (h, m) = (f.head.as_str(), f.mid.as_str());
    type Case<'a> = (&'a [(&'a str, &'a str, &'a str)], bool, bool);
    let cases: [Case; 6] = [
        (&[(PR, h, "open"), ("O/r#8", h, "open")], false, true),
        (&[(PR, h, "open"), (other, m, "open")], false, false),
        (&[(PR, h, "open"), (other, m, "open")], true, false),
        (&[(PR, h, "open")], false, false),
        (&[(PR, h, "open")], true, true),
        (&[(PR, h, "open"), (other, h, "closed")], false, false),
    ];
    for (rows, truncated, stays) in cases {
        f.lists(&[(PR, h, "open"), (other, h, "open")], false);
        f.kept(other, &f.base, h).write(&done);
        assert!(f.entry(other, &f.base, h).is_some());
        f.lists(rows, truncated);
        f.kept(PR, &f.base, h).write(&done);
        let left = f.entry(other, &f.base, h).is_some();
        assert_eq!(left, stays, "{rows:?} truncated {truncated}");
    }
}

#[test]
fn an_account_whose_list_was_never_read_makes_no_list_whole() {
    let f = fixture("accounts");
    let whole = || at(&listed(&f.store).unwrap(), "complete").cloned();
    assert_eq!(whole(), Some(Value::Bool(true)));
    let view = ModuleStore::new(&f.store, "prs", Author::System, &f.clock);
    let login = Change::field("login", b"me-at-work");
    block_on(view.apply(&[("account".into(), "employer".into(), login)]))
        .unwrap()
        .unwrap();
    assert_eq!(whole(), Some(Value::Bool(false)));
}

#[test]
fn the_file_of_another_store_is_neither_read_nor_changed() {
    let f = fixture("other-store");
    f.report();
    f.plant();
    let before = std::fs::read(f.file()).unwrap();
    let second = open(&f.dir, "t.db");
    f.clone_in(&second);
    f.lists_in(&second, &[(PR, &f.head, "open")], false);
    assert!(!planted(&f.report_in(&second, PR, &f.head)));
    assert_eq!(std::fs::read(f.file()).unwrap(), before);
    f.main_moves();
    assert!(planted(&f.report()));
}

#[test]
fn only_that_it_is_too_large_is_kept_of_a_comparison_that_was_not_made() {
    let f = fixture("too-large");
    let too_large = Outcome::Unavailable {
        reason: "comparison_too_large",
    };
    f.kept(PR, &f.base, &f.head).write(&too_large);
    assert_eq!(f.entry(PR, &f.base, &f.head), Some(too_large));
    let r = f.report();
    assert!(
        encode(&r).contains("comparison_too_large"),
        "not built again"
    );
    f.kept(PR, &f.base, &f.head).forget();
    assert_eq!(f.entry(PR, &f.base, &f.head), None);
    f.kept(PR, &f.base, &f.head).write(&Outcome::Unavailable {
        reason: "no_merge_base",
    });
    assert_eq!(f.entry(PR, &f.base, &f.head), None);
}

#[test]
fn what_the_caller_says_of_the_file_is_replaced() {
    let f = fixture("caller");
    let asked = obj(&[("pr", s(PR)), ("prepared", obj(&[("store", s("evil"))]))]);
    let told = with_forge("diff.report", asked.clone(), &f.store);
    assert_eq!(at(&told, "prepared"), listed(&f.store).as_ref());
    let told = with_forge("diff.interpret", asked, &f.store);
    assert_eq!(at(&told, "prepared"), None);
}

#[test]
fn the_git_guards_come_before_what_is_kept() {
    let f = fixture("guards");
    f.report();
    f.main_moves();
    let info = f.repo.join(".git/info");
    std::fs::create_dir_all(&info).unwrap();
    std::fs::write(info.join("attributes"), "*.rs -diff\n").unwrap();
    let asked = || obj(&[("pr", s(PR)), ("head", s(&f.head))]);
    let refused = f.asked(&f.store, asked()).unwrap_err();
    assert_eq!(refused.id(), "unsafe_attributes");
    std::fs::remove_file(info.join("attributes")).unwrap();
    assert!(f.asked(&f.store, asked()).is_ok());
}

#[test]
fn what_the_store_holds_is_served_before_what_the_file_keeps() {
    let f = fixture("first");
    f.report();
    f.plant();
    assert!(!planted(&f.report()));
}

#[test]
fn a_report_against_a_base_the_caller_chose_neither_reads_nor_replaces_the_entry() {
    let f = fixture("chosen-base");
    f.report();
    f.plant();
    let main = f.main_moves();
    for base in [&main, &f.mid] {
        let asked = obj(&[
            ("pr", s(PR)),
            ("head", s(&f.head)),
            ("base", s(base)),
            ("base_ref", s("main")),
        ]);
        assert!(!planted(&f.asked(&f.store, asked).unwrap()));
    }
    let Some(Outcome::Built(left)) = f.entry(PR, &f.base, &f.head) else {
        panic!("still kept")
    };
    assert!(comparison::encode(&left).contains(PLANTED));
}

#[test]
fn a_store_that_has_the_name_of_the_file_keeps_nothing_and_loses_nothing() {
    let f = fixture("same-name");
    for name in [FILE, "Comparison-Cache.SQLite"] {
        let dir = f.dir.join(format!("in-{name}"));
        std::fs::create_dir_all(&dir).unwrap();
        let store = open(&dir, name);
        f.clone_in(&store);
        f.lists_in(&store, &[(PR, &f.head, "open")], false);
        assert_eq!(listed(&store), None);
        assert!(at(&f.report_in(&store, PR, &f.head), "id").is_some());
        drop(store);
        let again = open(&dir, name);
        assert!(at(&f.report_in(&again, PR, &f.head), "id").is_some());
        assert!(
            !wait(again.writes_since(Position::START))
                .unwrap()
                .is_empty()
        );
    }
}

#[test]
fn a_store_made_again_under_its_name_finds_its_file() {
    let mut f = fixture("made-again");
    f.report();
    f.plant();
    f.store = open(&f.dir, "elsewhere.db");
    for suffix in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(f.dir.join(format!("s.db{suffix}")));
    }
    f.store = open(&f.dir, "s.db");
    f.clone_in(&f.store);
    f.lists(&[(PR, &f.head, "open")], false);
    assert!(planted(&f.report()));
}

#[test]
fn the_latest_list_of_a_pull_request_says_its_head() {
    let f = fixture("two-lists");
    for (at_ms, head) in [("4000", &f.head), ("6000", &f.mid)] {
        f.lists_of(&f.store, "employer", at_ms, &[(PR, &f.mid, "open")], false);
        let told = listed(&f.store).unwrap();
        let Some(Value::Object(open)) = at(&told, "open") else {
            panic!("open")
        };
        assert_eq!(open.get(PR), Some(&s(head)), "read at {at_ms}");
    }
}
