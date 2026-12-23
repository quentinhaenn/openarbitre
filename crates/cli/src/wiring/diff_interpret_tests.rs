//! ST-207 T-13, T-16 (`02c_wave2b.md`): the current report, the one paid call, its record and its purge.

use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use anvil_core::{
    ActionError, Ai, AiError, Author, Change, Context, LocalBoxFuture, Module, ModuleStore,
    Position, Principal, SimClock, Store, Value, decode, encode,
};
use anvil_diff::account::PrContext;
use anvil_diff::comparison::{self, Analyzer, Outcome};
use anvil_diff::model::{Comparison, Status};
use anvil_diff::stored::Stored;
use anvil_sqlite::SqliteStore;

use super::Diff;
use crate::store::{block_on, wait};

#[path = "../../tests/support/fake_claude.rs"]
mod fake_claude;
use fake_claude::{Fake as Claude, MODEL_ID, Mode};

const DAY: u64 = 86_400_000;

pub(super) fn git(dir: &Path, args: &[&str]) -> String {
    let o = Command::new("git")
        .current_dir(dir)
        .args(["-c", "user.name=t", "-c", "user.email=t@t"])
        .args(["-c", "commit.gpgsign=false"])
        .args(args)
        .output()
        .unwrap();
    assert!(o.status.success(), "git {args:?}");
    String::from_utf8_lossy(&o.stdout).trim().to_string()
}

pub(super) fn commit(dir: &Path, files: &[(&str, &str)]) -> String {
    for (p, text) in files {
        let p = dir.join(p);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }
    git(dir, &["add", "-A", "-f"]);
    git(dir, &["commit", "-q", "--allow-empty", "-m", "c"]);
    git(dir, &["rev-parse", "HEAD"])
}

/// 40 lines, two of them replaced.
pub(super) fn text(five: &str, thirty: &str) -> String {
    (1..=40)
        .map(|i| match i {
            5 => format!("{five}\n"),
            30 => format!("{thirty}\n"),
            _ => format!("line {i}\n"),
        })
        .collect()
}

pub(super) fn s(x: &str) -> Value {
    Value::Str(x.into())
}

pub(super) fn obj(kv: &[(&str, Value)]) -> Value {
    Value::Object(kv.iter().map(|(k, v)| (k.to_string(), v.clone())).collect())
}

/// `v.a.b`; panics when absent.
pub(super) fn at<'a>(v: &'a Value, path: &str) -> &'a Value {
    opt(v, path).unwrap_or_else(|| panic!("no {path}"))
}

pub(super) fn opt<'a>(v: &'a Value, path: &str) -> Option<&'a Value> {
    path.split('.').try_fold(v, |v, k| match v {
        Value::Object(m) => m.get(k),
        _ => None,
    })
}

pub(super) fn txt(v: &Value, path: &str) -> String {
    match at(v, path) {
        Value::Str(x) => x.clone(),
        other => panic!("{path}: {other:?}"),
    }
}

pub(super) fn list<'a>(v: &'a Value, path: &str) -> &'a [Value] {
    match at(v, path) {
        Value::List(l) => l,
        other => panic!("{path}: {other:?}"),
    }
}

pub(super) fn decisions(v: &Value) -> Vec<String> {
    let l = list(v, "report.decisions");
    l.iter().map(|d| txt(d, "id")).collect()
}

/// What the forge last said of the pull request (the wiring reads it from the snapshot).
#[derive(Clone)]
pub(super) struct Forge {
    pub(super) head: String,
    pub(super) base: String,
    pub(super) base_ref: String,
    pub(super) body_hash: String,
}

pub(super) struct Fx {
    pub(super) dir: PathBuf,
    pub(super) repo: PathBuf,
    pub(super) store: SqliteStore,
    pub(super) clock: SimClock,
    pub(super) base: String,
    pub(super) h1: String,
    pub(super) h2: String,
    pub(super) forge: RefCell<Option<Forge>>,
}

/// `H1` changes lines 5 and 30 of `src/a.txt`; `H2` changes line 30 again.
pub(super) fn fixture(tag: &str) -> Fx {
    fixture_in(tag, &[])
}

/// `fixture` with `more` files in the base commit, so both sides hold them.
pub(super) fn fixture_in(tag: &str, more: &[(&str, &str)]) -> Fx {
    let dir = std::env::temp_dir().join(format!("anvil-t13-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let repo = dir.join("clone");
    std::fs::create_dir_all(&repo).unwrap();
    let repo = repo.canonicalize().unwrap();
    git(&repo, &["init", "-q", "-b", "main"]);
    git(
        &repo,
        &["remote", "add", "origin", "https://github.com/o/r"],
    );
    let a = text("line 5", "line 30");
    let base = commit(&repo, &[&[("src/a.txt", a.as_str())][..], more].concat());
    git(&repo, &["switch", "-q", "-c", "feat"]);
    let h1 = commit(&repo, &[("src/a.txt", &text("five", "thirty"))]);
    let h2 = commit(&repo, &[("src/a.txt", &text("five", "THIRTY"))]);
    let store = crate::store::open(&dir.join("s.db")).unwrap();
    let fx = Fx {
        forge: RefCell::new(Some(Forge {
            head: h1.clone(),
            base: base.clone(),
            base_ref: "main".into(),
            body_hash: "b1".into(),
        })),
        clock: SimClock::new(1_000_000),
        dir,
        repo,
        store,
        base,
        h1,
        h2,
    };
    let path = fx.repo.to_string_lossy().into_owned();
    fx.write("clone", "o/r", "path", &path);
    fx
}

impl Fx {
    pub(super) fn view(&self) -> ModuleStore<'_, SqliteStore> {
        ModuleStore::new(&self.store, "diff", Author::UiUser, &self.clock)
    }

    pub(super) fn write(&self, category: &str, id: &str, field: &str, text: &str) {
        let change = Change::field(field, text.as_bytes());
        block_on(self.view().apply(&[(category.into(), id.into(), change)]))
            .unwrap()
            .unwrap();
    }

    pub(super) fn move_to(&self, head: &str) {
        self.forge.borrow_mut().as_mut().unwrap().head = head.into();
    }

    /// The action as the dispatch calls it: `data_dir` and `forge` are added by the wiring.
    pub(super) fn call(
        &self,
        name: &str,
        input: Value,
        ai: Option<&dyn Ai>,
    ) -> Result<Value, ActionError> {
        let Value::Object(mut m) = input else {
            panic!()
        };
        m.insert("data_dir".into(), s(&self.dir.to_string_lossy()));
        if let Some(f) = self.forge.borrow().as_ref() {
            let facts = [
                ("head", s(&f.head)),
                ("base_ref", s(&f.base_ref)),
                ("base_oid", s(&f.base)),
                ("body_hash", s(&f.body_hash)),
            ];
            m.insert("forge".into(), obj(&facts));
        }
        let ctx = Context {
            author: Author::UiUser,
            clock: &self.clock,
            store: self.view(),
            ai,
            principal: Principal::Pilot,
            projects: &[],
        };
        block_on(Diff.execute(name, Value::Object(m), &ctx)).unwrap()
    }

    pub(super) fn report_of(&self, pr: &str, head: &str) -> Value {
        let input = obj(&[("pr", s(pr)), ("head", s(head))]);
        self.call("diff.report", input, None).unwrap()
    }

    pub(super) fn report(&self, head: &str) -> Value {
        self.report_of("o/r#7", head)
    }

    fn interpret(&self, id: &str, again: bool, ai: &Fake) -> Result<Value, ActionError> {
        let input = [
            ("pr", s("o/r#7")),
            ("report", s(id)),
            ("again", Value::Bool(again)),
        ];
        self.call("diff.interpret", obj(&input), Some(ai))
    }

    /// `(id, body or fields as text)` of the present records of a category.
    pub(super) fn records(&self, category: &str) -> Vec<(String, anvil_core::RecordState)> {
        let all = wait(self.view().records(category)).unwrap();
        all.into_iter()
            .filter(|(_, st)| matches!(st.status, anvil_core::Status::Present))
            .collect()
    }

    pub(super) fn current(&self) -> Option<String> {
        let all = self.records("current");
        assert!(all.len() <= 1, "{all:?}");
        all.first().and_then(|(_, st)| st.text("report"))
    }

    pub(super) fn writes(&self) -> usize {
        wait(self.store.writes_since(Position::START))
            .unwrap()
            .len()
    }

    pub(super) fn runs(&self) -> Vec<Value> {
        let all = self.records("interpretation-run");
        all.iter()
            .map(|(_, st)| decode(&st.text("body").unwrap()).unwrap())
            .collect()
    }

    pub(super) fn requests(&self) -> Vec<PathBuf> {
        let Ok(dir) = std::fs::read_dir(self.dir.join("interpretation")) else {
            return vec![];
        };
        dir.map(|e| e.unwrap().path()).collect()
    }
}

type During<'a> = Box<dyn Fn() + 'a>;

/// Counts its calls and explains the changed lines of `src/a.txt` whose number is in `lines`.
struct Fake<'a> {
    calls: Cell<usize>,
    seen: RefCell<Vec<Value>>,
    lines: Vec<i64>,
    fails: Option<AiError>,
    failure: Option<&'static str>,
    during: Option<During<'a>>,
}

