//! ST-52 T-1 to T-3: the state parser, the readers and the merge, and the answers the screen
//! sends (`decide`). Cases refer to `.ctdd/stories/ST-52/02_specs.md`.

use std::path::Path;

use anvil_agents::chantier::End;

use super::super::chantier::{
    DECIDE,
    tests::{Fx, accept_cards, fx, fx_builtin, refused, txt},
};
use super::*;
use crate::dispatch::{InputKind, PrepareError, prepare};
use crate::modules::story_records::{drop_task, plan, task};
use crate::store::block_on;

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

fn obj<'a>(v: &'a Value, k: &str) -> &'a Value {
    let Value::Object(o) = v else {
        panic!("object")
    };
    &o[k]
}

fn unread(v: &Value) -> bool {
    obj(v, "unreadable") == &Value::Bool(true)
}

/// The rows of `agents.progress.list`, which takes no input and answers its own schema.
fn listed(f: &Fx) -> Vec<Value> {
    let out = f.run(LIST, &[], &[]).unwrap();
    anvil_core::conforms(&descriptors()[0].output, &out).expect("conforms to its schema");
    val_list(&out, "stories").to_vec()
}

fn project(name: &str, repos: &[&str]) -> anvil_core::ProjectRef {
    anvil_core::ProjectRef {
        name: name.into(),
        repos: repos.iter().map(|r| r.to_string()).collect(),
    }
}

/// The registry is one project `p` owning `/r` (the work items) and `repos`.
fn own(f: &mut Fx, repos: &[&Path]) {
    let mut all = vec!["/r".to_string()];
    all.extend(repos.iter().map(|r| r.to_str().unwrap().to_string()));
    let all: Vec<&str> = all.iter().map(String::as_str).collect();
    f.projects = vec![project("p", &all)];
}

fn names_of(rows: &[Value]) -> Vec<String> {
    rows.iter().map(|r| txt(r, "story")).collect()
}

fn each(rows: &[Value], k: &str) -> Vec<String> {
    rows.iter().map(|r| txt(r, k)).collect()
}

fn task_ids(r: &Value) -> Vec<String> {
    each(val_list(r, "tasks"), "id")
}

fn states(r: &Value) -> Vec<String> {
    each(val_list(r, "steps"), "state")
}

fn plan_of(r: &Value) -> [String; 3] {
    ["effort", "delivery", "watch"].map(|k| txt(obj(r, "plan"), k))
}

fn plant(root: &Path, dir: &str, text: &str) {
    let d = root.join(".ctdd/stories").join(dir);
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("state.json"), text).unwrap();
}

const DONE: &str = r#"{"phases":{"1_story":{"status":"done"}}}"#;

fn with_task(id: &str) -> String {
    format!(
        r#"{{"phases":{{"1_story":{{"status":"done"}}}},"tasks":{{"{id}":{{"status":"done"}}}}}}"#
    )
}

// CTDD: RG-197-8
#[test]
fn a_store_story_waiting_for_the_sheet_case_1() {
    let f = fx_builtin("pr-wait");
    f.up_to("st-52", 0);
    let item = f.hand_over("st-52", "planner");
    let rows = listed(&f);
    assert_eq!(rows.len(), 1);
    let r = &rows[0];
    let got = ["story", "source", "current", "waiting", "decision", "repo"].map(|k| txt(r, k));
    assert_eq!(
        got,
        ["st-52", "store", "sheet", "plan", item.as_str(), "/r"]
    );
    assert_eq!(
        states(r),
        ["to_validate", "closed", "closed", "closed", "closed"]
    );
}

// CTDD: RG-197-8
#[test]
fn a_store_story_takes_its_title_from_the_latest_sheet() {
    let f = fx("pr-title");
    f.up_to("st-52", 0);
    assert_eq!(txt(&listed(&f)[0], "title"), "");
    for (kind, n, text) in [
        ("sheet", "2", "# ST-52: Old title"),
        ("sheet", "10", "Draft.\n\n# ST-52: New title \n\n## Need\n"),
        ("da", "11", "# Objections"),
    ] {
        doc(&f, "p", "st-52", kind, n, text);
    }
    assert_eq!(txt(&listed(&f)[0], "title"), "ST-52: New title");
}

