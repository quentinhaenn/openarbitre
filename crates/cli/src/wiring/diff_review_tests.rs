//! ST-149 T-2, T-3: `diff.review` records the pilot's judgement of one decision; `diff.summary`
//! resolves it. The stored summary stands in for the clone (`diff.summary` reads it first).

use anvil_core::{ActionError, Author, Context, Module, ModuleStore, RecordId, SimClock, Store};
use anvil_diff::extract::{Category, Coverage, Risk};
use anvil_diff::summary::{Summary, SummaryDecision};
use anvil_diff::verdict::{Review, State, key};

use super::*;
use crate::store::{block_on, wait};

const PR: &str = "acme/app#7";
const HEAD: &str = "2222222222222222222222222222222222222222";
const HEAD2: &str = "4444444444444444444444444444444444444444";
const BASE: &str = "1111111111111111111111111111111111111111";
const API: &str = "public_api:src/a.rs";
const DEP: &str = "dependency:Cargo.toml:serde";
const NOW: u64 = 5_000;

fn decision(id: &str, category: Category, summary: &str, file: &str) -> SummaryDecision {
    SummaryDecision {
        id: id.into(),
        category,
        summary: summary.into(),
        files: vec![file.into()],
        locations: vec![(file.into(), 1)],
        risk: Risk::High,
        coverage: Coverage::Violates,
    }
}

fn summary(head: &str, api_text: &str) -> Summary {
    Summary {
        head: head.into(),
        base: BASE.into(),
        rules: vec![],
        zones: vec![],
        zones_lowered: vec![],
        decisions: Some(vec![
            decision(API, Category::PublicApi, api_text, "src/a.rs"),
            decision(DEP, Category::Dependency, "adds serde", "Cargo.toml"),
        ]),
        decisions_error: None,
        impact: None,
        base_refused: Some(false),
        analysis: Some(anvil_diff::analyzers::indexed_version().into()),
    }
}

fn digest_of(s: &Summary, id: &str) -> String {
    let ds = s.decisions.as_ref().unwrap();
    ds.iter().find(|d| d.id == id).unwrap().digest()
}

struct Fx {
    store: anvil_sqlite::SqliteStore,
    clock: SimClock,
}

fn fx(tag: &str) -> Fx {
    let dir = std::env::temp_dir().join(format!("anvil-review-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let f = Fx {
        store: crate::store::open(&dir.join("s.db")).expect("store"),
        clock: SimClock::new(NOW),
    };
    f.keep(&summary(HEAD, "New endpoint"));
    f
}

fn obj(kv: &[(&str, &str)]) -> Value {
    Value::Object(
        kv.iter()
            .map(|(k, v)| (k.to_string(), Value::Str(v.to_string())))
            .collect(),
    )
}

impl Fx {
    fn view(&self) -> ModuleStore<'_, anvil_sqlite::SqliteStore> {
        ModuleStore::new(&self.store, "diff", Author::UiUser, &self.clock)
    }

    /// Stores `s` as `diff.summarize` would.
    fn keep(&self, s: &Summary) {
        block_on(store(&self.view(), s)).unwrap().unwrap();
    }

    fn call(&self, action: &str, input: Value) -> Result<Value, ActionError> {
        let ctx = Context {
            projects: &[],
            author: Author::UiUser,
            clock: &self.clock,
            store: self.view(),
            ai: None,
            principal: anvil_core::Principal::Pilot,
        };
        block_on(Module::<anvil_sqlite::SqliteStore>::execute(
            &Diff, action, input, &ctx,
        ))
        .expect("store")
    }

    fn review(
        &self,
        pr: &str,
        head: &str,
        decision: &str,
        digest: &str,
        state: &str,
        reason: Option<&str>,
    ) -> Result<Value, ActionError> {
        let mut kv = vec![
            ("pr", pr),
            ("head", head),
            ("decision", decision),
            ("digest", digest),
            ("state", state),
        ];
        kv.extend(reason.map(|r| ("reason", r)));
        self.call("diff.review", obj(&kv))
    }

    fn read(&self, pr: &str, head: &str) -> Value {
        self.call("diff.summary", obj(&[("pr", pr), ("head", head)]))
            .expect("summary")
    }

    fn body(&self, pr: &str, decision: &str) -> Option<String> {
        let rec = RecordId {
            module: "diff".into(),
            category: "review".into(),
            id: key(pr, decision),
        };
        wait(self.store.state(&rec))
            .unwrap()
            .and_then(|s| s.text("body"))
    }

    fn records(&self) -> usize {
        wait(self.store.records("diff", "review")).unwrap().len()
    }
}