fn fake<'a>(lines: &[i64]) -> Fake<'a> {
    Fake {
        calls: Cell::new(0),
        seen: RefCell::new(vec![]),
        lines: lines.to_vec(),
        fails: None,
        failure: None,
        during: None,
    }
}

impl Fake<'_> {
    fn answer(&self, request: &Value) -> Value {
        let told = |n: &i64| {
            let cited: Vec<Value> = list(request, "items")
                .iter()
                .filter(|i| txt(i, "kind") == "fragment" && at(i, "line") == &Value::Int(*n))
                .map(|i| at(i, "id").clone())
                .collect();
            let stmt = |t: &str| obj(&[("text", s(t)), ("basis", s("inferred"))]);
            let none = || Value::List(vec![]);
            obj(&[
                ("id", s(&format!("d-line-{n}"))),
                ("category", s("behaviour")),
                ("importance", s("normal")),
                ("before", stmt("old state")),
                ("after", stmt("new state")),
                ("rationale", s("unknown")),
                ("alternatives", none()),
                ("risks", none()),
                ("questions", none()),
                ("fragments", Value::List(cited)),
                ("evidence", none()),
            ])
        };
        let all = self.lines.iter().map(told).collect();
        obj(&[("schema", Value::Int(1)), ("decisions", Value::List(all))])
    }
}

impl Ai for Fake<'_> {
    fn complete<'a>(
        &'a self,
        request: &'a Value,
        _timeout_ms: u64,
    ) -> LocalBoxFuture<'a, Result<Value, AiError>> {
        self.calls.set(self.calls.get() + 1);
        self.seen.borrow_mut().push(request.clone());
        if let Some(f) = &self.during {
            f();
        }
        let r = match self.fails {
            Some(e) => Err(e),
            None => {
                let attempt = obj(&[
                    ("n", Value::Int(1)),
                    ("outcome", s("ok")),
                    ("duration_ms", Value::Int(1200)),
                    ("cost", obj(&[("microusd", Value::Int(4200))])),
                ]);
                let mut meta = vec![
                    ("attempts", Value::List(vec![attempt])),
                    ("cost", Value::Int(4200)),
                    ("model_id", s("model-x")),
                    ("claude_version", s("2.1.0")),
                ];
                match self.failure {
                    Some(f) => {
                        meta.push(("failure", s(f)));
                        Ok(obj(&[("meta", obj(&meta))]))
                    }
                    None => Ok(obj(&[
                        ("answer", self.answer(request)),
                        ("meta", obj(&meta)),
                    ])),
                }
            }
        };
        Box::pin(async move { r })
    }
}

// ---- the current report (S1 to S8)

#[test]
fn the_report_of_the_forge_head_is_stored_once_and_served_again() {
    let fx = fixture("served");
    let first = fx.report(&fx.h1);
    let id = txt(&first, "id");
    assert_eq!(fx.current(), Some(id.clone()));
    let writes = fx.writes();
    assert_eq!(fx.report(&fx.h1), first);
    assert_eq!(fx.writes(), writes, "the second read wrote");
    assert_eq!(fx.records("report").len(), 1);
}

#[test]
fn another_head_an_unknown_pull_request_or_another_base_moves_nothing() {
    let fx = fixture("aside");
    let id = txt(&fx.report(&fx.h1), "id");
    let other = fx.report(&fx.h2);
    assert_eq!(opt(&other, "id"), None);
    assert_eq!(txt(&other, "report.head"), fx.h2);
    let based = |base: &str, name: &str| {
        let input = obj(&[
            ("pr", s("o/r#7")),
            ("head", s(&fx.h1)),
            ("base", s(base)),
            ("base_ref", s(name)),
        ]);
        fx.call("diff.report", input, None).unwrap()
    };
    assert_eq!(opt(&based(&fx.h2, "main"), "id"), None);
    assert_eq!(opt(&based(&fx.base, "release"), "id"), None);
    assert_eq!(txt(&based(&fx.base, "main"), "id"), id);
    *fx.forge.borrow_mut() = None;
    assert_eq!(opt(&fx.report(&fx.h1), "id"), None);
    assert_eq!(fx.current(), Some(id));
    assert_eq!(fx.records("report").len(), 1);
}