/// Revision `n` of the `kind` document of `story` in project `p`.
fn doc(f: &Fx, p: &str, story: &str, kind: &str, n: &str, text: &str) {
    let key = anvil_agents::key::scoped(p, &format!("{story}.{kind}.{n}"));
    for (k, v) in [
        ("project", p),
        ("story", story),
        ("kind", kind),
        ("n", n),
        ("text", text),
    ] {
        f.put_field("story_doc", &key, k, v);
    }
}

/// Projects `a` and `b`, each with a work item `st-52`, and the session `s-a` of `a`.
fn two_st52(tag: &str) -> Fx {
    let mut f = fx(tag);
    accept_cards(&f.store, &["a", "b"]);
    let (ra, rb) = (f.dir.join("ra"), f.dir.join("rb"));
    let (ra, rb) = (ra.to_str().unwrap(), rb.to_str().unwrap());
    f.projects = vec![project("a", &[ra]), project("b", &[rb])];
    for repo in [ra, rb] {
        let ctx = f.ctx(None);
        let gate = f
            .agents
            .launch_gate(&ctx, "st-52", repo, "story-writer", None);
        let w = block_on(gate).expect("ready").unwrap().writes;
        block_on(ctx.store.apply(&w)).unwrap().unwrap();
    }
    f.put_field("session", "s-a", "chantier", "st-52");
    f.put_field("session", "s-a", "repo", ra);
    super::super::work::tests::prove(&f, "s-a");
    f
}

/// The titles the session `s-a` receives.
fn titles_of_a(f: &Fx) -> Vec<String> {
    let out = f.run_as(Some("s-a"), LIST, object([])).unwrap();
    each(val_list(&out, "stories"), "title")
}

// CTDD: RG-197-8
#[test]
fn two_projects_with_the_same_story_show_each_its_own_sheet_title() {
    let f = two_st52("pr-titles");
    doc(&f, "a", "st-52", "sheet", "1", "# ST-52: Alpha");
    doc(&f, "b", "st-52", "sheet", "2", "# ST-52: Beta");
    assert_eq!(each(&listed(&f), "title"), ["ST-52: Alpha", "ST-52: Beta"]);
    assert_eq!(titles_of_a(&f), ["ST-52: Alpha"]);
}

// CTDD: RG-197-8
#[test]
fn a_session_never_receives_the_title_of_another_project_s_sheet() {
    let f = two_st52("pr-titles-foreign");
    doc(&f, "b", "st-52", "sheet", "1", "# ST-52: Beta");
    doc(&f, "b", "st-60", "sheet", "1", "# ST-60: Beta only");
    assert_eq!(titles_of_a(&f), [""]);
}

// CTDD: RG-197-8
#[test]
fn a_hash_line_in_a_code_block_is_not_a_title() {
    let f = fx("pr-title-fence");
    f.up_to("st-52", 0);
    let fenced = "Run it:\n\n```sh\n# build first\nmake\n```\n";
    doc(&f, "p", "st-52", "sheet", "1", fenced);
    assert_eq!(txt(&listed(&f)[0], "title"), "");
    let after = format!("{fenced}\n# ST-52: Real title\n");
    doc(&f, "p", "st-52", "sheet", "2", &after);
    assert_eq!(txt(&listed(&f)[0], "title"), "ST-52: Real title");
}

// CTDD: RG-197-8
#[test]
fn a_latest_sheet_without_a_heading_gives_no_title_whatever_an_older_one_had() {
    let f = fx("pr-title-gone");
    f.up_to("st-52", 0);
    doc(&f, "p", "st-52", "sheet", "1", "# ST-52: Old title");
    doc(
        &f,
        "p",
        "st-52",
        "sheet",
        "2",
        "## Need\n\nNo heading of its own.",
    );
    assert_eq!(txt(&listed(&f)[0], "title"), "");
}

// CTDD: RG-197-8
#[test]
fn a_store_step_named_plan_does_not_wait_any_more() {
    let f = fx("pr-oldplan");
    f.up_to("st-52", 2);
    f.hand_over("st-52", "planner");
    let r = &listed(&f)[0];
    assert_eq!(
        (txt(r, "current"), txt(r, "waiting")),
        ("plan".into(), String::new())
    );
}

