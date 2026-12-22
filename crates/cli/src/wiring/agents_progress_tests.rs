//! ST-52 T-1 to T-3: the state parser, the readers and the merge, and the answers the screen
//! sends (`decide`). Cases refer to `.ctdd/stories/ST-52/02_specs.md`.

use std::path::Path;

use anvil_agents::chantier::End;

use super::super::chantier::{
    DECIDE,
    tests::{fx, refused, txt},
};
use super::*;

fn steps_of(p: &Parsed) -> Vec<(&str, &str)> {
    p.steps.iter().map(|s| (s.name.as_str(), s.state)).collect()
}

fn ids(p: &Parsed) -> Vec<&str> {
    p.tasks.iter().map(|t| t.id.as_str()).collect()
}

#[test]
fn tasks_sort_by_number_and_an_unknown_status_is_todo_cases_2_9() {
    let json = r#"{"phases":{},"tasks":{
        "X-1":{"status":"done"},
        "T-10":{"status":"blocked","note":"waits","at":"2026-12-07T10:00:00Z","pr":2},
        "T-2":{"status":"weird"},
        "T-1":{"status":"done","pr":-1}}}"#;
    let p = read_state(json).unwrap();
    assert_eq!(ids(&p), ["T-1", "T-2", "T-10", "X-1"]);
    let st: Vec<_> = p.tasks.iter().map(|t| t.status).collect();
    assert_eq!(st, ["done", "todo", "blocked", "done"]);
    let t10 = &p.tasks[2];
    assert_eq!(
        (t10.note.as_str(), t10.at.as_str(), t10.pr),
        ("waits", "2026-12-07T10:00:00Z", 2)
    );
    assert_eq!(p.tasks[0].pr, 0, "a negative pr is not a pull request");
}

#[test]
fn a_task_carries_its_started_time_or_none_st86() {
    let json = r#"{"phases":{},"tasks":{
        "T-1":{"status":"done","at":"2026-12-08T11:00:00Z","started":"2026-12-08T09:30:00Z"},
        "T-2":{"status":"todo"}}}"#;
    let p = read_state(json).unwrap();
    assert_eq!(p.tasks[0].started, "2026-12-08T09:30:00Z");
    assert_eq!(p.tasks[1].started, "");
}

#[test]
fn no_tasks_key_gives_no_tasks_case_3() {
    let p = read_state(r#"{"phases":{"1_story":{"status":"done"}}}"#).unwrap();
    assert!(p.tasks.is_empty());
    assert_eq!(steps_of(&p), [("story", "done")]);
}

#[test]
fn not_json_or_without_phases_is_not_a_state_cases_4_18() {
    for text in ["not json", "[]", "{}", r#"{"phases":[]}"#, ""] {
        assert!(read_state(text).is_none(), "{text}");
    }
}

#[test]
fn waiting_and_current_steps_cases_7_8() {
    let json = r#"{"current_phase":"5_da","phases":{
        "6_code":{"status":"pending"},
        "5_da":{"status":"pending"},
        "4_plan":{"status":"to_validate"},
        "3_archi":{"status":"in_progress"},
        "10_late":{"status":"done"},
        "nope":{"status":"done"}}}"#;
    let p = read_state(json).unwrap();
    assert_eq!(
        steps_of(&p),
        [
            ("archi", "in_progress"),
            ("plan", "to_validate"),
            ("da", "in_progress"),
            ("code", "closed"),
            ("late", "done"),
            ("nope", "done"),
        ]
    );
}

#[test]
fn a_skipped_step_keeps_its_reason_and_does_not_hold_the_story_case_24() {
    let json = r#"{"phases":{
        "1_story":{"status":"done"},
        "2_da":{"status":"skipped (not required)"},
        "3_x":{"status":"skipped: no code"},
        "4_y":{"status":"skipped"}}}"#;
    let p = read_state(json).unwrap();
    let got: Vec<_> = p
        .steps
        .iter()
        .map(|s| (s.state, s.reason.as_str()))
        .collect();
    let want = [
        ("done", ""),
        ("skipped", "not required"),
        ("skipped", "no code"),
        ("skipped", ""),
    ];
    assert_eq!(got, want);
    let r = row("st", "repo", &p, ["", ""], false);
    assert_eq!(txt(&r, "current"), "");
    assert_eq!(txt(&val_list(&r, "steps")[1], "reason"), "not required");
    let open = r#"{"phases":{"1_a":{"status":"skipped"},"2_b":{"status":"pending"}}}"#;
    let r = row("st", "repo", &read_state(open).unwrap(), ["", ""], false);
    assert_eq!(txt(&r, "current"), "b");
}

#[test]
fn only_the_plan_step_makes_a_story_wait_for_review_case_7() {
    let json = r#"{"phases":{"3_archi":{"status":"to_validate"}}}"#;
    let r = row("st", "repo", &read_state(json).unwrap(), ["", ""], false);
    assert_eq!(
        (txt(&r, "waiting"), txt(&r, "current")),
        (String::new(), "archi".into())
    );
}

