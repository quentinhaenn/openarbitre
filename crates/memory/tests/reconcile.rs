//! Questions, vocabulary edits, confirm and correct against the simulated store (ST-42 T-4;
//! matrix rows 1 to 12, 14, 17 to 26, 32, 37, 42, 43, 56 to 60, PROP-ST42-2).

use std::cell::Cell;

use arbitre_core::{Author, DeviceId, SimClock, SimStore, Store, read_items, ready};
use arbitre_memory::answer::{self, Adjust};
use arbitre_memory::key::Locator;
use arbitre_memory::ops::{self, AssertReq, Ctx, Failure};
use arbitre_memory::record::{Attest, Project, QKind, QState, Question};
use arbitre_memory::tbox::{Entry, Sort};
use proptest::prelude::*;

struct Fx {
    store: SimStore,
    clock: SimClock,
    n: Cell<u32>,
}

fn fx() -> Fx {
    Fx {
        store: SimStore::new(DeviceId::from_u128(1)),
        clock: SimClock::new(1_000),
        n: Cell::new(0),
    }
}

fn project(name: &str, env: &str) -> Project {
    Project {
        name: name.into(),
        environment: env.into(),
        repos: vec!["r1".into()],
    }
}

fn who(author: &str, verified: bool) -> Attest {
    Attest {
        author: author.into(),
        verified,
        tool: None,
        revision: None,
        fingerprints: None,
    }
}

fn refused(e: Failure) -> String {
    match e {
        Failure::Refused(e) => e.id().to_string(),
        other => panic!("{other:?}"),
    }
}

impl Fx {
    fn ctx(&self) -> Ctx<'_> {
        self.clock.advance(1);
        self.n.set(self.n.get() + 1);
        let seed: &'static str = Box::leak(format!("seed-{}", self.n.get()).into_boxed_str());
        Ctx::new(&self.clock, Author::CliUser, seed)
    }

    fn say(
        &self,
        p: &Project,
        by: &Attest,
        kinds: &[&str],
        statement: &str,
        links: &[(&str, &str)],
    ) -> String {
        let req = AssertReq {
            kinds: kinds.iter().map(|k| (*k).into()).collect(),
            statement: statement.into(),
            concerns: vec![],
            links: links
                .iter()
                .map(|(n, t)| ((*n).into(), (*t).into()))
                .collect(),
            attest: by.clone(),
        };
        ready(ops::assert(&self.store, &self.ctx(), p, &req)).unwrap()
    }

    fn classify(&self, p: &Project, by: &Attest, file: &str, class: &str) -> String {
        let loc = Locator::parse(file, &p.repos).unwrap();
        let (id, _) = ready(ops::classify(&self.store, &self.ctx(), p, &loc, class, by)).unwrap();
        id
    }

    fn withdraw(&self, id: &str, by: &str, on: bool) {
        ready(ops::withdraw(&self.store, &self.ctx(), id, by, on)).unwrap();
    }

    fn questions(&self) -> Vec<Question> {
        ready(answer::questions(&self.store)).unwrap()
    }

    fn open(&self, kind: QKind) -> Vec<Question> {
        let mut all: Vec<Question> = self
            .questions()
            .into_iter()
            .filter(|q| q.kind == kind && q.is_open())
            .collect();
        all.sort_by(|a, b| a.id.cmp(&b.id));
        all
    }

    fn answer(&self, q: &Question, option: &str) -> Result<(), Failure> {
        ready(answer::answer(
            &self.store,
            &self.ctx(),
            &q.id,
            option,
            &Adjust::default(),
        ))
    }

    /// Title and activity of the grouped item `mg-<n>`.
    fn group(&self, n: u32) -> Option<(String, bool)> {
        let (items, _) = ready(read_items(&self.store)).unwrap();
        items
            .into_iter()
            .find(|i| i.id == format!("mg-{n}"))
            .map(|i| (i.title, i.stored == arbitre_core::StoredStatus::Active))
    }

    fn relation(&self, name: &str, single_valued: bool) {
        let e = Entry::relation(name, &[], &[], single_valued);
        ready(answer::set_entry(&self.store, &self.ctx(), e)).unwrap();
    }

    fn read(&self, p: &Project, id: &str) -> ops::View {
        ready(ops::read(&self.store, &p.scope(), id)).unwrap()
    }
}