#[test]
fn a_default_branch_that_is_not_the_base_of_the_pull_request_moves_nothing() {
    let fx = fixture("trunk");
    git(&fx.repo, &["branch", "-q", "trunk", &fx.base]);
    git(
        &fx.repo,
        &["update-ref", "refs/remotes/origin/main", &fx.base],
    );
    assert_eq!(
        txt(&fx.report(&fx.h1), "report.base.requested_ref"),
        "origin/main"
    );
    assert!(fx.current().is_some(), "origin/main is the base ref main");
    let fx = fixture("trunk2");
    let input = obj(&[
        ("pr", s("o/r#7")),
        ("head", s(&fx.h1)),
        ("data_dir", s(&fx.dir.to_string_lossy())),
        (
            "forge",
            obj(&[
                ("head", s(&fx.h1)),
                ("base_ref", s("release")),
                ("base_oid", s(&fx.base)),
            ]),
        ),
    ]);
    let ctx = Context {
        author: Author::UiUser,
        clock: &fx.clock,
        store: fx.view(),
        ai: None,
        principal: Principal::Pilot,
        projects: &[],
    };
    let out = block_on(Diff.execute("diff.report", input, &ctx))
        .unwrap()
        .unwrap();
    assert_eq!(opt(&out, "id"), None);
    assert_eq!(fx.current(), None);
}

#[test]
fn the_case_of_the_repository_name_makes_no_second_pull_request() {
    let fx = fixture("case");
    fx.report_of("o/r#7", &fx.h1);
    fx.move_to(&fx.h2);
    fx.report_of("O/R#7", &fx.h2);
    let all = fx.records("current");
    assert_eq!(all.len(), 1, "{all:?}");
    assert_eq!(all[0].0, "o/r#7");
}

#[test]
fn a_reset_to_an_older_head_keeps_what_was_decided_in_between() {
    let fx = fixture("reset");
    let ai = fake(&[5]);
    let first = txt(&fx.report(&fx.h1), "id");
    let told = fx.interpret(&first, false, &ai).unwrap();
    assert!(decisions(&told).contains(&"d-line-5".into()));
    fx.move_to(&fx.h2);
    let second = fx.report(&fx.h2);
    assert!(
        decisions(&second).contains(&"d-line-5".into()),
        "{second:?}"
    );
    let more = fake(&[30]);
    let told = fx.interpret(&txt(&second, "id"), false, &more).unwrap();
    assert!(decisions(&told).contains(&"d-line-30".into()));
    fx.move_to(&fx.h1);
    let back = fx.report(&fx.h1);
    assert_ne!(txt(&back, "id"), first);
    assert_eq!(fx.current(), Some(txt(&back, "id")));
    assert!(decisions(&back).contains(&"d-line-5".into()));
    let withdrawn = list(&back, "report.withdrawn").iter().map(|w| txt(w, "id"));
    let known: BTreeSet<String> = withdrawn.chain(decisions(&back)).collect();
    assert!(known.contains("d-line-30"), "{known:?}");
}

#[test]
fn an_interpreted_report_is_what_the_next_read_serves() {
    let fx = fixture("told");
    let id = txt(&fx.report(&fx.h1), "id");
    let told = fx.interpret(&id, false, &fake(&[5])).unwrap();
    let read = fx.report(&fx.h1);
    assert_eq!(at(&read, "report"), at(&told, "report"));
    assert_eq!(txt(&read, "id"), txt(&told, "id"));
    assert_eq!(txt(&read, "report.profile"), "enriched");
}

/// The codes and texts of the limits of an answer.
fn limits(v: &Value) -> Vec<(String, String)> {
    let l = list(v, "report.limits").iter();
    l.map(|x| (txt(x, "code"), txt(x, "text"))).collect()
}

#[test]
fn an_unreadable_record_never_stops_the_report_and_is_named() {
    let fx = fixture("broken");
    let id = txt(&fx.report(&fx.h1), "id");
    let (key, _) = fx.records("report").remove(0);
    fx.write("report", &key, "body", "{\"report\":1}");
    for head in [fx.h1.clone(), fx.h2.clone()] {
        fx.move_to(&head);
        let out = fx.report(&head);
        assert_eq!(opt(&out, "id"), None);
        assert_eq!(txt(&out, "report.head"), head);
        let told = limits(&out);
        let named =
            |(code, text): &(String, String)| code == "report_unreadable" && text.contains(&id);
        assert_eq!(told.iter().filter(|l| named(l)).count(), 1, "{told:?}");
    }
    assert_eq!(fx.current(), Some(id.clone()));
    fx.move_to(&fx.h1);
    let ai = fake(&[5]);
    let e = fx.interpret(&id, false, &ai).unwrap_err();
    assert_eq!((e.id(), ai.calls.get()), ("report_unreadable", 0));
    let problems = wait(Diff.revalidate(&[("report".into(), key)], &fx.view())).unwrap();
    let found: Vec<&str> = problems.iter().map(|p| p.id.as_str()).collect();
    assert_eq!(found, ["report_unreadable"]);
}

/// The current report as if an analyzer had failed in it: same id, its comparison inside.
fn with_a_failed_analyzer(fx: &Fx) {
    let id = fx.current().unwrap();
    let all = fx.records("report");
    let (key, st) = all.iter().find(|(k, _)| k.ends_with(&id)).unwrap();
    let mut kept = Stored::from_value(&decode(&st.text("body").unwrap()).unwrap()).unwrap();
    let (_, st) = fx.records("comparison").remove(0);
    let c = decode(&st.text("body").unwrap()).unwrap();
    let mut c = Comparison::from_value(&c).unwrap();
    c.analyzers[0].status = Status::Failed;
    kept.comparison = Some(c);
    kept.report.status = "partial".into();
    fx.write("report", key, "body", &encode(&kept.to_value()));
}

#[test]
fn a_report_with_a_failed_analyzer_is_composed_again_once_none_fails() {
    let fx = fixture("retry");
    let id = txt(&fx.report(&fx.h1), "id");
    let told = txt(&fx.interpret(&id, false, &fake(&[5])).unwrap(), "id");
    with_a_failed_analyzer(&fx);
    let again = fx.report(&fx.h1);
    assert_eq!(txt(&again, "report.status"), "complete");
    assert_ne!(txt(&again, "id"), told);
    assert_eq!(fx.current(), Some(txt(&again, "id")));
    assert!(decisions(&again).contains(&"d-line-5".into()));
}

#[test]
fn a_report_with_its_own_comparison_is_followed_without_the_stored_one() {
    let fx = fixture("own-cmp");
    let id = txt(&fx.report(&fx.h1), "id");
    fx.interpret(&id, false, &fake(&[5])).unwrap();
    with_a_failed_analyzer(&fx);
    let (key, _) = fx.records("comparison").remove(0);
    block_on(
        fx.view()
            .apply(&[("comparison".into(), key, Change::Delete)]),
    )
    .unwrap()
    .unwrap();
    fx.move_to(&fx.h2);
    let next = fx.report(&fx.h2);
    assert!(opt(&next, "id").is_some());
    assert!(decisions(&next).contains(&"d-line-5".into()));
}