// CTDD: RG-197-30
#[test]
fn a_hand_run_story_still_waits_on_its_plan_step() {
    let mut f = fx("pr-handplan");
    let repo = f.dir.join("repo");
    plant(
        &repo,
        "ST-4",
        r#"{"phases":{"4_plan":{"status":"to_validate"}}}"#,
    );
    own(&mut f, &[&repo]);
    assert_eq!(txt(&listed(&f)[0], "waiting"), "plan");
}

// CTDD: RG-197-30
#[test]
fn the_store_wins_and_unreadable_files_hide_nothing_cases_4_5() {
    let mut f = fx("pr-merge");
    f.up_to("st-39", 1);
    let repo = f.dir.join("repo");
    plant(&repo, "ST-39", DONE);
    plant(&repo, "ST-40", DONE);
    plant(&repo, "ST-41", "not json");
    own(&mut f, &[&repo]);
    let rows = listed(&f);
    assert_eq!(names_of(&rows), ["st-39", "ST-40", "ST-41"]);
    assert_eq!(each(&rows, "source"), ["store", "repo", "repo"]);
    // a hand-run row carries its repository, an unreadable one too
    let path = repo.to_str().unwrap();
    assert_eq!(each(&rows, "repo"), ["/r", path, path]);
    assert!(unread(&rows[2]));
    assert!(val_list(&rows[2], "steps").is_empty());
    assert!(!unread(&rows[1]));
}

/// A session copy of `item` with a stale sheet, another task list and a `Full` zones file.
fn stale_copy(f: &Fx, item: &str, dir: &str) {
    let root = f.wt(item, "s-1");
    plant(
        &root,
        dir,
        r#"{"feature":"ST-52 — stale","phases":{"1_story":{"status":"done"}},"tasks":{"T-9":{"status":"done"}},"plan":{"effort":"9 h","delivery":"old","watch":"old"}}"#,
    );
    let d = root.join(".ctdd/stories").join(dir);
    std::fs::write(d.join("zones.toml"), "Full = [\"a\"]\n").unwrap();
    std::fs::write(d.join("01_story.md"), "# Stale\n\n- T-8 stale\n").unwrap();
}

// CTDD: RG-197-8, RG-197-27 (I-16)
#[test]
fn a_store_row_shows_the_stores_tasks_and_reads_no_file_of_a_copy() {
    let f = fx("pr-tasks");
    f.up_to("st-52", 0);
    f.up_to("epic-x", 0);
    stale_copy(&f, "st-52", "ST-52");
    stale_copy(&f, "epic-x", "epic-x");
    // 2026-12-07T10:00:00Z and T11, T13 in ms
    let done = [
        ("status", "done"),
        ("note", "wired"),
        ("at", "1796641200000"),
        ("started", "1796637600000"),
        ("pr", "2"),
    ];
    task(&f.store, "p", "st-52", "T-1", 0, &done);
    let blocked = [("status", "blocked"), ("at", "1796648400000")];
    task(&f.store, "p", "st-52", "T-2", 1, &blocked);
    let meta = [
        ("effort", "5 h"),
        ("delivery", "2 PRs"),
        ("watch", "T-2"),
        ("zone", "std"),
    ];
    plan(&f.store, "p", "st-52", &meta);
    let rows = listed(&f);
    assert_eq!(names_of(&rows), ["epic-x", "st-52"]);
    let r = &rows[1];
    let got: Vec<(String, String, String, String, String, Value)> = val_list(r, "tasks")
        .iter()
        .map(|t| {
            let [id, status, note, at, started] =
                ["id", "status", "note", "at", "started"].map(|k| txt(t, k));
            (id, status, note, at, started, obj(t, "pr").clone())
        })
        .collect();
    let want = |id: &str, status: &str, note: &str, at: &str, started: &str, pr| {
        let [a, b, c, d, e] = [id, status, note, at, started].map(String::from);
        (a, b, c, d, e, Value::Int(pr))
    };
    assert_eq!(
        got,
        [
            want(
                "T-1",
                "done",
                "wired",
                "2026-12-07T11:00:00Z",
                "2026-12-07T10:00:00Z",
                2
            ),
            want("T-2", "blocked", "", "2026-12-07T13:00:00Z", "", 0),
        ]
    );
    assert_eq!(plan_of(r), ["5 h", "2 PRs", "T-2"]);
    assert_eq!((txt(r, "kind"), txt(r, "title")), ("std".into(), "".into()));
    // the story with no record shows nothing of its copy
    let bare = &rows[0];
    assert_eq!(task_ids(bare), Vec::<String>::new());
    assert_eq!(plan_of(bare), ["", "", ""]);
    assert_eq!(txt(bare, "kind"), "");
}