fn three_say_debt(f: &Fx, p: &Project) -> Vec<String> {
    ["debt", "Debt", "DEBT "]
        .iter()
        .enumerate()
        .map(|(i, kind)| f.say(p, &who(&format!("s-{i}"), true), &[kind], "owed", &[]))
        .collect()
}

#[test]
fn three_trusted_authors_raise_one_promotion_with_a_definition_only() {
    // rows 1, 56
    let f = fx();
    let p = project("p", "employer");
    f.say(&p, &who("s-0", true), &["debt"], "one", &[]);
    f.say(&p, &who("s-1", true), &["debt"], "two", &[]);
    assert!(f.open(QKind::Promotion).is_empty(), "two authors only");
    f.say(&p, &who("s-2", true), &["DEBT "], "three", &[]);
    let open = f.open(QKind::Promotion);
    assert_eq!(open.len(), 1);
    let q = &open[0];
    assert_eq!(q.key, "debt");
    assert_eq!(q.state, QState::Open);
    let proposal = q.proposal.clone().unwrap();
    assert_eq!(
        (proposal.name.as_str(), proposal.sort),
        ("debt", Sort::Class)
    );
    assert_eq!(
        f.group(1),
        Some(("Knowledge to arbitrate (1)".into(), true))
    );
}

#[test]
fn unlaunched_sessions_and_a_repeating_author_do_not_count() {
    // rows 2, 3
    let f = fx();
    let p = project("p", "employer");
    for i in 0..5 {
        f.say(&p, &who(&format!("anon-{i}"), false), &["debt"], "x", &[]);
    }
    for _ in 0..4 {
        f.say(&p, &who("s-0", true), &["debt"], "x", &[]);
    }
    assert!(f.questions().is_empty());
    assert_eq!(f.group(1), None);
}

#[test]
fn accepting_adds_a_version_and_rewrites_no_knowledge() {
    // rows 4, 11
    let f = fx();
    let p = project("p", "employer");
    let ids = three_say_debt(&f, &p);
    assert!(f.read(&p, &ids[0]).summary.untyped);
    let writes = ready(
        f.store
            .writes_of(&arbitre_memory::record::record("knowledge", &ids[0])),
    )
    .unwrap()
    .len();
    let q = f.open(QKind::Promotion).remove(0);
    f.answer(&q, "accept").unwrap();
    let v = ready(answer::vocabulary(&f.store, None)).unwrap();
    assert_eq!(v.version, 2);
    assert!(v.has_class("debt"));
    for id in &ids {
        assert!(!f.read(&p, id).summary.untyped, "no longer untyped");
    }
    let after = ready(
        f.store
            .writes_of(&arbitre_memory::record::record("knowledge", &ids[0])),
    )
    .unwrap()
    .len();
    assert_eq!(after, writes, "nothing rewritten");
    assert!(f.open(QKind::Promotion).is_empty());
    assert_eq!(
        f.group(1),
        Some(("Knowledge to arbitrate (1)".into(), false)),
        "done at zero"
    );
    let again = f.answer(&q, "accept").unwrap_err();
    assert_eq!(refused(again), "memory_question_closed");
}

#[test]
fn refusing_is_never_proposed_again_and_listed() {
    // row 5
    let f = fx();
    let p = project("p", "employer");
    three_say_debt(&f, &p);
    let q = f.open(QKind::Promotion).remove(0);
    f.answer(&q, "refuse").unwrap();
    for i in 3..10 {
        f.say(&p, &who(&format!("s-{i}"), true), &["debt"], "more", &[]);
    }
    assert!(f.open(QKind::Promotion).is_empty());
    let v = ready(answer::vocabulary(&f.store, None)).unwrap();
    assert!(v.is_refused("debt"));
    assert!(!v.has_class("debt"));
}

