//! ST-197 T-9, T-21: `doc.submit`, `doc.show` and the `cycle_doc_revision` refs (RG-197-1, 2, 3, 4,
//! 9, 19, 21, 22). Sessions are planted and proven by their token. Seams, not threads.

use std::rc::Rc;

use anvil_agents::chantier::{Actor, Entry, State as P};
use anvil_agents::key::scoped;
use anvil_core::{Author, DeviceId, Principal, ProjectRef, RecordState, Schema, SimStore};

use super::super::chantier::tests::{Fx, refused, val};
use super::super::work::tests::{agent, at_phase, prove, world};
use super::*;
use crate::store::block_on;

const ITEM: &str = "st-9";
/// sha256 of `first text`.
const FIRST: &str = "fa0343363edb8cb3ed1c098a47c28e56a7d7c8ade8dce7ed408b12b6280dd135";

// ---- local helpers ----

/// `st-9` at `phase` in progress with session `s-1` in `role`.
fn staged(tag: &str, phase: &str, role: &str) -> Fx {
    let f = world(&format!("doc-{tag}"));
    at_phase(&f, ITEM, phase, P::InProgress);
    agent(&f, "s-1", ITEM, role);
    f
}

fn writer(tag: &str) -> Fx {
    staged(tag, "sheet", "story-writer")
}

fn with(mut args: Value, key: &str, v: Value) -> Value {
    if let Value::Object(o) = &mut args {
        o.insert(key.into(), v);
    }
    args
}

fn doc_args(kind: &str, text: &str) -> Value {
    val(&[("kind", kind), ("text", text)], &[])
}

fn submit(f: &Fx, id: &str, kind: &str, text: &str) -> Result<Value, ActionError> {
    f.run_as(Some(id), SUBMIT, doc_args(kind, text))
}

fn show(f: &Fx, who: Option<&str>, kv: &[(&str, &str)]) -> Result<Value, ActionError> {
    f.run_as(who, SHOW, val(kv, &[]))
}

fn field_of<'a>(v: &'a Value, k: &str) -> &'a Value {
    let Value::Object(o) = v else {
        panic!("an object, got {v:?}")
    };
    o.get(k).unwrap_or_else(|| panic!("no `{k}` in {v:?}"))
}

fn docs(r: Result<Value, ActionError>) -> Vec<Value> {
    let v = r.expect("accepted");
    let Value::List(l) = field_of(&v, "docs") else {
        panic!("a list")
    };
    l.clone()
}

/// `(kind, n, text)` of each row, in order.
fn brief(rows: &[Value]) -> Vec<(String, i64, String)> {
    rows.iter()
        .map(|r| {
            let text = |k| match field_of(r, k) {
                Value::Str(s) => s.clone(),
                other => panic!("text `{k}`, got {other:?}"),
            };
            let Value::Int(n) = field_of(r, "n") else {
                panic!("n")
            };
            (text("kind"), *n, text("text"))
        })
        .collect()
}

fn line(kind: &str, n: i64, text: &str) -> (String, i64, String) {
    (kind.into(), n, text.into())
}

fn output(kind: &str, n: i64, digest: &str) -> Value {
    Value::Object(
        [
            ("story", Value::Str(ITEM.into())),
            ("kind", Value::Str(kind.into())),
            ("n", Value::Int(n)),
            ("digest", Value::Str(digest.into())),
        ]
        .map(|(k, v)| (k.to_string(), v))
        .into(),
    )
}

/// Everything a refused call must leave as it was.
fn written(f: &Fx) -> String {
    format!("{:?}{:?}", f.present("story_doc"), f.present("push"))
}

fn record_of(f: &Fx, project: &str, id: &str) -> RecordState {
    let key = scoped(project, id);
    f.present("story_doc")
        .into_iter()
        .find(|(k, _)| *k == key)
        .unwrap_or_else(|| panic!("no record {id} in {project}"))
        .1
}

/// `[story, kind, n, author, role, at, digest, text, project]` of a `story_doc` record of `p`.
fn fields(f: &Fx, id: &str) -> [String; 9] {
    let st = record_of(f, "p", id);
    [
        "story", "kind", "n", "author", "role", "at", "digest", "text", "project",
    ]
    .map(|k| st.text(k).unwrap_or_else(|| panic!("no field {k}")))
}

