//! ST-88: phase documents and verdicts (RG-88-1, 88-10, 88-11), literal values through the real store.

use std::path::Path;

use super::super::chantier::tests::{Fx, fx, refused, txt};
use super::*;

const WAITING: &str =
    r#"{"phases":{"1_story":{"status":"validated"},"2_specs":{"status":"to_validate"}}}"#;

/// `<dir>/<sub>` as a repository holding story `ST-88` with `state`; returns the repo path.
fn repo(f: &Fx, sub: &str, state: &str) -> String {
    let root = f.dir.join(sub);
    let story = root.join(".ctdd/stories/ST-88");
    std::fs::create_dir_all(&story).unwrap();
    std::fs::write(story.join("state.json"), state).unwrap();
    root.to_str().unwrap().to_string()
}

fn file(repo: &str, name: &str, text: &str) {
    let dir = Path::new(repo).join(".ctdd/stories/ST-88");
    std::fs::write(dir.join(name), text).unwrap();
}

fn docs(f: &Fx, repo: &str) -> Value {
    f.run(DOCUMENTS, &[("story", "ST-88")], &[("repo", &[repo])])
        .unwrap()
}

fn items(v: &Value, k: &str) -> Vec<Value> {
    let Value::Object(o) = v else { panic!() };
    match o.get(k) {
        Some(Value::List(l)) => l.clone(),
        _ => panic!("no list {k}"),
    }
}

fn give(
    f: &Fx,
    repo: &str,
    d: &Value,
    phase: &str,
    verdict: &str,
    note: &str,
) -> Result<Value, ActionError> {
    let kv = [
        ("story", "ST-88"),
        ("phase", phase),
        ("verdict", verdict),
        ("note", note),
        ("digest", &txt(d, "digest")),
        ("source", &txt(d, "source")),
    ];
    f.run(VERDICT, &kv, &[("repo", &[repo])])
}

fn pending(f: &Fx, repo: &str) -> Vec<(String, String)> {
    let out = f.run(VERDICTS, &[], &[("repo", &[repo])]).unwrap();
    let rows = items(&out, "verdicts");
    rows.iter()
        .map(|r| (txt(r, "phase"), txt(r, "state")))
        .collect()
}

fn pair(v: &[Value], k1: &str, k2: &str) -> Vec<(String, String)> {
    v.iter().map(|r| (txt(r, k1), txt(r, k2))).collect()
}

#[test]
fn only_listed_files_are_read_and_phases_come_from_state_json() {
    let f = fx("pd-read");
    let r = repo(&f, "r", WAITING);
    file(&r, "02_specs.md", "# specs <b>x</b>");
    file(&r, "notes.md", "secret");
    let d = docs(&f, &r);
    assert_eq!(txt(&d, "source"), r);
    let names: Vec<String> = items(&d, "docs").iter().map(|x| txt(x, "name")).collect();
    assert_eq!(names, ["02_specs.md"]);
    assert_eq!(txt(&items(&d, "docs")[0], "text"), "# specs <b>x</b>");
    assert_eq!(
        pair(&items(&d, "phases"), "name", "state"),
        [
            ("story".into(), "done".into()), // nobody named (ST-233)
            ("specs".into(), "to_validate".into())
        ]
    );
}

#[test]
fn a_bad_story_name_is_refused_and_a_missing_story_is_not_found() {
    let f = fx("pd-name");
    let r = repo(&f, "r", WAITING);
    for bad in ["../x", "st/88", ""] {
        let e = f.run(DOCUMENTS, &[("story", bad)], &[("repo", &[&r])]);
        assert_eq!(refused(e), "path_refused", "{bad}");
    }
    let d = f
        .run(DOCUMENTS, &[("story", "ST-9")], &[("repo", &[&r])])
        .unwrap();
    assert_eq!(items(&d, "docs").len(), 0);
    assert_eq!(txt(&d, "digest"), "");
}