// CTDD: RG-197-1, RG-197-8
#[test]
fn store_tasks_follow_order_and_a_dropped_one_is_gone() {
    let f = fx("pr-order");
    f.up_to("st-5", 0);
    f.up_to("st-52", 0);
    task(&f.store, "p", "st-52", "T-1", 2, &[]);
    task(&f.store, "p", "st-52", "T-2", 1, &[]);
    task(&f.store, "p", "st-52", "T-10", 0, &[]);
    task(&f.store, "p", "st-52", "T-3", 3, &[]);
    task(&f.store, "p", "st-5", "T-7", 0, &[]);
    drop_task(&f.store, "p", "st-52", "T-3");
    let rows = listed(&f);
    assert_eq!(names_of(&rows), ["st-5", "st-52"]);
    assert_eq!(task_ids(&rows[0]), ["T-7"]);
    assert_eq!(task_ids(&rows[1]), ["T-10", "T-2", "T-1"]);
}

// CTDD: RG-197-23
#[test]
fn a_plan_with_no_zone_yet_has_no_kind() {
    let f = fx("pr-nozone");
    f.up_to("st-52", 0);
    plan(&f.store, "p", "st-52", &[("effort", "1 h")]);
    let r = &listed(&f)[0];
    assert_eq!(txt(r, "kind"), "");
    assert_eq!(plan_of(r), ["1 h", "", ""]);
}

// CTDD: RG-197-8
#[test]
fn an_undecodable_task_record_makes_its_story_unreadable_only() {
    let f = fx("pr-badrec");
    for c in ["st-1", "st-2", "st-3"] {
        f.up_to(c, 0);
    }
    task(&f.store, "p", "st-1", "T-1", 0, &[("status", "weird")]);
    task(&f.store, "p", "st-2", "T-1", 0, &[("at", "noon")]);
    task(&f.store, "p", "st-3", "T-1", 0, &[]);
    let rows = listed(&f);
    assert_eq!(names_of(&rows), ["st-1", "st-2", "st-3"]);
    let bad: Vec<bool> = rows.iter().map(unread).collect();
    assert_eq!(bad, [true, true, false]);
    assert_eq!(task_ids(&rows[2]), ["T-1"]);
}

// CTDD: RG-197-8
#[test]
fn two_projects_with_the_same_story_name_never_mix() {
    let mut f = fx("pr-twoproj");
    accept_cards(&f.store, &["a", "b"]);
    let (ra, rb) = (f.dir.join("ra"), f.dir.join("rb"));
    let (ra, rb) = (ra.to_str().unwrap(), rb.to_str().unwrap());
    f.projects = vec![project("a", &[ra]), project("b", &[rb])];
    for repo in [ra, rb] {
        let ctx = f.ctx(None);
        let gate = f
            .agents
            .launch_gate(&ctx, "st-1", repo, "story-writer", None);
        let w = block_on(gate).expect("ready").unwrap().writes;
        block_on(ctx.store.apply(&w)).unwrap().unwrap();
    }
    for (p, id, zone) in [("a", "T-1", "full"), ("b", "T-2", "gen")] {
        task(&f.store, p, "st-1", id, 0, &[]);
        plan(&f.store, p, "st-1", &[("effort", p), ("zone", zone)]);
    }
    let rows = listed(&f);
    assert_eq!(each(&rows, "repo"), [ra, rb]);
    assert_eq!(each(&rows, "kind"), ["full", "gen"]);
    assert_eq!(
        rows.iter().map(task_ids).collect::<Vec<_>>(),
        [["T-1"], ["T-2"]]
    );
    assert_eq!(
        rows.iter()
            .map(|r| plan_of(r)[0].clone())
            .collect::<Vec<_>>(),
        ["a", "b"]
    );
}