#[test]
fn any_current_phase_type_is_accepted_case_17() {
    for cur in [r#""current_phase":"done","#, r#""current_phase":4,"#, ""] {
        let p = read_state(&format!(
            r#"{{{cur}"phases":{{"1_story":{{"status":"done"}}}}}}"#
        ));
        assert_eq!(steps_of(&p.unwrap()), [("story", "done")], "{cur}");
    }
}

#[test]
fn a_state_of_exactly_1_mib_is_read_and_one_byte_more_is_not_case_20() {
    let head = r#"{"phases":{"1_a":{"status":"done"}},"pad":""#;
    let tail = r#""}"#;
    let fill = (1 << 20) - head.len() - tail.len();
    let dir = std::env::temp_dir().join(format!("anvil-st52-mib-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("state.json");
    std::fs::write(&file, format!("{head}{}{tail}", "x".repeat(fill))).unwrap();
    assert!(regular(&file).is_some());
    std::fs::write(&file, format!("{head}{}{tail}", "x".repeat(fill + 1))).unwrap();
    assert!(regular(&file).is_none());
}

#[test]
fn a_note_is_cut_at_200_characters_case_20() {
    let note = "é".repeat(500);
    let p = read_state(&format!(
        r#"{{"phases":{{}},"tasks":{{"T-1":{{"note":"{note}"}}}}}}"#
    ));
    assert_eq!(p.unwrap().tasks[0].note.chars().count(), 200);
}

// ---- readers ----

fn val_list<'a>(v: &'a Value, k: &str) -> &'a [Value] {
    let Value::Object(o) = v else {
        panic!("object")
    };
    let Some(Value::List(l)) = o.get(k) else {
        panic!("list {k}")
    };
    l
}

fn list_with(f: &super::super::chantier::tests::Fx, repos: &[&str]) -> Vec<Value> {
    let out = f.run(LIST, &[], &[("repo", repos)]).unwrap();
    val_list(&out, "stories").to_vec()
}

fn names_of(rows: &[Value]) -> Vec<String> {
    rows.iter().map(|r| txt(r, "story")).collect()
}

fn plant(root: &Path, dir: &str, text: &str) {
    let d = root.join(".ctdd/stories").join(dir);
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("state.json"), text).unwrap();
}

const DONE: &str = r#"{"phases":{"1_story":{"status":"done"}}}"#;

#[test]
fn a_store_story_waiting_for_the_plan_case_1() {
    let f = fx("pr-wait");
    f.up_to("st-52", 2);
    let item = f.hand_over("st-52", "planner");
    let rows = list_with(&f, &[]);
    assert_eq!(rows.len(), 1);
    let r = &rows[0];
    let want = ("st-52", "store", "plan", "plan", item.as_str());
    let got = (
        txt(r, "story"),
        txt(r, "source"),
        txt(r, "current"),
        txt(r, "waiting"),
        txt(r, "decision"),
    );
    assert_eq!(
        (
            got.0.as_str(),
            got.1.as_str(),
            got.2.as_str(),
            got.3.as_str(),
            got.4.as_str()
        ),
        want
    );
    let states: Vec<String> = val_list(r, "steps")
        .iter()
        .map(|s| txt(s, "state"))
        .collect();
    assert_eq!(
        states,
        [
            "validated",
            "validated",
            "to_validate",
            "closed",
            "closed",
            "closed"
        ]
    );
}

#[test]
fn the_store_wins_and_unreadable_files_hide_nothing_cases_4_5() {
    let f = fx("pr-merge");
    f.up_to("st-39", 1);
    let repo = f.dir.join("repo");
    plant(&repo, "ST-39", DONE);
    plant(&repo, "ST-40", DONE);
    plant(&repo, "ST-41", "not json");
    let rows = list_with(&f, &[repo.to_str().unwrap()]);
    assert_eq!(names_of(&rows), ["st-39", "ST-40", "ST-41"]);
    let src: Vec<String> = rows.iter().map(|r| txt(r, "source")).collect();
    assert_eq!(src, ["store", "repo", "repo"]);
    assert_eq!(rows[1].clone(), list_with(&f, &[repo.to_str().unwrap()])[1]);
    let Value::Object(bad) = &rows[2] else {
        panic!()
    };
    assert_eq!(bad.get("unreadable"), Some(&Value::Bool(true)));
    assert!(val_list(&rows[2], "steps").is_empty());
    let Value::Object(good) = &rows[1] else {
        panic!()
    };
    assert_eq!(good.get("unreadable"), Some(&Value::Bool(false)));
}

