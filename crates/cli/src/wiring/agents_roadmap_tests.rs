//! Tests of ST-86 PR 1 (RG-86-1 to 3): literal expected values, run through the real epic store and
//! the real progress reader.

use super::chantier::tests::{Fx, fx, refused, txt};
use super::epic::OPEN;
use super::*;

const ST52: &str = r#"{"current_phase":"2_code","phases":{"1_sheet":{"status":"done"},"2_code":{"status":"in_progress"},"3_review":{"status":"pending"}},"tasks":{"T-1":{"status":"done","note":"one"},"T-2":{"status":"in_progress","note":"write the reader"},"T-3":{"status":"todo","note":"wire the screen"}}}"#;
const DONE: &str = r#"{"phases":{"1_sheet":{"status":"done"},"2_code":{"status":"done"}},"tasks":{"T-1":{"status":"done","note":"x"}}}"#;
const TO_VALIDATE: &str =
    r#"{"phases":{"1_sheet":{"status":"to_validate"},"2_code":{"status":"pending"}}}"#;

fn plant(root: &str, dir: &str, text: &str) {
    let d = std::path::Path::new(root).join(".ctdd/stories").join(dir);
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("state.json"), text).unwrap();
}

fn repo(f: &Fx, sub: &str) -> String {
    let p = f.dir.join(sub);
    std::fs::create_dir_all(&p).unwrap();
    p.to_str().unwrap().to_string()
}

fn epic(f: &Fx, name: &str, milestone: &str, repo: &str, stories: &[&str]) {
    let kv = [
        ("name", name),
        ("title", name),
        ("milestone", milestone),
        ("repo", repo),
    ];
    f.run(OPEN, &kv, &[("story", stories)]).unwrap();
    f.clock.advance(1);
}

fn left(f: &Fx, kv: &[(&str, &str)]) -> Result<Value, ActionError> {
    f.run(LEFT, kv, &[])
}

fn at<'a>(v: &'a Value, path: &[&str]) -> &'a Value {
    path.iter().fold(v, |v, k| match v {
        Value::Object(o) => o.get(*k).unwrap_or_else(|| panic!("no {k} in {v:?}")),
        Value::List(l) => &l[k.parse::<usize>().unwrap()],
        _ => panic!("no {k}"),
    })
}

fn counts(v: &Value) -> [i64; 3] {
    ["stories_left", "tasks_left", "gestures_waiting"].map(|k| match at(v, &[k]) {
        Value::Int(n) => *n,
        other => panic!("{other:?}"),
    })
}

#[test]
fn what_is_left_of_a_story_in_progress_and_nothing_of_a_finished_one() {
    let f = fx("roadmap-left");
    let r = repo(&f, "r1");
    plant(&r, "ST-52", ST52);
    plant(&r, "ST-63", DONE);
    epic(
        &f,
        "epic-2",
        "Cockpit",
        &r,
        &["ST-52=Progress", "ST-63=Epics"],
    );
    let out = left(&f, &[("milestone", "Cockpit")]).unwrap();
    assert_eq!(
        txt(&out, "text"),
        "Cockpit: 1 story left (ST-52): code in progress, review not started; 2 tasks left; 0 gestures waiting for you."
    );
    let m = at(&out, &["blocks", "0", "milestones", "0"]);
    assert_eq!(counts(m), [1, 2, 0]);
    assert_eq!(counts(at(&out, &["totals"])), [1, 2, 0]);
    let stories = at(m, &["epics", "0", "stories"]);
    let Value::List(l) = stories else { panic!() };
    assert_eq!(l.len(), 1, "ST-63 is finished and hidden");
    assert_eq!(txt(&l[0], "id"), "ST-52");
    let Value::List(tasks) = at(&l[0], &["tasks"]) else {
        panic!()
    };
    let ids: Vec<String> = tasks.iter().map(|t| txt(t, "id")).collect();
    assert_eq!(ids, ["T-2", "T-3"]);
    assert_eq!(txt(at(&l[0], &["steps", "0"]), "name"), "code");
    assert_eq!(txt(at(&l[0], &["steps", "0"]), "state"), "in_progress");
    assert_eq!(txt(at(&l[0], &["steps", "1"]), "state"), "not_started");
}

