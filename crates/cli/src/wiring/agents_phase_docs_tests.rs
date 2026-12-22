//! ST-197 T-10: documents and verdicts of a story come from the store (RG-197-4, 9, 15, 22, 30).

use anvil_agents::chantier::Chantier;
use anvil_agents::key::scoped;
use anvil_core::ProjectRef;

use super::super::chantier::tests::{Fx, fx, legacy_specs, refused, txt, val};
use super::super::chantier::writes;
use super::*;
use crate::dispatch::prepare;
use crate::modules::story_records::story_doc;
use crate::store::block_on;

/// sha256 over `sheet\0sha256("v2")\0da\0sha256("devil")\0` (RG-197-9), no phase waiting.
const V2_DEVIL: &str = "58d72540080a0b23098946ae8d3eeac22190b6b6e40e049a68c574e64004f23c";
/// sha256 over `<V2_DEVIL>\0specs\02`: `specs` is the second hand-over.
const WAITING_V2_DEVIL: &str = "92e20809fcf929c5986bf479f6c189152bedb44b8af5ed794c81855ca2b2ec6e";
/// sha256 over `\0specs\02`: no document, `specs` is the second hand-over.
const WAITING_NO_DOC: &str = "df59427310802aba7ee0d8ca5b47bfdb5041bb8d23493f3435707953cf15d307";
/// sha256 over `\0review\06`.
const REVIEW_NO_DOC: &str = "17c578e6f969454d31b33f14c707fce1a36072bc487d8b190b4842a7266ffb88";
/// 2023-11-14T22:13:20Z.
const AT: u64 = 1_700_000_000_000;

fn save(f: &Fx, project: &str, story: &str, rec: &Chantier) {
    let ctx = f.ctx(None);
    let extra = vec![("project", project.to_string())];
    let w = writes(&scoped(project, story), rec, extra);
    block_on(ctx.store.apply(&w)).unwrap().unwrap();
}

/// A work item with `done` phases validated and, when `waiting`, the next one handed over.
fn record_at(done: usize, waiting: bool) -> Chantier {
    let mut rec = Chantier::create(&legacy_specs(), "system", 1);
    for i in 0..done + usize::from(waiting) {
        let role = rec.phases[rec.current().unwrap()].roles[0].clone();
        rec = rec.submit(&role, "s", 1).unwrap().next;
        if i < done {
            rec = rec.decide("validate", 1).unwrap().next;
        }
    }
    rec
}

/// Work item `st-88` of project `p`: `story` validated, `specs` waiting for the pilot.
fn waiting(f: &Fx) {
    save(f, "p", "st-88", &record_at(1, true));
}

fn doc(f: &Fx, kind: &str, n: u32, text: &str) {
    story_doc(&f.store, "p", "st-88", kind, n, text, AT);
}

fn docs(f: &Fx) -> Value {
    f.run(DOCUMENTS, &[("story", "ST-88")], &[]).unwrap()
}

fn items(v: &Value, k: &str) -> Vec<Value> {
    let Value::Object(o) = v else { panic!() };
    match o.get(k) {
        Some(Value::List(l)) => l.clone(),
        _ => panic!("no list {k}"),
    }
}

fn has(v: &Value, k: &str) -> bool {
    let Value::Object(o) = v else { panic!() };
    o.get(k).is_some()
}

fn flag(v: &Value, k: &str) -> bool {
    let Value::Object(o) = v else { panic!() };
    o.get(k) == Some(&Value::Bool(true))
}

fn number(v: &Value, k: &str) -> i64 {
    let Value::Object(o) = v else { panic!() };
    match o.get(k) {
        Some(Value::Int(n)) => *n,
        _ => panic!("no number {k}"),
    }
}

fn pairs(v: &Value, list: &str, a: &str, b: &str) -> Vec<(String, String)> {
    let rows = items(v, list);
    rows.iter().map(|r| (txt(r, a), txt(r, b))).collect()
}