#[test]
fn a_reset_undone_brings_back_the_decisions_with_their_text() {
    let fx = fixture("undone");
    fx.report(&fx.h1);
    fx.move_to(&fx.h2);
    let second = txt(&fx.report(&fx.h2), "id");
    let told = fx.interpret(&second, false, &fake(&[30])).unwrap();
    let of = |v: &Value| {
        let mut l = list(v, "report.decisions").iter();
        l.find(|d| txt(d, "id") == "d-line-30").cloned()
    };
    let before = of(&told).unwrap();
    fx.move_to(&fx.h1);
    let meanwhile = of(&fx.report(&fx.h1)).unwrap();
    assert_ne!(txt(&meanwhile, "after.text"), "new state");
    fx.move_to(&fx.h2);
    let back = fx.report(&fx.h2);
    assert_eq!(of(&back), Some(before));
    let gone: Vec<String> = list(&back, "report.withdrawn")
        .iter()
        .map(|w| txt(w, "id"))
        .collect();
    assert!(!gone.contains(&"d-line-30".into()), "{gone:?}");
    let asks = |(code, text): &(String, String)| {
        code == "reinterpretation_needed" && text.contains("d-line-30")
    };
    assert!(!limits(&back).iter().any(asks), "{:?}", limits(&back));
}

#[test]
fn a_change_undone_then_made_again_brings_back_its_decision() {
    let fx = fixture("redone");
    let id = txt(&fx.report(&fx.h1), "id");
    let told = fx.interpret(&id, false, &fake(&[5])).unwrap();
    let of = |v: &Value| {
        let mut l = list(v, "report.decisions").iter();
        l.find(|d| txt(d, "id") == "d-line-5").cloned()
    };
    git(&fx.repo, &["checkout", "-q", "--detach", &fx.base]);
    let without = commit(&fx.repo, &[("src/a.txt", &text("line 5", "thirty"))]);
    fx.move_to(&without);
    let next = fx.report(&without);
    assert_eq!(of(&next), None);
    let gone = |v: &Value| {
        let l = list(v, "report.withdrawn").iter();
        l.map(|w| txt(w, "id")).collect::<Vec<_>>()
    };
    assert_eq!(gone(&next), ["d-line-5"]);
    fx.move_to(&fx.h1);
    let back = fx.report(&fx.h1);
    assert_eq!(of(&back), of(&told));
    assert_eq!(gone(&back), Vec::<String>::new());
}

#[test]
fn a_report_too_large_in_between_loses_no_decision() {
    let fx = fixture("large");
    let id = txt(&fx.report(&fx.h1), "id");
    fx.interpret(&id, false, &fake(&[5])).unwrap();
    let many: Vec<(String, &str)> = (0..301).map(|i| (format!("m/{i}.txt"), "x\n")).collect();
    let files: Vec<(&str, &str)> = many.iter().map(|(p, t)| (p.as_str(), *t)).collect();
    let large = commit(&fx.repo, &files);
    fx.move_to(&large);
    let out = fx.report(&large);
    assert_eq!(txt(&out, "report.status"), "unavailable");
    assert_eq!(fx.current(), Some(txt(&out, "id")));
    let e = fx
        .interpret(&txt(&out, "id"), false, &fake(&[]))
        .unwrap_err();
    assert_eq!(e.id(), "nothing_to_interpret");
    fx.move_to(&fx.h2);
    let next = fx.report(&fx.h2);
    assert!(decisions(&next).contains(&"d-line-5".into()));
}

#[test]
fn a_slow_report_of_another_head_does_not_replace_a_newer_one() {
    let fx = fixture("slow");
    let first = txt(&fx.report(&fx.h1), "id");
    fx.move_to(&fx.h2);
    let second = txt(&fx.report(&fx.h2), "id");
    git(&fx.repo, &["checkout", "-q", "--detach", &fx.base]);
    let third = commit(&fx.repo, &[("src/a.txt", &text("5", "line 30"))]);
    // The slow one starts while `first` is current, and waits for the lock.
    fx.write("current", "o/r#7", "report", &first);
    fx.write("current", "o/r#7", "decided", &first);
    let held = std::fs::File::create(fx.dir.join("diff-report.lock")).unwrap();
    held.lock().unwrap();
    let (dir, base) = (fx.dir.clone(), fx.base.clone());
    let late = std::thread::scope(|t| {
        let slow = t.spawn(|| {
            let other = Fx {
                store: crate::store::open(&dir.join("s.db")).unwrap(),
                clock: SimClock::new(2_000_000),
                repo: dir.join("clone"),
                forge: RefCell::new(Some(Forge {
                    head: third.clone(),
                    base: base.clone(),
                    base_ref: "main".into(),
                    body_hash: "b1".into(),
                })),
                h1: String::new(),
                h2: String::new(),
                dir,
                base,
            };
            opt(&other.report(&third), "id").cloned()
        });
        std::thread::sleep(std::time::Duration::from_millis(2000));
        fx.clock.set(3_000_000);
        fx.write("current", "o/r#7", "report", &second);
        fx.write("current", "o/r#7", "decided", &second);
        held.unlock().unwrap();
        slow.join().unwrap()
    });
    assert_eq!(late, None);
    assert_eq!(fx.current(), Some(second));
}

#[test]
fn the_default_branch_and_its_name_are_one_analysis() {
    let fx = fixture("origin");
    git(
        &fx.repo,
        &["update-ref", "refs/remotes/origin/main", &fx.base],
    );
    let id = txt(&fx.report(&fx.h1), "id");
    let told = txt(&fx.interpret(&id, false, &fake(&[5])).unwrap(), "id");
    let input = obj(&[
        ("pr", s("o/r#7")),
        ("head", s(&fx.h1)),
        ("base", s(&fx.base)),
        ("base_ref", s("main")),
    ]);
    let named = fx.call("diff.report", input, None).unwrap();
    assert_eq!(txt(&named, "id"), told);
    let ai = fake(&[30]);
    let e = fx.interpret(&told, false, &ai).unwrap_err();
    assert_eq!((e.id(), ai.calls.get()), ("already_interpreted", 0));
}

#[test]
fn a_report_waits_for_the_lock_of_another_process() {
    let fx = fixture("lock");
    let held = std::fs::File::create(fx.dir.join("diff-report.lock")).unwrap();
    held.lock().unwrap();
    let done = std::sync::atomic::AtomicBool::new(false);
    let (dir, h1, base) = (fx.dir.clone(), fx.h1.clone(), fx.base.clone());
    std::thread::scope(|t| {
        t.spawn(|| {
            let other = Fx {
                store: crate::store::open(&dir.join("s.db")).unwrap(),
                clock: SimClock::new(2_000_000),
                repo: dir.join("clone"),
                forge: RefCell::new(Some(Forge {
                    head: h1.clone(),
                    base: base.clone(),
                    base_ref: "main".into(),
                    body_hash: "b1".into(),
                })),
                h2: String::new(),
                dir,
                base,
                h1,
            };
            other.report(&other.h1);
            done.store(true, std::sync::atomic::Ordering::SeqCst);
        });
        std::thread::sleep(std::time::Duration::from_millis(1500));
        let early = done.load(std::sync::atomic::Ordering::SeqCst);
        held.unlock().unwrap();
        assert!(!early, "written while the lock was held");
    });
    assert!(done.load(std::sync::atomic::Ordering::SeqCst));
    assert!(fx.current().is_some());
}