// CTDD: RG-197-30
#[test]
fn the_pilot_reads_the_hand_run_stories_of_every_project() {
    let mut f = fx("pr-all");
    let (ra, rb) = (f.dir.join("ra"), f.dir.join("rb"));
    plant(&ra, "ST-A", DONE);
    plant(&rb, "ST-B", DONE);
    let (a, b) = (ra.to_str().unwrap(), rb.to_str().unwrap());
    f.projects = vec![project("a", &[a]), project("b", &[b]), project("c", &[])];
    let rows = listed(&f);
    assert_eq!(names_of(&rows), ["ST-A", "ST-B"]);
    assert_eq!(each(&rows, "repo"), [a, b]);
    assert_eq!(each(&rows, "source"), ["repo", "repo"]);
}

// CTDD: RG-197-30
#[test]
fn the_repositories_follow_the_scope_of_the_caller() {
    let reg = [
        project("a", &["/a1", "owner/name", "/shared"]),
        project("b", &["/b1", "/shared"]),
        project("c", &[]),
    ];
    let of = |who| hand_run_repos(&reg, who);
    let paths = |p: &[&str]| p.iter().map(std::path::PathBuf::from).collect::<Vec<_>>();
    // every project for the pilot, each repository once, absolute paths only
    assert_eq!(of(scope::Scope::Pilot), paths(&["/a1", "/shared", "/b1"]));
    assert_eq!(of(scope::Scope::Session("b")), paths(&["/b1", "/shared"]));
    assert_eq!(of(scope::Scope::Session("c")), paths(&[]));
    // a session whose repository is in no project reads none
    assert_eq!(of(scope::Scope::Session("")), paths(&[]));
}

// CTDD: RG-197-30
#[test]
fn a_project_with_no_repository_gives_no_row_and_no_error() {
    let mut f = fx("pr-norepo");
    let repo = f.dir.join("repo");
    plant(&repo, "ST-1", DONE);
    let r = repo.to_str().unwrap();
    f.projects = vec![project("c", &[])];
    assert_eq!(names_of(&listed(&f)), Vec::<String>::new());
    f.projects.push(project("d", &[r]));
    assert_eq!(names_of(&listed(&f)), ["ST-1"]);
}

// CTDD: RG-197-30
#[test]
fn a_repository_of_two_projects_is_read_once() {
    let mut f = fx("pr-shared");
    let repo = f.dir.join("repo");
    plant(&repo, "ST-1", DONE);
    let r = repo.to_str().unwrap();
    f.projects = vec![project("a", &[r]), project("b", &[r])];
    assert_eq!(names_of(&listed(&f)), ["ST-1"]);
}

/// The repositories of the answer that were not read, with the reason.
fn unread_of(f: &Fx) -> Vec<(String, String)> {
    let out = f.run(LIST, &[], &[]).unwrap();
    anvil_core::conforms(&descriptors()[0].output, &out).expect("conforms to its schema");
    let all = val_list(&out, "unread").iter();
    all.map(|r| (txt(r, "repo"), txt(r, "reason"))).collect()
}

// CTDD: RG-197-30 (amended 2026-12-22: no cap)
#[test]
fn every_repository_of_the_registry_is_read() {
    let mut f = fx("pr-21");
    let repos: Vec<String> = (0..21)
        .map(|i| {
            let repo = f.dir.join(format!("r{i:02}"));
            plant(&repo, &format!("S-{i:02}"), DONE);
            repo.to_str().unwrap().to_string()
        })
        .collect();
    let repos: Vec<&str> = repos.iter().map(String::as_str).collect();
    f.projects = vec![project("p", &repos)];
    let rows = listed(&f);
    assert_eq!(rows.len(), 21);
    assert_eq!(txt(&rows[20], "story"), "S-20");
    assert_eq!(unread_of(&f), []);
}