/// Plants revision `n` of `(story, kind)` in `project`: author `s-9`, role `planner`, at 1500 ms.
fn plant(f: &Fx, project: &str, story: &str, kind: &str, n: &str, digest: &str, text: &str) {
    let ctx = f.ctx(None);
    let fields = vec![
        ("story", story.to_string()),
        ("kind", kind.to_string()),
        ("n", n.to_string()),
        ("author", "s-9".to_string()),
        ("role", "planner".to_string()),
        ("at", "1500".to_string()),
        ("digest", digest.to_string()),
        ("text", text.to_string()),
        ("project", project.to_string()),
    ];
    let key = scoped(project, &format!("{story}.{kind}.{n}"));
    block_on(ctx.store.apply(&record("story_doc", &key, fields)))
        .unwrap()
        .unwrap();
}

/// Sets the state of `phase` of `st-9`, the history untouched.
fn set_phase(f: &Fx, phase: &str, state: P) {
    let mut rec = f.get(ITEM);
    let p = rec.phases.iter_mut().find(|p| p.name == phase);
    p.expect("a phase").state = state;
    f.put(ITEM, &rec);
}

/// Releases `s-1` at the seam `called`, between the caller read and the lock.
fn at_the_seam(f: &Rc<Fx>, then: impl Fn(&Fx) + 'static) {
    let g = f.clone();
    let once = std::cell::Cell::new(false);
    f.agents.set_seam(move |at| {
        if at == "called" && !once.replace(true) {
            then(&g);
        }
    });
}

/// The pilot's `resumed` entry on `st-9`: the attempt moves past `s-1`, which stays live.
fn resume(f: &Fx) {
    let mut rec = f.get(ITEM);
    rec.history.push(Entry {
        at: 9,
        kind: "resumed".into(),
        by: "pilot".into(),
        actor: Actor::Pilot,
        ..Entry::default()
    });
    f.put(ITEM, &rec);
}

/// Projects `p` (`/r`) and `q` (`/q`), each with its own `st-9` in sheet; `s-p` and `s-q`.
fn two_projects(tag: &str) -> Fx {
    let mut f = world(&format!("doc-{tag}"));
    f.projects = [("p", "/r"), ("q", "/q")]
        .map(|(name, repo)| ProjectRef {
            name: name.into(),
            repos: vec![repo.into()],
        })
        .to_vec();
    f.agents.repo.add("/q", "main", "h0");
    for repo in ["/r", "/q"] {
        let ctx = f.ctx(None);
        let gate = block_on(f.agents.launch_gate(&ctx, ITEM, repo, "planner", None));
        let writes = gate.expect("ready").expect("gate").writes;
        block_on(ctx.store.apply(&writes)).unwrap().unwrap();
    }
    agent(&f, "s-p", ITEM, "planner");
    agent(&f, "s-q", ITEM, "planner");
    f.put_field("session", "s-q", "repo", "/q");
    f
}

// ---- the surface ----

// CTDD: RG-197-2, RG-197-4, RG-197-22
#[test]
fn submit_writes_and_show_reads_and_neither_takes_more_inputs() {
    let inputs = |d: &ActionDescriptor| {
        let Schema::Object(props) = &d.input else {
            panic!("an object")
        };
        props
            .iter()
            .map(|p| (p.name.clone(), p.required))
            .collect::<Vec<_>>()
    };
    let named = |v: &[(&str, bool)]| {
        v.iter()
            .map(|(n, r)| (n.to_string(), *r))
            .collect::<Vec<_>>()
    };
    let all = descriptors();
    let [submit, show] = &all[..] else {
        panic!("two actions")
    };
    assert_eq!(submit.name, "agents.story.doc.submit");
    assert!(submit.mutating);
    assert_eq!(inputs(submit), named(&[("kind", true), ("text", true)]));
    assert_eq!(show.name, "agents.story.doc.show");
    assert!(!show.mutating);
    let want = [
        ("story", true),
        ("kind", false),
        ("n", false),
        ("project", false),
    ];
    assert_eq!(inputs(show), named(&want));
}