fn give_in(
    f: &Fx,
    extra: &[(&str, &str)],
    digest: &str,
    phase: &str,
    verdict: &str,
    note: &str,
) -> Result<Value, ActionError> {
    let mut kv = vec![
        ("story", "ST-88"),
        ("phase", phase),
        ("verdict", verdict),
        ("note", note),
        ("digest", digest),
    ];
    kv.extend_from_slice(extra);
    f.run(VERDICT, &kv, &[])
}

fn give(f: &Fx, digest: &str, phase: &str, verdict: &str) -> Result<Value, ActionError> {
    give_in(f, &[], digest, phase, verdict, "")
}

fn verdicts(f: &Fx, kv: &[(&str, &str)]) -> Value {
    f.run(VERDICTS, kv, &[]).unwrap()
}

fn pending(f: &Fx) -> Vec<(String, String)> {
    pairs(&verdicts(f, &[]), "verdicts", "phase", "state")
}

fn one(phase: &str, state: &str) -> [(String, String); 1] {
    [(phase.to_string(), state.to_string())]
}

// CTDD: RG-197-4
// CTDD: RG-197-9
// CTDD: RG-197-15
#[test]
fn documents_are_the_latest_revision_of_each_kind_and_no_file_is_read() {
    let mut f = fx("pd-read");
    let repo = f.dir.join("repo");
    let dir = repo.join(".ctdd/stories/ST-88");
    std::fs::create_dir_all(&dir).unwrap();
    let state = r#"{"phases":{"1_story":{"status":"to_validate"}}}"#;
    std::fs::write(dir.join("state.json"), state).unwrap();
    std::fs::write(dir.join("01_story.md"), "from the file").unwrap();
    f.projects = vec![ProjectRef {
        name: "p".into(),
        repos: vec![repo.to_str().unwrap().into()],
    }];
    waiting(&f);
    doc(&f, "sheet", 1, "v1");
    doc(&f, "sheet", 2, "v2");
    doc(&f, "da", 1, "devil");
    let d = docs(&f);
    assert!(flag(&d, "found"));
    assert_eq!(txt(&d, "digest"), WAITING_V2_DEVIL);
    let got: Vec<(String, String, i64, String)> = items(&d, "docs")
        .iter()
        .map(|x| (txt(x, "name"), txt(x, "text"), number(x, "n"), txt(x, "at")))
        .collect();
    let at = "2023-11-14T22:13:20Z".to_string();
    assert_eq!(
        got,
        [
            ("sheet".to_string(), "v2".to_string(), 2, at.clone()),
            ("da".to_string(), "devil".to_string(), 1, at),
        ]
    );
    let phases = pairs(&d, "phases", "name", "state");
    let want = [
        ("story", "validated"),
        ("specs", "to_validate"),
        ("plan", "closed"),
        ("da", "closed"),
        ("code", "closed"),
        ("review", "closed"),
    ]
    .map(|(n, s)| (n.to_string(), s.to_string()));
    assert_eq!(phases, want);
    assert!(!has(&d, "source") && !has(&d, "disagree"));
}

// CTDD: RG-197-4
// CTDD: RG-197-15
#[test]
fn found_means_a_work_item_exists_even_with_no_document() {
    let mut f = fx("pd-found");
    let repo = f.dir.join("repo");
    let dir = repo.join(".ctdd/stories/ST-9");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("state.json"), r#"{"phases":{}}"#).unwrap();
    f.projects = vec![ProjectRef {
        name: "p".into(),
        repos: vec![repo.to_str().unwrap().into()],
    }];
    waiting(&f);
    let d = docs(&f);
    assert!(flag(&d, "found"));
    assert_eq!(txt(&d, "digest"), WAITING_NO_DOC);
    assert_eq!(items(&d, "docs").len(), 0);
    let none = f.run(DOCUMENTS, &[("story", "ST-9")], &[]).unwrap();
    assert!(!flag(&none, "found"));
    assert_eq!(txt(&none, "digest"), "");
    assert_eq!(items(&none, "docs").len(), 0);
    assert_eq!(items(&none, "phases").len(), 0);
}