// ---- the call (I1 to I9)

#[test]
fn one_run_makes_one_call_and_its_report_becomes_current() {
    let fx = fixture("run");
    let id = txt(&fx.report(&fx.h1), "id");
    let ai = fake(&[5]);
    let out = fx.interpret(&id, false, &ai).unwrap();
    assert_eq!(ai.calls.get(), 1);
    assert_eq!(at(&out, "current"), &Value::Bool(true));
    assert_eq!(fx.current(), Some(txt(&out, "id")));
    assert_eq!(txt(&out, "report.status"), "complete");
    assert_eq!(txt(&out, "report.interpretation.trigger"), "explicit");
    assert_eq!(
        at(&out, "report.interpretation.cost.microusd"),
        &Value::Int(4200)
    );
    assert_eq!(
        list(&out, "report.interpretation.sent"),
        ["context_excerpt", "declared_rationale", "fragment"].map(s)
    );
    let run = fx.runs().remove(0);
    assert_eq!(txt(&run, "run"), txt(&out, "report.interpretation.run"));
    assert_eq!(txt(&run, "outcome"), "ok");
    assert_eq!(txt(&run, "model_id"), "model-x");
    assert_eq!(at(&run, "cost.microusd"), &Value::Int(4200));
    assert_eq!(
        opt(&run, "request"),
        None,
        "the request is not in the store"
    );
}

#[test]
fn the_title_of_the_pull_request_is_not_sent() {
    let fx = fixture("title");
    let id = txt(&fx.report(&fx.h1), "id");
    let ai = fake(&[5]);
    fx.interpret(&id, false, &ai).unwrap();
    let seen = ai.seen.borrow();
    let sources = list(&seen[0], "items")
        .iter()
        .filter_map(|i| opt(i, "source"));
    assert_eq!(sources.filter(|x| *x == &s("pr_title")).count(), 0);
    assert_eq!(opt(&seen[0], "pr.title"), None);
}

#[test]
fn a_second_click_is_not_paid_unless_asked_again() {
    let fx = fixture("twice");
    let id = txt(&fx.report(&fx.h1), "id");
    let ai = fake(&[5]);
    let out = fx.interpret(&id, false, &ai).unwrap();
    let now = txt(&out, "id");
    let e = fx.interpret(&now, false, &ai).unwrap_err();
    assert_eq!(e.id(), "already_interpreted");
    assert_eq!(ai.calls.get(), 1);
    fx.clock.set(2_000_000);
    let more = fake(&[30]);
    let out = fx.interpret(&now, true, &more).unwrap();
    assert_eq!(more.calls.get(), 1);
    let ids = decisions(&out);
    assert!(
        ids.contains(&"d-line-5".into()) && ids.contains(&"d-line-30".into()),
        "{ids:?}"
    );
    let seen = more.seen.borrow();
    let lines: BTreeSet<_> = list(&seen[0], "items")
        .iter()
        .filter(|i| txt(i, "kind") == "fragment")
        .map(|i| format!("{:?}", at(i, "line")))
        .collect();
    assert_eq!(lines, [format!("{:?}", Value::Int(30))].into());
}

#[test]
fn a_report_that_is_not_current_is_refused_before_the_call() {
    let fx = fixture("old");
    let id = txt(&fx.report(&fx.h1), "id");
    fx.move_to(&fx.h2);
    let ai = fake(&[5]);
    let e = fx.interpret(&id, false, &ai).unwrap_err();
    assert_eq!(e.id(), "report_not_current", "the forge head moved");
    fx.report(&fx.h2);
    for x in [id.as_str(), "nothing", ""] {
        let e = fx.interpret(x, true, &ai).unwrap_err();
        assert_eq!(e.id(), "report_not_current", "{x:?}");
    }
    assert_eq!((ai.calls.get(), fx.runs().len()), (0, 0));
}

#[test]
fn nothing_left_to_explain_or_nothing_that_may_be_sent_costs_nothing() {
    let fx = fixture("all");
    let ai = fake(&[5, 30]);
    let id = txt(&fx.report(&fx.h1), "id");
    let now = txt(&fx.interpret(&id, false, &ai).unwrap(), "id");
    let e = fx.interpret(&now, true, &ai).unwrap_err();
    assert_eq!((e.id(), ai.calls.get()), ("nothing_to_interpret", 1));

    let fx = fixture("env");
    git(&fx.repo, &["checkout", "-q", "--detach", &fx.base]);
    let secret = commit(&fx.repo, &[(".env", "TOKEN=canary-secret\n")]);
    fx.move_to(&secret);
    let ai = fake(&[]);
    let id = txt(&fx.report(&secret), "id");
    let e = fx.interpret(&id, false, &ai).unwrap_err();
    assert_eq!((e.id(), ai.calls.get()), ("nothing_to_interpret", 0));
    assert_eq!((fx.runs().len(), fx.requests().len()), (0, 0));
}

#[test]
fn a_request_over_the_cap_is_refused_before_the_call() {
    let fx = fixture("cap");
    let long = "x".repeat(210_000);
    let big = commit(&fx.repo, &[("src/a.txt", &text("five", &long))]);
    fx.move_to(&big);
    let ai = fake(&[5]);
    let id = txt(&fx.report(&big), "id");
    let e = fx.interpret(&id, false, &ai).unwrap_err();
    assert_eq!((e.id(), ai.calls.get()), ("request_too_large", 0));
    assert_eq!((fx.runs().len(), fx.requests().len()), (0, 0));
}

#[test]
fn a_clone_that_may_fetch_is_refused_before_it_is_read() {
    let fx = fixture("promisor");
    let id = txt(&fx.report(&fx.h1), "id");
    git(&fx.repo, &["config", "remote.origin.promisor", "true"]);
    let input = obj(&[("pr", s("o/r#7")), ("head", s(&fx.h1))]);
    let want = fx.call("diff.report", input, None).unwrap_err();
    let ai = fake(&[5]);
    let e = fx.interpret(&id, false, &ai).unwrap_err();
    assert_eq!((e.id(), ai.calls.get()), (want.id(), 0));
}

#[test]
fn one_run_at_a_time_on_the_machine() {
    let fx = fixture("busy");
    let id = txt(&fx.report(&fx.h1), "id");
    let held = std::fs::File::create(fx.dir.join("diff-interpret.lock")).unwrap();
    held.lock().unwrap();
    let ai = fake(&[5]);
    let e = fx.interpret(&id, false, &ai).unwrap_err();
    assert_eq!((e.id(), ai.calls.get()), ("interpret_running", 0));
    held.unlock().unwrap();
    fx.interpret(&id, false, &ai).unwrap();
    assert_eq!(ai.calls.get(), 1);
}