fn s<'a>(v: &'a Value, k: &str) -> Option<&'a str> {
    text(v, k)
}

fn decision_row<'a>(v: &'a Value, id: &str) -> &'a Value {
    let Value::Object(m) = v else {
        panic!("object")
    };
    let Some(Value::List(ds)) = m.get("decisions") else {
        panic!("decisions")
    };
    ds.iter().find(|d| s(d, "id") == Some(id)).expect(id)
}

fn d_api() -> String {
    digest_of(&summary(HEAD, "New endpoint"), API)
}

#[test]
fn review_is_stored_and_read_back() {
    let f = fx("stored");
    let out = f
        .review(PR, HEAD, API, &d_api(), "rejected", Some("too wide"))
        .expect("review");
    assert_eq!(
        (s(&out, "decision"), s(&out, "state")),
        (Some(API), Some("rejected"))
    );
    let body = f.body(PR, API).expect("a record");
    let got = Review::from_body(&key(PR, API), body.as_bytes()).expect("decodes");
    assert_eq!(
        got,
        Review {
            decision: API.into(),
            state: State::Rejected,
            reason: Some("too wide".into()),
            head: HEAD.into(),
            digest: d_api(),
            summary: "New endpoint".into(),
            at: NOW as i64,
            analysis: Some(anvil_diff::analyzers::indexed_version().into()),
        }
    );
}

#[test]
fn review_of_an_unknown_decision_is_stale() {
    let f = fx("unknown");
    let e = f
        .review(
            PR,
            HEAD,
            "public_api:src/zzz.rs",
            &d_api(),
            "accepted",
            None,
        )
        .unwrap_err();
    assert_eq!(e.id(), "review_stale");
    assert_eq!(f.records(), 0);
}

#[test]
fn review_with_old_digest_is_stale() {
    // CASE-149-2: the decision changed since the pilot read it.
    let f = fx("old-digest");
    let e = f
        .review(PR, HEAD, API, "0000000000000000", "rejected", Some("x"))
        .unwrap_err();
    assert_eq!(e.id(), "review_stale");
    assert_eq!(f.records(), 0);
}

#[test]
fn review_of_a_head_without_a_stored_summary_is_stale() {
    let f = fx("no-head");
    let e = f
        .review(PR, HEAD2, API, &d_api(), "accepted", None)
        .unwrap_err();
    assert_eq!(e.id(), "review_stale");
}

#[test]
fn to_review_with_a_reason_is_refused() {
    // CASE-149-3.
    let f = fx("reset-reason");
    let e = f
        .review(PR, HEAD, API, &d_api(), "to_review", Some("why"))
        .unwrap_err();
    assert_eq!(e.id(), "review_reason_invalid");
    assert_eq!(f.records(), 0);
}

#[test]
fn a_reason_of_201_characters_is_refused_and_200_is_kept() {
    // CASE-149-4.
    let f = fx("reason-len");
    let long = "x".repeat(201);
    let e = f
        .review(PR, HEAD, API, &d_api(), "rejected", Some(&long))
        .unwrap_err();
    assert_eq!(e.id(), "review_reason_invalid");
    assert_eq!(f.records(), 0);
    let edge = "x".repeat(200);
    f.review(PR, HEAD, API, &d_api(), "rejected", Some(&edge))
        .expect("200 characters");
    assert_eq!(f.records(), 1);
}