// ---- doc.submit writes ----

// CTDD: RG-197-1, RG-197-2
#[test]
fn a_submit_writes_one_revision_and_answers_its_number_and_digest() {
    let f = writer("one");
    let item = f.get(ITEM);
    let got = submit(&f, "s-1", "sheet", "first text").expect("accepted");
    let at = anvil_core::Clock::now(&f.clock).to_string();
    assert_eq!(got, output("sheet", 1, FIRST));
    let want = [
        ITEM,
        "sheet",
        "1",
        "s-1",
        "story-writer",
        &at,
        FIRST,
        "first text",
        "p",
    ];
    assert_eq!(fields(&f, "st-9.sheet.1"), want);
    assert_eq!(f.present("story_doc").len(), 1);
    assert_eq!(f.present("push"), vec![]);
    assert_eq!(f.get(ITEM), item, "no history entry, same rev");
}

// CTDD: INV-05, RG-197-3
#[test]
fn a_second_submit_is_revision_two_and_leaves_the_first() {
    let f = writer("two");
    submit(&f, "s-1", "sheet", "first text").expect("1");
    let first = record_of(&f, "p", "st-9.sheet.1");
    let got = submit(&f, "s-1", "sheet", "second").expect("2");
    assert_eq!(field_of(&got, "n"), &Value::Int(2));
    assert_eq!(record_of(&f, "p", "st-9.sheet.1"), first);
    assert_eq!(fields(&f, "st-9.sheet.2")[7], "second");
}

// CTDD: INV-05, RG-197-3 (the numbers are per story and per kind, numeric)
#[test]
fn the_next_number_is_read_from_this_story_and_this_kind() {
    let f = writer("numbers");
    plant(&f, "p", ITEM, "sheet", "9", "d9", "nine");
    plant(&f, "p", ITEM, "sheet", "10", "d10", "ten");
    plant(&f, "p", ITEM, "da", "30", "da", "other kind");
    plant(&f, "p", "st-90", "sheet", "40", "s90", "other story");
    let got = submit(&f, "s-1", "sheet", "first text").expect("accepted");
    assert_eq!(got, output("sheet", 11, FIRST));
}

// CTDD: RG-197-2
#[test]
fn each_kind_is_written_by_a_role_of_its_phase() {
    let cases = [
        ("sheet", "planner", "sheet"),
        ("sheet", "specificateur", "sheet"),
        ("sheet", "architecte", "sheet"),
        ("da", "devil-advocate", "da"),
        ("review", "reviewer", "review"),
    ];
    for (i, (phase, role, kind)) in cases.into_iter().enumerate() {
        let f = staged(&format!("role-{i}"), phase, role);
        let got = submit(&f, "s-1", kind, "first text");
        assert_eq!(got.expect(role), output(kind, 1, FIRST), "{role}");
    }
}

// CTDD: RG-197-2
#[test]
fn a_text_with_quotes_unicode_and_newlines_is_read_back_unchanged() {
    let f = writer("verbatim");
    let text = "# \"Title\" 'x' \\ é 漢 🎉\n\n\tindented | $VAR\n";
    submit(&f, "s-1", "sheet", text).expect("accepted");
    let rows = docs(show(&f, Some("s-1"), &[("story", ITEM)]));
    assert_eq!(brief(&rows), [line("sheet", 1, text)]);
}

// CTDD: RG-197-2
#[test]
fn control_characters_are_removed_before_the_text_is_stored_and_hashed() {
    let f = writer("control");
    let got = submit(&f, "s-1", "sheet", "first\u{0} te\rxt\u{7}").expect("accepted");
    assert_eq!(got, output("sheet", 1, FIRST));
    assert_eq!(fields(&f, "st-9.sheet.1")[7], "first text");
}

// ---- doc.submit refusals, in order ----

