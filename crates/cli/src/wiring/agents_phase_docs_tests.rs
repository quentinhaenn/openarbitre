//! ST-197 T-10: documents of a story come from the store (RG-197-4, 9, 15, 22, 30).

use anvil_agents::chantier::{Actor, Chantier, Entry};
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
/// sha256 over `<V2_DEVIL>\0specs\03`: the third hand-over.
const AGAIN_V2_DEVIL: &str = "4c190558bcb3c5294897686cd4794c5d98f348bb7b65b6934bf77f1df746817e";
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

#[test]
fn a_phase_is_validated_only_by_the_pilot_as_in_the_list_st233() {
    let f = fx("pd-by");
    let mut rec = record_at(3, false);
    let of = |rec: &Chantier, i: usize| {
        let name = &rec.phases[i].name;
        let hit = |e: &Entry| e.kind == "validated" && e.phase == *name;
        rec.history.iter().position(hit).unwrap()
    };
    let (one, two) = (of(&rec, 1), of(&rec, 2));
    rec.history[one].by = "s-1".into();
    rec.history[one].actor = Actor::Session;
    rec.history[two].kind = "noted".into(); // its entry is gone
    save(&f, "p", "st-88", &rec);
    let phases = items(&docs(&f), "phases");
    let states: Vec<String> = phases.iter().map(|p| txt(p, "state")).collect();
    assert_eq!(states[..3], ["validated", "done", "done"]);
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
    let kv: &[(&str, &str)] = &[("story", "ST-88")];
    let pilot = anvil_core::Principal::Pilot;
    assert!(prepare(&modules, &pilot, DOCUMENTS, val(kv, &[])).is_ok());
    let e = prepare(&modules, &pilot, DOCUMENTS, val(kv, repo)).unwrap_err();
    let e = format!("{e:?}");
    assert!(e.contains("UnknownKey") && e.contains("repo"), "{e}");
}

// CTDD: RG-197-9 (a digest is for one hand-over, never the next one)
#[test]
fn the_digest_changes_when_the_phase_waits_again_on_the_same_documents() {
    let resumed = record_at(1, true).decide("resume", 2).unwrap().next;
    let amended = record_at(1, true).amend(&legacy_specs()[1..], 2).unwrap();
    // `amend` starts the rounds of the phase again
    for (name, rec) in [("pd-again", resumed), ("pd-amend", amended.next)] {
        let f = fx(name);
        let again = rec.submit("specificateur", "s", 3).unwrap().next;
        save(&f, "p", "st-88", &again);
        doc(&f, "sheet", 1, "v2");
        doc(&f, "da", 1, "devil");
        assert_eq!(txt(&docs(&f), "digest"), AGAIN_V2_DEVIL, "{name}");
    }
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
fn the_same_name_in_two_projects_never_mixes_documents() {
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
}

#[test]
fn the_verdict_actions_are_gone_and_phases_carry_name_and_state_only() {
    let modules = crate::modules::all();
    let pilot = anvil_core::Principal::Pilot;
    for gone in ["agents.story.verdict", "agents.story.verdicts"] {
        let e = prepare(&modules, &pilot, gone, val(&[], &[])).unwrap_err();
        assert!(
            format!("{e:?}").starts_with("UnknownAction"),
            "{gone}: {e:?}"
        );
    }
    let flags: Vec<(String, bool, bool)> = descriptors()
        .into_iter()
        .map(|a| (a.name, a.pilot_only, a.mutating))
        .collect();
    assert_eq!(flags, [(DOCUMENTS.to_string(), false, false)]);
    let f = fx("pd-shape");
    waiting(&f);
    let phases = items(&docs(&f), "phases");
    assert_eq!(phases.len(), 6);
    for p in phases {
        let Value::Object(o) = p else { panic!() };
        assert_eq!(o.keys().collect::<Vec<_>>(), ["name", "state"]);
    }
}