#[test]
fn a_reason_with_a_control_character_is_refused() {
    let f = fx("reason-ctl");
    let e = f
        .review(PR, HEAD, API, &d_api(), "rejected", Some("two\nlines"))
        .unwrap_err();
    assert_eq!(e.id(), "review_reason_invalid");
}

#[test]
fn last_review_wins() {
    let f = fx("last");
    f.review(PR, HEAD, API, &d_api(), "accepted", None).unwrap();
    f.review(
        PR,
        HEAD,
        API,
        &d_api(),
        "rejected",
        Some("on second thought"),
    )
    .unwrap();
    assert_eq!(f.records(), 1);
    let row = f.read(PR, HEAD);
    let api = decision_row(&row, API);
    assert_eq!(s(api, "review"), Some("rejected"));
    assert_eq!(s(api, "reason"), Some("on second thought"));
}

#[test]
fn diff_review_is_pilot_only_and_mutating() {
    let all = <Diff as Module<anvil_sqlite::SqliteStore>>::actions(&Diff);
    let d = all
        .iter()
        .find(|a| a.name == "diff.review")
        .expect("diff.review");
    assert_eq!((d.mutating, d.pilot_only), (true, true));
    let read = all.iter().find(|a| a.name == "diff.summary").unwrap();
    assert_eq!((read.mutating, read.pilot_only), (false, false));
}

#[test]
fn summary_lists_the_review_of_each_decision() {
    let f = fx("lists");
    f.review(PR, HEAD, API, &d_api(), "rejected", Some("too wide"))
        .unwrap();
    let row = f.read(PR, HEAD);
    let (api, dep) = (decision_row(&row, API), decision_row(&row, DEP));
    assert_eq!(s(api, "review"), Some("rejected"));
    assert_eq!(s(api, "reviewed_head"), Some(HEAD));
    assert_eq!(s(api, "digest"), Some(d_api().as_str()));
    assert_eq!(s(dep, "review"), Some("to_review"));
    assert!(text(dep, "reviewed_head").is_none());
}

#[test]
fn stale_reviews_are_listed_apart() {
    // The head moved and the decision's text changed: its review no longer applies.
    let f = fx("stale");
    f.review(PR, HEAD, API, &d_api(), "rejected", Some("too wide"))
        .unwrap();
    f.keep(&summary(HEAD2, "New route"));
    let row = f.read(PR, HEAD2);
    assert_eq!(s(decision_row(&row, API), "review"), Some("to_review"));
    let Value::Object(m) = &row else { panic!() };
    let Some(Value::List(stale)) = m.get("stale_reviews") else {
        panic!("stale_reviews")
    };
    assert_eq!(stale.len(), 1);
    assert_eq!(s(&stale[0], "decision"), Some(API));
    assert_eq!(s(&stale[0], "state"), Some("rejected"));
}

#[test]
fn a_review_of_another_pr_does_not_apply() {
    // `#1` and `#12`: the prefix keeps them apart, in both directions.
    let f = fx("prs");
    f.review("acme/app#12", HEAD, API, &d_api(), "rejected", Some("x"))
        .unwrap();
    let row = f.read("acme/app#1", HEAD);
    assert_eq!(s(decision_row(&row, API), "review"), Some("to_review"));
    let Value::Object(m) = &row else { panic!() };
    assert!(m.get("stale_reviews").is_none());
    f.review(
        "acme/app#1",
        HEAD,
        DEP,
        &digest_of(&summary(HEAD, "New endpoint"), DEP),
        "accepted",
        None,
    )
    .unwrap();
    let row = f.read("acme/app#12", HEAD);
    assert_eq!(s(decision_row(&row, DEP), "review"), Some("to_review"));
    assert_eq!(s(decision_row(&row, API), "review"), Some("rejected"));
}