#[test]
fn a_failed_call_keeps_every_decision_and_is_recorded() {
    for (fails, failure) in [
        (AiError::Timeout, "ai_timeout"),
        (AiError::Unreachable, "ai_unreachable"),
        (AiError::KeyRefused, "ai_key_refused"),
    ] {
        let fx = fixture(failure);
        let id = txt(&fx.report(&fx.h1), "id");
        let told = fx.interpret(&id, false, &fake(&[5])).unwrap();
        fx.clock.set(2_000_000);
        let ai = Fake {
            fails: Some(fails),
            ..fake(&[])
        };
        let out = fx.interpret(&txt(&told, "id"), true, &ai).unwrap();
        assert_eq!(ai.calls.get(), 1);
        assert_eq!(decisions(&out), decisions(&told));
        assert_eq!(txt(&out, "report.status"), "partial");
        assert_eq!(txt(&out, "report.interpretation.cost"), "unknown");
        assert_eq!(fx.current(), Some(txt(&out, "id")));
        let run = txt(&out, "report.interpretation.run");
        let runs = fx.runs();
        let run = runs.iter().find(|r| txt(r, "run") == run).unwrap();
        assert_eq!(
            (txt(run, "outcome"), txt(run, "failure")),
            ("failed".into(), failure.into())
        );
        assert_eq!(txt(run, "cost"), "unknown");
        assert_eq!(list(run, "attempts").len(), 1);
    }
}

#[test]
fn when_nothing_was_sent_it_is_an_error_and_the_report_stays() {
    for (fails, failure, want) in [
        (Some(AiError::NotConfigured), None, "ai_not_configured"),
        (None, Some("confinement_unsafe"), "confinement_unsafe"),
    ] {
        let fx = fixture(want);
        let id = txt(&fx.report(&fx.h1), "id");
        let ai = Fake {
            fails,
            failure,
            ..fake(&[])
        };
        assert_eq!(fx.interpret(&id, false, &ai).unwrap_err().id(), want);
        assert_eq!(fx.current(), Some(id.clone()));
        assert_eq!((fx.runs().len(), fx.requests().len()), (0, 0), "{want}");
        fx.interpret(&id, false, &fake(&[5])).unwrap();
    }
    let fx = fixture("no-port");
    let id = txt(&fx.report(&fx.h1), "id");
    let input = obj(&[
        ("pr", s("o/r#7")),
        ("report", s(&id)),
        ("again", Value::Bool(false)),
    ]);
    let e = fx.call("diff.interpret", input, None).unwrap_err();
    assert_eq!(e.id(), "ai_not_configured");
}

#[test]
fn a_paid_run_without_a_usable_answer_keeps_its_cost() {
    for failure in ["no_structured_output", "tool_activity"] {
        let fx = fixture(failure);
        let id = txt(&fx.report(&fx.h1), "id");
        let ai = Fake {
            failure: Some(failure),
            ..fake(&[])
        };
        let out = fx.interpret(&id, false, &ai).unwrap();
        assert_eq!(txt(&out, "report.status"), "partial");
        let run = fx.runs().remove(0);
        assert_eq!(
            (txt(&run, "outcome"), txt(&run, "failure")),
            ("failed".into(), "output_invalid".into())
        );
        assert_eq!(txt(&run, "detail"), failure);
        assert_eq!(at(&run, "cost.microusd"), &Value::Int(4200));
        assert_eq!(fx.requests().len(), 1);
    }
}

#[test]
fn a_paid_run_whose_report_cannot_be_stored_keeps_its_cost() {
    let fx = fixture("nostore");
    let id = txt(&fx.report(&fx.h1), "id");
    let ai = Fake {
        during: Some(Box::new(|| {
            fx.write("report", "o/r#7/another", "body", "{}");
        })),
        ..fake(&[5])
    };
    let e = fx.interpret(&id, false, &ai).unwrap_err();
    assert_eq!(e.id(), "report_unreadable");
    assert_eq!(fx.current(), Some(id));
    let run = fx.runs().remove(0);
    assert_eq!(txt(&run, "outcome"), "ok");
    assert_eq!(at(&run, "cost.microusd"), &Value::Int(4200));
}

#[test]
fn a_pull_request_moved_to_another_base_is_not_interpreted_on_the_old_one() {
    let fx = fixture("retarget");
    let id = txt(&fx.report(&fx.h1), "id");
    fx.forge.borrow_mut().as_mut().unwrap().base_ref = "release".into();
    let ai = fake(&[5]);
    let e = fx.interpret(&id, false, &ai).unwrap_err();
    assert_eq!((e.id(), ai.calls.get()), ("report_not_current", 0));
}

/// Through the real dispatch: the snapshot gives the head, the port starts one process, only for this action.
#[test]
fn the_dispatch_gives_the_facts_and_the_model_to_the_right_action() {
    let fx = fixture("e2e");
    let bin = Claude::new(&fx.dir, Mode::Ok);
    // SAFETY: nextest runs one test per process; nothing else reads this variable.
    unsafe { std::env::set_var("ANVIL_CLAUDE", &bin.bin) };
    let row = obj(&[
        ("locator", s("o/r#7")),
        ("head", s(&fx.h1)),
        ("base", s("main")),
        ("base_oid", s(&fx.base)),
    ]);
    let body = encode(&obj(&[("prs", Value::List(vec![row]))]));
    let prs = ModuleStore::new(&fx.store, "prs", Author::System, &fx.clock);
    let put = |category: &str, field: &str, text: &str| {
        let change = Change::field(field, text.as_bytes());
        (category.to_string(), "personal".to_string(), change)
    };
    block_on(prs.apply(&[
        put("account", "login", "me"),
        put("snapshot", "account", "me"),
        put("snapshot", "body", &body),
        put("snapshot", "fetched_at", "5"),
    ]))
    .unwrap()
    .unwrap();
    let modules = crate::modules::all();
    let go = |name: &str, input: Value| {
        let all = Module::<SqliteStore>::actions(&Diff);
        let action = all.into_iter().find(|a| a.name == name).unwrap();
        crate::call::execute(
            &action,
            input,
            Author::UiUser,
            Principal::Pilot,
            &modules,
            &fx.store,
            &fx.clock,
        )
    };
    let read = go(
        "diff.report",
        obj(&[("pr", s("o/r#7")), ("head", s(&fx.h1))]),
    )
    .unwrap();
    let id = txt(&read, "id");
    assert_eq!(bin.spawns(), 0);
    let input = obj(&[
        ("pr", s("o/r#7")),
        ("report", s(&id)),
        ("again", Value::Bool(false)),
    ]);
    let out = go("diff.interpret", input).unwrap();
    assert_eq!(bin.spawns(), 1);
    assert_eq!(at(&out, "current"), &Value::Bool(true));
    assert_eq!(txt(&fx.runs()[0], "model_id"), MODEL_ID);
    let sent = std::fs::read(&fx.requests()[0]).unwrap();
    assert_eq!(bin.dumped("stdin"), sent, "the file is what was sent");
}