// CTDD: RG-197-2 (no pilot twin)
#[test]
fn only_a_proven_session_submits_and_the_pilot_cannot() {
    let f = writer("caller");
    f.session("s-unstarted", ITEM, "story-writer");
    let agent_as = |session: Option<&str>| Principal::Agent {
        session: session.map(Into::into),
    };
    let callers = [
        (Principal::Pilot, "phase_transition_refused"),
        (Principal::LocalCli, "phase_transition_refused"),
        (agent_as(None), "phase_transition_refused"),
        (agent_as(Some("nobody")), "phase_transition_refused"),
        (agent_as(Some("s-unstarted")), "identity_mismatch"),
        (Principal::UntrustedClient, "phase_transition_refused"),
    ];
    let before = written(&f);
    for (who, want) in callers {
        let mut ctx = f.ctx(None);
        ctx.principal = who.clone();
        let args = with(doc_args("sheet", "x"), "story", Value::Str(ITEM.into()));
        let run: LocalBoxFuture<'_, _> = f.agents.execute(SUBMIT, args, &ctx);
        let got = refused(block_on(run).expect("ready"));
        assert_eq!(got, want, "{who:?}");
    }
    assert_eq!(written(&f), before);
}

// CTDD: RG-197-19
#[test]
fn an_unknown_work_item_answers_before_the_fence() {
    let f = world("doc-unknown");
    f.session("s-1", "st-404", "story-writer");
    f.put_field("session", "s-1", "released", "1");
    prove(&f, "s-1");
    let got = refused(submit(&f, "s-1", "zones", ""));
    assert_eq!(got, "chantier_unknown");
    assert_eq!(written(&f), "[][]");
}

// CTDD: RG-197-2
#[test]
fn a_work_item_not_named_after_a_story_has_no_document() {
    let f = world("doc-unnamed");
    at_phase(&f, "c", "sheet", P::InProgress);
    agent(&f, "s-1", "c", "story-writer");
    let before = written(&f);
    let got = refused(submit(&f, "s-1", "sheet", "x"));
    assert_eq!(got, "phase_transition_refused");
    f.put_field("session", "s-1", "released", "1");
    let got = refused(submit(&f, "s-1", "sheet", "x"));
    assert_eq!(got, "phase_transition_refused", "before the fence");
    assert_eq!(written(&f), before);
}

// CTDD: RG-197-19
#[test]
fn a_released_session_is_fenced_before_the_kind() {
    let f = writer("released");
    f.put_field("session", "s-1", "released", "1");
    let before = written(&f);
    assert_eq!(refused(submit(&f, "s-1", "zones", "")), "session_fenced");
    assert_eq!(written(&f), before);
}

// CTDD: RG-197-19
#[test]
fn a_release_between_the_call_and_the_lock_writes_nothing() {
    let f = Rc::new(writer("gap-release"));
    let before = written(&f);
    at_the_seam(&f, |g| g.put_field("session", "s-1", "released", "1"));
    assert_eq!(refused(submit(&f, "s-1", "sheet", "x")), "session_fenced");
    assert_eq!(written(&f), before, "no record, no push");
}

// CTDD: RG-197-19
#[test]
fn a_resume_between_the_call_and_the_lock_writes_nothing() {
    let f = Rc::new(writer("gap-resume"));
    let before = written(&f);
    at_the_seam(&f, resume);
    assert_eq!(refused(submit(&f, "s-1", "sheet", "x")), "session_fenced");
    assert_eq!(written(&f), before, "no record, no push");
}

// CTDD: RG-197-19
#[test]
fn after_a_resume_only_the_new_session_submits() {
    let f = writer("resumed");
    resume(&f);
    agent(&f, "s-2", ITEM, "story-writer");
    let before = written(&f);
    assert_eq!(refused(submit(&f, "s-1", "sheet", "old")), "session_fenced");
    assert_eq!(written(&f), before);
    submit(&f, "s-2", "sheet", "new").expect("the current attempt");
    assert_eq!(fields(&f, "st-9.sheet.1")[3], "s-2");
}

// CTDD: RG-197-2, RG-197-22
#[test]
fn an_unknown_kind_is_refused_before_the_role() {
    let f = staged("kind", "code", "codeur");
    let before = written(&f);
    for kind in ["", "Sheet", "zones", "mutants_equivalents", "arbitrations"] {
        let got = refused(submit(&f, "s-1", kind, "x"));
        assert_eq!(got, "doc_kind_invalid", "{kind:?}");
    }
    assert_eq!(written(&f), before);
}