// ---- freshness of a stored summary (ST-225, docs/contract/ST-118.md)

fn git(dir: &Path, args: &[&str]) -> String {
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

/// `main` at `base`; the pull request adds `mid`, then `head`.
struct Clone {
    root: PathBuf,
    base: String,
    mid: String,
    head: String,
}

fn cloned(f: &Fx, tag: &str) -> Clone {
    let root = std::env::temp_dir().join(format!("anvil-fresh-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    let root = root.canonicalize().unwrap();
    git(&root, &["init", "-q", "-b", "main"]);
    let url = "https://github.com/acme/app";
    git(&root, &["remote", "add", "origin", url]);
    let commit = || {
        git(&root, &["commit", "-q", "--allow-empty", "-m", "c"]);
        git(&root, &["rev-parse", "HEAD"])
    };
    let base = commit();
    git(&root, &["switch", "-q", "-c", "feat"]);
    let (mid, head) = (commit(), commit());
    let path = Change::field("path", root.to_str().unwrap().as_bytes());
    block_on(f.view().apply(&[("clone".into(), "acme/app".into(), path)]))
        .unwrap()
        .unwrap();
    Clone {
        root,
        base,
        mid,
        head,
    }
}

impl Clone {
    /// The summary of the head as it is stored, against `base`, made by `analysis`.
    fn summary(&self, base: &str, analysis: Option<&str>) -> Summary {
        Summary {
            base: base.into(),
            analysis: analysis.map(Into::into),
            ..summary(&self.head, "New endpoint")
        }
    }

    fn main_at(&self, commit: &str) {
        git(&self.root, &["update-ref", "refs/heads/main", commit]);
    }
}

/// `freshness`, then `stale_because`.
fn age(v: &Value) -> (String, Vec<String>) {
    let because = match v {
        Value::Object(m) => match m.get("stale_because") {
            Some(Value::List(l)) => l
                .iter()
                .map(|x| match x {
                    Value::Str(s) => s.clone(),
                    other => panic!("{other:?}"),
                })
                .collect(),
            None => vec![],
            other => panic!("{other:?}"),
        },
        _ => panic!("object"),
    };
    (s(v, "freshness").expect("freshness").into(), because)
}

fn aged(word: &str, because: &[&str]) -> (String, Vec<String>) {
    (word.into(), because.iter().map(|b| b.to_string()).collect())
}

#[test]
fn a_stored_summary_is_current_while_its_merge_base_and_its_analysis_are() {
    let f = fx("fresh");
    let c = cloned(&f, "fresh");
    let now = anvil_diff::analyzers::indexed_version();
    f.keep(&c.summary(&c.base, Some(now)));
    let read = || age(&f.read(PR, &c.head));
    assert_eq!(read(), aged("current", &[]));
    // `main` moves on its own side: the merge base is the same
    git(&c.root, &["switch", "-q", "main"]);
    git(&c.root, &["commit", "-q", "--allow-empty", "-m", "side"]);
    assert_ne!(git(&c.root, &["rev-parse", "main"]), c.base);
    assert_eq!(read(), aged("current", &[]));
    // `main` takes part of the pull request: the merge base moves
    git(&c.root, &["switch", "-q", "--detach"]);
    c.main_at(&c.mid);
    assert_eq!(read(), aged("stale", &["base"]));
    f.keep(&c.summary(&c.base, Some("1+extractor-0")));
    assert_eq!(read(), aged("stale", &["base", "analysis"]));
    c.main_at(&c.base);
    assert_eq!(read(), aged("stale", &["analysis"]));
}

#[test]
fn a_summary_that_does_not_name_its_analysis_is_unknown_never_current() {
    let f = fx("fresh-old");
    let c = cloned(&f, "fresh-old");
    f.keep(&c.summary(&c.base, None));
    assert_eq!(age(&f.read(PR, &c.head)), aged("unknown", &[]));
    // what is known to differ is said all the same
    c.main_at(&c.mid);
    assert_eq!(age(&f.read(PR, &c.head)), aged("stale", &["base"]));
}

#[test]
fn a_merge_base_that_cannot_be_found_leaves_the_age_unknown() {
    let now = anvil_diff::analyzers::indexed_version();
    // no local clone
    let f = fx("fresh-none");
    assert_eq!(age(&f.read(PR, HEAD)), aged("unknown", &[]));
    f.keep(&Summary {
        analysis: Some("1+extractor-0".into()),
        ..summary(HEAD, "New endpoint")
    });
    assert_eq!(age(&f.read(PR, HEAD)), aged("stale", &["analysis"]));
    // the head is not in the clone
    let c = cloned(&f, "fresh-none");
    f.keep(&Summary {
        base: c.base.clone(),
        analysis: Some(now.into()),
        ..summary(HEAD2, "New endpoint")
    });
    assert_eq!(age(&f.read(PR, HEAD2)), aged("unknown", &[]));
    // no default branch
    f.keep(&c.summary(&c.base, Some(now)));
    assert_eq!(age(&f.read(PR, &c.head)), aged("current", &[]));
    git(&c.root, &["update-ref", "-d", "refs/heads/main"]);
    assert_eq!(age(&f.read(PR, &c.head)), aged("unknown", &[]));
}

#[test]
fn the_age_of_a_summary_is_computed_at_each_read_and_never_stored() {
    let f = fx("fresh-kept");
    let c = cloned(&f, "fresh-kept");
    f.keep(&c.summary(&c.base, Some("1+extractor-0")));
    let stored = || {
        let rec = RecordId {
            module: "diff".into(),
            category: "summary".into(),
            id: c.head.clone(),
        };
        wait(f.store.state(&rec))
            .unwrap()
            .unwrap()
            .text("body")
            .unwrap()
    };
    let before = stored();
    f.read(PR, &c.head);
    assert_eq!(stored(), before);
    assert!(!before.contains("freshness") && !before.contains("stale_because"));
}

#[test]
fn a_summary_computed_for_the_read_is_current() {
    let f = fx("fresh-now");
    let c = cloned(&f, "fresh-now");
    assert_eq!(age(&f.read(PR, &c.head)), aged("current", &[]));
}

// ---- a rejection the new analysis no longer matches (ST-225, docs/contract/ST-118.md)

/// The rows of `stale_reviews` that block: `(decision, state, summary, reason)`.
fn held(v: &Value) -> Vec<(String, String, String, String)> {
    let Value::Object(m) = v else {
        panic!("object")
    };
    let Some(Value::List(l)) = m.get("stale_reviews") else {
        return vec![];
    };
    let of = |r: &Value, k: &str| s(r, k).unwrap_or_default().to_string();
    l.iter()
        .filter(|r| matches!(r, Value::Object(o) if o.get("blocks") == Some(&Value::Bool(true))))
        .map(|r| {
            (
                of(r, "decision"),
                of(r, "state"),
                of(r, "summary"),
                of(r, "reason"),
            )
        })
        .collect()
}

fn row(id: &str, state: &str, text: &str, reason: &str) -> (String, String, String, String) {
    (id.into(), state.into(), text.into(), reason.into())
}

/// The rejection of `API` given on another analysis, then the summary of `head` by the current one.
fn rejected_before(f: &Fx, head: &str, text: &str) {
    f.keep(&Summary {
        analysis: Some("1+extractor-0".into()),
        ..summary(HEAD, "New endpoint")
    });
    f.review(PR, HEAD, API, &d_api(), "rejected", Some("too wide"))
        .unwrap();
    f.keep(&summary(head, text));
}

#[test]
fn only_the_pilot_lifts_a_rejection_that_a_new_analysis_reworded() {
    let f = fx("held");
    rejected_before(&f, HEAD2, "New route");
    let blocking = vec![row(API, "rejected", "New endpoint", "too wide")];
    assert_eq!(held(&f.read(PR, HEAD2)), blocking);
    // neither another digest nor an acceptance of words no longer shown answers it
    let e = f.review(PR, HEAD2, API, "0000000000000000", "to_review", None);
    assert_eq!(e.unwrap_err().id(), "review_stale");
    let e = f.review(PR, HEAD2, API, &d_api(), "accepted", None);
    assert_eq!(e.unwrap_err().id(), "review_stale");
    assert_eq!(held(&f.read(PR, HEAD2)), blocking);
    // taken back by its own digest
    f.review(PR, HEAD2, API, &d_api(), "to_review", None)
        .expect("taken back");
    assert_eq!(held(&f.read(PR, HEAD2)), vec![]);
    let kept = Review::from_body(&key(PR, API), f.body(PR, API).unwrap().as_bytes()).unwrap();
    assert_eq!(
        (kept.state, kept.reason, kept.summary.as_str(), kept.at),
        (State::ToReview, None, "New endpoint", NOW as i64)
    );
}

#[test]
fn a_verdict_on_the_new_words_answers_the_old_rejection() {
    for state in ["accepted", "rejected"] {
        let f = fx(&format!("held-{state}"));
        rejected_before(&f, HEAD2, "New route");
        let now = digest_of(&summary(HEAD2, "New route"), API);
        f.review(PR, HEAD2, API, &now, state, None).unwrap();
        let read = f.read(PR, HEAD2);
        assert_eq!(held(&read), vec![]);
        assert_eq!(s(decision_row(&read, API), "review"), Some(state));
    }
}

#[test]
fn a_rejection_whose_decision_vanished_can_be_taken_back() {
    let f = fx("held-gone");
    rejected_before(&f, HEAD2, "New route");
    let mut bare = summary(HEAD2, "New route");
    bare.decisions = Some(vec![]);
    f.keep(&bare);
    assert_eq!(held(&f.read(PR, HEAD2)).len(), 1);
    f.review(PR, HEAD2, API, &d_api(), "to_review", None)
        .expect("taken back");
    assert_eq!(held(&f.read(PR, HEAD2)), vec![]);
}

#[test]
fn a_recorded_review_that_cannot_be_read_blocks_until_it_is_taken_back() {
    let f = fx("held-bad");
    let plant = |fields: Change| {
        block_on(f.view().apply(&[("review".into(), key(PR, DEP), fields)]))
            .unwrap()
            .unwrap();
    };
    plant(Change::field("body", b"{\"state\":\"rejected\"}"));
    let read = f.read(PR, HEAD);
    assert_eq!(held(&read), vec![row(DEP, "unreadable", "", "")]);
    assert_eq!(s(decision_row(&read, DEP), "review"), Some("to_review"));
    // the review of another pull request is not this one's
    assert_eq!(held(&f.read("acme/app#1", HEAD)), vec![]);
    let Value::Object(m) = &read else { panic!() };
    let Some(Value::List(l)) = m.get("stale_reviews") else {
        panic!()
    };
    let digest = s(&l[0], "digest").expect("digest").to_string();
    let e = f.review(PR, HEAD, DEP, "0000000000000000", "to_review", None);
    assert_eq!(e.unwrap_err().id(), "review_stale");
    f.review(PR, HEAD, DEP, &digest, "to_review", None)
        .expect("taken back");
    assert_eq!(held(&f.read(PR, HEAD)), vec![]);
    // a record without a body is no better read
    let f = fx("held-empty");
    let other = Change::field("note", b"x");
    block_on(f.view().apply(&[("review".into(), key(PR, DEP), other)]))
        .unwrap()
        .unwrap();
    assert_eq!(
        held(&f.read(PR, HEAD)),
        vec![row(DEP, "unreadable", "", "")]
    );
}