#[test]
fn two_scopes_reaching_n_give_one_question() {
    // row 6
    let f = fx();
    let (p1, p2) = (project("p1", "employer"), project("p2", "personal"));
    for p in [&p1, &p2] {
        for i in 0..3 {
            f.say(p, &who(&format!("s-{i}"), true), &["debt"], "x", &[]);
        }
    }
    assert_eq!(f.open(QKind::Promotion).len(), 1);
}

#[test]
fn moot_does_not_flap_and_a_new_author_reopens() {
    // rows 8, 9
    let f = fx();
    let p = project("p", "employer");
    let ids = three_say_debt(&f, &p);
    for id in &ids {
        f.withdraw(id, "s-0", true);
    }
    let q = &f.questions()[0];
    assert_eq!(q.state, QState::Moot);
    assert_eq!(q.authors_at_moot, vec!["s-0", "s-1", "s-2"]);
    for id in &ids {
        f.withdraw(id, "s-0", false);
    }
    assert!(f.open(QKind::Promotion).is_empty(), "same authors again");
    f.say(&p, &who("s-9", true), &["debt"], "new voice", &[]);
    let open = f.open(QKind::Promotion);
    assert_eq!(open.len(), 1);
    assert_eq!(open[0].generation, 2);
}

#[test]
fn accepting_with_an_unknown_end_refuses_and_keeps_the_question_open() {
    // row 10
    let f = fx();
    let p = project("p", "employer");
    for i in 0..3 {
        f.say(&p, &who(&format!("s-{i}"), true), &["depends"], "x", &[]);
    }
    let q = f.open(QKind::Promotion).remove(0);
    let adjust = Adjust {
        domain: Some(vec!["widget".into()]),
        ..Adjust::default()
    };
    let e = ready(answer::answer(&f.store, &f.ctx(), &q.id, "accept", &adjust)).unwrap_err();
    assert_eq!(refused(e), "memory_vocab_unknown_end");
    assert_eq!(f.open(QKind::Promotion).len(), 1);
    assert!(ready(answer::versions(&f.store)).unwrap().is_empty());
    let e = f.answer(&q, "maybe").unwrap_err();
    assert_eq!(refused(e), "memory_option_invalid");
    let e = ready(answer::answer(
        &f.store,
        &f.ctx(),
        "mq-nope",
        "accept",
        &Adjust::default(),
    ))
    .unwrap_err();
    assert_eq!(refused(e), "memory_question_unknown");
}

#[test]
fn a_hostile_name_is_accepted_untyped_and_never_asked_about() {
    // row 57
    let f = fx();
    let p = project("p", "employer");
    let long = "x".repeat(5_000);
    for kind in [long.as_str(), "line\nbreak"] {
        for i in 0..3 {
            let id = f.say(&p, &who(&format!("s-{i}"), true), &[kind], "x", &[]);
            assert!(f.read(&p, &id).summary.untyped);
        }
    }
    assert!(f.questions().is_empty());
}

#[test]
fn a_relation_promotion_proposes_the_observed_ends_and_single_value() {
    let f = fx();
    let p = project("p", "employer");
    let target = f.say(&p, &who("s-0", true), &["finding"], "1.2", &[]);
    for i in 0..3 {
        f.say(
            &p,
            &who(&format!("s-{i}"), true),
            &["decision"],
            &format!("app {i}"),
            &[("version_min", &target)],
        );
    }
    let q = f.open(QKind::Promotion).remove(0);
    let e = q.proposal.unwrap();
    assert_eq!(e.sort, Sort::Relation);
    assert_eq!(e.domain, vec!["decision"]);
    assert_eq!(e.codomain, vec!["finding"]);
    assert!(e.single_valued);
}