// CTDD: RG-197-2
#[test]
fn a_cycle_without_a_da_phase_has_no_da_document() {
    let f = staged("light", "sheet", "planner");
    let mut rec = f.get(ITEM);
    rec.phases.retain(|p| p.name != "da");
    f.put(ITEM, &rec);
    let before = written(&f);
    assert_eq!(refused(submit(&f, "s-1", "da", "x")), "doc_kind_invalid");
    assert_eq!(written(&f), before);
}

// CTDD: RG-197-2
#[test]
fn a_role_outside_the_owner_phase_is_refused() {
    let cases = [
        ("code", "codeur", "sheet"),
        ("review", "reviewer", "da"),
        ("sheet", "planner", "review"),
        ("sheet", "devil-advocate", "sheet"),
    ];
    for (i, (phase, role, kind)) in cases.into_iter().enumerate() {
        let f = staged(&format!("outside-{i}"), phase, role);
        let before = written(&f);
        let got = refused(submit(&f, "s-1", kind, "x"));
        assert_eq!(got, "phase_role_refused", "{role} {kind}");
        assert_eq!(written(&f), before, "{role} {kind}");
    }
}

// CTDD: RG-197-2
#[test]
fn the_role_answers_before_the_state_of_the_document() {
    let f = staged("role-first", "sheet", "reviewer");
    plant(&f, "p", ITEM, "sheet", "1", "d", "x");
    set_phase(&f, "sheet", P::ToValidate);
    let got = refused(submit(&f, "s-1", "sheet", "x"));
    assert_eq!(got, "phase_role_refused");
}

// CTDD: REF-05, RG-197-2 (the state answers before the phase and the text)
#[test]
fn a_handed_over_approved_or_closed_document_takes_no_revision() {
    for (i, state) in [P::ToValidate, P::Validated, P::Closed]
        .into_iter()
        .enumerate()
    {
        let f = writer(&format!("not-open-{i}"));
        submit(&f, "s-1", "sheet", "first text").expect("open");
        set_phase(&f, "sheet", state);
        let before = written(&f);
        for text in ["more", ""] {
            let got = refused(submit(&f, "s-1", "sheet", text));
            assert_eq!(got, "doc_not_open", "{state:?}");
        }
        assert_eq!(written(&f), before, "{state:?}");
    }
}

// CTDD: RG-197-2 (an absent document has no state: the phase answers)
#[test]
fn an_absent_document_of_a_phase_not_in_progress_is_refused_by_phase() {
    for (i, state) in [P::ToValidate, P::Validated, P::Closed]
        .into_iter()
        .enumerate()
    {
        let f = writer(&format!("absent-{i}"));
        set_phase(&f, "sheet", state);
        let before = written(&f);
        let got = refused(submit(&f, "s-1", "sheet", ""));
        assert_eq!(got, "phase_role_refused", "{state:?}");
        assert_eq!(written(&f), before, "{state:?}");
    }
}

// CTDD: RG-197-2
#[test]
fn a_blank_or_oversized_text_writes_nothing() {
    let f = writer("text");
    let before = written(&f);
    assert_eq!(refused(submit(&f, "s-1", "sheet", " \n\t")), "doc_empty");
    let big = "a".repeat(262_145);
    assert_eq!(refused(submit(&f, "s-1", "sheet", &big)), "doc_too_large");
    assert_eq!(written(&f), before);
}

// CTDD: REF-05, RG-197-3 (the state is read under the lock)
#[test]
fn a_phase_handed_over_between_the_call_and_the_lock_takes_no_revision() {
    let f = Rc::new(writer("gap-handover"));
    submit(&f, "s-1", "sheet", "first text").expect("open");
    let before = written(&f);
    at_the_seam(&f, |g| set_phase(g, "sheet", P::ToValidate));
    assert_eq!(refused(submit(&f, "s-1", "sheet", "late")), "doc_not_open");
    assert_eq!(written(&f), before);
}

// ---- project scoping ----