// CTDD: RG-197-30
#[test]
fn a_bad_story_name_and_a_repo_input_are_refused() {
    let f = fx("pd-name");
    for bad in ["../x", "st/88", ""] {
        let e = f.run(DOCUMENTS, &[("story", bad)], &[]);
        assert_eq!(refused(e), "path_refused", "{bad}");
    }
    // the catalogue check every surface runs before the module
    let modules = crate::modules::all();
    let repo: &[(&str, &[&str])] = &[("repo", &["/r"])];
    let calls: [(&str, &[(&str, &str)]); 3] = [
        (DOCUMENTS, &[("story", "ST-88")]),
        (
            VERDICT,
            &[
                ("story", "ST-88"),
                ("phase", "specs"),
                ("verdict", "approve"),
                ("digest", ""),
            ],
        ),
        (VERDICTS, &[]),
    ];
    for (name, kv) in calls {
        let pilot = anvil_core::Principal::Pilot;
        assert!(prepare(&modules, &pilot, name, val(kv, &[])).is_ok());
        let e = prepare(&modules, &pilot, name, val(kv, repo)).unwrap_err();
        let e = format!("{e:?}");
        assert!(
            e.contains("UnknownKey") && e.contains("repo"),
            "{name}: {e}"
        );
    }
}

// CTDD: RG-197-9
#[test]
fn a_verdict_is_stored_and_listed_pending() {
    let f = fx("pd-ok");
    waiting(&f);
    doc(&f, "sheet", 1, "v2");
    doc(&f, "da", 1, "devil");
    let out = give_in(
        &f,
        &[],
        WAITING_V2_DEVIL,
        "specs",
        "changes",
        " fix the title ",
    )
    .unwrap();
    assert_eq!(txt(&out, "digest"), WAITING_V2_DEVIL);
    let all = verdicts(&f, &[("story", "ST-88")]);
    let rows = items(&all, "verdicts");
    assert_eq!(rows.len(), 1);
    let row = &rows[0];
    let got = [
        "story", "project", "phase", "verdict", "note", "state", "digest",
    ]
    .map(|k| txt(row, k));
    assert_eq!(
        got,
        [
            "st-88",
            "p",
            "specs",
            "changes",
            "fix the title",
            "pending",
            WAITING_V2_DEVIL
        ]
    );
    assert!(!has(row, "source"));
    assert_eq!(f.field("phase_verdict", "st-88.specs", "source"), "");
    let other = verdicts(&f, &[("story", "ST-9")]);
    assert_eq!(items(&other, "verdicts").len(), 0);
}

#[test]
fn refusals_leave_nothing_stored() {
    let f = fx("pd-refuse");
    waiting(&f);
    doc(&f, "sheet", 1, "v2");
    doc(&f, "da", 1, "devil");
    let d = WAITING_V2_DEVIL;
    for phase in ["story", "nope"] {
        let e = give(&f, d, phase, "approve");
        assert_eq!(refused(e), "phase_not_waiting", "{phase}");
    }
    let blank = give_in(&f, &[], d, "specs", "changes", "  ");
    assert_eq!(refused(blank), "note_required");
    let maybe = give(&f, d, "specs", "maybe");
    assert_eq!(refused(maybe), "input_invalid");
    let long = give_in(&f, &[], d, "specs", "changes", &"x".repeat(501));
    assert_eq!(refused(long), "input_invalid");
    let stale = give(&f, "0", "specs", "approve");
    assert_eq!(refused(stale), "gesture_changed");
    let kv = [
        ("story", "ST-9"),
        ("phase", "specs"),
        ("verdict", "approve"),
        ("digest", d),
    ];
    assert_eq!(refused(f.run(VERDICT, &kv, &[])), "story_unknown");
    assert_eq!(pending(&f), []);
}

