//! ST-149, ST-223 RG-18: the records of the retired `diff.review` are still read by
//! `diff.summary`. The writes are `diff.verdict` (`diff_verdict_tests.rs`). The stored summary
//! stands in for the clone (`diff.summary` reads it first).

use anvil_core::{Author, Context, Module, ModuleStore, SimClock};
use anvil_diff::extract::{Category, Coverage, Risk};
use anvil_diff::summary::{Summary, SummaryDecision};
use anvil_diff::verdict::{Review, State, key};

use super::*;
use crate::store::block_on;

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

    /// A record `diff.review` wrote, on the summary of `HEAD`.
    fn plant(&self, pr: &str, decision: &str, state: State, reason: Option<&str>) {
        let r = Review {
            decision: decision.into(),
            state,
            reason: reason.map(Into::into),
            head: HEAD.into(),
            digest: digest_of(&summary(HEAD, "New endpoint"), decision),
            summary: "as read".into(),
            at: NOW as i64,
        };
        let change = anvil_core::Change::field("body", &r.to_body());
        let write = ("review".to_string(), key(pr, decision), change);
        block_on(self.view().apply(&[write])).unwrap().unwrap();
    }

    fn read(&self, pr: &str, head: &str) -> Value {
        let ctx = Context {
            projects: &[],
            author: Author::UiUser,
            clock: &self.clock,
            store: self.view(),
            ai: None,
            principal: anvil_core::Principal::Pilot,
        };
        let input = obj(&[("pr", pr), ("head", head)]);
        block_on(Module::<anvil_sqlite::SqliteStore>::execute(
            &Diff,
            "diff.summary",
            input,
            &ctx,
        ))
        .expect("store")
        .expect("summary")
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

#[test]
fn summary_lists_the_review_of_each_decision() {
    let f = fx("lists");
    f.plant(PR, API, State::Rejected, Some("too wide"));
    let row = f.read(PR, HEAD);
    let (api, dep) = (decision_row(&row, API), decision_row(&row, DEP));
    assert_eq!(s(api, "review"), Some("rejected"));
    assert_eq!(s(api, "reason"), Some("too wide"));
    assert_eq!(s(api, "reviewed_head"), Some(HEAD));
    let digest = digest_of(&summary(HEAD, "New endpoint"), API);
    assert_eq!(s(api, "digest"), Some(digest.as_str()));
    assert_eq!(s(dep, "review"), Some("to_review"));
    assert!(text(dep, "reviewed_head").is_none());
    let read = <Diff as Module<anvil_sqlite::SqliteStore>>::actions(&Diff);
    let read = read.iter().find(|a| a.name == "diff.summary").unwrap();
    assert_eq!((read.mutating, read.pilot_only), (false, false));
}

#[test]
fn stale_reviews_are_listed_apart() {
    // The head moved and the decision's text changed: its review no longer applies.
    let f = fx("stale");
    f.plant(PR, API, State::Rejected, Some("too wide"));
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
    f.plant("acme/app#12", API, State::Rejected, Some("x"));
    let row = f.read("acme/app#1", HEAD);
    assert_eq!(s(decision_row(&row, API), "review"), Some("to_review"));
    let Value::Object(m) = &row else { panic!() };
    assert!(m.get("stale_reviews").is_none());
    f.plant("acme/app#1", DEP, State::Accepted, None);
    let row = f.read("acme/app#12", HEAD);
    assert_eq!(s(decision_row(&row, DEP), "review"), Some("to_review"));
    assert_eq!(s(decision_row(&row, API), "review"), Some("rejected"));
}