#[test]
fn an_explicit_contradiction_is_one_question_and_marks_both_sides() {
    // row 17, 24, 25, 26
    let f = fx();
    let p = project("p", "employer");
    let a = f.say(&p, &who("s-0", false), &["finding"], "uses tabs", &[]);
    let b = f.say(
        &p,
        &who("s-1", false),
        &["finding"],
        "uses spaces",
        &[("contradicts", &a)],
    );
    let open = f.open(QKind::Contradiction);
    assert_eq!(open.len(), 1);
    let id = open[0].id.clone();
    for k in [&a, &b] {
        let s = f.read(&p, k).summary;
        assert!(s.contradicted);
        assert_eq!(s.question.as_deref(), Some(id.as_str()));
    }
    assert_eq!(f.group(1).unwrap().0, "Knowledge to arbitrate (1)");
    // a session withdraws a side: lifted by it, never answered
    f.withdraw(&b, "s-5", true);
    let q = ready(answer::question(&f.store, &id)).unwrap();
    assert_eq!((q.state, q.by.as_str()), (QState::Lifted, "s-5"));
    assert!(!f.read(&p, &a).summary.contradicted);
    assert_eq!(
        refused(f.answer(&q, "keep_first").unwrap_err()),
        "memory_question_closed"
    );
    // the side comes back: generation 2
    f.withdraw(&b, "s-5", false);
    let q = ready(answer::question(&f.store, &id)).unwrap();
    assert_eq!((q.state, q.generation), (QState::Open, 2));
    assert_eq!(f.group(1).unwrap().0, "Knowledge to arbitrate (1)");
}

#[test]
fn keeping_one_side_withdraws_the_other_by_the_pilot_without_alert() {
    let f = fx();
    let p = project("p", "employer");
    let a = f.say(&p, &who("s-0", false), &["finding"], "one", &[]);
    let b = f.say(
        &p,
        &who("user", true),
        &["finding"],
        "two",
        &[("contradicts", &a)],
    );
    let q = f.open(QKind::Contradiction).remove(0);
    let pair = q.pair.clone().unwrap();
    f.answer(&q, "keep_first").unwrap();
    let (kept, dropped) = (&pair.a, &pair.b);
    assert!(!f.read(&p, kept).summary.withdrawn);
    let gone = f.read(&p, dropped);
    assert!(gone.summary.withdrawn);
    assert_eq!(gone.trace.last().unwrap().by, "user");
    assert!(gone.summary.alert.is_none(), "the pilot's own act");
    let _ = (a, b);
    assert!(f.open(QKind::Contradiction).is_empty());
}

#[test]
fn both_hold_declares_the_pair_compatible_for_that_motif() {
    // row 24
    let f = fx();
    let p = project("p", "employer");
    let a = f.say(&p, &who("s-0", false), &["finding"], "one", &[]);
    f.say(
        &p,
        &who("s-1", false),
        &["finding"],
        "two",
        &[("contradicts", &a)],
    );
    let q = f.open(QKind::Contradiction).remove(0);
    f.answer(&q, "both").unwrap();
    assert!(f.open(QKind::Contradiction).is_empty());
    f.say(&p, &who("s-2", false), &["finding"], "unrelated", &[]);
    assert!(
        f.open(QKind::Contradiction).is_empty(),
        "never raised again"
    );
}

#[test]
fn a_single_valued_relation_violated_asks_and_equal_values_agree() {
    // rows 18, 19
    let f = fx();
    let p = project("p", "employer");
    f.relation("version_min", true);
    let (a, b) = (
        f.say(&p, &who("s-0", false), &["finding"], "1.2", &[]),
        f.say(&p, &who("s-0", false), &["finding"], "1.4", &[]),
    );
    let same = f.say(&p, &who("s-0", false), &["finding"], "1.4", &[]);
    f.say(
        &p,
        &who("s-1", false),
        &["decision"],
        "same",
        &[("version_min", &b), ("version_min", &same)],
    );
    assert!(f.open(QKind::Contradiction).is_empty(), "1.4 and 1.4 agree");
    f.say(
        &p,
        &who("s-1", false),
        &["decision"],
        "app",
        &[("version_min", &a), ("version_min", &b)],
    );
    assert_eq!(f.open(QKind::Contradiction).len(), 1);
}