// CTDD: RG-197-9
#[test]
fn a_new_revision_makes_the_verdict_stale() {
    let f = fx("pd-stale");
    waiting(&f);
    doc(&f, "sheet", 1, "v2");
    doc(&f, "da", 1, "devil");
    give(&f, WAITING_V2_DEVIL, "specs", "approve").unwrap();
    assert_eq!(pending(&f), one("specs", "pending"));
    doc(&f, "sheet", 2, "v3");
    assert_eq!(pending(&f), one("specs", "stale"));
    let old = give(&f, WAITING_V2_DEVIL, "specs", "approve");
    assert_eq!(refused(old), "gesture_changed");
}

// CTDD: RG-197-9
#[test]
fn an_applied_verdict_is_gone_and_stale_when_the_phase_waits_on_new_documents() {
    let f = fx("pd-replay");
    waiting(&f);
    doc(&f, "sheet", 1, "v2");
    doc(&f, "da", 1, "devil");
    give(&f, WAITING_V2_DEVIL, "specs", "approve").unwrap();
    save(&f, "p", "st-88", &record_at(2, false));
    assert_eq!(pending(&f), []);
    doc(&f, "sheet", 2, "v3");
    waiting(&f);
    assert_eq!(pending(&f), one("specs", "stale"));
}

// CTDD: RG-197-9 (an approval is for one hand-over, never the next one)
#[test]
fn an_old_verdict_is_stale_when_the_phase_waits_again_on_the_same_documents() {
    let f = fx("pd-again");
    waiting(&f);
    doc(&f, "sheet", 1, "v2");
    doc(&f, "da", 1, "devil");
    give(&f, WAITING_V2_DEVIL, "specs", "approve").unwrap();
    let resumed = record_at(1, true).decide("resume", 2).unwrap().next;
    let again = resumed.submit("specificateur", "s", 3).unwrap().next;
    save(&f, "p", "st-88", &again);
    assert_eq!(pending(&f), one("specs", "stale"));
    let old = give(&f, WAITING_V2_DEVIL, "specs", "approve");
    assert_eq!(refused(old), "gesture_changed");
}

// CTDD: RG-197-9: `amend` starts the rounds of a phase again
#[test]
fn an_old_verdict_is_stale_after_an_amend_that_keeps_the_phase() {
    let f = fx("pd-amend");
    waiting(&f);
    doc(&f, "sheet", 1, "v2");
    doc(&f, "da", 1, "devil");
    give(&f, WAITING_V2_DEVIL, "specs", "approve").unwrap();
    let amended = record_at(1, true).amend(&legacy_specs()[1..], 2).unwrap();
    let again = amended.next.submit("specificateur", "s", 3).unwrap().next;
    assert_eq!(again.phases[1].round, 1);
    save(&f, "p", "st-88", &again);
    assert_eq!(pending(&f), one("specs", "stale"));
}

// CTDD: RG-197-9
#[test]
fn with_no_phase_waiting_the_digest_is_the_documents_only() {
    let f = fx("pd-idle");
    save(&f, "p", "st-88", &record_at(1, false));
    doc(&f, "sheet", 1, "v2");
    doc(&f, "da", 1, "devil");
    assert_eq!(txt(&docs(&f), "digest"), V2_DEVIL);
}

// CTDD: RG-197-9 (the digest is read under the lock)
#[test]
fn a_revision_between_the_call_and_the_lock_refuses_the_verdict() {
    let f = std::rc::Rc::new(fx("pd-gap"));
    waiting(&f);
    doc(&f, "sheet", 1, "v2");
    doc(&f, "da", 1, "devil");
    let g = f.clone();
    let once = std::cell::Cell::new(false);
    f.agents.set_seam(move |at| {
        if at == "called" && !once.replace(true) {
            doc(&g, "sheet", 2, "v3");
        }
    });
    let late = give(&f, WAITING_V2_DEVIL, "specs", "approve");
    assert_eq!(refused(late), "gesture_changed");
    assert_eq!(f.present("phase_verdict"), vec![]);
}

