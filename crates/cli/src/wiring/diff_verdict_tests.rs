//! `diff.verdict.set` and `.list` through the module on a temporary store (ST-27 T-2; each test
//! names its case of `02_specs.md`). The summary is a fixture document: the stored summary carries
//! no `decisions` until ST-26 PR 4, so `record` and `document` take it as a `Value`.

use arbitre_core::{
    Author, Clock, Module, Position, SimClock, Store, Write, check_pilot, conforms, decode,
};
use arbitre_sqlite::SqliteStore;

use super::super::{Diff, Summary, store};
use super::*;
use crate::store::block_on;

const A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const C: &str = "cccccccccccccccccccccccccccccccccccccccc";
const PR: &str = "acme/app#7";
const D1: &str = "dependency:Cargo.toml:serde";
const D2: &str = "public_api:src/lib.rs";
const D3: &str = "module:rust:app::x";
const S1: &str = "adds dependency \"serde\" to Cargo.toml";
const S2: &str = "changes the public API of src/lib.rs: adds 1, removes 0, changes 0";
const S3: &str = "creates module rust:app::x";

struct Fx {
    store: SqliteStore,
    clock: SimClock,
}

fn fx(tag: &str) -> Fx {
    let dir = std::env::temp_dir().join(format!("arbitre-verdict-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let store = crate::store::open(&dir.join("s.db")).expect("store");
    Fx {
        store,
        clock: SimClock::new(5_000),
    }
}

impl Fx {
    fn view(&self) -> ModuleStore<'_, SqliteStore> {
        ModuleStore::new(&self.store, "diff", Author::UiUser, &self.clock)
    }

    fn ctx(&self, author: Author) -> Context<'_, SqliteStore> {
        Context {
            author,
            clock: &self.clock,
            store: ModuleStore::new(&self.store, "diff", author, &self.clock),
            ai: None,
            caller: None,
        }
    }

    fn log(&self) -> Vec<Write> {
        let w = block_on(self.store.writes_since(Position::START))
            .unwrap()
            .unwrap();
        w.into_iter().map(|(_, w)| w).collect()
    }

    /// `set` on the fixture summary `sum`.
    fn set(&self, sum: &Value, kv: &[(&str, &str)]) -> Result<Value, ActionError> {
        let input = input(kv);
        let asked = ask(&input)?;
        let at = i64::try_from(self.clock.now()).unwrap();
        block_on(record(&asked, sum, at, &self.view())).unwrap()
    }

    fn list(&self, pr: &str, head: &str, sum: &Value) -> Value {
        let view = self.view();
        let pr = verdict::pr_key(pr);
        let rv = block_on(reviews(&view, &pr)).unwrap().unwrap();
        document(&pr, head, sum, &rv).unwrap()
    }

    fn body(&self, id: &str) -> Option<String> {
        let st = block_on(self.view().state(VERDICT, id)).unwrap().unwrap();
        present(st)?.text("body")
    }

    fn plant(&self, id: &str, body: &str) {
        let change = Change::field("body", body.as_bytes());
        block_on(self.view().apply(&[(VERDICT.into(), id.into(), change)]))
            .unwrap()
            .unwrap();
    }
}

fn input(kv: &[(&str, &str)]) -> Value {
    object(kv.iter().map(|(k, v)| (*k, Value::Str((*v).into()))))
}

fn set_in(decision: &str, state: &str) -> Vec<(&'static str, String)> {
    vec![
        ("pr", PR.into()),
        ("head", A.into()),
        ("decision", decision.into()),
        ("state", state.into()),
    ]
}

fn kv<'a>(v: &'a [(&'static str, String)]) -> Vec<(&'static str, &'a str)> {
    v.iter().map(|(k, s)| (*k, s.as_str())).collect()
}

fn s_(v: &str) -> Value {
    Value::Str(v.into())
}

/// A summary document with `decisions` as `(id, digest, summary)`.
fn sum(decs: &[(&str, &str, &str)]) -> Value {
    let list = decs
        .iter()
        .map(|(id, d, s)| object([("id", s_(id)), ("digest", s_(d)), ("summary", s_(s))]))
        .collect();
    object([("decisions", Value::List(list))])
}

fn fixture() -> Value {
    sum(&[(D1, "1:d1", S1), (D2, "1:d2", S2), (D3, "1:d3", S3)])
}

fn field<'a>(v: &'a Value, k: &str) -> &'a Value {
    match v {
        Value::Object(o) => o.get(k).unwrap_or_else(|| panic!("no {k} in {v:?}")),
        _ => panic!("{v:?}"),
    }
}