#[test]
fn adding_a_constraint_over_existing_data_asks_for_every_pair_and_removing_lifts_them() {
    // rows 12, 22
    let f = fx();
    let p = project("p", "employer");
    let vals: Vec<String> = ["1.1", "1.2", "1.3"]
        .iter()
        .map(|v| f.say(&p, &who("s-0", false), &["finding"], v, &[]))
        .collect();
    for i in 0..2 {
        f.say(
            &p,
            &who("s-1", false),
            &["decision"],
            &format!("app {i}"),
            &[("depends_on", &vals[0]), ("depends_on", &vals[1])],
        );
    }
    assert!(
        f.open(QKind::Contradiction).is_empty(),
        "not single-valued yet"
    );
    f.relation("depends_on", true);
    assert_eq!(
        f.open(QKind::Contradiction).len(),
        2,
        "one per violating pair"
    );
    assert_eq!(f.group(1).unwrap().0, "Knowledge to arbitrate (2)");
    ready(answer::remove_entry(&f.store, &f.ctx(), "depends_on")).unwrap();
    assert!(f.open(QKind::Contradiction).is_empty());
    let lifted: Vec<_> = f
        .questions()
        .into_iter()
        .filter(|q| q.state == QState::Lifted)
        .collect();
    assert!(lifted.len() == 2 && lifted.iter().all(|q| q.by == "user"));
    let v = ready(answer::vocabulary(&f.store, None)).unwrap();
    assert!(v.is_refused("depends_on"));
    assert_eq!(
        f.group(1),
        Some(("Knowledge to arbitrate (2)".into(), false)),
        "done at zero"
    );
}

#[test]
fn frozen_entries_refuse_and_old_versions_read_back() {
    // rows 13, 15
    let f = fx();
    let e = ready(answer::remove_entry(&f.store, &f.ctx(), "concerns")).unwrap_err();
    assert_eq!(refused(e), "memory_entry_frozen");
    f.relation("depends_on", false);
    f.relation("depends_on", true);
    let v1 = ready(answer::vocabulary(&f.store, Some(1))).unwrap();
    assert!(v1.entry("depends_on").is_none());
    let v2 = ready(answer::vocabulary(&f.store, Some(2))).unwrap();
    assert!(!v2.entry("depends_on").unwrap().single_valued);
    let v3 = ready(answer::vocabulary(&f.store, None)).unwrap();
    assert!(v3.entry("depends_on").unwrap().single_valued);
    assert_eq!(
        refused(ready(answer::vocabulary(&f.store, Some(9))).unwrap_err()),
        "memory_invalid"
    );
}

#[test]
fn the_starting_vocabulary_has_no_exclusive_pair() {
    // row 14
    let f = fx();
    let p = project("p", "employer");
    f.classify(&p, &who("s-0", false), "r1:src/migrations", "trap");
    f.classify(&p, &who("s-1", false), "r1:src/migrations", "convention");
    assert!(f.questions().is_empty());
}

#[test]
fn exclusive_classes_on_one_individual_ask_and_keep_first_retires_the_other_edge() {
    // row 21
    let f = fx();
    let p = project("p", "employer");
    let mut dep = Entry::class("deprecated");
    ready(answer::set_entry(&f.store, &f.ctx(), dep.clone())).unwrap();
    dep = Entry::class("maintained");
    dep.disjoint_with = vec!["deprecated".into()];
    ready(answer::set_entry(&f.store, &f.ctx(), dep)).unwrap();
    let id = f.classify(&p, &who("s-0", false), "r1:src/db", "deprecated");
    f.classify(&p, &who("s-1", false), "r1:src/db", "Maintained");
    let q = f.open(QKind::Contradiction).remove(0);
    let pair = q.pair.clone().unwrap();
    f.answer(&q, "keep_first").unwrap();
    let edges = f.read(&p, &id).edges;
    let retired = |eid: &str| {
        edges
            .iter()
            .find(|e| e.edge.id == eid)
            .unwrap()
            .edge
            .retired
    };
    assert!(!retired(&pair.a) && retired(&pair.b));
    assert!(f.open(QKind::Contradiction).is_empty());
}