// CTDD: RG-197-30 (amended 2026-12-22: a hole is named)
#[test]
fn a_repository_that_cannot_be_read_is_named_with_its_reason() {
    use std::os::unix::fs::{PermissionsExt, symlink};
    let mut f = fx("pr-unread");
    let at = |n: &str| f.dir.join(n);
    let all = [
        "good", "empty", "gone", "file", "shut", "closed", "link", "odd",
    ]
    .map(at);
    let [good, empty, gone, file, shut, closed, link, odd] = &all;
    plant(good, "ST-1", DONE);
    std::fs::create_dir_all(empty).unwrap(); // no story: read, not named
    std::fs::write(file, "x").unwrap();
    for repo in [shut, closed] {
        plant(repo, "ST-2", DONE);
    }
    plant(&link.join(".claude/worktrees/w"), "ST-3", DONE);
    symlink(good.join(".ctdd"), link.join(".ctdd")).unwrap();
    std::fs::create_dir_all(odd.join(".ctdd")).unwrap();
    std::fs::write(odd.join(".ctdd/stories"), "x").unwrap();
    let mode = |p: &Path, m| std::fs::set_permissions(p, PermissionsExt::from_mode(m)).unwrap();
    let stories = closed.join(".ctdd/stories");
    mode(shut, 0);
    mode(&stories, 0);
    let paths = all.each_ref().map(|p| p.to_str().unwrap());
    f.projects = vec![project("p", &paths)];
    let (rows, got) = (listed(&f), unread_of(&f));
    mode(shut, 0o755);
    mode(&stories, 0o755);
    assert_eq!(names_of(&rows), ["ST-1", "ST-3"]); // a worktree is still read
    let want = [
        (gone, "the folder does not exist"),
        (file, "it is not a folder"),
        (shut, "the folder cannot be listed: permission denied"),
        (closed, ".ctdd/stories cannot be listed: permission denied"),
        (link, ".ctdd is a link, never followed"),
        (odd, ".ctdd/stories is not a folder"),
    ];
    assert_eq!(
        got,
        want.map(|(p, why)| (p.to_str().unwrap().to_string(), why.to_string()))
    );
}

// CTDD: RG-197-30 (amended 2026-12-22)
#[test]
fn a_session_is_not_told_of_the_repositories_of_another_project() {
    let reg = [
        project("p", &["/nonexistent/mine"]),
        project("q", &["/nonexistent/theirs"]),
    ];
    let named = |who| {
        let Value::List(all) = super::unread(&hand_run_repos(&reg, who)) else {
            panic!("a list")
        };
        each(&all, "repo")
    };
    let all = ["/nonexistent/mine", "/nonexistent/theirs"];
    assert_eq!(named(scope::Scope::Pilot), all);
    assert_eq!(named(scope::Scope::Session("p")), ["/nonexistent/mine"]);
}

#[test]
fn no_record_gives_no_store_row_and_a_missing_repo_no_rows_cases_14_15() {
    let mut f = fx("pr-none");
    std::fs::create_dir_all(f.dir.join("worktrees/old/s-1")).unwrap();
    own(&mut f, &[Path::new("/nonexistent/anvil-st52")]);
    assert!(listed(&f).is_empty());
    let repo = f.dir.join("repo");
    plant(&repo, "ST-1", DONE);
    own(&mut f, &[&repo]);
    assert_eq!(names_of(&listed(&f)), ["ST-1"]);
}

// CTDD: RG-197-30
#[test]
fn the_list_takes_no_repo_input() {
    let input = object([("repo", Value::List(vec![Value::Str("/r".into())]))]);
    let got = prepare(
        &crate::modules::all(),
        &anvil_core::Principal::Pilot,
        LIST,
        input,
    );
    let Err(PrepareError::Input { kind, field, .. }) = got else {
        panic!("repo is accepted")
    };
    assert_eq!((kind, field.as_str()), (InputKind::UnknownKey, "repo"));
}

#[test]
fn symlinks_are_never_followed_case_18() {
    let mut f = fx("pr-link");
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
    own(&mut f, &[&repo]);
    let rows = listed(&f);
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
    own(&mut f, &[&via]);
    assert!(listed(&f).is_empty());
}