#[cfg(unix)]
#[test]
fn symlinks_are_never_followed_directory_file_or_stories_dir() {
    use std::os::unix::fs::symlink;
    let f = fx("pd-link");
    // the story directory is a symlink to a real one elsewhere
    let real = repo(&f, "real", WAITING);
    let linked = f.dir.join("linked");
    std::fs::create_dir_all(linked.join(".ctdd/stories")).unwrap();
    symlink(
        Path::new(&real).join(".ctdd/stories/ST-88"),
        linked.join(".ctdd/stories/ST-88"),
    )
    .unwrap();
    let l = linked.to_str().unwrap();
    assert_eq!(docs(&f, l), docs(&f, "/nonexistent"));
    // `.ctdd/stories` itself a symlink
    let via = f.dir.join("via");
    std::fs::create_dir_all(via.join(".ctdd")).unwrap();
    symlink(
        Path::new(&real).join(".ctdd/stories"),
        via.join(".ctdd/stories"),
    )
    .unwrap();
    assert_eq!(txt(&docs(&f, via.to_str().unwrap()), "digest"), "");
    // a listed file that is a symlink is skipped
    std::fs::write(f.dir.join("outside.md"), "outside").unwrap();
    let dir = Path::new(&real).join(".ctdd/stories/ST-88");
    symlink(f.dir.join("outside.md"), dir.join("02_specs.md")).unwrap();
    assert_eq!(items(&docs(&f, &real), "docs").len(), 0);
}

#[test]
fn a_verdict_is_stored_and_listed_pending() {
    let f = fx("pd-ok");
    let r = repo(&f, "r", WAITING);
    file(&r, "02_specs.md", "v1");
    let d = docs(&f, &r);
    give(&f, &r, &d, "specs", "changes", " fix the title ").unwrap();
    let rows = items(
        &f.run(VERDICTS, &[], &[("repo", &[&r])]).unwrap(),
        "verdicts",
    );
    assert_eq!(rows.len(), 1);
    let row = &rows[0];
    let got = [
        "story", "phase", "verdict", "note", "state", "source", "digest",
    ]
    .map(|k| txt(row, k));
    assert_eq!(
        got,
        [
            "st-88".to_string(),
            "specs".into(),
            "changes".into(),
            "fix the title".into(),
            "pending".into(),
            r.clone(),
            txt(&d, "digest")
        ]
    );
}

#[test]
fn refusals_leave_nothing_stored() {
    let f = fx("pd-refuse");
    let r = repo(&f, "r", WAITING);
    let d = docs(&f, &r);
    assert_eq!(
        refused(give(&f, &r, &d, "story", "approve", "")),
        "phase_not_waiting"
    );
    assert_eq!(
        refused(give(&f, &r, &d, "nope", "approve", "")),
        "phase_not_waiting"
    );
    assert_eq!(
        refused(give(&f, &r, &d, "specs", "changes", "  ")),
        "note_required"
    );
    assert_eq!(
        refused(give(&f, &r, &d, "specs", "maybe", "")),
        "input_invalid"
    );
    assert_eq!(
        refused(give(&f, &r, &d, "specs", "changes", &"x".repeat(501))),
        "input_invalid"
    );
    let stale = object([
        ("digest", Value::Str("0".into())),
        ("source", Value::Str(r.clone())),
    ]);
    assert_eq!(
        refused(give(&f, &r, &stale, "specs", "approve", "")),
        "gesture_changed"
    );
    let other = object([
        ("digest", Value::Str(txt(&d, "digest"))),
        ("source", Value::Str("/else".into())),
    ]);
    assert_eq!(
        refused(give(&f, &r, &other, "specs", "approve", "")),
        "gesture_changed"
    );
    let none = f.run(
        VERDICT,
        &[
            ("story", "ST-9"),
            ("phase", "specs"),
            ("verdict", "approve"),
            ("digest", "d"),
            ("source", "s"),
        ],
        &[("repo", &[&r])],
    );
    assert_eq!(refused(none), "story_unknown");
    assert_eq!(pending(&f, &r), []);
}

#[test]
fn a_changed_document_makes_the_verdict_stale() {
    let f = fx("pd-stale");
    let r = repo(&f, "r", WAITING);
    file(&r, "02_specs.md", "v1");
    let d = docs(&f, &r);
    give(&f, &r, &d, "specs", "approve", "").unwrap();
    assert_eq!(
        pending(&f, &r),
        [("specs".to_string(), "pending".to_string())]
    );
    file(&r, "02_specs.md", "v2");
    assert_eq!(
        pending(&f, &r),
        [("specs".to_string(), "stale".to_string())]
    );
    let old = give(&f, &r, &d, "specs", "approve", "");
    assert_eq!(refused(old), "gesture_changed");
}

#[test]
fn an_applied_verdict_is_not_replayed_when_the_phase_waits_again() {
    let f = fx("pd-replay");
    let r = repo(&f, "r", WAITING);
    let d = docs(&f, &r);
    give(&f, &r, &d, "specs", "approve", "").unwrap();
    // the orchestrator applies it: the phase is validated
    let done = r#"{"phases":{"1_story":{"status":"validated"},"2_specs":{"status":"validated"}}}"#;
    file(&r, "state.json", done);
    assert_eq!(pending(&f, &r), []);
    // the phase is re-opened with another round: the old verdict is stale, never pending
    let again = r#"{"phases":{"1_story":{"status":"validated"},"2_specs":{"status":"to_validate","note":"round 2"}}}"#;
    file(&r, "state.json", again);
    assert_eq!(
        pending(&f, &r),
        [("specs".to_string(), "stale".to_string())]
    );
}