#[test]
fn a_result_that_comes_after_a_new_head_is_kept_aside() {
    let fx = fixture("late");
    let id = txt(&fx.report(&fx.h1), "id");
    let ai = Fake {
        during: Some(Box::new(|| {
            fx.move_to(&fx.h2);
            fx.report(&fx.h2);
        })),
        ..fake(&[5])
    };
    let out = fx.interpret(&id, false, &ai).unwrap();
    assert_eq!(at(&out, "current"), &Value::Bool(false));
    assert_ne!(fx.current(), Some(txt(&out, "id")));
    let current = fx.report(&fx.h2);
    assert_eq!(fx.current(), Some(txt(&current, "id")));
    assert_eq!(txt(&current, "report.head"), fx.h2);
    assert_eq!(fx.records("report").len(), 3, "the late one is kept");
    assert_eq!(txt(&fx.runs()[0], "outcome"), "ok");
}

#[test]
fn a_run_cut_before_its_end_is_told_before_paying_again() {
    let fx = fixture("cut");
    let id = txt(&fx.report(&fx.h1), "id");
    // Killed during the call: only what was written before it remains.
    let dies = Fake {
        during: Some(Box::new(|| panic!("killed"))),
        ..fake(&[5])
    };
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        fx.interpret(&id, false, &dies)
    }));
    assert!(r.is_err());
    assert_eq!(txt(&fx.runs()[0], "outcome"), "started");
    let ai = fake(&[5]);
    let e = fx.interpret(&id, false, &ai).unwrap_err();
    assert_eq!((e.id(), ai.calls.get()), ("already_interpreted", 0));
    assert!(e.message().contains("interrupted"), "{}", e.message());
    assert!(e.message().contains("unknown"), "{}", e.message());
    fx.clock.set(2_000_000);
    fx.interpret(&id, true, &ai).unwrap();
    assert_eq!(ai.calls.get(), 1);
}

#[test]
fn an_id_of_an_earlier_report_is_not_given_to_another_decision() {
    let fx = fixture("ids");
    let id = txt(&fx.report(&fx.h1), "id");
    fx.interpret(&id, false, &fake(&[5])).unwrap();
    git(&fx.repo, &["checkout", "-q", "--detach", &fx.base]);
    let undone = commit(&fx.repo, &[("src/b.txt", "1\n2\n3\n4\nnew\n")]);
    fx.move_to(&undone);
    let next = txt(&fx.report(&undone), "id");
    let out = fx.interpret(&next, false, &fake(&[5])).unwrap();
    let ids = decisions(&out);
    assert!(!ids.contains(&"d-line-5".into()), "{ids:?}");
    assert!(ids.iter().any(|i| i.starts_with("d-line-5-")), "{ids:?}");
}

// ---- policy, record, purge (P1 to P3)

#[test]
fn cycle_documents_are_context_only_when_the_policy_says_so() {
    let fx = fixture("policy");
    let story = ".ctdd/stories/ST-1/01_story.md";
    let body = "# ST-1\n\n## Need\n\nOnly admins may share.\n";
    let head = commit(&fx.repo, &[(story, body), ("src/a.txt", &text("5", "30"))]);
    fx.move_to(&head);
    let kinds = |ai: &Fake| -> BTreeSet<String> {
        let seen = ai.seen.borrow();
        list(&seen[0], "items")
            .iter()
            .map(|i| txt(i, "kind"))
            .collect()
    };
    let id = txt(&fx.report(&head), "id");
    let ai = fake(&[]);
    let _ = fx.interpret(&id, false, &ai);
    assert!(!kinds(&ai).contains("cycle_doc"));
    let set = |on: bool| {
        let input = obj(&[("repo", s("O/R")), ("allow_cycle_docs", Value::Bool(on))]);
        fx.call("diff.policy.set", input, None).unwrap()
    };
    assert_eq!(at(&set(true), "allow_cycle_docs"), &Value::Bool(true));
    fx.clock.set(2_000_000);
    let ai = fake(&[]);
    let _ = fx.interpret(&fx.current().unwrap(), true, &ai);
    assert!(kinds(&ai).contains("cycle_doc"));
    set(false);
    fx.clock.set(3_000_000);
    let ai = fake(&[]);
    let _ = fx.interpret(&fx.current().unwrap(), true, &ai);
    assert!(!kinds(&ai).contains("cycle_doc"));
}

#[test]
fn a_policy_needs_a_repository_name() {
    let fx = fixture("polbad");
    for bad in ["", "o", "o/r#7", "../x", "o/r/s"] {
        let input = obj(&[("repo", s(bad)), ("allow_cycle_docs", Value::Bool(true))]);
        let e = fx.call("diff.policy.set", input, None).unwrap_err();
        assert_eq!(e.id(), "policy_input_invalid", "{bad:?}");
    }
    assert_eq!(fx.records("policy").len(), 0);
}

#[test]
fn a_purge_erases_the_code_lines_everywhere() {
    let fx = fixture("purge");
    let canary = "canary-5f1d";
    let head = commit(&fx.repo, &[("src/a.txt", &text(canary, "thirty"))]);
    fx.move_to(&head);
    let id = txt(&fx.report(&head), "id");
    let out = fx.interpret(&id, false, &fake(&[5])).unwrap();
    let run = txt(&out, "report.interpretation.run");
    let files = fx.requests();
    assert_eq!(
        files,
        [fx.dir.join("interpretation").join(format!("{run}.json"))]
    );
    let mode = std::fs::metadata(&files[0]).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o600);
    assert!(std::fs::read_to_string(&files[0]).unwrap().contains(canary));
    let purge = |run: &str| {
        let input = obj(&[("run", s(run))]);
        fx.call("diff.interpretation.purge", input, None)
    };
    for bad in ["nope", "", "../s.db", &"0".repeat(64)] {
        assert_eq!(
            purge(bad).unwrap_err().id(),
            "interpret_not_found",
            "{bad:?}"
        );
    }
    purge(&run).unwrap();
    assert_eq!(fx.requests(), Vec::<PathBuf>::new());
    assert_eq!(purge(&run).unwrap_err().id(), "interpret_not_found");
    assert_eq!(txt(&fx.runs()[0], "outcome"), "ok", "the record stays");
    for e in std::fs::read_dir(&fx.dir).unwrap() {
        let p = e.unwrap().path();
        if p.is_file() {
            let bytes = std::fs::read(&p).unwrap();
            let found = bytes.windows(canary.len()).any(|w| w == canary.as_bytes());
            assert!(!found, "{} still has it", p.display());
        }
    }
}

