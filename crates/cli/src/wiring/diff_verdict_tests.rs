//! ST-223 T-5, T-6, T-6a: the pilot's verdicts, questions and objections, over a real clone and store.

use anvil_core::{Ai, AiError, Author, Change, LocalBoxFuture, ModuleStore, SimClock, Value};
use anvil_diff::verdict::{self, Review};

use super::Diff;
use super::interpret_tests::{Fx, at, commit, fixture, list, obj, opt, s, text, txt};
use crate::store::block_on;

const PR: &str = "o/r#7";

/// Explains the changed lines of the fixture, one decision per group of line numbers.
pub(super) struct Tell<'a>(pub(super) &'a [(&'a str, &'a [i64])]);

impl Ai for Tell<'_> {
    fn complete<'a>(
        &'a self,
        request: &'a Value,
        _timeout_ms: u64,
    ) -> LocalBoxFuture<'a, Result<Value, AiError>> {
        let none = || Value::List(vec![]);
        let stmt = |t: &str| obj(&[("text", s(t)), ("basis", s("inferred"))]);
        let told = |(id, lines): &(&str, &[i64])| {
            let cites = |i: &&Value| {
                let here = |n: &i64| at(i, "line") == &Value::Int(*n);
                txt(i, "kind") == "fragment" && lines.iter().any(here)
            };
            let cited = list(request, "items").iter().filter(cites);
            let cited = cited.map(|i| at(i, "id").clone()).collect();
            obj(&[
                ("id", s(id)),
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
        let all = Value::List(self.0.iter().map(told).collect());
        let answer = obj(&[("schema", Value::Int(1)), ("decisions", all)]);
        let attempt = obj(&[
            ("n", Value::Int(1)),
            ("outcome", s("ok")),
            ("duration_ms", Value::Int(1)),
            ("cost", obj(&[("microusd", Value::Int(1))])),
        ]);
        let meta = obj(&[
            ("attempts", Value::List(vec![attempt])),
            ("cost", Value::Int(1)),
            ("model_id", s("model-x")),
            ("claude_version", s("2.1.0")),
        ]);
        Box::pin(async move { Ok(obj(&[("answer", answer), ("meta", meta)])) })
    }
}

impl Fx {
    /// The report of `head`, then explained by `told`.
    pub(super) fn explained(&self, head: &str, told: &[(&str, &[i64])]) -> Value {
        self.move_to(head);
        let id = txt(&self.report(head), "id");
        let input = [
            ("pr", s(PR)),
            ("report", s(&id)),
            ("again", Value::Bool(false)),
        ];
        self.call("diff.interpret", obj(&input), Some(&Tell(told)))
            .unwrap()
    }

    pub(super) fn reviews(&self) -> Value {
        self.call("diff.reviews", obj(&[("pr", s(PR))]), None)
            .unwrap()
    }

    fn version(&self) -> i64 {
        match at(&self.reviews(), "review_version") {
            Value::Int(n) => *n,
            other => panic!("{other:?}"),
        }
    }

    /// The row of `id` in the live decisions, else in what is still owed.
    pub(super) fn row(&self, id: &str) -> Value {
        let all = self.reviews();
        let find = |l: &[Value]| l.iter().find(|d| txt(d, "id") == id).cloned();
        let live = find(list(&all, "decisions"));
        live.or_else(|| find(list(&all, "rejections.carriers")))
            .unwrap_or_else(|| panic!("no {id} in {all:?}"))
    }

    fn state(&self, id: &str) -> String {
        txt(&self.row(id), "state")
    }

    /// `kind id` of what is still owed.
    fn owed(&self) -> Vec<String> {
        let all = self.reviews();
        assert_eq!(txt(&all, "rejections.state"), "known", "{all:?}");
        let one = |c: &Value| format!("{} {}", txt(c, "kind"), txt(c, "id"));
        list(&all, "rejections.carriers").iter().map(one).collect()
    }

    /// The verdict on what the pilot sees now; the error id when refused.
    pub(super) fn judge(
        &self,
        id: &str,
        verdict: &str,
        reason: Option<&str>,
    ) -> Result<Value, String> {
        let revision = txt(&self.row(id), "review_revision");
        let head = self.forge_head();
        self.judge_at(&head, id, &revision, verdict, reason)
    }

    fn judge_at(
        &self,
        head: &str,
        id: &str,
        revision: &str,
        verdict: &str,
        reason: Option<&str>,
    ) -> Result<Value, String> {
        let mut input = vec![
            ("pr", s(PR)),
            ("head", s(head)),
            ("decision", s(id)),
            ("review_revision", s(revision)),
            ("verdict", s(verdict)),
        ];
        input.extend(reason.map(|r| ("reason", s(r))));
        let out = self.call("diff.verdict", obj(&input), None);
        out.map_err(|e| e.id().to_string())
    }

    fn forge_head(&self) -> String {
        self.forge.borrow().as_ref().unwrap().head.clone()
    }

    /// Commits `src/a.txt` on the branch; the new head.
    pub(super) fn push(&self, five: &str, thirty: &str) -> String {
        commit(&self.repo, &[("src/a.txt", &text(five, thirty))])
    }

    pub(super) fn ask(&self, more: &[(&str, Value)]) -> Result<Value, String> {
        let head = self.forge_head();
        let mut input = vec![
            ("pr", s(PR)),
            ("head", s(&head)),
            ("question", s("Why this value?")),
        ];
        input.extend(more.iter().cloned());
        let out = self.call("diff.ask", obj(&input), None);
        out.map_err(|e| e.id().to_string())
    }

    pub(super) fn answer(&self, pr: &str, request: &str, event: &str) -> Result<Value, String> {
        let input = [
            ("pr", s(pr)),
            ("request", s(request)),
            ("event", s(event)),
            ("answer", s("Because of the limit.")),
        ];
        let out = self.call("diff.answer", obj(&input), None);
        out.map_err(|e| e.id().to_string())
    }
}

fn words(v: &Value, path: &str, key: &str) -> Vec<String> {
    list(v, path).iter().map(|a| txt(a, key)).collect()
}

// ---- verdicts

#[test]
fn a_refusal_is_owed_until_the_pilot_accepts_even_within_one_clock_tick() {
    let fx = fixture("st223-owed");
    fx.explained(&fx.h1, &[("d-five", &[5])]);
    assert_eq!(fx.state("d-five"), "to_review");
    let before = fx.version();
    let out = fx.judge("d-five", "rejected", Some("wrong bound")).unwrap();
    assert_eq!(at(&out, "review_version"), &Value::Int(before + 1));
    let row = fx.row("d-five");
    assert_eq!(txt(&row, "state"), "rejected");
    assert_eq!(txt(&row, "reason"), "wrong bound");
    assert_eq!(
        words(&row, "actions", "verdict"),
        ["accepted", "clarification_requested"]
    );
    assert_eq!(fx.owed(), ["decision d-five"]);
    // the clock of the fixture does not move: the order of the acts still holds
    fx.judge("d-five", "accepted", None).unwrap();
    assert_eq!(fx.state("d-five"), "accepted");
    assert_eq!(fx.owed(), [""; 0]);
    fx.judge("d-five", "rejected", Some("on second thought"))
        .unwrap();
    assert_eq!(fx.owed(), ["decision d-five"]);
    assert_eq!(fx.records("review-log").len(), 3, "nothing is replaced");
}

#[test]
fn a_verdict_on_something_else_than_what_is_shown_is_refused_and_writes_nothing() {
    let fx = fixture("st223-stale");
    fx.explained(&fx.h1, &[("d-five", &[5])]);
    let now = txt(&fx.row("d-five"), "review_revision");
    let writes = fx.writes();
    let on = |head: &str, id: &str, revision: &str, verdict: &str, reason| {
        fx.judge_at(head, id, revision, verdict, reason)
            .unwrap_err()
    };
    let h1 = fx.h1.as_str();
    assert_eq!(
        on(&fx.h2, "d-five", &now, "accepted", None),
        "review_stale_head"
    );
    assert_eq!(
        on(h1, "d-five", "r-old", "accepted", None),
        "review_stale_revision"
    );
    assert_eq!(
        on(h1, "d-nobody", &now, "accepted", None),
        "review_not_allowed"
    );
    assert_eq!(
        on(h1, "d-five", &now, "acknowledged", None),
        "review_not_allowed"
    );
    assert_eq!(
        on(h1, "d-five", &now, "rejected", None),
        "review_reason_invalid"
    );
    assert_eq!(
        on(h1, "d-five", &now, "rejected", Some("two\nlines")),
        "review_reason_invalid"
    );
    assert_eq!(
        on(h1, "d-five", &now, "accepted", Some("why not")),
        "review_reason_invalid"
    );
    let long = "x".repeat(201);
    assert_eq!(
        on(h1, "d-five", &now, "rejected", Some(&long)),
        "review_reason_invalid"
    );
    assert_eq!(
        on(h1, "d-five", &now, "rejected", Some("")),
        "review_reason_invalid"
    );
    // not a verdict of this action
    assert_eq!(
        on(h1, "d-five", &now, "to_review", None),
        "review_input_invalid"
    );
    // a question is `diff.ask`, never a bare verdict
    assert_eq!(
        on(h1, "d-five", &now, "clarification_requested", None),
        "review_not_allowed"
    );
    // the forge moved: the head shown is no longer the one of the pull request
    fx.move_to(&fx.h2);
    assert_eq!(
        on(h1, "d-five", &now, "accepted", None),
        "review_stale_head"
    );
    assert_eq!(fx.writes(), writes);
    // the bound itself is kept
    fx.move_to(h1);
    let edge = "x".repeat(200);
    fx.judge_at(h1, "d-five", &now, "rejected", Some(&edge))
        .unwrap();
    assert_eq!(txt(&fx.row("d-five"), "reason"), edge);
}

#[test]
fn a_refusal_outlives_the_change_it_was_given_on() {
    let fx = fixture("st223-outlives");
    fx.explained(&fx.h1, &[("d-thirty", &[30])]);
    fx.judge("d-thirty", "rejected", Some("no")).unwrap();
    // the agent removes the refused line
    let undone = fx.push("five", "line 30");
    fx.move_to(&undone);
    fx.report(&undone);
    assert_eq!(fx.owed(), ["withdrawn d-thirty"]);
    let row = fx.row("d-thirty");
    assert_eq!(words(&row, "actions", "verdict"), ["acknowledged"]);
    assert_eq!(txt(&row, "reason"), "no", "the pilot reads what he refused");
    fx.judge("d-thirty", "acknowledged", None).unwrap();
    assert_eq!(fx.owed(), [""; 0]);
    // cleared by an act of his own: the same change, back, is a new one to review
    let back = fx.push("five", "thirty");
    fx.move_to(&back);
    fx.report(&back);
    assert_eq!(fx.owed(), [""; 0]);
}

#[test]
fn a_refused_part_removed_then_put_back_is_still_refused() {
    // the five conditions of "Conditions before the merge gate goes live"
    let fx = fixture("st223-back");
    fx.explained(&fx.h1, &[("d-both", &[5, 30])]);
    fx.judge("d-both", "rejected", Some("not the second"))
        .unwrap();
    let undone = fx.push("five", "line 30");
    fx.explained(&undone, &[("d-rest", &[5])]);
    assert_eq!(fx.owed(), ["decision d-rest"], "the rest inherits");
    fx.judge("d-rest", "accepted", None).unwrap();
    assert_eq!(fx.owed(), [""; 0], "the refused part is gone");
    let back = fx.push("five", "thirty");
    fx.move_to(&back);
    fx.report(&back);
    assert_eq!(fx.owed(), ["withdrawn d-both"], "put back, unexplained");
    fx.explained(&back, &[("d-again", &[30])]);
    assert_eq!(fx.owed(), ["decision d-again"], "put back, explained");
    assert_eq!(fx.state("d-rest"), "accepted", "the rest stays accepted");
    fx.judge("d-again", "accepted", None).unwrap();
    assert_eq!(fx.owed(), [""; 0]);
}

#[test]
fn a_refused_part_put_back_in_another_file_is_still_refused() {
    let fx = fixture("st223-elsewhere");
    let new = |name: &str| commit(&fx.repo, &[(name, "only here\n")]);
    let first = new("src/new.txt");
    fx.move_to(&first);
    let id = txt(&fx.report(&first), "id");
    let input = [
        ("pr", s(PR)),
        ("report", s(&id)),
        ("again", Value::Bool(false)),
    ];
    let ai = Tell(&[("d-new", &[1]), ("d-five", &[5])]);
    fx.call("diff.interpret", obj(&input), Some(&ai)).unwrap();
    fx.judge("d-new", "rejected", Some("no such file")).unwrap();
    std::fs::remove_file(fx.repo.join("src/new.txt")).unwrap();
    let moved = new("src/other.txt");
    fx.move_to(&moved);
    fx.report(&moved);
    assert_eq!(fx.owed(), ["withdrawn d-new"]);
    fx.explained(&moved, &[("d-other", &[1])]);
    assert!(
        fx.owed().contains(&"decision d-other".to_string()),
        "{:?}",
        fx.owed()
    );
}

#[test]
fn a_verdict_says_what_changed_since() {
    let fx = fixture("st223-changed");
    fx.explained(&fx.h1, &[("d-thirty", &[30])]);
    fx.judge("d-thirty", "accepted", None).unwrap();
    let row = fx.row("d-thirty");
    assert_eq!(list(&row, "changed"), []);
    assert!(!list(&row, "held").is_empty());
    fx.move_to(&fx.h2);
    fx.report(&fx.h2);
    let all = fx.reviews();
    let live = words(&all, "decisions", "id");
    if live.contains(&"d-thirty".to_string()) {
        assert_eq!(fx.state("d-thirty"), "stale");
        assert!(!list(&fx.row("d-thirty"), "changed").is_empty());
    } else {
        // withdrawn: an acceptance never carries to what replaced it
        for id in live {
            assert_ne!(fx.state(&id), "accepted", "{id}");
        }
    }
}

#[test]
fn an_analysis_that_cannot_run_keeps_every_refusal() {
    let fx = fixture("st223-unavailable");
    fx.explained(&fx.h1, &[("d-five", &[5])]);
    fx.judge("d-five", "rejected", Some("no")).unwrap();
    let head = fx.too_large();
    fx.move_to(&head);
    let out = fx.report(&head);
    assert_eq!(txt(&out, "report.status"), "unavailable");
    let all = fx.reviews();
    assert_eq!(at(&all, "analysed"), &Value::Bool(false));
    assert_eq!(fx.owed(), ["decision d-five"]);
    let row = list(&all, "rejections.carriers")[0].clone();
    assert_eq!(words(&row, "actions", "verdict"), ["acknowledged"]);
    assert!(txt(&list(&row, "actions")[0], "note").contains("not analysed"));
    // here the acknowledgement needs its reason
    let bare = fx.judge("d-five", "acknowledged", None).unwrap_err();
    assert_eq!(bare, "review_reason_invalid");
    fx.judge("d-five", "acknowledged", Some("read by hand"))
        .unwrap();
    assert_eq!(fx.owed(), [""; 0]);
}

impl Fx {
    /// A head whose analysis is `unavailable`.
    pub(super) fn too_large(&self) -> String {
        let many: String = (0..60_000).map(|i| format!("row {i}\n")).collect();
        commit(&self.repo, &[("src/big.txt", &many)])
    }
}

// ---- a damaged store

#[test]
fn a_record_that_does_not_read_makes_the_refusals_unknown_and_stops_the_writes() {
    for category in [
        "review-log",
        "lineage",
        "request",
        "answer",
        "objection-resolution",
        "override",
    ] {
        let fx = fixture(&format!("st223-broken-{category}"));
        fx.explained(&fx.h1, &[("d-five", &[5])]);
        fx.write(category, &format!("{PR}/x/y"), "body", "{nope");
        let all = fx.reviews();
        assert_eq!(txt(&all, "rejections.state"), "unknown", "{category}");
        let why = format!("the {category} record x/y cannot be read");
        assert_eq!(txt(&all, "rejections.reason"), why);
        assert_eq!(txt(&all, "unreadable"), why);
        for hidden in ["decisions", "requests", "blocks", "rejections.carriers"] {
            assert_eq!(opt(&all, hidden), None, "{category}: {hidden}");
        }
        let head = fx.h1.clone();
        let refused = fx.judge_at(&head, "d-five", "r", "accepted", None);
        assert_eq!(refused.unwrap_err(), "review_unreadable", "{category}");
        // another pull request is not touched by it
        let other = fx.call("diff.reviews", obj(&[("pr", s("o/r#70"))]), None);
        assert_eq!(txt(&other.unwrap(), "rejections.state"), "known");
    }
}

#[test]
fn an_old_refusal_that_does_not_read_is_unknown_never_silence() {
    let fx = fixture("st223-old-broken");
    fx.report(&fx.h1);
    fx.write("review", &format!("{PR}/d-old"), "body", "{nope");
    assert_eq!(txt(&fx.reviews(), "rejections.state"), "unknown");
}

// ---- objections: the refusals of `diff.review`

fn old_refusal(fx: &Fx, id: &str) {
    let r = Review {
        decision: id.into(),
        state: verdict::State::Rejected,
        reason: Some("said long ago".into()),
        head: "a".repeat(40),
        digest: "gone".into(),
        summary: "An old decision".into(),
        at: 5,
        analysis: None,
    };
    let body = String::from_utf8(r.to_body()).unwrap();
    fx.write("review", &verdict::key(PR, id), "body", &body);
}

#[test]
fn an_old_refusal_stands_until_the_pilot_settles_or_moves_it() {
    let fx = fixture("st223-objection");
    fx.explained(&fx.h1, &[("d-five", &[5])]);
    old_refusal(&fx, "d-old");
    old_refusal(&fx, "d-older");
    assert_eq!(fx.owed(), ["objection d-old", "objection d-older"]);
    assert_eq!(txt(&fx.row("d-old"), "summary"), "An old decision");
    let resolve = |id: &str, outcome: &str, decision: Option<&str>, reason: &str| {
        let mut input = vec![
            ("pr", s(PR)),
            ("objection", s(id)),
            ("outcome", s(outcome)),
            ("reason", s(reason)),
        ];
        input.extend(decision.map(|d| ("decision", s(d))));
        let out = fx.call("diff.objection.resolve", obj(&input), None);
        out.map_err(|e| e.id().to_string())
    };
    let writes = fx.writes();
    let refused = |r: Result<Value, String>| r.unwrap_err();
    assert_eq!(
        refused(resolve("d-none", "settled", None, "ok")),
        "objection_not_found"
    );
    assert_eq!(
        refused(resolve("d-old", "settled", None, "")),
        "review_reason_invalid"
    );
    // moved to a decision he has not refused: the refusal would vanish
    assert_eq!(
        refused(resolve("d-old", "moved", Some("d-five"), "same")),
        "objection_target_invalid"
    );
    assert_eq!(
        refused(resolve("d-old", "moved", None, "same")),
        "objection_target_invalid"
    );
    assert_eq!(
        refused(resolve("d-old", "settled", Some("d-five"), "same")),
        "objection_target_invalid"
    );
    assert_eq!(fx.writes(), writes);
    resolve("d-old", "settled", None, "fixed since").unwrap();
    assert_eq!(fx.owed(), ["objection d-older"]);
    fx.judge("d-five", "rejected", Some("still")).unwrap();
    resolve("d-older", "moved", Some("d-five"), "same thing").unwrap();
    assert_eq!(fx.owed(), ["decision d-five"]);
    assert_eq!(fx.records("review").len(), 2, "the old records stay");
}

// ---- questions

#[test]
fn a_question_waits_for_its_answer_and_an_answer_never_lifts_a_refusal() {
    let fx = fixture("st223-ask");
    fx.explained(&fx.h1, &[("d-five", &[5])]);
    fx.judge("d-five", "rejected", Some("no")).unwrap();
    let revision = txt(&fx.row("d-five"), "review_revision");
    let on = [("decision", s("d-five")), ("review_revision", s(&revision))];
    let asked = fx.ask(&on).unwrap();
    let id = txt(&asked, "request");
    assert_eq!(fx.state("d-five"), "clarification_requested");
    assert_eq!(fx.owed(), ["decision d-five"], "a question lifts nothing");
    let all = fx.reviews();
    let request = &list(&all, "requests")[0];
    assert_eq!(txt(request, "question"), "Why this value?");
    assert_eq!(at(request, "open"), &Value::Bool(true));
    let out = fx.answer(PR, &id, "e1").unwrap();
    assert_eq!(txt(&out, "result"), "recorded");
    assert_eq!(at(&out, "applicable"), &Value::Bool(true));
    let writes = fx.writes();
    assert_eq!(txt(&fx.answer(PR, &id, "e1").unwrap(), "result"), "already");
    assert_eq!(fx.writes(), writes, "a repeated event writes nothing");
    let all = fx.reviews();
    let request = &list(&all, "requests")[0];
    assert_eq!(at(request, "open"), &Value::Bool(false));
    assert_eq!(words(request, "answers", "text"), ["Because of the limit."]);
    assert_eq!(words(request, "answers", "responder"), ["pilot"]);
    assert_eq!(fx.state("d-five"), "to_review");
    assert_eq!(fx.owed(), ["decision d-five"], "an answer lifts nothing");
}

#[test]
fn an_answer_names_a_request_of_that_pull_request() {
    let fx = fixture("st223-other-pr");
    fx.explained(&fx.h1, &[("d-five", &[5])]);
    let revision = txt(&fx.row("d-five"), "review_revision");
    let on = [("decision", s("d-five")), ("review_revision", s(&revision))];
    let id = txt(&fx.ask(&on).unwrap(), "request");
    let writes = fx.writes();
    assert_eq!(
        fx.answer(PR, "q-none", "e").unwrap_err(),
        "request_not_found"
    );
    assert_eq!(
        fx.answer("o/r#8", &id, "e").unwrap_err(),
        "request_other_pr"
    );
    assert_eq!(fx.answer(PR, &id, "").unwrap_err(), "review_input_invalid");
    assert_eq!(
        fx.answer(PR, &id, "a/b").unwrap_err(),
        "review_input_invalid"
    );
    assert_eq!(fx.writes(), writes);
}

#[test]
fn a_question_on_lines_is_asked_only_where_nothing_explains_them() {
    let fx = fixture("st223-lines");
    let told = fx.explained(&fx.h1, &[("d-five", &[5])]);
    let Value::Object(states) = at(&told, "report.block_states") else {
        panic!()
    };
    let block = |state: &str| {
        let hit = states.iter().find(|(_, v)| **v == s(state));
        hit.unwrap_or_else(|| panic!("no {state} in {states:?}")).0
    };
    let open = [("block", s(block("unexplained")))];
    let asked = fx.ask(&open).unwrap();
    assert!(txt(&asked, "request").starts_with("q-"));
    let explained = [("block", s(block("explained")))];
    assert_eq!(fx.ask(&explained).unwrap_err(), "review_not_allowed");
    assert_eq!(fx.ask(&[]).unwrap_err(), "review_input_invalid");
    let both = [
        ("block", s(block("unexplained"))),
        ("decision", s("d-five")),
    ];
    assert_eq!(fx.ask(&both).unwrap_err(), "review_input_invalid");
    let stranger = [
        ("block", s(block("unexplained"))),
        ("fragments", Value::List(vec![s("src/z.txt#1:new:1")])),
    ];
    assert_eq!(fx.ask(&stranger).unwrap_err(), "review_input_invalid");
    // the same block at the next head: still open; removed with its file: not any more
    let same = fx.push("FIVE", "thirty");
    fx.move_to(&same);
    fx.report(&same);
    assert_eq!(
        at(&list(&fx.reviews(), "requests")[0], "open"),
        &Value::Bool(true)
    );
    let nothing = fx.push("line 5", "line 30");
    fx.move_to(&nothing);
    fx.report(&nothing);
    assert_eq!(
        at(&list(&fx.reviews(), "requests")[0], "open"),
        &Value::Bool(false)
    );
}

// ---- who, and what is read

#[test]
fn every_write_of_the_review_is_the_pilots() {
    use anvil_core::Module;
    let all = Module::<anvil_sqlite::SqliteStore>::actions(&Diff);
    let flags = |n: &str| {
        let a = all.iter().find(|a| a.name == n).expect(n);
        (a.pilot_only, a.mutating)
    };
    for n in [
        "diff.verdict",
        "diff.ask",
        "diff.answer",
        "diff.objection.resolve",
        "diff.override",
    ] {
        assert_eq!(flags(n), (true, true), "{n}");
    }
    for n in ["diff.reviews", "diff.gate"] {
        assert_eq!(flags(n), (false, false), "{n}");
    }
    assert!(all.iter().all(|a| a.name != "diff.review"), "replaced");
}

#[test]
fn a_report_stored_before_the_contents_were_kept_is_built_again() {
    let fx = fixture("st223-before");
    let id = txt(&fx.report(&fx.h1), "id");
    let key = format!("{PR}/{id}");
    let (_, st) = fx.records("report").remove(0);
    let Some(Value::Object(mut m)) = anvil_core::decode(&st.text("body").unwrap()) else {
        panic!()
    };
    assert!(m.remove("contents").is_some());
    let old = anvil_core::encode(&Value::Object(m));
    let v = ModuleStore::new(&fx.store, "diff", Author::UiUser, &fx.clock);
    let change = Change::field("body", old.as_bytes());
    block_on(v.apply(&[("report".into(), key, change)]))
        .unwrap()
        .unwrap();
    let again = txt(&fx.report(&fx.h1), "id");
    assert_ne!(again, id);
    assert_eq!(fx.current(), Some(again));
}

#[test]
fn an_edited_description_or_a_moved_base_asks_for_a_new_report() {
    let fx = fixture("st223-body");
    let first = txt(&fx.report(&fx.h1), "id");
    fx.forge.borrow_mut().as_mut().unwrap().body_hash = "b2".into();
    let second = txt(&fx.report(&fx.h1), "id");
    assert_ne!(second, first);
    assert_eq!(txt(&fx.report(&fx.h1), "id"), second, "once");
}

#[test]
fn a_later_act_is_later_even_when_the_clock_goes_back() {
    let fx = fixture("st223-clock");
    fx.explained(&fx.h1, &[("d-five", &[5])]);
    fx.judge("d-five", "accepted", None).unwrap();
    fx.clock.set(10);
    fx.judge("d-five", "rejected", Some("no")).unwrap();
    assert_eq!(fx.owed(), ["decision d-five"]);
    let _: &SimClock = &fx.clock;
    assert!(opt(&fx.row("d-five"), "at").is_some());
}