#[test]
fn confirm_adds_an_attestation_and_confirmed_needs_two_trusted_authors() {
    // rows 32, 42, 43
    let f = fx();
    let p = project("p", "employer");
    let id = f.say(&p, &who("s-0", false), &["finding"], "x", &[]);
    let confirm = |by: Attest| ready(ops::confirm(&f.store, &f.ctx(), &p.scope(), &id, &by));
    confirm(who("s-1", false)).unwrap();
    confirm(who("s-2", false)).unwrap();
    let s = f.read(&p, &id);
    assert_eq!(s.attestations.len(), 3);
    assert!(!s.summary.confirmed, "unverified authors");
    confirm(who("s-3", true)).unwrap();
    assert!(!f.read(&p, &id).summary.confirmed, "one trusted author");
    confirm(who("s-4", true)).unwrap();
    assert!(f.read(&p, &id).summary.confirmed);
    f.withdraw(&id, "s-0", true);
    assert_eq!(
        refused(confirm(who("s-5", true)).unwrap_err()),
        "memory_withdrawn"
    );
    let other = project("q", "employer").scope();
    let e = ready(ops::confirm(
        &f.store,
        &f.ctx(),
        &other,
        &id,
        &who("s-5", true),
    ))
    .unwrap_err();
    assert_eq!(refused(e), "memory_not_found");
}

#[test]
fn a_correction_is_one_batch_derived_and_alerts_on_the_pilots_knowledge() {
    // rows 37, 38, 60
    let f = fx();
    let p = project("p", "employer");
    let old = f.say(&p, &who("user", true), &["convention"], "tabs", &[]);
    let by = who("s-3", false);
    let new = ready(ops::correct(&f.store, &f.ctx(), &p, &old, "spaces", &by)).unwrap();
    let k = f.read(&p, &new);
    assert_eq!(k.summary.kinds, vec!["convention"]);
    assert!(
        k.edges
            .iter()
            .any(|e| e.edge.name == "derived_from" && e.edge.to == old)
    );
    let was = f.read(&p, &old);
    assert!(was.summary.withdrawn);
    assert_eq!(
        was.summary.alert.map(|a| a.as_str()),
        Some("user_knowledge_corrected")
    );
    assert!(
        f.open(QKind::Contradiction).is_empty(),
        "a correction asks nothing"
    );
    assert_eq!(
        f.group(1).unwrap(),
        ("Knowledge to arbitrate (1)".into(), true),
        "the alert counts"
    );
    // crash: nothing visible
    let before = ready(f.store.writes_since(arbitre_core::Position::START))
        .unwrap()
        .len();
    f.store.crash_next_write();
    assert!(ready(ops::correct(&f.store, &f.ctx(), &p, &new, "again", &by)).is_err());
    f.store.reopen();
    assert_eq!(
        ready(f.store.writes_since(arbitre_core::Position::START))
            .unwrap()
            .len(),
        before
    );
}

#[test]
fn the_pilots_own_withdrawal_leaves_the_count_unchanged() {
    // row 60
    let f = fx();
    let p = project("p", "employer");
    let id = f.say(&p, &who("user", true), &["convention"], "tabs", &[]);
    f.withdraw(&id, "user", true);
    assert_eq!(f.group(1), None);
    f.withdraw(&id, "user", false);
    f.withdraw(&id, "s-9", true);
    assert_eq!(f.group(1).unwrap().0, "Knowledge to arbitrate (1)");
}