#[test]
fn requests_older_than_thirty_days_go_at_the_next_run() {
    let fx = fixture("prune");
    let id = txt(&fx.report(&fx.h1), "id");
    let out = fx.interpret(&id, false, &fake(&[5])).unwrap();
    let old = fx.requests().remove(0);
    fx.clock.set(1_000_000 + 30 * DAY - 1);
    let out = fx.interpret(&txt(&out, "id"), true, &fake(&[])).unwrap();
    assert!(old.exists(), "one millisecond early");
    fx.clock.set(1_000_000 + 30 * DAY);
    let _ = fx.interpret(&txt(&out, "id"), true, &fake(&[30]));
    assert!(!old.exists());
    assert_eq!(fx.requests().len(), 2);
}

// ---- another extractor version (ST-225, ST-206 amendment of 2026-12-22)

/// A shipped analyzer as another extractor version ships it.
struct Older(Box<dyn Analyzer>);

impl Analyzer for Older {
    fn name(&self) -> &'static str {
        self.0.name()
    }
    fn version(&self) -> &'static str {
        match self.0.version() {
            "1" => "1",
            _ => "1+extractor-3",
        }
    }
    fn run(&self, ctx: &comparison::Context) -> Result<comparison::Output, String> {
        self.0.run(ctx)
    }
}

/// The report of `head` composed and made current by an older extractor, which named every symbol `old_name`.
fn by_an_older_extractor(fx: &Fx, head: &str) -> (String, Comparison) {
    let older: Vec<Older> = anvil_diff::analyzers::all()
        .into_iter()
        .map(Older)
        .collect();
    let refs: Vec<&dyn Analyzer> = older.iter().map(|a| a as &dyn Analyzer).collect();
    let index = |t: &str| {
        let mut found = anvil_codegraph::extract_rust(t);
        for x in &mut found.symbols {
            x.symbol_id = "old_name".into();
        }
        found
    };
    let Outcome::Built(c) =
        comparison::build_with(&fx.repo, &fx.base, head, &refs, &index).unwrap()
    else {
        panic!("unavailable");
    };
    let pr = PrContext {
        repo: "o/r".into(),
        pr: 7,
        requested_ref: "main".into(),
    };
    block_on(super::diff_read::store_comparison(&fx.view(), &c))
        .unwrap()
        .unwrap();
    let a = super::diff_read::Analysis::new(fx.repo.clone(), c.clone(), pr);
    let seen = block_on(super::diff_current::current(&fx.view(), "o/r#7"))
        .unwrap()
        .unwrap();
    block_on(super::diff_current::built(
        &fx.view(),
        &fx.dir,
        &a,
        seen.as_ref(),
    ))
    .unwrap()
    .unwrap();
    (fx.current().unwrap(), c)
}

/// `H3` on the branch: a function and a configuration file, so that a symbol and a structural decision exist.
fn with_code(fx: &Fx) -> String {
    let files = [
        ("src/lib.rs", "pub fn new_name() -> u8 {\n    1\n}\n"),
        (".config/nextest.toml", "[profile.default]\nretries = 1\n"),
    ];
    let h3 = commit(&fx.repo, &files);
    fx.move_to(&h3);
    h3
}

fn symbols(c: &Value) -> BTreeSet<String> {
    let new = |b: &Value| opt(b, "symbols.new").map(|_| txt(b, "symbols.new"));
    list(c, "blocks").iter().filter_map(new).collect()
}

#[test]
fn st225_another_extractor_version_is_a_new_analysis_and_the_old_one_stays_readable() {
    let fx = fixture("extractor");
    let h3 = with_code(&fx);
    let (old, was) = by_an_older_extractor(&fx, &h3);
    let new = fx.report(&h3);
    assert_ne!(
        txt(&new, "id"),
        old,
        "head and base are the same, the extractor is not"
    );
    assert_eq!(fx.current(), Some(txt(&new, "id")));
    assert_eq!(
        symbols(&was.to_value()),
        BTreeSet::from(["src/lib.rs::old_name".into()])
    );
    assert_eq!(
        symbols(at(&new, "comparison")),
        BTreeSet::from(["src/lib.rs::new_name".into()]),
        "the symbols of the blocks are built again"
    );
    // the old analysis is evidence: found by its key and by the report that cites it
    let kept = block_on(super::diff_current::read(&fx.view(), "o/r#7", &old))
        .unwrap()
        .unwrap();
    assert_eq!(kept.report.comparison, was.key);
    let found = block_on(super::diff_current::comparison_of(&fx.view(), &old, &kept))
        .unwrap()
        .unwrap();
    assert_eq!(found, was);
    // and the same version is served again without a new analysis
    let writes = fx.writes();
    assert_eq!(txt(&fx.report(&h3), "id"), txt(&new, "id"));
    assert_eq!(fx.writes(), writes);
}

#[test]
fn st225_a_new_analysis_keeps_what_was_decided() {
    let fx = fixture("extractor-carry");
    let id = txt(&fx.report(&fx.h1), "id");
    fx.interpret(&id, false, &fake(&[5])).unwrap();
    let (old, _) = by_an_older_extractor(&fx, &fx.h1);
    let new = fx.report(&fx.h1);
    assert_ne!(txt(&new, "id"), old);
    assert!(decisions(&new).contains(&"d-line-5".into()));
}

#[test]
fn st225_a_stale_analysis_is_refused_before_any_paid_call() {
    let fx = fixture("extractor-paid");
    let (old, _) = by_an_older_extractor(&fx, &fx.h1);
    let ai = fake(&[5]);
    for again in [false, true] {
        let e = fx.interpret(&old, again, &ai).unwrap_err();
        assert_eq!(e.id(), "report_not_current");
    }
    assert_eq!(
        (ai.calls.get(), fx.runs().len(), fx.requests().len()),
        (0, 0, 0)
    );
    let id = txt(&fx.report(&fx.h1), "id");
    fx.interpret(&id, false, &ai).unwrap();
    assert_eq!(ai.calls.get(), 1);
}

/// The merge gate still fails on a rejection given before the extractor changed.
#[test]
fn st225_a_new_analysis_keeps_an_active_rejection_blocking() {
    let fx = fixture("extractor-reject");
    let h3 = with_code(&fx);
    by_an_older_extractor(&fx, &h3);
    let named = || obj(&[("pr", s("o/r#7")), ("head", s(&h3))]);
    let summary = || fx.call("diff.summarize", named(), None).unwrap();
    let before = summary();
    let d = list(&before, "decisions")
        .first()
        .expect("a decision")
        .clone();
    let verdict = obj(&[
        ("pr", s("o/r#7")),
        ("head", s(&h3)),
        ("decision", at(&d, "id").clone()),
        ("digest", at(&d, "digest").clone()),
        ("state", s("rejected")),
        ("reason", s("no retries")),
    ]);
    fx.call("diff.review", verdict, None).unwrap();
    fx.report(&h3);
    let gate = crate::serve::gate::decision_input(obj(&[("head", s(&h3))]), Some(Ok(summary())));
    assert_eq!(txt(&gate, "decision_state"), "fail");
    assert!(txt(&gate, "decision_rules").contains("no retries"));
}