// CTDD: RG-197-1, RG-197-3
#[test]
fn two_projects_with_the_same_story_number_and_read_their_own() {
    let f = two_projects("scope");
    submit(&f, "s-p", "sheet", "of p").expect("p");
    submit(&f, "s-q", "sheet", "of q").expect("q 1");
    submit(&f, "s-q", "sheet", "of q again").expect("q 2");
    let mine = docs(show(&f, Some("s-p"), &[("story", ITEM), ("kind", "sheet")]));
    assert_eq!(brief(&mine), [line("sheet", 1, "of p")]);
    let theirs = docs(show(&f, Some("s-q"), &[("story", ITEM)]));
    assert_eq!(brief(&theirs), [line("sheet", 2, "of q again")]);
}

// CTDD: RG-197-4
#[test]
fn a_session_never_reads_another_project() {
    let f = two_projects("foreign");
    plant(&f, "q", ITEM, "sheet", "1", "d", "of q");
    assert_eq!(docs(show(&f, Some("s-p"), &[("story", ITEM)])), vec![]);
    let asked = show(&f, Some("s-p"), &[("story", ITEM), ("project", "q")]);
    assert!(!format!("{asked:?}").contains("of q"), "{asked:?}");
}

// CTDD: RG-197-4
#[test]
fn the_pilot_names_the_project_when_two_hold_the_story() {
    let f = two_projects("pilot");
    plant(&f, "p", ITEM, "sheet", "1", "d", "of p");
    plant(&f, "q", ITEM, "sheet", "1", "d", "of q");
    let got = refused(show(&f, None, &[("story", ITEM)]));
    assert_eq!(got, "name_ambiguous");
    let q = docs(show(&f, None, &[("story", ITEM), ("project", "q")]));
    assert_eq!(brief(&q), [line("sheet", 1, "of q")]);
}

// ---- doc.show ----

// CTDD: RG-197-4, RG-197-21
#[test]
fn a_row_carries_every_field_with_an_iso_time_and_the_ref() {
    let f = world("doc-row");
    plant(&f, "p", ITEM, "sheet", "2", "abc", "body");
    let rows = docs(show(&f, None, &[("story", ITEM)]));
    let want = [
        ("story", Value::Str(ITEM.into())),
        ("kind", Value::Str("sheet".into())),
        ("n", Value::Int(2)),
        ("author", Value::Str("s-9".into())),
        ("role", Value::Str("planner".into())),
        ("at", Value::Str("1970-01-01T00:00:01.5Z".into())),
        ("digest", Value::Str("abc".into())),
        ("text", Value::Str("body".into())),
        ("ref", Value::Str("st-9.sheet.2".into())),
    ];
    let want = Value::Object(want.map(|(k, v)| (k.to_string(), v)).into());
    assert_eq!(rows, vec![want]);
}

/// Two sheets (9 and 10), one da, one review.
fn shelf(tag: &str) -> Fx {
    let f = world(&format!("doc-{tag}"));
    plant(&f, "p", ITEM, "review", "1", "r1", "review one");
    plant(&f, "p", ITEM, "sheet", "9", "s9", "sheet nine");
    plant(&f, "p", ITEM, "sheet", "10", "s10", "sheet ten");
    plant(&f, "p", ITEM, "da", "1", "a1", "da one");
    f
}

// CTDD: RG-197-4
#[test]
fn without_a_kind_the_latest_of_each_kind_is_listed_in_kind_order() {
    let f = shelf("latest");
    let rows = docs(show(&f, None, &[("story", ITEM)]));
    let want = [
        line("sheet", 10, "sheet ten"),
        line("da", 1, "da one"),
        line("review", 1, "review one"),
    ];
    assert_eq!(brief(&rows), want);
}

// CTDD: RG-197-4
#[test]
fn a_kind_lists_its_revisions_latest_first() {
    let f = shelf("history");
    let rows = docs(show(&f, None, &[("story", ITEM), ("kind", "sheet")]));
    let want = [
        line("sheet", 10, "sheet ten"),
        line("sheet", 9, "sheet nine"),
    ];
    assert_eq!(brief(&rows), want);
}