#[test]
fn newest_copy_wins_and_disagreeing_copies_are_flagged_and_bound() {
    let f = fx("pd-copies");
    let main = repo(&f, "main", WAITING);
    file(&main, "02_specs.md", "old");
    let wt_root = format!("{main}/.claude/worktrees/st-88-w1");
    let story = Path::new(&wt_root).join(".ctdd/stories/ST-88");
    std::fs::create_dir_all(&story).unwrap();
    std::fs::write(story.join("state.json"), WAITING).unwrap();
    std::fs::write(story.join("02_specs.md"), "new").unwrap();
    let later = std::time::SystemTime::now() + std::time::Duration::from_secs(60);
    let st = std::fs::File::options()
        .write(true)
        .open(story.join("state.json"))
        .unwrap();
    st.set_modified(later).unwrap();
    let d = docs(&f, &main);
    assert_eq!(txt(&d, "source"), wt_root);
    assert_eq!(txt(&items(&d, "docs")[0], "text"), "new");
    let other: Vec<String> = match &items(&d, "disagree")[..] {
        [Value::Str(s)] => vec![s.clone()],
        x => panic!("{x:?}"),
    };
    assert_eq!(other, std::slice::from_ref(&main));
    // a verdict read on the checkout copy is refused while the newest copy is the worktree
    let on_main = object([
        ("digest", Value::Str(txt(&d, "digest"))),
        ("source", Value::Str(main.clone())),
    ]);
    assert_eq!(
        refused(give(&f, &main, &on_main, "specs", "approve", "")),
        "gesture_changed"
    );
    give(&f, &main, &d, "specs", "approve", "").unwrap();
}

#[test]
fn an_untouched_worktree_copy_loses_to_the_checkout_as_in_the_list_st233() {
    let f = fx("pd-untouched");
    let main = repo(&f, "main", WAITING);
    let wt = format!("{main}/.claude/worktrees/st-88-w1");
    repo(&f, "main/.claude/worktrees/st-88-w1", WAITING);
    std::fs::write(Path::new(&wt).join(".git"), "gitdir: elsewhere").unwrap();
    let state = Path::new(&wt).join(".ctdd/stories/ST-88/state.json");
    let later = |secs| {
        let at = std::time::SystemTime::now() + std::time::Duration::from_secs(secs);
        let st = std::fs::File::options().write(true).open(&state).unwrap();
        st.set_modified(at).unwrap();
    };
    later(60);
    assert_eq!(txt(&docs(&f, &main), "source"), main);
    later(900);
    assert_eq!(txt(&docs(&f, &main), "source"), main); // only dated again
    file(&wt, "02_specs.md", "revised");
    assert_eq!(txt(&docs(&f, &main), "source"), wt);
}

/// A copy of `story` under `root`, dated `secs` from now; the worktree itself has no date.
fn copy_at(root: &str, story: &str, doc: &str, secs: u64) {
    let dir = Path::new(root).join(".ctdd/stories").join(story);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("state.json"), WAITING).unwrap();
    std::fs::write(dir.join("02_specs.md"), doc).unwrap();
    let at = std::time::SystemTime::now() + std::time::Duration::from_secs(secs);
    let st = std::fs::File::options()
        .write(true)
        .open(dir.join("state.json"))
        .unwrap();
    st.set_modified(at).unwrap();
}

#[test]
fn a_worktree_of_st_200_never_supplies_the_documents_of_st_20_st233() {
    let f = fx("pd-prefix");
    let main = f.dir.join("main").to_str().unwrap().to_string();
    let wt = |n: &str| format!("{main}/.claude/worktrees/{n}");
    copy_at(&main, "ST-20", "from main", 0);
    copy_at(&wt("st-200"), "ST-20", "from st-200", 900);
    let read = || {
        let d = f
            .run(DOCUMENTS, &[("story", "ST-20")], &[("repo", &[&*main])])
            .unwrap();
        (txt(&d, "source"), txt(&items(&d, "docs")[0], "text"))
    };
    assert_eq!(read(), (main.clone(), "from main".into()));
    copy_at(&wt("st-20-w1"), "ST-20", "from st-20-w1", 600);
    assert_eq!(read(), (wt("st-20-w1"), "from st-20-w1".into()));
    copy_at(&wt("st-20"), "ST-20", "from st-20", 700);
    assert_eq!(read(), (wt("st-20"), "from st-20".into()));
}