fn list_of<'a>(v: &'a Value, k: &str) -> &'a [Value] {
    match field(v, k) {
        Value::List(l) => l,
        o => panic!("{o:?}"),
    }
}

fn rows(v: &Value, k: &str) -> Vec<(String, String)> {
    list_of(v, k)
        .iter()
        .map(|r| {
            let t = |k| text(r, k).unwrap_or_default().to_string();
            (t("decision"), t("state"))
        })
        .collect()
}

fn refused(r: Result<Value, ActionError>) -> String {
    r.expect_err("refused").id().to_string()
}

fn pair(a: &str, b: &str) -> (String, String) {
    (a.into(), b.into())
}

fn written(v: &Value) -> bool {
    *field(v, "written") == Value::Bool(true)
}

#[test]
fn case01_accept_writes_the_literal_body_with_the_stored_summary() {
    let f = fx("c1");
    let out = f.set(&fixture(), &kv(&set_in(D1, "accepted"))).unwrap();
    let want = format!(
        r#"{{"at":5000,"digest":"1:d1","head":"{A}","state":"accepted","summary":"adds dependency \"serde\" to Cargo.toml"}}"#
    );
    assert_eq!(
        f.body("acme/app#7/dependency:Cargo.toml:serde").as_deref(),
        Some(want.as_str())
    );
    let doc = format!(
        r#"{{"decision":"{D1}","head":"{A}","pr":"acme/app#7","state":"accepted","written":true}}"#
    );
    assert_eq!(out, decode(&doc).unwrap());
}