// CTDD: RG-197-4
#[test]
fn a_number_picks_one_revision_and_an_unknown_one_is_refused() {
    let f = shelf("number");
    let pick = |n| {
        let args = val(&[("story", ITEM), ("kind", "sheet")], &[]);
        f.run_as(None, SHOW, with(args, "n", Value::Int(n)))
    };
    assert_eq!(brief(&docs(pick(9))), [line("sheet", 9, "sheet nine")]);
    assert_eq!(refused(pick(11)), "doc_unknown");
}

// CTDD: RG-197-4
#[test]
fn an_unknown_story_or_a_kind_with_no_revision_is_an_empty_list() {
    let f = world("doc-empty");
    plant(&f, "p", "st-90", "sheet", "1", "d", "other story");
    assert_eq!(docs(show(&f, None, &[("story", ITEM)])), vec![]);
    let da = show(&f, None, &[("story", "st-90"), ("kind", "da")]);
    assert_eq!(docs(da), vec![]);
}

// CTDD: RG-197-4
#[test]
fn an_unknown_kind_lists_nothing_and_a_number_needs_its_kind() {
    let f = shelf("show-inputs");
    let zones = show(&f, None, &[("story", ITEM), ("kind", "zones")]);
    assert_eq!(docs(zones), vec![]);
    let args = with(val(&[("story", ITEM)], &[]), "n", Value::Int(9));
    assert_eq!(refused(f.run_as(None, SHOW, args)), "input_invalid");
}

// CTDD: RG-197-4
#[test]
fn a_session_reads_another_story_of_its_project() {
    let f = writer("other-story");
    plant(&f, "p", "st-8", "sheet", "1", "d", "of st-8");
    let rows = docs(show(&f, Some("s-1"), &[("story", "st-8")]));
    assert_eq!(brief(&rows), [line("sheet", 1, "of st-8")]);
}

// CTDD: RG-197-1
#[test]
fn a_record_that_does_not_decode_is_an_error_and_nothing_is_written() {
    for (i, (kind, n)) in [("sheet", "x"), ("zones", "1")].into_iter().enumerate() {
        let f = writer(&format!("broken-{i}"));
        plant(&f, "p", ITEM, kind, n, "d", "broken");
        let before = written(&f);
        let got = refused(show(&f, None, &[("story", ITEM)]));
        assert_eq!(got, "chantier_record_invalid", "show {kind} {n}");
        let got = refused(submit(&f, "s-1", "sheet", "x"));
        assert_eq!(got, "chantier_record_invalid", "submit {kind} {n}");
        assert_eq!(written(&f), before);
        let ctx = f.ctx(None);
        let latest = block_on(latest_doc_ref(&ctx.store, "p", ITEM, DocKind::Sheet));
        assert!(latest.expect("ready").is_err(), "{kind} {n}");
    }
}

// ---- the read helpers ----

fn doc_ref(story: &str, kind: DocKind, n: u32, digest: &str) -> DocRef {
    DocRef {
        story: story.into(),
        kind,
        n,
        digest: digest.into(),
    }
}

fn read_all(f: &Fx) -> Vec<Revision> {
    let ctx = f.ctx(None);
    block_on(revisions(&ctx.store, "p", ITEM))
        .expect("ready")
        .expect("reads")
}

// CTDD: RG-197-1
#[test]
fn revisions_are_one_story_of_one_project_in_kind_order_latest_first() {
    let f = shelf("revisions");
    plant(&f, "q", ITEM, "sheet", "20", "q", "other project");
    plant(&f, "p", "st-90", "sheet", "30", "o", "other story");
    let all = read_all(&f);
    let ids: Vec<_> = all.iter().map(|r| (r.doc.kind, r.doc.n)).collect();
    let want = [
        (DocKind::Sheet, 10),
        (DocKind::Sheet, 9),
        (DocKind::Da, 1),
        (DocKind::Review, 1),
    ];
    assert_eq!(ids, want);
    let ten = Revision {
        doc: doc_ref(ITEM, DocKind::Sheet, 10, "s10"),
        author: "s-9".into(),
        role: "planner".into(),
        at: 1500,
        text: "sheet ten".into(),
    };
    assert_eq!(all[0], ten);
    let kept: Vec<_> = latest(&all).into_iter().map(|r| r.doc.n).collect();
    assert_eq!(kept, [10, 1, 1]);
}