#[test]
fn size_and_count_are_capped_case_20() {
    let mut f = fx("pr-cap");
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
    own(&mut f, &[&repo]);
    let rows = listed(&f);
    assert_eq!(names_of(&rows), ["BIG", "EDGE"]);
    assert!(unread(&rows[0]));
    assert!(!unread(&rows[1]));
    let many = f.dir.join("many");
    for i in 0..205 {
        plant(&many, &format!("S-{i:03}"), DONE);
    }
    own(&mut f, &[&many]);
    let rows = listed(&f);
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
    let rows = listed(&f);
    assert_eq!(names_of(&rows), ["broken", "gone"]);
    assert!(unread(&rows[0]));
    assert_eq!(txt(&rows[1], "end"), "abandoned");
    assert_eq!(txt(&rows[1], "decision"), "");
}

// ---- the answers of the screen (existing `decide`) ----

fn plan_state(f: &super::super::chantier::tests::Fx) -> (String, String) {
    let rows = listed(f);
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
    let steps = val_list(&listed(&f)[0], "steps").to_vec();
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
    let steps = val_list(&listed(&f)[0], "steps").to_vec();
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

#[test]
fn the_latest_file_wins_between_checkout_and_worktrees_a7() {
    let mut f = fx("pr-wt");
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
    own(&mut f, &[&repo]);
    let rows = listed(&f);
    assert_eq!(names_of(&rows), ["ST-70", "ST-71", "ST-72"]);
    let tasks: Vec<_> = rows.iter().map(task_ids).collect();
    assert_eq!(tasks, [["T-2"], ["T-3"], ["T-7"]]);
    // a story found in a worktree belongs to the repository, not to the worktree
    let path = repo.to_str().unwrap();
    assert_eq!(each(&rows, "repo"), [path, path, path]);
}

#[test]
fn a_symlinked_worktree_file_or_root_is_refused_a7() {
    let mut f = fx("pr-wt-link");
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
    own(&mut f, &[&repo]);
    let rows = listed(&f);
    assert_eq!(names_of(&rows), ["ST-80"]);
    assert_eq!(task_ids(&rows[0]), ["T-1"]);
}

#[test]
fn a_full_checkout_never_hides_the_stories_of_its_worktrees_st233() {
    let mut f = fx("pr-wt-full");
    let repo = f.dir.join("repo");
    for i in 0..205 {
        plant(&repo, &format!("S-{i:03}"), DONE);
        stamp(&repo, &format!("S-{i:03}"), 10);
    }
    let wt = repo.join(".claude/worktrees/w1");
    plant(&wt, "Z-extra", DONE);
    plant(&wt, "S-000", &with_task("T-NEW"));
    stamp(&wt, "S-000", 20);
    own(&mut f, &[&repo]);
    let rows = listed(&f);
    assert_eq!(rows.len(), 206);
    assert_eq!(txt(&rows[205], "story"), "Z-extra");
    assert_eq!(task_ids(&rows[0]), ["T-NEW"]);
}

#[test]
fn a_file_story_names_its_repository_even_from_a_worktree_st233() {
    let mut f = fx("pr-repo");
    let (one, two) = (f.dir.join("one"), f.dir.join("two"));
    let (a, b) = (one.to_str().unwrap(), two.to_str().unwrap());
    plant(&one, "ST-90", DONE);
    plant(&one.join(".claude/worktrees/w1"), "ST-91", DONE);
    plant(&one, "ST-92", "not json");
    plant(&two, "ST-93", DONE);
    own(&mut f, &[&one, &two]);
    let rows = listed(&f);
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
    let mut f = fx("pr-fresh");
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
    own(&mut f, &[&repo]);
    let read = || {
        let rows = listed(&f);
        rows.iter().flat_map(task_ids).collect::<Vec<_>>()
    };
    assert_eq!(read(), ["T-EDITED", "T-MAIN", "T-MAIN", "T-ONLY"]);
    stamp(&new, "ST-1", 1_000 + 301);
    assert_eq!(read()[0], "T-UNTOUCHED"); // one second more: edited there
}

#[test]
fn an_unreadable_copy_loses_to_a_readable_one_whatever_the_dates_st233() {
    let mut f = fx("pr-bad-copy");
    let repo = f.dir.join("repo");
    let wt = repo.join(".claude/worktrees/w1");
    plant(&repo, "ST-1", &with_task("T-1"));
    stamp(&repo, "ST-1", 10);
    plant(&wt, "ST-1", "not json");
    stamp(&wt, "ST-1", 20);
    own(&mut f, &[&repo]);
    let rows = listed(&f);
    assert_eq!((rows.len(), task_ids(&rows[0])), (1, vec!["T-1".into()]));
}

#[test]
fn a_thousand_stories_and_more_are_all_listed_st233() {
    let mut f = fx("pr-many");
    let repo = f.dir.join("repo");
    for i in 0..1003 {
        plant(&repo, &format!("S-{i:04}"), DONE);
    }
    for i in 0..203 {
        let root = repo.join(format!(".claude/worktrees/w-{i:03}"));
        plant(&root, &format!("W-{i:03}"), DONE);
    }
    let names = {
        own(&mut f, &[&repo]);
        names_of(&listed(&f))
    };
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
    let mut f = fx("pr-merged");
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
    own(&mut f, &[&repo]);
    let read = || task_ids(&listed(&f)[0]);
    assert_eq!(read(), ["T-EDITED"]);
    plant(&merged, "ST-1", &with_task("T-NEWS"));
    stamp(&merged, "ST-1", 9_000);
    assert_eq!(read(), ["T-NEWS"]); // the same size, other words: an edit
}

#[test]
fn on_a_tie_the_checkout_wins_st233() {
    let mut f = fx("pr-tie");
    let repo = f.dir.join("repo");
    let wt = repo.join(".claude/worktrees/w");
    plant(&wt, "ST-1", &with_task("T-WORKTREE"));
    plant(&repo, "ST-1", &with_task("T-MAIN"));
    stamp(&wt, "ST-1", 5_000);
    stamp(&repo, "ST-1", 5_000);
    made_at(&wt, 0);
    own(&mut f, &[&repo]);
    let rows = listed(&f);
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
        let rows = listed(f);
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
    let mut f = fx("pr-nostate");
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
    own(&mut f, &[&repo]);
    let rows = listed(&f);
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
    assert_eq!(plan_state(&f).0, "plan");
    assert_eq!(states(&listed(&f)[0])[2], "to_validate");
    assert_eq!(refused(f.open("st-52", "codeur")), "phase_waiting");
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

// CTDD: RG-197-23, RG-197-30
#[test]
fn kind_and_plan_reach_the_row_for_hand_run_and_store_stories_ac_52_9_10() {
    let mut f = fx("pr-kind");
    let repo = f.dir.join("repo");
    let state = r#"{"feature":"ST-90 — Synonyms","phases":{"1_story":{"status":"done"}},"plan":{"effort":"5 h","delivery":"2 PRs","watch":"T-2"}}"#;
    plant(&repo, "ST-90", state);
    let zones = repo.join(".ctdd/stories/ST-90/zones.toml");
    std::fs::write(zones, "Std = [\"a\"]\n").unwrap();
    plant(&repo, "ST-91", DONE);
    f.up_to("st-92", 0);
    let meta = [("watch", "the lock"), ("zone", "full")];
    plan(&f.store, "p", "st-92", &meta);
    own(&mut f, &[&repo]);
    let rows = listed(&f);
    assert_eq!(names_of(&rows), ["ST-90", "ST-91", "st-92"]);
    assert_eq!(each(&rows, "kind"), ["std", "", "full"]);
    assert_eq!(plan_of(&rows[0]), ["5 h", "2 PRs", "T-2"]);
    assert_eq!(each(&rows, "title"), ["ST-90 — Synonyms", "", ""]);
    assert_eq!(plan_of(&rows[1]), ["", "", ""]);
    assert_eq!(plan_of(&rows[2]), ["", "", "the lock"]);
    assert_eq!(txt(&rows[0], "repo"), repo.to_str().unwrap());
}