fn copy_state(
    f: &super::super::chantier::tests::Fx,
    item: &str,
    session: &str,
    tasks: &str,
    age: u64,
) {
    let root = f.wt(item, session);
    plant(
        &root,
        "ST-01",
        r#"{"phases":{},"tasks":{"T-9":{"status":"done"}}}"#,
    );
    plant(
        &root,
        "ST-52",
        &format!(r#"{{"phases":{{}},"tasks":{{{tasks}}}}}"#),
    );
    let file = std::fs::File::options()
        .write(true)
        .open(root.join(".ctdd/stories/ST-52/state.json"))
        .unwrap();
    let at = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_700_000_000 + age);
    file.set_modified(at).unwrap();
}

fn task_ids(r: &Value) -> Vec<String> {
    val_list(r, "tasks").iter().map(|t| txt(t, "id")).collect()
}

#[test]
fn the_newest_copy_gives_the_tasks_of_the_story_only_cases_6_22() {
    let f = fx("pr-tasks");
    f.up_to("st-52", 0);
    f.up_to("epic-x", 0);
    copy_state(&f, "st-52", "s-2", r#""T-2":{"status":"todo"}"#, 100);
    copy_state(&f, "st-52", "s-1", r#""T-1":{"status":"done"}"#, 10);
    copy_state(&f, "epic-x", "s-1", r#""T-5":{"status":"done"}"#, 10);
    let rows = list_with(&f, &[]);
    assert_eq!(names_of(&rows), ["epic-x", "st-52"]);
    assert_eq!(task_ids(&rows[0]), Vec::<String>::new());
    assert_eq!(task_ids(&rows[1]), ["T-2"]);
}

#[test]
fn no_record_gives_no_store_row_and_a_missing_repo_no_rows_cases_14_15() {
    let f = fx("pr-none");
    std::fs::create_dir_all(f.dir.join("worktrees/old/s-1")).unwrap();
    assert!(list_with(&f, &["/nonexistent/anvil-st52"]).is_empty());
    let repo = f.dir.join("repo");
    plant(&repo, "ST-1", DONE);
    assert_eq!(
        names_of(&list_with(&f, &[repo.to_str().unwrap()])),
        ["ST-1"]
    );
}

#[test]
fn a_hostile_repo_input_is_refused_case_19() {
    let f = fx("pr-input");
    let run = |repos: &[&str]| f.run(LIST, &[], &[("repo", repos)]);
    assert_eq!(refused(run(&["relative/dir"])), "input_invalid");
    assert_eq!(refused(run(&["/a/../etc"])), "input_invalid");
    let many = vec!["/nonexistent/x"; 21];
    assert_eq!(refused(run(&many)), "input_invalid");
    assert!(run(&many[..20]).is_ok());
}

#[test]
fn symlinks_are_never_followed_case_18() {
    let f = fx("pr-link");
    let secret = f.dir.join("secret.json");
    std::fs::write(&secret, DONE).unwrap();
    let repo = f.dir.join("repo");
    plant(&repo, "ST-1", DONE);
    let link = repo.join(".ctdd/stories/ST-2");
    std::fs::create_dir_all(&link).unwrap();
    std::os::unix::fs::symlink(&secret, link.join("state.json")).unwrap();
    let elsewhere = f.dir.join("elsewhere");
    plant(&elsewhere, "ST-3", DONE);
    std::os::unix::fs::symlink(
        elsewhere.join(".ctdd/stories/ST-3"),
        repo.join(".ctdd/stories/ST-4"),
    )
    .unwrap();
    let rows = list_with(&f, &[repo.to_str().unwrap()]);
    assert_eq!(names_of(&rows), ["ST-1", "ST-2", "ST-4"]);
    let flags: Vec<bool> = rows
        .iter()
        .map(|r| val_list(r, "steps").is_empty())
        .collect();
    assert_eq!(flags, [false, true, true]);
    // `.ctdd` itself a symlink: nothing read
    let via = f.dir.join("via");
    std::fs::create_dir_all(&via).unwrap();
    std::os::unix::fs::symlink(repo.join(".ctdd"), via.join(".ctdd")).unwrap();
    assert!(list_with(&f, &[via.to_str().unwrap()]).is_empty());
}

#[test]
fn size_and_count_are_capped_case_20() {
    let f = fx("pr-cap");
    let repo = f.dir.join("repo");
    let pad = "x".repeat(1 << 20);
    plant(&repo, "BIG", &format!(r#"{{"phases":{{}},"pad":"{pad}"}}"#));
    plant(
        &repo,
        "EDGE",
        &format!(
            r#"{{"phases":{{}},"pad":"{}"}}"#,
            "x".repeat((1 << 20) - 40)
        ),
    );
    let rows = list_with(&f, &[repo.to_str().unwrap()]);
    let unread = |r: &Value| matches!(r, Value::Object(o) if o.get("unreadable") == Some(&Value::Bool(true)));
    assert_eq!(names_of(&rows), ["BIG", "EDGE"]);
    assert!(unread(&rows[0]));
    assert!(!unread(&rows[1]));
    let many = f.dir.join("many");
    for i in 0..205 {
        plant(&many, &format!("S-{i:03}"), DONE);
    }
    let rows = list_with(&f, &[many.to_str().unwrap()]);
    assert_eq!(rows.len(), 205); // the old cap of 200 hid five of them (ST-233)
    assert_eq!(txt(&rows[204], "story"), "S-204");
}

#[test]
fn an_ended_story_and_a_broken_record_cases_1_23() {
    let f = fx("pr-end");
    f.up_to("gone", 1);
    let mut rec = f.get("gone");
    rec.end = End::Abandoned;
    f.put("gone", &rec);
    f.put_field("chantier", "broken", "phases", "zz");
    let rows = list_with(&f, &[]);
    assert_eq!(names_of(&rows), ["broken", "gone"]);
    let Value::Object(b) = &rows[0] else { panic!() };
    assert_eq!(b.get("unreadable"), Some(&Value::Bool(true)));
    assert_eq!(txt(&rows[1], "end"), "abandoned");
    assert_eq!(txt(&rows[1], "decision"), "");
}

// ---- the answers of the screen (existing `decide`) ----

fn plan_state(f: &super::super::chantier::tests::Fx) -> (String, String) {
    let rows = list_with(f, &[]);
    (txt(&rows[0], "current"), txt(&rows[0], "waiting"))
}

#[test]
fn validate_starts_the_next_step_case_10() {
    let f = fx("pr-validate");
    f.up_to("st-52", 2);
    f.hand_over("st-52", "planner");
    f.run(
        DECIDE,
        &[("chantier", "st-52"), ("option", "validate")],
        &[],
    )
    .unwrap();
    assert_eq!(plan_state(&f), ("da".into(), String::new()));
    let steps = val_list(&list_with(&f, &[])[0], "steps").to_vec();
    assert_eq!(txt(&steps[2], "state"), "validated");
    assert_eq!(txt(&steps[3], "state"), "in_progress");
}

#[test]
fn resume_keeps_the_plan_current_case_11() {
    let f = fx("pr-resume");
    f.up_to("st-52", 2);
    f.hand_over("st-52", "planner");
    f.run(DECIDE, &[("chantier", "st-52"), ("option", "resume")], &[])
        .unwrap();
    assert_eq!(plan_state(&f), ("plan".into(), String::new()));
    let steps = val_list(&list_with(&f, &[])[0], "steps").to_vec();
    assert_eq!(txt(&steps[2], "state"), "in_progress");
    assert_eq!(txt(&steps[3], "state"), "closed");
}

#[test]
fn deciding_when_nothing_waits_is_refused_case_12() {
    let f = fx("pr-nowait");
    f.up_to("st-52", 2);
    let r = f.run(
        DECIDE,
        &[("chantier", "st-52"), ("option", "validate")],
        &[],
    );
    assert_eq!(refused(r), "phase_transition_refused");
    assert_eq!(plan_state(&f), ("plan".into(), String::new()));
}
fn stamp(root: &Path, dir: &str, secs: u64) {
    let file = root.join(".ctdd/stories").join(dir).join("state.json");
    let f = std::fs::File::options().write(true).open(file).unwrap();
    let at = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_700_000_000 + secs);
    f.set_modified(at).unwrap();
}

fn with_task(id: &str) -> String {
    format!(
        r#"{{"phases":{{"1_story":{{"status":"done"}}}},"tasks":{{"{id}":{{"status":"done"}}}}}}"#
    )
}

#[test]
fn the_latest_file_wins_between_checkout_and_worktrees_a7() {
    let f = fx("pr-wt");
    let repo = f.dir.join("repo");
    let wt = repo.join(".claude/worktrees/w1");
    plant(&repo, "ST-70", &with_task("T-1"));
    plant(&wt, "ST-70", &with_task("T-2"));
    plant(&wt, "ST-72", &with_task("T-7"));
    plant(&repo, "ST-71", &with_task("T-3"));
    plant(&wt, "ST-71", &with_task("T-4"));
    stamp(&repo, "ST-70", 10);
    stamp(&wt, "ST-70", 20);
    stamp(&repo, "ST-71", 20);
    stamp(&wt, "ST-71", 10);
    let rows = list_with(&f, &[repo.to_str().unwrap()]);
    assert_eq!(names_of(&rows), ["ST-70", "ST-71", "ST-72"]);
    let tasks: Vec<_> = rows.iter().map(task_ids).collect();
    assert_eq!(tasks, [["T-2"], ["T-3"], ["T-7"]]);
}

#[test]
fn a_symlinked_worktree_file_or_root_is_refused_a7() {
    let f = fx("pr-wt-link");
    let repo = f.dir.join("repo");
    plant(&repo, "ST-80", &with_task("T-1"));
    stamp(&repo, "ST-80", 10);
    let secret = f.dir.join("secret.json");
    std::fs::write(&secret, with_task("T-SECRET")).unwrap();
    let d = repo.join(".claude/worktrees/w1/.ctdd/stories/ST-80");
    std::fs::create_dir_all(&d).unwrap();
    std::os::unix::fs::symlink(&secret, d.join("state.json")).unwrap();
    let other = f.dir.join("other");
    plant(&other, "ST-81", &with_task("T-OTHER"));
    std::os::unix::fs::symlink(&other, repo.join(".claude/worktrees/w2")).unwrap();
    let rows = list_with(&f, &[repo.to_str().unwrap()]);
    assert_eq!(names_of(&rows), ["ST-80"]);
    assert_eq!(task_ids(&rows[0]), ["T-1"]);
}

#[test]
fn a_full_checkout_never_hides_the_stories_of_its_worktrees_st233() {
    let f = fx("pr-wt-full");
    let repo = f.dir.join("repo");
    for i in 0..205 {
        plant(&repo, &format!("S-{i:03}"), DONE);
        stamp(&repo, &format!("S-{i:03}"), 10);
    }
    let wt = repo.join(".claude/worktrees/w1");
    plant(&wt, "Z-extra", DONE);
    plant(&wt, "S-000", &with_task("T-NEW"));
    stamp(&wt, "S-000", 20);
    let rows = list_with(&f, &[repo.to_str().unwrap()]);
    assert_eq!(rows.len(), 206);
    assert_eq!(txt(&rows[205], "story"), "Z-extra");
    assert_eq!(task_ids(&rows[0]), ["T-NEW"]);
}

#[test]
fn a_file_story_names_its_repository_even_from_a_worktree_st233() {
    let f = fx("pr-repo");
    let (one, two) = (f.dir.join("one"), f.dir.join("two"));
    let (a, b) = (one.to_str().unwrap(), two.to_str().unwrap());
    plant(&one, "ST-90", DONE);
    plant(&one.join(".claude/worktrees/w1"), "ST-91", DONE);
    plant(&one, "ST-92", "not json");
    plant(&two, "ST-93", DONE);
    let rows = list_with(&f, &[a, b]);
    let got: Vec<_> = rows
        .iter()
        .map(|r| (txt(r, "story"), txt(r, "repo")))
        .collect();
    let want = [("ST-90", a), ("ST-91", a), ("ST-92", a), ("ST-93", b)];
    assert_eq!(got, want.map(|(s, r)| (s.to_string(), r.to_string())));
}

/// Makes `root` a worktree created at `secs`.
fn made_at(root: &Path, secs: u64) {
    let git = root.join(".git");
    std::fs::write(&git, "gitdir: elsewhere").unwrap();
    let at = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_700_000_000 + secs);
    let f = std::fs::File::options().write(true).open(git).unwrap();
    f.set_modified(at).unwrap();
}

#[test]
fn a_copy_untouched_since_its_worktree_was_made_loses_to_an_edited_one_st233() {
    let f = fx("pr-fresh");
    let repo = f.dir.join("repo");
    let (old, new) = (
        repo.join(".claude/worktrees/a-old"),
        repo.join(".claude/worktrees/b-new"),
    );
    for (story, main, edited) in [("ST-1", 10, 500), ("ST-2", 10, 10), ("ST-3", 700, 500)] {
        plant(&repo, story, &with_task("T-MAIN"));
        stamp(&repo, story, main);
        plant(&old, story, &with_task("T-EDITED"));
        stamp(&old, story, edited);
        plant(&new, story, &with_task("T-UNTOUCHED"));
        stamp(&new, story, 1_000 + 300); // still the checkout of the files
    }
    plant(&new, "ST-4", &with_task("T-ONLY"));
    stamp(&new, "ST-4", 1_000);
    made_at(&old, 0);
    made_at(&new, 1_000);
    let read = || {
        let rows = list_with(&f, &[repo.to_str().unwrap()]);
        rows.iter().flat_map(task_ids).collect::<Vec<_>>()
    };
    assert_eq!(read(), ["T-EDITED", "T-MAIN", "T-MAIN", "T-ONLY"]);
    stamp(&new, "ST-1", 1_000 + 301);
    assert_eq!(read()[0], "T-UNTOUCHED"); // one second more: edited there
}

#[test]
fn an_unreadable_copy_loses_to_a_readable_one_whatever_the_dates_st233() {
    let f = fx("pr-bad-copy");
    let repo = f.dir.join("repo");
    let wt = repo.join(".claude/worktrees/w1");
    plant(&repo, "ST-1", &with_task("T-1"));
    stamp(&repo, "ST-1", 10);
    plant(&wt, "ST-1", "not json");
    stamp(&wt, "ST-1", 20);
    let rows = list_with(&f, &[repo.to_str().unwrap()]);
    assert_eq!((rows.len(), task_ids(&rows[0])), (1, vec!["T-1".into()]));
}

#[test]
fn a_thousand_stories_and_more_are_all_listed_st233() {
    let f = fx("pr-many");
    let repo = f.dir.join("repo");
    for i in 0..1003 {
        plant(&repo, &format!("S-{i:04}"), DONE);
    }
    for i in 0..203 {
        let root = repo.join(format!(".claude/worktrees/w-{i:03}"));
        plant(&root, &format!("W-{i:03}"), DONE);
    }
    let names = names_of(&list_with(&f, &[repo.to_str().unwrap()]));
    assert_eq!(names.len(), 1206);
    assert_eq!((&*names[1002], &*names[1205]), ("S-1002", "W-202"));
}

/// Steps with their reason and who validated or closed them.
fn full_steps(p: &Parsed) -> Vec<(&str, &str, &str, &str)> {
    p.steps
        .iter()
        .map(|s| (s.name.as_str(), s.state, s.reason.as_str(), s.by.as_str()))
        .collect()
}

#[test]
fn each_way_a_phase_ends_keeps_its_own_state_st233() {
    let json = r#"{"current_phase":"14_n","phases":{
        "1_a":{"status":"done","note":"validated by the pilot 2026-12-20"},
        "2_b":{"status":"validated","by":"pilot"},
        "3_c":{"status":"validated"},
        "4_d":{"status":"validated","by":"planner"},
        "5_e":{"status":"admin_closed","by":"pilot","reason":"merged in #478"},
        "6_f":{"status":"deferred","reason":"until CI resumes"},
        "7_g":{"status":"abandoned","reason":"cut"},
        "8_h":{"status":"skipped","reason":"not required"},
        "9_i":{"status":"done_pr1"},
        "10_j":{"status":"Validated","by":"pilot"},
        "11_k":{"status":3},
        "12_l":{"status":""},
        "13_m":{"status":"todo"},
        "14_n":{"status":"todo"},
        "15_o":{},
        "15b_p":{"status":"done"},
        "16_q":"done",
        "17_r":{"status":"parked","reason":"waits for the tool"}}}"#;
    let p = read_state(json).unwrap();
    assert_eq!(
        full_steps(&p),
        [
            ("a", "done", "", ""), // a note proves nothing
            ("b", "validated", "", "pilot"),
            ("c", "done", "", ""), // nobody named: unknown provenance
            ("d", "done", "", "planner"),
            ("e", "admin_closed", "merged in #478", "pilot"),
            ("f", "deferred", "until CI resumes", ""),
            ("g", "abandoned", "cut", ""),
            ("h", "skipped", "not required", ""),
            ("i", "unknown", "done_pr1", ""),
            ("j", "unknown", "Validated", "pilot"),
            ("k", "unknown", "3", ""),
            ("l", "unknown", "", ""),
            ("m", "closed", "", ""),
            ("n", "in_progress", "", ""),
            ("o", "closed", "", ""),
            ("p", "done", "", ""),
            ("q", "done", "", ""),
            ("r", "unknown", "parked: waits for the tool", ""),
        ]
    );
    let steps = val_list(&row("st", "repo", &p, ["", ""], false), "steps").to_vec();
    assert_eq!(
        (txt(&steps[4], "state"), txt(&steps[4], "by")),
        ("admin_closed".into(), "pilot".into())
    );
}

#[test]
fn a_phase_with_no_number_comes_last_under_its_name_st233() {
    let p = read_state(r#"{"phases":{"review":"to_validate","1_sheet":"done"}}"#).unwrap();
    let got: Vec<_> = p.steps.iter().map(|s| (s.name.as_str(), s.state)).collect();
    assert_eq!(got, [("sheet", "done"), ("review", "to_validate")]);
}

#[test]
fn the_next_active_step_passes_over_what_is_put_off_or_closed_st233() {
    let current = |statuses: &[&str]| {
        let phases: Vec<_> = statuses
            .iter()
            .enumerate()
            .map(|(i, s)| format!(r#""{i}_s{i}":{{"status":"{s}"}}"#))
            .collect();
        let json = format!(r#"{{"phases":{{{}}}}}"#, phases.join(","));
        let r = row("st", "repo", &read_state(&json).unwrap(), ["", ""], false);
        txt(&r, "current")
    };
    for over in ["done", "admin_closed", "deferred", "abandoned", "skipped"] {
        assert_eq!(current(&[over, "pending"]), "s1", "{over}");
        assert_eq!(current(&["done", over]), "", "{over}");
    }
    assert_eq!(current(&["odd", "pending"]), "s0"); // unknown: still open
}

#[test]
fn a_merge_that_only_dates_a_copy_again_hides_no_edit_st233() {
    let f = fx("pr-merged");
    let repo = f.dir.join("repo");
    let (merged, edited) = (
        repo.join(".claude/worktrees/a-merged"),
        repo.join(".claude/worktrees/b-edited"),
    );
    plant(&repo, "ST-1", &with_task("T-MAIN"));
    plant(&merged, "ST-1", &with_task("T-MAIN"));
    plant(&edited, "ST-1", &with_task("T-EDITED"));
    for (root, at) in [(&repo, 1_000), (&edited, 2_000), (&merged, 9_000)] {
        stamp(root, "ST-1", at);
    }
    made_at(&merged, 0);
    made_at(&edited, 0);
    let read = || task_ids(&list_with(&f, &[repo.to_str().unwrap()])[0]);
    assert_eq!(read(), ["T-EDITED"]);
    plant(&merged, "ST-1", &with_task("T-NEWS"));
    stamp(&merged, "ST-1", 9_000);
    assert_eq!(read(), ["T-NEWS"]); // the same size, other words: an edit
}

#[test]
fn on_a_tie_the_checkout_wins_st233() {
    let f = fx("pr-tie");
    let repo = f.dir.join("repo");
    let wt = repo.join(".claude/worktrees/w");
    plant(&wt, "ST-1", &with_task("T-WORKTREE"));
    plant(&repo, "ST-1", &with_task("T-MAIN"));
    stamp(&wt, "ST-1", 5_000);
    stamp(&repo, "ST-1", 5_000);
    made_at(&wt, 0);
    let rows = list_with(&f, &[repo.to_str().unwrap()]);
    assert_eq!(task_ids(&rows[0]), ["T-MAIN"]);
}

#[test]
fn a_deferred_plan_waits_for_nobody_st233() {
    let json = r#"{"phases":{"1_story":{"status":"deferred"},"4_plan":{"status":"deferred"}}}"#;
    let r = row("st", "repo", &read_state(json).unwrap(), ["", ""], false);
    assert_eq!((txt(&r, "current"), txt(&r, "waiting")), Default::default());
}

#[test]
fn an_abandoned_task_is_not_a_task_to_do_st233() {
    let json = r#"{"phases":{},"tasks":{"T-1":{"status":"abandoned"},"T-2":{"status":"blocked"}}}"#;
    let p = read_state(json).unwrap();
    let st: Vec<_> = p.tasks.iter().map(|t| t.status).collect();
    assert_eq!(st, ["abandoned", "blocked"]);
}

#[test]
fn a_store_phase_is_validated_only_by_the_pilot_st233() {
    let f = fx("pr-by");
    let mut rec = f.up_to("st-52", 3);
    let steps = |f: &super::super::chantier::tests::Fx| -> Vec<(String, String)> {
        let rows = list_with(f, &[]);
        let steps = val_list(&rows[0], "steps").iter();
        steps.map(|s| (txt(s, "state"), txt(s, "by"))).collect()
    };
    let pair = |s: &str, b: &str| (s.to_string(), b.to_string());
    assert_eq!(steps(&f)[..3], vec![pair("validated", "pilot"); 3]);
    let of = |p: &str| {
        let name = rec.phases[p.parse::<usize>().unwrap()].name.clone();
        let hit = |e: &anvil_agents::chantier::Entry| e.kind == "validated" && e.phase == name;
        rec.history.iter().position(hit).unwrap()
    };
    let (one, two) = (of("1"), of("2"));
    rec.history[one].by = "s-1".into();
    rec.history[one].actor = anvil_agents::chantier::Actor::Session;
    rec.history[two].kind = "noted".into(); // its entry is gone
    f.put("st-52", &rec);
    let got = steps(&f);
    assert_eq!(
        got[..3],
        [
            pair("validated", "pilot"),
            pair("done", "s-1"),
            pair("done", "")
        ]
    );
}

#[test]
fn a_story_without_a_state_is_listed_as_unreadable_st233() {
    let f = fx("pr-nostate");
    let repo = f.dir.join("nostate");
    let folder = |root: &Path, n: &str| {
        let d = root.join(".ctdd/stories").join(n);
        std::fs::create_dir_all(&d).unwrap();
        d
    };
    std::fs::write(folder(&repo, "ST-90").join("01_story.md"), "# x").unwrap();
    std::fs::write(folder(&repo, "ST-91").join("01_story.md"), "# x").unwrap();
    plant(&repo.join(".claude/worktrees/w"), "ST-91", DONE);
    std::fs::write(folder(&repo, "ST-92").join("notes.md"), "x").unwrap();
    plant(&repo, "ST-93", r#"{"phases":{"sheet":"done"}}"#); // no phase it can place
    let rows = list_with(&f, &[repo.to_str().unwrap()]);
    assert_eq!(names_of(&rows), ["ST-90", "ST-91", "ST-93"]);
    let got = rows.iter().map(|r| obj_flag(r, "unreadable"));
    assert_eq!(got.collect::<Vec<_>>(), [true, false, true]);
    assert_eq!(txt(&rows[0], "repo"), repo.to_str().unwrap());
}

fn obj_flag(r: &Value, k: &str) -> bool {
    matches!(r, Value::Object(o) if o.get(k) == Some(&Value::Bool(true)))
}

#[test]
fn a_validation_declared_in_a_file_opens_nothing_st233() {
    let f = fx("pr-declared");
    f.up_to("st-52", 2);
    f.hand_over("st-52", "planner");
    let all = [
        "1_sheet",
        "2_specs",
        "3_plan",
        "4_da",
        "5_skeleton",
        "6_code",
    ];
    let phases = all.map(|p| format!(r#""{p}":{{"status":"validated","by":"pilot"}}"#));
    let json = format!(r#"{{"phases":{{{}}}}}"#, phases.join(","));
    plant(&f.wt("st-52", "s-1"), "ST-52", &json);
    assert_eq!(plan_state(&f), ("plan".into(), "plan".into()));
    assert_eq!(refused(f.open("st-52", "codeur")), "phase_waiting");
}

#[test]
fn a_copy_reached_through_a_symlink_gives_no_tasks_case_18() {
    let f = fx("pr-copylink");
    f.up_to("st-52", 0);
    let secret = f.dir.join("elsewhere");
    plant(
        &secret,
        "ST-52",
        r#"{"phases":{},"tasks":{"T-7":{"status":"done"}}}"#,
    );
    let copies = f.wt("st-52", "s").parent().unwrap().to_path_buf();
    // story directory a symlink
    let a = copies.join("s-1/.ctdd/stories");
    std::fs::create_dir_all(&a).unwrap();
    std::os::unix::fs::symlink(secret.join(".ctdd/stories/ST-52"), a.join("ST-52")).unwrap();
    assert!(task_ids(&list_with(&f, &[])[0]).is_empty());
    // session directory a symlink
    std::fs::remove_dir_all(copies.join("s-1")).unwrap();
    std::os::unix::fs::symlink(&secret, copies.join("s-2")).unwrap();
    assert!(task_ids(&list_with(&f, &[])[0]).is_empty());
}

fn obj<'a>(v: &'a Value, k: &str) -> &'a Value {
    let Value::Object(o) = v else {
        panic!("object")
    };
    &o[k]
}

#[test]
fn the_kind_is_the_strongest_listed_zone_ac_52_9() {
    let std_gen = "# c\nStd = [\n  \"a.rs\",\n]\nGen = [\"b.rs\"]\n";
    assert_eq!(zone_kind(std_gen), "std");
    assert_eq!(zone_kind("Gen = [\"b.rs\"]\nFull = [\n \"x\",\n]"), "full");
    assert_eq!(zone_kind("Gen = [\n  \"b.rs\",\n]\n"), "gen");
    assert_eq!(zone_kind("Std = []\n# Full = [\"x\"]\nGen = [\n]"), "");
    assert_eq!(zone_kind("Std = [] # \"x\"\nGen = [\n]"), "");
    assert_eq!(zone_kind("Generic = [\"x\"]"), "");
    assert_eq!(zone_kind(""), "");
}

#[test]
fn kind_and_plan_reach_the_row_for_repo_and_store_stories_ac_52_9_10() {
    let f = fx("pr-kind");
    let repo = f.dir.join("repo");
    let state = r#"{"feature":"ST-90 — Synonyms","phases":{"1_story":{"status":"done"}},"plan":{"effort":"5 h","delivery":"2 PRs","watch":"T-2"}}"#;
    plant(&repo, "ST-90", state);
    let zones = repo.join(".ctdd/stories/ST-90/zones.toml");
    std::fs::write(zones, "Std = [\"a\"]\n").unwrap();
    plant(&repo, "ST-91", DONE);
    f.up_to("st-92", 0);
    let copy = f.wt("st-92", "s-1");
    plant(&copy, "ST-92", state);
    let zones = copy.join(".ctdd/stories/ST-92/zones.toml");
    std::fs::write(zones, "Full = [\"a\"]").unwrap();
    let rows = list_with(&f, &[repo.to_str().unwrap()]);
    assert_eq!(names_of(&rows), ["ST-90", "ST-91", "st-92"]);
    let kinds: Vec<_> = rows.iter().map(|r| txt(r, "kind")).collect();
    assert_eq!(kinds, ["std", "", "full"]);
    let plan = obj(&rows[0], "plan");
    let got = [
        txt(plan, "effort"),
        txt(plan, "delivery"),
        txt(plan, "watch"),
    ];
    assert_eq!(got, ["5 h", "2 PRs", "T-2"]);
    assert_eq!(txt(&rows[0], "repo"), repo.to_str().unwrap());
    assert_eq!(txt(&rows[0], "title"), "ST-90 — Synonyms");
    assert_eq!(txt(&rows[1], "title"), "");
    assert_eq!(txt(&rows[2], "title"), "ST-90 — Synonyms");
    assert_eq!(txt(obj(&rows[1], "plan"), "effort"), "");
    assert_eq!(txt(obj(&rows[2], "plan"), "watch"), "T-2");
}