// CTDD: RG-197-9
#[test]
fn the_documents_digest_is_the_hash_of_the_latest_refs_and_empty_with_none() {
    assert_eq!(docs_digest(&[]), "");
    let f = world("doc-digest");
    plant(&f, "p", ITEM, "sheet", "1", "aaa", "s");
    plant(&f, "p", ITEM, "review", "1", "bbb", "r");
    // sha256 of `sheet\0aaa\0review\0bbb\0`
    let want = "6a8ce2e4b36a91f4b059916c870c319ba03d09f4a2bd8a48dd179f2d3b377052";
    assert_eq!(docs_digest(&read_all(&f)), want);
}

// ---- cycle_doc_revision (RG-197-21) ----

fn latest_of(f: &Fx, project: &str, story: &str, kind: DocKind) -> Option<DocRef> {
    let ctx = f.ctx(None);
    block_on(latest_doc_ref(&ctx.store, project, story, kind))
        .expect("ready")
        .expect("reads")
}

fn exists(f: &Fx, project: &str, doc: &DocRef) -> bool {
    let ctx = f.ctx(None);
    block_on(doc_ref_exists(&ctx.store, project, doc))
        .expect("ready")
        .expect("reads")
}

// CTDD: RG-197-21
#[test]
fn the_latest_ref_is_the_greatest_number() {
    let f = shelf("ref-latest");
    let want = doc_ref(ITEM, DocKind::Sheet, 10, "s10");
    assert_eq!(latest_of(&f, "p", ITEM, DocKind::Sheet), Some(want));
}

// CTDD: RG-197-21
#[test]
fn there_is_no_latest_ref_without_a_revision_of_that_project_story_and_kind() {
    let f = world("doc-ref-none");
    plant(&f, "p", ITEM, "sheet", "1", "d", "x");
    assert_eq!(latest_of(&f, "p", ITEM, DocKind::Da), None);
    assert_eq!(latest_of(&f, "q", ITEM, DocKind::Sheet), None);
    assert_eq!(latest_of(&f, "p", "st-8", DocKind::Sheet), None);
}

// CTDD: RG-197-21
#[test]
fn a_ref_exists_with_its_digest_in_its_project_only() {
    let f = shelf("ref-exists");
    let right = doc_ref(ITEM, DocKind::Sheet, 9, "s9");
    assert!(exists(&f, "p", &right), "an older revision still exists");
    for wrong in [
        doc_ref(ITEM, DocKind::Sheet, 9, "s10"),
        doc_ref(ITEM, DocKind::Sheet, 11, "s9"),
        doc_ref(ITEM, DocKind::Da, 9, "s9"),
        doc_ref("st-8", DocKind::Sheet, 9, "s9"),
    ] {
        assert!(!exists(&f, "p", &wrong), "{wrong:?}");
    }
    assert!(!exists(&f, "q", &right), "another project");
}

// CTDD: RG-197-21
#[test]
fn an_unreadable_store_is_an_error_not_an_absent_ref() {
    let f = world("doc-ref-down");
    let store = SimStore::new(DeviceId::from_u128(1));
    store.unavailable(usize::MAX);
    let view = ModuleStore::new(&store, "agents", Author::UiUser, &f.clock);
    let doc = doc_ref(ITEM, DocKind::Sheet, 1, "d");
    let there = block_on(doc_ref_exists(&view, "p", &doc)).expect("ready");
    assert!(there.is_err(), "{there:?}");
    let latest = block_on(latest_doc_ref(&view, "p", ITEM, DocKind::Sheet)).expect("ready");
    assert!(latest.is_err(), "{latest:?}");
}

// CTDD: RG-197-4: the story id and the work item name are the same story
#[test]
fn the_story_id_in_capitals_reads_the_same_documents() {
    let f = shelf("show-capitals");
    let want = docs(show(&f, None, &[("story", ITEM)]));
    assert!(!want.is_empty());
    let capitals = ITEM.to_uppercase();
    assert_eq!(docs(show(&f, None, &[("story", capitals.as_str())])), want);
}