#[test]
fn a_copy_only_dated_again_does_not_hide_the_one_that_was_edited_st233() {
    let f = fx("pd-redated");
    let main = f.dir.join("main").to_str().unwrap().to_string();
    let wt = |n: &str| format!("{main}/.claude/worktrees/{n}");
    copy_at(&main, "ST-197", "same", 0);
    copy_at(&wt("st-197"), "ST-197", "same", 900); // a merge
    copy_at(&wt("st-197-replan"), "ST-197", "edited", 600);
    let d = f
        .run(DOCUMENTS, &[("story", "ST-197")], &[("repo", &[&*main])])
        .unwrap();
    assert_eq!(txt(&d, "source"), wt("st-197-replan"));
    // the three say the same progress: the list shows the checkout, not the copy dated last
    assert_eq!(txt(&d, "progress_source"), main);
}

#[test]
fn the_copy_that_supplied_the_progress_is_named_when_it_differs_st233() {
    let f = fx("pd-progress");
    let main = repo(&f, "main", WAITING);
    file(&main, "02_specs.md", "same");
    assert_eq!(txt(&docs(&f, &main), "progress_source"), "");
    let other = format!("{main}/.claude/worktrees/a-lead");
    copy_at(&other, "ST-88", "same", 900);
    assert_eq!(txt(&docs(&f, &main), "progress_source"), ""); // the same words
    let state = Path::new(&other).join(".ctdd/stories/ST-88/state.json");
    std::fs::write(&state, r#"{"phases":{"1_story":{"status":"done"}}}"#).unwrap();
    let d = docs(&f, &main);
    assert_eq!(txt(&d, "source"), main);
    assert_eq!(txt(&d, "progress_source"), other);
}

#[test]
fn st51_shape_one_approve_on_the_last_phase_flags_nothing() {
    let f = fx("pd-st51");
    let mut ph: Vec<String> = (1..=7)
        .map(|i| format!(r#""{i}_p{i}":{{"status":"validated"}}"#))
        .collect();
    ph.push(r#""8_review":{"status":"to_validate"}"#.into());
    let r = repo(&f, "r", &format!(r#"{{"phases":{{{}}}}}"#, ph.join(",")));
    let d = docs(&f, &r);
    give(&f, &r, &d, "review", "approve", "").unwrap();
    let flagged = items(&docs(&f, &r), "phases")
        .iter()
        .filter(|p| matches!(p, Value::Object(o) if o.get("moved_without_verdict") == Some(&Value::Bool(true))))
        .count();
    assert_eq!(flagged, 0);
}

#[test]
fn another_agents_fresh_worktree_never_becomes_the_copy() {
    let f = fx("pd-agent-wt");
    let main = repo(&f, "main", WAITING);
    let story = Path::new(&main).join(".claude/worktrees/agent-abc/.ctdd/stories/ST-88");
    std::fs::create_dir_all(&story).unwrap();
    std::fs::write(story.join("state.json"), WAITING).unwrap();
    let later = std::time::SystemTime::now() + std::time::Duration::from_secs(60);
    let st = std::fs::File::options()
        .write(true)
        .open(story.join("state.json"))
        .unwrap();
    st.set_modified(later).unwrap();
    let d = docs(&f, &main);
    assert_eq!(txt(&d, "source"), main);
    assert!(items(&d, "disagree").is_empty());
}

#[test]
fn a_phase_validated_without_your_verdict_is_flagged_only_after_the_first_verdict() {
    let f = fx("pd-moved");
    let r = repo(&f, "r", WAITING);
    let flags = |d: &Value| -> Vec<bool> {
        items(d, "phases").iter().map(|p| matches!(p, Value::Object(o) if o.get("moved_without_verdict") == Some(&Value::Bool(true)))).collect()
    };
    assert_eq!(
        flags(&docs(&f, &r)),
        [false, false],
        "no verdict yet: no flag"
    );
    let d = docs(&f, &r);
    give(&f, &r, &d, "specs", "approve", "").unwrap();
    let done = r#"{"phases":{"1_story":{"status":"validated"},"2_specs":{"status":"validated"},"3_plan":{"status":"validated"}}}"#;
    file(&r, "state.json", done);
    assert_eq!(
        flags(&docs(&f, &r)),
        [false, false, true],
        "story predates verdicts, specs approved, plan moved by chat"
    );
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