#[test]
fn seen_takes_an_alert_out_of_n_and_a_new_alert_counts_again() {
    // rows 62, 63
    let f = fx();
    let p = project("p", "employer");
    let id = f.say(&p, &who("user", true), &["convention"], "tabs", &[]);
    f.withdraw(&id, "s-9", true);
    assert_eq!(f.group(1).unwrap().0, "Knowledge to arbitrate (1)");
    let before = f.read(&p, &id);
    assert!(!before.summary.alert_seen);
    ready(ops::seen(&f.store, &f.ctx(), &id)).unwrap();
    assert!(!f.group(1).unwrap().1, "N is 0: the group item is done");
    let after = f.read(&p, &id);
    assert!(after.summary.withdrawn, "the knowledge is untouched");
    assert_eq!(after.trace, before.trace);
    assert_eq!(
        after.summary.alert.map(|a| a.as_str()),
        Some("user_knowledge_withdrawn")
    );
    assert!(after.summary.alert_seen);
    ready(ops::seen(&f.store, &f.ctx(), &id)).unwrap();
    assert!(!f.group(1).unwrap().1, "seen twice is seen");
    f.withdraw(&id, "user", false);
    f.withdraw(&id, "s-9", true);
    assert_eq!(f.group(2).unwrap().0, "Knowledge to arbitrate (1)");
    assert!(!f.read(&p, &id).summary.alert_seen);
}

#[test]
fn seen_on_an_alert_of_an_edge_and_only_on_a_standing_alert() {
    // rows 62, 64
    let f = fx();
    let p = project("p", "employer");
    let other = f.say(&p, &who("s-0", false), &["finding"], "b", &[]);
    let id = f.say(
        &p,
        &who("user", true),
        &["finding"],
        "a",
        &[("contradicts", &other)],
    );
    let edge = f.read(&p, &id).edges[0].edge.id.clone();
    let err = |f: &Fx, x: &str| refused(ready(ops::seen(&f.store, &f.ctx(), x)).unwrap_err());
    assert_eq!(err(&f, &edge), "memory_no_alert", "not retired");
    assert_eq!(err(&f, &id), "memory_no_alert", "not withdrawn");
    assert_eq!(err(&f, "nope"), "memory_no_alert", "unknown");
    f.withdraw(&id, "user", true);
    assert_eq!(err(&f, &id), "memory_no_alert", "the pilot's own act");
    f.withdraw(&id, "user", false);
    ready(ops::withdraw_edge(&f.store, &f.ctx(), &edge, "s-1")).unwrap();
    assert_eq!(f.group(1).unwrap().0, "Knowledge to arbitrate (1)");
    ready(ops::seen(&f.store, &f.ctx(), &edge)).unwrap();
    assert!(!f.group(1).unwrap().1);
}

#[test]
fn the_group_item_follows_n_and_the_next_one_opens_the_next_generation() {
    // row 59
    let f = fx();
    let p = project("p", "employer");
    let a = f.say(&p, &who("s-0", false), &["finding"], "a", &[]);
    f.say(
        &p,
        &who("s-1", false),
        &["finding"],
        "b",
        &[("contradicts", &a)],
    );
    f.say(
        &p,
        &who("s-1", false),
        &["finding"],
        "c",
        &[("contradicts", &a)],
    );
    assert_eq!(
        f.group(1).unwrap(),
        ("Knowledge to arbitrate (2)".into(), true)
    );
    f.answer(&f.open(QKind::Contradiction)[0], "both").unwrap();
    assert_eq!(
        f.group(1).unwrap(),
        ("Knowledge to arbitrate (1)".into(), true)
    );
    f.answer(&f.open(QKind::Contradiction)[0], "both").unwrap();
    assert!(!f.group(1).unwrap().1, "done at zero");
    let d = f.say(&p, &who("s-2", false), &["finding"], "d", &[]);
    assert_eq!(f.group(2), None);
    f.say(
        &p,
        &who("s-3", false),
        &["finding"],
        "e",
        &[("contradicts", &d)],
    );
    assert_eq!(
        f.group(2).unwrap(),
        ("Knowledge to arbitrate (1)".into(), true)
    );
}