fn moved(f: &Fx) -> Vec<bool> {
    let d = docs(f);
    let phases = items(&d, "phases");
    phases
        .iter()
        .map(|p| flag(p, "moved_without_verdict"))
        .collect()
}

#[test]
fn a_phase_validated_without_your_verdict_is_flagged_only_after_the_first_verdict() {
    let f = fx("pd-moved");
    waiting(&f);
    assert_eq!(moved(&f), [false; 6], "no verdict yet: no flag");
    give(&f, WAITING_NO_DOC, "specs", "approve").unwrap();
    save(&f, "p", "st-88", &record_at(3, false));
    assert_eq!(
        moved(&f),
        [false, false, true, false, false, false],
        "story predates verdicts, specs approved, plan moved by chat"
    );
}

#[test]
fn one_approve_on_the_last_phase_flags_nothing() {
    let f = fx("pd-last");
    save(&f, "p", "st-88", &record_at(5, true));
    give(&f, REVIEW_NO_DOC, "review", "approve").unwrap();
    assert_eq!(moved(&f), [false; 6]);
}

fn projects_a_b(f: &mut Fx) {
    f.projects = ["a", "b"]
        .map(|name| ProjectRef {
            name: name.into(),
            repos: vec![format!("/{name}")],
        })
        .to_vec();
    for (project, text) in [("a", "v2"), ("b", "other")] {
        save(f, project, "st-88", &record_at(1, true));
        story_doc(&f.store, project, "st-88", "sheet", 1, text, AT);
    }
    story_doc(&f.store, "a", "st-88", "da", 1, "devil", AT);
}

// CTDD: RG-197-4
// CTDD: RG-197-9
#[test]
fn the_same_name_in_two_projects_never_mixes_documents_or_verdicts() {
    let mut f = fx("pd-two");
    projects_a_b(&mut f);
    let of = |p: &str| {
        let kv = [("story", "ST-88"), ("project", p)];
        let d = f.run(DOCUMENTS, &kv, &[]).unwrap();
        (txt(&d, "digest"), pairs(&d, "docs", "name", "text"))
    };
    let (a, a_docs) = of("a");
    let (b, b_docs) = of("b");
    assert_eq!(a, WAITING_V2_DEVIL);
    let pair = |k: &str, t: &str| (k.to_string(), t.to_string());
    assert_eq!(a_docs, [pair("sheet", "v2"), pair("da", "devil")]);
    assert_eq!(b_docs, [pair("sheet", "other")]);
    assert_ne!(a, b);

    let unnamed = f.run(DOCUMENTS, &[("story", "ST-88")], &[]);
    assert_eq!(refused(unnamed), "name_ambiguous");
    let unnamed = give(&f, &a, "specs", "approve");
    assert_eq!(refused(unnamed), "name_ambiguous");
    let crossed = give_in(&f, &[("project", "b")], &a, "specs", "approve", "");
    assert_eq!(refused(crossed), "gesture_changed");

    give_in(&f, &[("project", "a")], &a, "specs", "approve", "").unwrap();
    let all = verdicts(&f, &[]);
    assert_eq!(
        pairs(&all, "verdicts", "project", "state"),
        [pair("a", "pending")]
    );
    let in_b = verdicts(&f, &[("project", "b")]);
    assert_eq!(items(&in_b, "verdicts").len(), 0);
}

#[test]
fn only_the_verdict_is_a_pilot_action() {
    let all = descriptors();
    let flags: Vec<(&str, bool, bool)> = all
        .iter()
        .map(|a| (a.name.as_str(), a.pilot_only, a.mutating))
        .collect();
    assert_eq!(
        flags,
        [
            (DOCUMENTS, false, false),
            (VERDICT, true, true),
            (VERDICTS, false, false)
        ]
    );
}