#[test]
fn a_step_to_validate_is_a_gesture_waiting_and_comes_first() {
    let f = fx("roadmap-gesture");
    let r = repo(&f, "r1");
    plant(&r, "ST-9", TO_VALIDATE);
    epic(&f, "e", "Cockpit", &r, &["ST-9=Nine"]);
    let out = left(&f, &[]).unwrap();
    let s = at(
        &out,
        &[
            "blocks",
            "0",
            "milestones",
            "0",
            "epics",
            "0",
            "stories",
            "0",
        ],
    );
    assert_eq!(
        txt(at(s, &["gestures", "0"]), "label"),
        "validate the sheet"
    );
    assert_eq!(counts(at(&out, &["totals"])), [1, 0, 1]);
    assert_eq!(
        txt(&out, "text"),
        "Cockpit: 1 story left (ST-9): sheet to validate, code not started; 0 tasks left; 1 gesture waiting for you."
    );
}

#[test]
fn a_story_with_no_progress_stays_and_a_finished_milestone_is_done_without_children() {
    let f = fx("roadmap-done");
    let r = repo(&f, "r1");
    plant(&r, "ST-1", DONE);
    epic(&f, "e1", "V1", &r, &["ST-1=One"]);
    epic(&f, "e2", "V2", &r, &["ST-7=Seven"]);
    let out = left(&f, &[]).unwrap();
    assert_eq!(
        txt(&out, "text"),
        "V1: done.\nV2: 1 story left (ST-7): not started, no progress yet; 0 tasks left; 0 gestures waiting for you."
    );
    let v1 = at(&out, &["blocks", "0", "milestones", "0"]);
    assert_eq!(at(v1, &["done"]), &Value::Bool(true));
    assert_eq!(at(v1, &["epics"]), &Value::List(vec![]));
    assert_eq!(
        txt(
            at(
                &out,
                &[
                    "blocks",
                    "0",
                    "milestones",
                    "1",
                    "epics",
                    "0",
                    "stories",
                    "0"
                ]
            ),
            "state"
        ),
        "no_progress"
    );
}

#[test]
fn blocks_follow_the_repository_and_the_repo_filter_keeps_one() {
    let f = fx("roadmap-repos");
    let (a, b) = (repo(&f, "a"), repo(&f, "b"));
    plant(&a, "ST-1", ST52);
    plant(&b, "ST-2", TO_VALIDATE);
    epic(&f, "ea", "M", &a, &["ST-1=A"]);
    epic(&f, "eb", "M", &b, &["ST-2=B"]);
    let all = left(&f, &[]).unwrap();
    assert_eq!(txt(at(&all, &["blocks", "0"]), "repo"), a);
    assert_eq!(txt(at(&all, &["blocks", "1"]), "repo"), b);
    assert_eq!(counts(at(&all, &["totals"])), [2, 2, 1]);
    let one = left(&f, &[("repo", &b)]).unwrap();
    assert_eq!(counts(at(&one, &["totals"])), [1, 0, 1]);
    let Value::List(blocks) = at(&one, &["blocks"]) else {
        panic!()
    };
    assert_eq!(blocks.len(), 1);
}

#[test]
fn no_epic_says_so_and_an_unknown_milestone_is_refused() {
    let f = fx("roadmap-none");
    assert_eq!(txt(&left(&f, &[]).unwrap(), "text"), "No epic declared.");
    let r = repo(&f, "r1");
    epic(&f, "e", "Cockpit", &r, &["ST-1=One"]);
    assert_eq!(
        refused(left(&f, &[("milestone", "Nope")])),
        "milestone_unknown"
    );
}