#[test]
fn a_failed_question_write_never_refuses_the_assertion_and_reconcile_repairs() {
    // row 58
    let f = fx();
    let p = project("p", "employer");
    let a = f.say(&p, &who("s-0", false), &["finding"], "a", &[]);
    let req = AssertReq {
        kinds: vec!["finding".into()],
        statement: "b".into(),
        concerns: vec![],
        links: vec![("contradicts".into(), a)],
        attest: who("s-1", false),
    };
    // room for the base write only: knowledge 2, attestation 4, edge 5, item 5, one commit
    f.store.full_after(2 + 4 + 5 + 5 + 1);
    let ctx = f.ctx();
    let id = ready(ops::assert(&f.store, &ctx, &p, &req)).unwrap();
    f.store.full_after(usize::MAX);
    assert!(ctx.pending.get(), "reconcile: pending");
    assert!(ready(ops::knowledge(&f.store, &id)).unwrap().is_some());
    assert!(f.open(QKind::Contradiction).is_empty());
    let ctx = f.ctx();
    ready(ops::reconcile(&f.store, &ctx, "s-1")).unwrap();
    assert!(!ctx.pending.get());
    assert_eq!(f.open(QKind::Contradiction).len(), 1);
}

#[derive(Debug, Clone)]
enum Step {
    Assert(Option<usize>),
    Withdraw(usize, bool),
    Retire(usize),
}

fn steps() -> impl Strategy<Value = Vec<Step>> {
    let step = prop_oneof![
        proptest::option::of(0usize..8).prop_map(Step::Assert),
        (0usize..8, any::<bool>()).prop_map(|(i, on)| Step::Withdraw(i, on)),
        (0usize..8).prop_map(Step::Retire),
    ];
    proptest::collection::vec(step, 1..14)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(24))]

    // PROP-ST42-2: open questions are the current contradictions, after every step.
    #[test]
    fn open_questions_equal_the_current_contradictions(plan in steps()) {
        let f = fx();
        let p = project("p", "employer");
        let mut ids: Vec<String> = Vec::new();
        let mut gone: Vec<bool> = Vec::new();
        // (from, to, retired, edge id)
        let mut links: Vec<(usize, usize, bool, String)> = Vec::new();
        for step in plan {
            match step {
                Step::Assert(to) => {
                    let to = to.filter(|t| *t < ids.len());
                    let link: Vec<(&str, &str)> = to
                        .map(|t| ("contradicts", ids[t].as_str()))
                        .into_iter()
                        .collect();
                    let id = f.say(&p, &who("s-0", false), &["finding"], &format!("k{}", ids.len()), &link);
                    if let Some(t) = to {
                        let e = ready(ops::read(&f.store, &p.scope(), &id)).unwrap().edges
                            .iter().find(|e| e.edge.name == "contradicts").unwrap().edge.id.clone();
                        links.push((ids.len(), t, false, e));
                    }
                    ids.push(id);
                    gone.push(false);
                }
                Step::Withdraw(i, on) if i < ids.len() && gone[i] != on => {
                    f.withdraw(&ids[i], "s-0", on);
                    gone[i] = on;
                }
                Step::Retire(j) if !links.is_empty() => {
                    let at = j % links.len();
                    let l = &mut links[at];
                    if !l.2 {
                        ready(ops::withdraw_edge(&f.store, &f.ctx(), &l.3, "s-0")).unwrap();
                        l.2 = true;
                    }
                }
                _ => {}
            }
            let mut expect: Vec<(String, String)> = links
                .iter()
                .filter(|(a, b, r, _)| !r && !gone[*a] && !gone[*b])
                .map(|(a, b, _, _)| {
                    let (x, y) = (ids[*a].clone(), ids[*b].clone());
                    if x <= y { (x, y) } else { (y, x) }
                })
                .collect();
            expect.sort();
            let mut got: Vec<(String, String)> = f
                .open(QKind::Contradiction)
                .iter()
                .map(|q| {
                    let p = q.pair.clone().unwrap();
                    (p.a, p.b)
                })
                .collect();
            got.sort();
            prop_assert_eq!(got, expect);
        }
    }
}