#[test]
fn case02_reject_with_a_reason() {
    let f = fx("c2");
    let mut i = set_in(D2, "rejected");
    i.push(("reason", "breaks the contract".into()));
    let out = f.set(&fixture(), &kv(&i)).unwrap();
    assert_eq!(text(&out, "reason"), Some("breaks the contract"));
    let b = f.body("acme/app#7/public_api:src/lib.rs").unwrap();
    assert!(b.contains(r#""reason":"breaks the contract""#), "{b}");
}

#[test]
fn case03_same_again_writes_nothing_even_when_the_clock_moved() {
    let f = fx("c3");
    let owned = set_in(D1, "accepted");
    let i = kv(&owned);
    assert!(written(&f.set(&fixture(), &i).unwrap()));
    f.clock.advance(60_000);
    assert!(!written(&f.set(&fixture(), &i).unwrap()));
    assert_eq!(f.log().len(), 1);
}

#[test]
fn case04_overwrite_keeps_one_record_and_two_writes() {
    let f = fx("c4");
    f.set(&fixture(), &kv(&set_in(D1, "accepted"))).unwrap();
    f.set(&fixture(), &kv(&set_in(D1, "rejected"))).unwrap();
    assert_eq!(f.log().len(), 2);
    let l = f.list(PR, A, &fixture());
    assert_eq!(rows(&l, "decisions")[0], pair(D1, "rejected"));
}

#[test]
fn case05_reset_drops_the_reason_and_a_first_reset_writes() {
    let f = fx("c5");
    let mut i = set_in(D1, "accepted");
    i.push(("reason", "ok".into()));
    f.set(&fixture(), &kv(&i)).unwrap();
    let out = f.set(&fixture(), &kv(&set_in(D1, "to_review"))).unwrap();
    assert!(written(&out));
    let b = f.body("acme/app#7/dependency:Cargo.toml:serde").unwrap();
    assert!(!b.contains("reason"), "{b}");
    let first = f.set(&fixture(), &kv(&set_in(D3, "to_review"))).unwrap();
    assert!(written(&first), "no record yet");
    assert_eq!(f.log().len(), 3);
}

#[test]
fn case06_16_17_18_19_grammar_refusals_write_nothing() {
    let f = fx("grammar");
    let mut i = set_in(D1, "to_review");
    i.push(("reason", "why".into()));
    assert_eq!(refused(f.set(&fixture(), &kv(&i))), "verdict_invalid"); // 6
    let mut i = set_in(D1, "accepted");
    i[0].1 = "acme/app#07".into();
    assert_eq!(refused(f.set(&fixture(), &kv(&i))), "pr_input_invalid"); // 16
    let bad = set_in(D1, "maybe"); // 17: `state` is a string, the catalogue refuses `_` in enums
    assert_eq!(refused(f.set(&fixture(), &kv(&bad))), "verdict_invalid");
    for (reason, ok) in [
        ("x".repeat(200), true),
        ("x".repeat(201), false),
        ("a\u{7}b".into(), false),
        (String::new(), false),
    ] {
        let mut i = set_in(D1, "accepted");
        i.push(("reason", reason));
        let r = f.set(&fixture(), &kv(&i)); // 18, 19
        assert_eq!(r.is_ok(), ok, "{r:?}");
        if let Err(e) = r {
            assert_eq!(e.id(), "verdict_invalid");
        }
    }
    let empty = set_in("", "accepted");
    assert_eq!(refused(f.set(&fixture(), &kv(&empty))), "verdict_invalid");
    assert_eq!(f.log().len(), 1, "only the 200-character reason wrote");
}

#[test]
fn case11_12_13_14_37_decision_refusals_write_nothing() {
    let f = fx("decref");
    let no = |s: &Value, d: &str| refused(f.set(s, &kv(&set_in(d, "accepted"))));
    assert_eq!(no(&fixture(), "nope"), "decision_unknown"); // 11
    let other = sum(&[(D1, "1:d1", S1)]);
    assert_eq!(no(&other, D3), "decision_unknown"); // 12
    let big = object([("decisions_error", s_("change_too_large"))]);
    assert_eq!(no(&big, D1), "decisions_unavailable"); // 13
    assert_eq!(no(&object([]), D1), "decisions_unavailable"); // 14
    let item = object([("id", s_(D1)), ("summary", s_(S1))]);
    let nodigest = object([("decisions", Value::List(vec![item]))]);
    assert_eq!(no(&nodigest, D1), "decisions_unavailable"); // 37
    assert!(f.log().is_empty());
}

#[test]
fn case14_15_37_through_execute_an_unknown_head_and_a_summary_without_decisions() {
    let f = fx("exec");
    let ctx = f.ctx(Author::UiUser);
    let run = |name: &str| {
        let i = input(&[
            ("pr", PR),
            ("head", A),
            ("decision", D1),
            ("state", "accepted"),
        ]);
        block_on(Diff.execute(name, i, &ctx)).unwrap().unwrap_err()
    };
    assert_eq!(
        run("diff.verdict.set").id(),
        "pr_not_local",
        "no clone, none stored"
    );
    let stored = Summary {
        head: A.into(),
        base: C.into(),
        rules: vec![],
        zones: vec![],
    };
    block_on(store(&f.view(), &stored)).unwrap().unwrap();
    let n = f.log().len();
    for name in ["diff.verdict.set", "diff.verdict.list"] {
        assert_eq!(run(name).id(), "decisions_unavailable", "{name}");
    }
    assert_eq!(f.log().len(), n, "nothing written");
}

#[test]
fn case21_22_key_is_lower_case_and_the_id_is_verbatim() {
    let f = fx("key");
    let id = "config:.github/workflows/ci.yml#x";
    let s = sum(&[(id, "1:x", "edits a workflow")]);
    let mut i = set_in(id, "accepted");
    i[0].1 = "Acme/App#7".into();
    let out = f.set(&s, &kv(&i)).unwrap();
    assert_eq!(text(&out, "pr"), Some("acme/app#7"));
    let key = "acme/app#7/config:.github/workflows/ci.yml#x";
    assert!(f.body(key).is_some());
    let l = f.list("ACME/app#7", A, &s);
    assert_eq!(rows(&l, "decisions"), [pair(id, "accepted")]);
}

#[test]
fn case23_prefix_keeps_pr_1_apart_from_pr_12() {
    let f = fx("prefix");
    for pr in ["acme/app#1", "acme/app#12"] {
        let mut i = set_in(D1, "accepted");
        i[0].1 = pr.into();
        f.set(&fixture(), &kv(&i)).unwrap();
    }
    let l = f.list("acme/app#1", A, &sum(&[]));
    assert_eq!(rows(&l, "stale"), [pair(D1, "accepted")]);
}

#[test]
fn case24_to_28_35_36_list_follows_the_head() {
    let f = fx("list");
    f.set(&fixture(), &kv(&set_in(D1, "accepted"))).unwrap();
    let mut i = set_in(D2, "rejected");
    i.push(("reason", "breaks the contract".into()));
    f.set(&fixture(), &kv(&i)).unwrap();
    let l = f.list(PR, A, &fixture());
    let judged = [
        pair(D1, "accepted"),
        pair(D2, "rejected"),
        pair(D3, "to_review"),
    ];
    assert_eq!(rows(&l, "decisions"), judged);
    let d = list_of(&l, "decisions");
    assert_eq!(text(&d[0], "reviewed_head"), Some(A));
    assert_eq!(text(&d[1], "reason"), Some("breaks the contract"));
    assert_eq!(text(&d[2], "reviewed_head"), None);
    assert!(list_of(&l, "stale").is_empty()); // 24
    let l = f.list(PR, C, &fixture()); // 25: same states, still reviewed on A
    assert_eq!(rows(&l, "decisions"), judged);
    assert_eq!(text(&list_of(&l, "decisions")[0], "reviewed_head"), Some(A));
    assert!(list_of(&l, "stale").is_empty());
    let adds2 = "changes the public API of src/lib.rs: adds 2, removes 0, changes 0";
    let l = f.list(
        PR,
        C,
        &sum(&[(D1, "1:d1", S1), (D2, "1:d2x", adds2), (D3, "1:d3", S3)]),
    ); // 26
    assert_eq!(rows(&l, "decisions")[1], pair(D2, "to_review"));
    let st = &list_of(&l, "stale")[0];
    assert_eq!(rows(&l, "stale"), [pair(D2, "rejected")]);
    assert_eq!((text(st, "summary"), text(st, "head")), (Some(S2), Some(A)));
    let l = f.list(PR, C, &sum(&[(D2, "1:d2", S2), (D3, "1:d3", S3)])); // 27
    assert_eq!(rows(&l, "stale"), [pair(D1, "accepted")]);
    assert!(list_of(&f.list(PR, A, &fixture()), "stale").is_empty()); // 28
    let l = f.list(PR, C, &sum(&[(D1, "1:bumped", S1), (D2, "1:d2", S2)])); // 35
    assert_eq!(rows(&l, "decisions")[0], pair(D1, "to_review"));
    assert_eq!(rows(&l, "stale"), [pair(D1, "accepted")]);
    let l = f.list(PR, C, &sum(&[(D1, "1:d1", "reworded"), (D2, "1:d2", S2)])); // 36
    assert_eq!(rows(&l, "decisions")[0], pair(D1, "accepted"));
    assert!(list_of(&l, "stale").is_empty());
}

#[test]
fn case29_stale_is_sorted_by_id_whatever_the_state() {
    let f = fx("stale");
    f.set(&fixture(), &kv(&set_in(D3, "rejected"))).unwrap();
    f.set(&fixture(), &kv(&set_in(D1, "to_review"))).unwrap();
    f.set(&fixture(), &kv(&set_in(D2, "accepted"))).unwrap();
    let l = f.list(PR, C, &sum(&[]));
    let want = [
        pair(D1, "to_review"),
        pair(D3, "rejected"),
        pair(D2, "accepted"),
    ];
    assert_eq!(rows(&l, "stale"), want);
}

#[test]
fn case30_damaged_records_are_ignored_by_list_and_reported_by_revalidate() {
    let f = fx("damaged");
    f.set(&fixture(), &kv(&set_in(D1, "accepted"))).unwrap();
    f.plant("acme/app#7/bad-state", r#"{"state":"ok"}"#);
    let extra = format!(
        r#"{{"at":1,"digest":"1:d","extra":1,"head":"{A}","state":"accepted","summary":"s"}}"#
    );
    f.plant("acme/app#7/extra", &extra);
    f.plant("acme/app#7", "{}");
    let l = f.list(PR, A, &fixture());
    assert_eq!(rows(&l, "decisions")[0], pair(D1, "accepted"));
    assert!(list_of(&l, "stale").is_empty());
    let view = f.view();
    let records = block_on(view.records(VERDICT)).unwrap().unwrap();
    let all: Vec<_> = records
        .iter()
        .map(|(id, _)| (VERDICT.to_string(), id.clone()))
        .collect();
    let problems = block_on(Diff.revalidate(&all, &view)).unwrap().unwrap();
    let mut got: Vec<_> = problems
        .iter()
        .map(|p| (p.id.as_str(), p.record.id.as_str()))
        .collect();
    got.sort();
    assert_eq!(
        got,
        [
            ("verdict_unreadable", "acme/app#7"),
            ("verdict_unreadable", "acme/app#7/bad-state"),
            ("verdict_unreadable", "acme/app#7/extra"),
        ]
    );
}

#[test]
fn inv5_list_leaves_the_store_byte_identical() {
    let f = fx("pure");
    f.set(&fixture(), &kv(&set_in(D1, "accepted"))).unwrap();
    let before = f.log();
    for head in [A, C] {
        f.list(PR, head, &fixture());
    }
    let ctx = f.ctx(Author::CliUser);
    let i = input(&[("pr", PR), ("head", A)]);
    let _ = block_on(Diff.execute("diff.verdict.list", i, &ctx)).unwrap();
    assert_eq!(f.log(), before);
}

#[test]
fn case08_09_20_33_the_descriptors() {
    let all = descriptors();
    let set = all.iter().find(|a| a.name == "diff.verdict.set").unwrap();
    let list = all.iter().find(|a| a.name == "diff.verdict.list").unwrap();
    assert!(set.pilot_only && set.mutating);
    assert!(!list.pilot_only && !list.mutating);
    for author in [Author::CliUser, Author::Assistant] {
        assert_eq!(check_pilot(set, author).unwrap_err().id(), "pilot_only");
        assert!(check_pilot(list, author).is_ok());
    }
    assert!(check_pilot(set, Author::UiUser).is_ok());
    let Schema::Object(props) = &set.input else {
        panic!()
    };
    assert!(
        props.iter().all(|p| p.name != "id"),
        "the gate reads `id` as a gesture"
    );
    let good = input(&kv(&set_in(D1, "accepted")));
    assert_eq!(conforms(&set.input, &good), Ok(()));
    let with = |k: &str, v: &str| {
        let Value::Object(mut m) = good.clone() else {
            panic!()
        };
        m.insert(k.into(), s_(v));
        Value::Object(m)
    };
    assert!(conforms(&set.input, &with("summary", "x")).is_err(), "20");
    assert!(conforms(&set.input, &with("id", "g1")).is_err(), "33");
}

#[test]
fn the_documents_conform_to_their_output_schemas() {
    let f = fx("schema");
    let all = descriptors();
    let schema = |n: &str| all.iter().find(|a| a.name == n).unwrap().output.clone();
    let mut i = set_in(D2, "rejected");
    i.push(("reason", "no".into()));
    let out = f.set(&fixture(), &kv(&i)).unwrap();
    assert_eq!(conforms(&schema("diff.verdict.set"), &out), Ok(()));
    let l = f.list(PR, C, &sum(&[(D1, "1:d1", S1)]));
    assert_eq!(list_of(&l, "stale").len(), 1);
    assert_eq!(conforms(&schema("diff.verdict.list"), &l), Ok(()));
    let l = f.list(PR, A, &fixture());
    assert_eq!(conforms(&schema("diff.verdict.list"), &l), Ok(()));
}

/// The first ```json block after the section heading of `docs/diff-check.md`.
fn documented_example() -> Value {
    let page = include_str!("../../../../docs/diff-check.md");
    let section = page
        .split("## Accept or reject a decision")
        .nth(1)
        .expect("section");
    let block = section.split("```json\n").nth(1).expect("example");
    decode(block.split("\n```").next().unwrap()).expect("the example is JSON")
}

#[test]
fn the_example_of_the_doc_is_what_list_prints() {
    let f = fx("doc");
    let (h1, h2, h3) = (
        "3f1c0a9d5e7b2c4f6a8e0b1d3c5f7a9b2d4e6f81",
        "91b0c2d4e6f8a0b2c4d6e8f0a1b3c5d7e9f1a377",
        "7d2e9b4a1c6f8e0a3b5d7f9c1e3a5b7d9f0c2e48",
    );
    let (sha, api, new, rx) = (
        "dependency:crates/diff/Cargo.toml:sha2",
        "public_api:crates/core/src/lib.rs",
        "module:rust:arbitre_diff::verdict",
        "dependency:crates/diff/Cargo.toml:regex",
    );
    let (s_sha, s_api, s_new, s_rx) = (
        "adds dependency \"sha2\" to crates/diff/Cargo.toml",
        "changes the public API of crates/core/src/lib.rs: adds 1, removes 1, changes 0",
        "creates module rust:arbitre_diff::verdict",
        "removes dependency \"regex\" from crates/diff/Cargo.toml",
    );
    let judged = sum(&[(sha, "1:a", s_sha), (api, "1:b", s_api), (rx, "1:c", s_rx)]);
    let pr = "acme/bulq-app#215";
    let on = |head, d, state, reason: Option<&str>| {
        let mut i = vec![
            ("pr", pr),
            ("head", head),
            ("decision", d),
            ("state", state),
        ];
        i.extend(reason.map(|r| ("reason", r)));
        f.set(&judged, &i).unwrap();
    };
    on(h1, sha, "accepted", None);
    on(h1, api, "rejected", Some("breaks the frozen contract"));
    on(h2, rx, "accepted", None);
    let now = sum(&[
        (sha, "1:a", s_sha),
        (api, "1:b", s_api),
        (new, "1:d", s_new),
    ]);
    assert_eq!(f.list(pr, h3, &now), documented_example());
}
