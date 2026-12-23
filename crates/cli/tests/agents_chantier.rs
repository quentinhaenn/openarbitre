//! ST-39 T-6, T-8: the launch gate, the hand-over of a real session and the review through the
//! real binary, real git and a fake `claude` at the process boundary (matrix rows 1 to 4, 9, 11,
//! 12, 27, 40, 71). Pilot-only actions have no surface yet: they are tested in-process in
//! `crates/cli/src/wiring/agents_chantier_tests.rs`.
mod support;

use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

use anvil_core::{Author, Change, LocalChange, RecordId, Store, ready};
use anvil_sqlite::{Options, SqliteStore};
use serde_json::Value as Json;
use support::agents::*;
use support::*;

const FAKE: &str = r#"#!/bin/sh
F="$FAKE_CLAUDE_DIR"
case "$1" in
  --bg)
    echo "$ANVIL_SESSION $ANVIL_SESSION_TOKEN" >> "$F/env.log"
    echo "$*" >> "$F/args.log"
    if [ -f "$F/refuse" ]; then echo 'Error: nope' >&2; exit 1; fi
    n=$(( $(cat "$F/agents.ndjson" 2>/dev/null | wc -l) + 1 ))
    printf '{"id":"fk%s","name":"%s","kind":"background","status":"busy","state":"blocked"}\n' "$n" "$3" >> "$F/agents.ndjson"
    echo "backgrounded · fk$n · $3"
    ;;
  agents) printf '['; paste -sd, "$F/agents.ndjson" 2>/dev/null; printf ']\n' ;;
  stop) echo "stopped $2" ;;
esac
"#;

/// A fake `gh api`: prints `$FAKE_CLAUDE_DIR/pr.json`, or fails when `gh-fail` exists; logs the
/// `GH_TOKEN` of each call to `gh-tokens`. `gh auth token --user X` prints `tok-X` (ST-148).
const FAKE_GH: &str = r#"#!/bin/sh
F="$FAKE_CLAUDE_DIR"
if [ "$1" = auth ]; then echo "tok-$4"; exit 0; fi
echo "$GH_TOKEN" >> "$F/gh-tokens"
[ -f "$F/gh-fail" ] && { echo boom >&2; exit 1; }
cat "$F/pr.json"
"#;

fn bind_employer(store: &std::path::Path) {
    let s = SqliteStore::open(store, &Options::default()).unwrap();
    let change = LocalChange {
        record: RecordId {
            module: "prs".into(),
            category: "account".into(),
            id: "employer".into(),
        },
        change: Change::field("login", b"alice"),
        author: Author::UiUser,
    };
    ready(s.apply_local(NOW, &[change])).expect("bound");
}

struct Fx {
    c: Ctx,
    dir: PathBuf,
    bin: String,
    path: String,
}

fn fx(tag: &str) -> Fx {
    fx_with(tag, true)
}

/// `account`: the employer environment has a GitHub login bound.
fn fx_with(tag: &str, account: bool) -> Fx {
    let c = ctx(tag);
    c.own_repo();
    if account {
        bind_employer(&c.store);
    }
    let dir = c.store.parent().unwrap().join("fake");
    std::fs::create_dir_all(&dir).unwrap();
    let bin = dir.join("claude");
    std::fs::write(&bin, FAKE).unwrap();
    std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o755)).unwrap();
    let gh_dir = dir.join("bin");
    std::fs::create_dir_all(&gh_dir).unwrap();
    let gh = gh_dir.join("gh");
    std::fs::write(&gh, FAKE_GH).unwrap();
    std::fs::set_permissions(&gh, std::fs::Permissions::from_mode(0o755)).unwrap();
    let path = format!(
        "{}:{}",
        gh_dir.display(),
        std::env::var("PATH").unwrap_or_default()
    );
    Fx {
        bin: bin.display().to_string(),
        c,
        dir,
        path,
    }
}

impl Fx {
    fn vars<'a>(&'a self, extra: &[(&'a str, &'a str)]) -> Vec<(&'a str, &'a str)> {
        let dir = self.dir.to_str().unwrap();
        let mut v = vec![
            ("ANVIL_CLAUDE", self.bin.as_str()),
            ("FAKE_CLAUDE_DIR", dir),
            ("PATH", self.path.as_str()),
            // The machine's own login: no read may use it.
            ("GH_TOKEN", "ambient"),
            ("GITHUB_TOKEN", "ambient"),
        ];
        v.extend_from_slice(extra);
        v
    }

    fn run(&self, args: &[&str], extra: &[(&str, &str)]) -> (i32, Json) {
        let rev = self.rev_for(args);
        let mut a = args.to_vec();
        a.extend(rev.as_deref().into_iter().flat_map(|r| ["--rev", r]));
        self.c.with(&a, &self.vars(extra))
    }

    /// The current `rev` a pilot write needs (ST-208 RG-208-50), when `args` sends none.
    fn rev_for(&self, args: &[&str]) -> Option<String> {
        const PILOT: [&str; 5] = ["decide", "reopen", "amend", "abandon", "review"];
        let pilot =
            args.len() > 2 && args[..2] == ["agents", "chantier"] && PILOT.contains(&args[2]);
        let at = args.iter().position(|a| *a == "--chantier")?;
        if !pilot || args.contains(&"--rev") {
            return None;
        }
        let show = ["agents", "chantier", "show", "--chantier", args[at + 1]];
        let (_, d) = self.c.with(&show, &self.vars(&[]));
        Some(d["rev"].as_i64()?.to_string())
    }

    fn launch_args<'a>(&'a self, chantier: &'a str, role: &'a str) -> Vec<&'a str> {
        let repo = self.c.copy.to_str().unwrap();
        let flags = ["--chantier", chantier, "--repo", repo, "--role", role];
        [&["agents", "session", "launch"][..], &flags[..]].concat()
    }

    fn launch(&self, chantier: &str, role: &str) -> Json {
        let (code, d) = self.run(&self.launch_args(chantier, role), &[]);
        assert_eq!(code, 0, "{d}");
        d
    }

    /// The id of the refusal of a launch.
    fn refused_launch(&self, chantier: &str, role: &str) -> String {
        let (code, d) = self.run(&self.launch_args(chantier, role), &[]);
        assert_eq!(code, 1, "{d}");
        failure(&d).2
    }

    fn show(&self, chantier: &str) -> Json {
        let (code, d) = self.run(&["agents", "chantier", "show", "--chantier", chantier], &[]);
        assert_eq!(code, 0, "{d}");
        d
    }

    fn token_of(&self, session: &str) -> String {
        let log = std::fs::read_to_string(self.dir.join("args.log")).unwrap_or_default();
        settings_token(&log, session)
    }

    /// As the session `id`: `(exit code, data or error)`.
    fn as_session(&self, id: &str, args: &[&str]) -> (i32, Json) {
        let token = self.token_of(id);
        self.run(
            args,
            &[("ANVIL_SESSION", id), ("ANVIL_SESSION_TOKEN", &token)],
        )
    }

    fn chantiers(&self) -> Vec<String> {
        let (_, d) = self.run(&["agents", "chantier", "list"], &[]);
        let rows = d["chantiers"].as_array().unwrap().clone();
        rows.iter()
            .map(|r| r["chantier"].as_str().unwrap().to_string())
            .collect()
    }
}

fn session_of(d: &Json) -> String {
    d["session"].as_str().unwrap().to_string()
}

#[test]
fn the_first_launch_starts_at_the_first_phase_and_a_coder_is_refused_rows_1_2_4() {
    let f = fx("launch-gate");
    // row 4: a new work item, coder first
    assert_eq!(f.refused_launch("alpha", "codeur"), "phase_role_refused");
    assert_eq!(
        f.chantiers(),
        Vec::<String>::new(),
        "a refusal leaves no record"
    );
    // row 1
    f.launch("alpha", "story-writer");
    let shown = f.show("alpha");
    assert_eq!(shown["cycle"], "enforced");
    assert_eq!(shown["current"], "sheet");
    assert_eq!(shown["phases"].as_array().unwrap().len(), 5);
    // row 2: the story is current, a coder is still refused, with the phase and the roles
    let (code, d) = f.run(&f.launch_args("alpha", "codeur"), &[]);
    assert_eq!(code, 1);
    assert!(
        d["error"]["message"].as_str().unwrap().contains("sheet"),
        "{d}"
    );
    assert!(
        d["error"]["message"]
            .as_str()
            .unwrap()
            .contains("story-writer"),
        "{d}"
    );
}

#[test]
fn a_session_hands_its_phase_over_and_the_pilot_sees_one_decision_rows_9_11_12() {
    let f = fx("submit");
    let a = session_of(&f.launch("alpha", "story-writer"));
    let (code, d) = f.as_session(&a, &["agents", "chantier", "submit", "--chantier", "alpha"]);
    assert_eq!(code, 0, "{d}");
    assert_eq!(
        (d["phase"].as_str(), d["state"].as_str()),
        (Some("sheet"), Some("to_validate"))
    );
    let shown = f.show("alpha");
    assert!(
        shown["decision"].as_str().unwrap().starts_with("ph-"),
        "{shown}"
    );
    assert_eq!(shown["phases"][0]["round"], 1);
    // row 12: the second hand-over is refused and writes nothing
    let history = shown["history"].as_array().unwrap().len();
    let (code, d) = f.as_session(&a, &["agents", "chantier", "submit", "--chantier", "alpha"]);
    assert_eq!(
        (code, failure(&d).2.as_str()),
        (1, "phase_transition_refused")
    );
    assert_eq!(
        f.show("alpha")["history"].as_array().unwrap().len(),
        history
    );
    // row 11: the pilot (no token) is not a session of the work item
    let (code, d) = f.run(
        &["agents", "chantier", "submit", "--chantier", "alpha"],
        &[],
    );
    assert_eq!(
        (code, failure(&d).2.as_str()),
        (1, "phase_transition_refused")
    );
}

#[test]
fn a_session_of_another_work_item_cannot_hand_this_one_over() {
    let f = fx("submit-other");
    f.launch("alpha", "story-writer");
    let b = session_of(&f.launch("beta", "story-writer"));
    let (code, d) = f.as_session(&b, &["agents", "chantier", "submit", "--chantier", "alpha"]);
    assert_eq!(
        (code, failure(&d).2.as_str()),
        (1, "phase_transition_refused")
    );
    assert_eq!(f.show("alpha")["current"], "sheet");
    assert_eq!(f.show("alpha")["phases"][0]["state"], "in_progress");
}

/// `alpha` of `p` and of `q`, each with its live session; the repository of both is `q`'s now.
fn moved(tag: &str) -> (Fx, String, String) {
    let f = fx(tag);
    let old = session_of(&f.launch("alpha", "story-writer"));
    let elsewhere = f.dir.join("elsewhere");
    std::fs::create_dir_all(&elsewhere).unwrap();
    let store = SqliteStore::open(&f.c.store, &Options::default()).unwrap();
    let clock = anvil_core::SimClock::new(NOW);
    let ctx = anvil_memory::ops::Ctx::new(&clock, Author::UiUser, "declare");
    for (p, repo) in [("p", elsewhere.to_str().unwrap()), ("q", &f.c.copy())] {
        let repos = [repo.to_string()];
        let set = anvil_memory::ops::set_project(&store, &ctx, p, "employer", &repos);
        ready(set).unwrap();
    }
    accept_cards(&f.c.store, "q");
    let new = session_of(&f.launch("alpha", "story-writer"));
    (f, old, new)
}

fn show_in(f: &Fx, project: &str) -> Json {
    let args = ["--chantier", "alpha", "--project", project];
    let (code, d) = f.run(&[&["agents", "chantier", "show"][..], &args].concat(), &[]);
    assert_eq!(code, 0, "{d}");
    d
}

#[test]
fn after_its_repository_changed_project_a_session_hands_over_its_own_work_item_only() {
    let (f, old, new) = moved("moved-submit");
    let states = || ["p", "q"].map(|p| show_in(&f, p)["phases"][0]["state"].clone());
    assert_eq!(states(), ["in_progress", "in_progress"]);
    let submit = ["agents", "chantier", "submit", "--chantier", "alpha"];
    let (code, d) = f.as_session(&old, &submit);
    assert_eq!(code, 0, "{d}");
    assert_eq!(states(), ["to_validate", "in_progress"]);
    let (code, d) = f.as_session(&new, &submit);
    assert_eq!(code, 0, "{d}");
    assert_eq!(states(), ["to_validate", "to_validate"]);
    // one notice each: the second did not replace the first
    let (_, d) = f.run(&["agents", "push", "list"], &[]);
    let told = d["pushes"].as_array().unwrap().iter();
    let mut told: Vec<_> = told.map(|p| p["session"].as_str().unwrap()).collect();
    told.sort_unstable();
    let mut both = [old, new];
    both.sort_unstable();
    assert_eq!(told, both);
}

#[test]
fn after_its_repository_changed_project_a_session_gives_its_own_review_and_stops_no_namesake() {
    let (f, old, new) = moved("moved-review");
    let role = |id: &str, role: &str| {
        f.plant("session", id, "role", role);
        f.plant("session", id, "card", &stamp_of(role));
    };
    role(&old, "reviewer");
    let give = ["--chantier", "alpha", "--locator", "acme/app#1"];
    let give = [&["agents", "chantier", "review"][..], &give].concat();
    let (code, d) = f.as_session(&old, &give);
    assert_eq!(code, 0, "{d}");
    let review = ["p", "q"].map(|p| show_in(&f, p)["review"].clone());
    assert_eq!(review, ["acme/app#1", ""]);
    role(&new, "orchestrator");
    let (code, d) = f.as_session(&new, &["agents", "session", "stop", "--id", &old]);
    assert_eq!((code, failure(&d).2.as_str()), (1, "stop_not_allowed"));
}

#[test]
fn the_reviewer_gives_the_review_once_another_role_is_refused_and_the_pilot_may_change_it_row_40() {
    // ST-192 D-12: only the reviewer card lists `agents.chantier.review`
    let f = fx("review");
    let a = session_of(&f.launch("alpha", "story-writer"));
    let give = |loc: &'static str| {
        [
            "agents",
            "chantier",
            "review",
            "--chantier",
            "alpha",
            "--locator",
            loc,
        ]
    };
    let (code, d) = f.as_session(&a, &give("acme/app#1"));
    assert_eq!((code, failure(&d).2.as_str()), (1, "role_forbidden"));
    assert_eq!(f.show("alpha")["review"], "");
    f.plant("session", &a, "role", "reviewer");
    f.plant("session", &a, "card", &stamp_of("reviewer"));
    let (code, d) = f.as_session(&a, &give("acme/app#1"));
    assert_eq!(code, 0, "{d}");
    let (code, _) = f.as_session(&a, &give("acme/app#1"));
    assert_eq!(code, 0, "the same value again is not a change");
    let url = "https://github.com/acme/app/pull/1";
    let (code, _) = f.as_session(&a, &give(url));
    assert_eq!(code, 0, "its URL is the same review");
    f.plant("chantier", "alpha", "review", url);
    let (code, _) = f.as_session(&a, &give(url));
    assert_eq!(code, 0, "one stored as its URL before");
    let (code, d) = f.as_session(&a, &give("acme/app#2"));
    assert_eq!((code, failure(&d).2.as_str()), (1, "review_set"));
    assert_eq!(f.show("alpha")["review"], "acme/app#1");
    let (code, d) = f.run(&give("acme/app#2"), &[]);
    assert_eq!(code, 0, "{d}");
    assert_eq!(f.show("alpha")["review"], "acme/app#2");
}

#[test]
fn a_failed_launch_leaves_no_work_item_record_row_71() {
    let f = fx("failed");
    std::fs::write(f.dir.join("refuse"), "").unwrap();
    assert_eq!(f.refused_launch("alpha", "story-writer"), "launch_refused");
    assert_eq!(f.chantiers(), Vec::<String>::new());
    std::fs::remove_file(f.dir.join("refuse")).unwrap();
    let first = session_of(&f.launch("alpha", "story-writer"));
    assert_eq!(f.chantiers(), ["alpha"]);
    // with a session present, a later failed launch keeps the record (new attempt)
    f.plant("session", &first, "attempt", "1000");
    std::fs::write(f.dir.join("refuse"), "").unwrap();
    assert_eq!(f.refused_launch("alpha", "story-writer"), "launch_refused");
    assert_eq!(f.chantiers(), ["alpha"]);
}

#[test]
fn two_first_launches_at_once_make_one_record_and_one_history_row_27() {
    let f = fx("race");
    let args = f.launch_args("alpha", "story-writer");
    let spawn = || {
        let mut c = f.c.cmd(&args, &f.vars(&[]));
        c.stdout(std::process::Stdio::piped()).spawn().unwrap()
    };
    let (one, two) = (spawn(), spawn());
    let (a, b) = (
        one.wait_with_output().unwrap(),
        two.wait_with_output().unwrap(),
    );
    let say = |o: &std::process::Output| String::from_utf8_lossy(&o.stdout).into_owned();
    // one wins; the other finds the key taken, under the lock (RG-76-6)
    let mut codes = [a.status.code(), b.status.code()];
    codes.sort();
    assert_eq!(codes, [Some(0), Some(1)], "{} {}", say(&a), say(&b));
    assert!(say(&a).contains("launch_exists") || say(&b).contains("launch_exists"));
    assert_eq!(f.chantiers(), ["alpha"]);
    let created = f.show("alpha")["history"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|e| e["kind"] == "created")
        .count();
    assert_eq!(created, 1);
}

impl Fx {
    /// A field of a record of module `agents`, written as the pilot's side would.
    fn plant(&self, category: &str, id: &str, field: &str, value: &str) {
        let s = SqliteStore::open(&self.c.store, &Options::default()).unwrap();
        let record = RecordId {
            module: "agents".into(),
            category: category.into(),
            id: id.into(),
        };
        let change = Change::field(field, value.as_bytes());
        let lc = LocalChange {
            record,
            change,
            author: Author::System,
        };
        self.c.tick.set(self.c.tick.get() + 100);
        ready(s.apply_local(NOW + 50_000 + self.c.tick.get(), &[lc])).expect("plant");
    }

    /// Every phase of `c` validated (what the pilot's decisions lead to).
    fn validate_all(&self, c: &str) {
        let rows = ["sheet", "da", "skeleton", "code", "review"].map(|n| {
            serde_json::json!({"name": n, "roles": ["r"], "pilot": true, "state": "validated", "round": 1})
        });
        let phases = serde_json::Value::Array(rows.to_vec()).to_string();
        self.plant(
            "chantier",
            &anvil_agents::key::scoped("p", c),
            "phases",
            &phases,
        );
    }

    fn pr(&self, merged: bool, head: &str) {
        let state = if merged { "closed" } else { "open" };
        let body = format!(r#"{{"state":"{state}","merged":{merged},"head":{{"sha":"{head}"}}}}"#);
        std::fs::write(self.dir.join("pr.json"), body).unwrap();
    }
}

/// The review given and merged, one copy left: `resources` has to read the forge.
fn merged_with_a_copy(f: &Fx) {
    let a = session_of(&f.launch("alpha", "story-writer"));
    assert_eq!(f.run(&["agents", "session", "stop", "--id", &a], &[]).0, 0);
    f.validate_all("alpha");
    let give = [
        "agents",
        "chantier",
        "review",
        "--chantier",
        "alpha",
        "--locator",
        "acme/app#7",
    ];
    assert_eq!(f.run(&give, &[]).0, 0);
    f.pr(true, &"f".repeat(40));
}

const RESOURCES: [&str; 5] = ["agents", "chantier", "resources", "--chantier", "alpha"];

fn gh_tokens(f: &Fx) -> Vec<String> {
    let log = std::fs::read_to_string(f.dir.join("gh-tokens")).unwrap_or_default();
    log.lines().map(String::from).collect()
}

#[test]
fn the_review_is_read_with_the_environment_account_never_the_ambient_login() {
    // ST-148 F-1: the agents module's forge.
    let f = fx("end-token");
    merged_with_a_copy(&f);
    let (code, d) = f.run(&RESOURCES, &[]);
    assert_eq!(code, 0, "{d}");
    assert_eq!(d["resources"][0]["kind"], "copy", "{d}");
    let tokens = gh_tokens(&f);
    assert!(!tokens.is_empty());
    assert!(tokens.iter().all(|t| t == "tok-alice"), "{tokens:?}");
}

#[test]
fn without_an_account_the_forge_is_not_read() {
    let f = fx_with("end-no-account", false);
    merged_with_a_copy(&f);
    let (code, d) = f.run(&RESOURCES, &[]);
    // no account: the review does not read, so the copy is kept (as a forge outage)
    assert_eq!(code, 0, "{d}");
    let copy = &d["resources"][0];
    assert_eq!(copy["kind"], "copy", "{d}");
    assert_eq!(copy["verdict"], "kept: unreadable", "{d}");
    assert!(gh_tokens(&f).is_empty());
}

#[test]
fn every_write_of_a_work_item_waits_for_the_launch_lock_rg_1_11() {
    let f = fx("lock");
    f.launch("alpha", "story-writer");
    let data = f.c.store.parent().unwrap().to_path_buf();
    let held = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(data.join("sessions.lock"))
        .unwrap();
    held.lock().unwrap();
    let rev = f
        .rev_for(&["agents", "chantier", "review", "--chantier", "alpha"])
        .unwrap();
    let args = [
        "agents",
        "chantier",
        "review",
        "--chantier",
        "alpha",
        "--locator",
        "acme/app#7",
        "--rev",
        &rev,
    ];
    let mut child =
        f.c.cmd(&args, &f.vars(&[]))
            .stdout(std::process::Stdio::piped())
            .spawn()
            .unwrap();
    std::thread::sleep(std::time::Duration::from_millis(800));
    assert!(
        child.try_wait().unwrap().is_none(),
        "written while the lock was held"
    );
    drop(held);
    assert_eq!(child.wait().unwrap().code(), Some(0));
    assert_eq!(f.show("alpha")["review"], "acme/app#7");
}

#[test]
fn a_released_session_no_longer_counts_toward_the_cap() {
    let f = fx("released-cap");
    f.plant("settings", "pilot", "n_sessions", "1");
    let a = session_of(&f.launch("alpha", "story-writer"));
    f.plant("session", &a, "attempt", "1000"); // a hand-over later: the attempt is past
    let (code, d) = f.run(&f.launch_args("alpha", "story-writer"), &[]);
    assert_eq!((code, failure(&d).2.as_str()), (1, "session_cap_reached"));
    // the end marks the session it returns: only that mark changes
    f.plant("session", &a, "released", "1");
    let (code, d) = f.run(&f.launch_args("alpha", "story-writer"), &[]);
    assert_eq!(code, 0, "{d}");
}

#[test]
fn a_second_launch_of_the_same_phase_and_round_is_refused_after_a_restart() {
    let f = fx("key-twice");
    f.launch("alpha", "story-writer");
    // each run is a new process: the key is read from the store
    assert_eq!(f.refused_launch("alpha", "story-writer"), "launch_exists");
    assert_eq!(f.refused_launch("alpha", "planner"), "launch_exists");
    assert_eq!(f.show("alpha")["current"], "sheet");
}

/// Writes `files` in `dir` and commits them.
fn commit(dir: &std::path::Path, files: &[(&str, &str)]) {
    for (path, text) in files {
        let at = dir.join(path);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, text).unwrap();
        git(dir, &["add", path]);
    }
    let who = ["-c", "user.name=t", "-c", "user.email=t@example.com"];
    git(dir, &[&who[..], &["commit", "-q", "-m", "c"]].concat());
}

// CTDD: RG-197-27, RG-197-1, RG-197-10
#[test]
fn a_new_story_keeps_its_plan_and_its_sheet_in_the_store_whatever_the_repository_holds() {
    let f = fx("story-store");
    let stale = r#"{"title":"stale","phases":{},"tasks":{"T-99":{"status":"done"}}}"#;
    commit(
        &f.c.copy,
        &[
            (".ctdd/stories/ST-9/state.json", stale),
            (".ctdd/stories/ST-9/01_story.md", "**T-99 stale**\n"),
        ],
    );
    let s = session_of(&f.launch("st-9", "planner"));
    let row = f.c.ok(&["agents", "session", "list"])["sessions"][0].clone();
    let copy = PathBuf::from(row["copy"].as_str().expect("a copy"));
    let submit = ["agents", "chantier", "submit", "--chantier", "st-9"];

    // the sheet of the repository is not a sheet
    let (code, d) = f.as_session(&s, &submit);
    assert_eq!(code, 1, "{d}");
    assert_eq!(failure(&d).2, "precheck_failed");
    assert!(d.to_string().contains("sheet_missing"), "{d}");

    let task = ["agents", "story", "plan", "set", "--task", "T-1=first"];
    let (code, d) = f.as_session(&s, &[&task[..], &["--task", "T-2=second"]].concat());
    assert_eq!(code, 0, "{d}");
    let sheet = "**RG-9-1 x**\n**T-1 t**\n- Rules: RG-9-1\n- Files: src/x.rs\n- Reuse: y\n";
    let doc = ["agents", "story", "doc", "submit", "--kind", "sheet"];
    let (code, d) = f.as_session(&s, &[&doc[..], &["--text", sheet]].concat());
    assert_eq!((code, d["n"].as_i64()), (0, Some(1)), "{d}");

    // the red tests are committed with the sheet (I-9)
    commit(
        &copy,
        &[
            (".ctdd/stories/ST-9/zones.toml", "Std = [\"src/x.rs\"]\n"),
            (
                "tests/t.rs",
                "#[test]\nfn t() {\n    assert_eq!(1, 2);\n}\n",
            ),
        ],
    );
    let (code, d) = f.as_session(&s, &submit);
    assert_eq!((code, d["state"].as_str()), (0, Some("to_validate")), "{d}");

    let shown =
        f.c.ok(&["agents", "story", "doc", "show", "--story", "st-9"]);
    let docs = shown["docs"].as_array().unwrap();
    assert_eq!(docs.len(), 1);
    assert_eq!(
        (docs[0]["text"].as_str(), docs[0]["author"].as_str()),
        (Some(sheet), Some(s.as_str()))
    );
    let rows = f.c.ok(&["agents", "progress", "list"])["stories"].clone();
    let rows = rows.as_array().unwrap();
    assert_eq!(rows.len(), 1, "{rows:?}");
    let ids: Vec<&str> = rows[0]["tasks"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["id"].as_str().unwrap())
        .collect();
    assert_eq!(ids, ["T-1", "T-2"]);
    assert_eq!(
        (rows[0]["source"].as_str(), rows[0]["waiting"].as_str()),
        (Some("store"), Some("plan"))
    );
}

// CTDD: ST-217 "Rows PR B adds": a refusal in the store never hides a work item from the page
#[test]
fn a_stored_refusal_is_read_over_http_in_list_and_show() {
    use support::surfaces::{Env, gui};
    let f = fx("refused-http");
    let session = session_of(&f.launch("alpha", "story-writer"));
    let attempt = f.show("alpha")["attempt"].as_i64().unwrap();
    // the session no longer holds the current attempt: the refusal counts; a terminal one, which
    // the reconcile that `serve` runs at its start does not launch again
    f.plant("session", &session, "attempt", "1000");
    let key = anvil_agents::key::scoped("p", "alpha");
    for (field, value) in [
        ("id", "story_blocked"),
        ("message", "alpha is after st-8 (open)"),
        ("at", "5000"),
        ("attempt", &attempt.to_string()),
        ("tries", "3"),
        ("cause", "prerequisite_open"),
        ("after", "st-8"),
    ] {
        f.plant("chantier", &key, &format!("launch_refused_{field}"), value);
    }
    let vars = f.vars(&[]);
    let env = Env {
        store: f.c.store.clone(),
        vars: vars.iter().map(|(k, v)| (k.into(), v.into())).collect(),
    };
    let server = gui::Server::start(&env, &[]);
    let read = |path: &str| {
        let r = gui::page(server.port, "GET", path, "");
        assert_eq!(r.json()["ok"], true, "{path}: {}", r.json());
        success(&r.json())
    };
    let want = serde_json::json!({
        "id": "story_blocked", "class": "terminal", "message": "alpha is after st-8 (open)",
        "at": 5000, "attempt": attempt, "tries": 3, "cause": "prerequisite_open", "after": "st-8",
    });
    let list = read("/api/agents.chantier.list");
    assert_eq!(list["chantiers"][0]["launch_refused"], want, "{list}");
    let show = read("/api/agents.chantier.show?input=%7B%22chantier%22%3A%22alpha%22%7D");
    assert_eq!(show["launch_refused"], want, "{show}");
}

// CTDD: RG-240-1: only the pilot ends a work item, through every surface as built
#[test]
fn only_the_pilot_ends_a_work_item_on_the_command_line_mcp_and_http_rg_240_1() {
    use support::surfaces::{Env, gui, mcp};
    let f = fx("end-surfaces");
    merged_with_a_copy(&f);
    let session = f.c.ok(&["agents", "session", "list"])["sessions"][0]["id"].clone();
    let session = session.as_str().expect("a session");
    let rev = f.show("alpha")["rev"].as_i64().expect("rev");
    let vars = f.vars(&[]);
    let env = Env {
        store: f.c.store.clone(),
        vars: vars.iter().map(|(k, v)| (k.into(), v.into())).collect(),
    };
    // from here on: nothing written, the forge never called
    let writes = std::cell::Cell::new(f.c.writes());
    let forget = || {
        let _ = std::fs::remove_file(f.dir.join("gh-tokens"));
        writes.set(f.c.writes());
    };
    let untouched = |who: &str| {
        assert_eq!(f.c.writes(), writes.get(), "{who}: the store changed");
        assert_eq!(gh_tokens(&f), Vec::<String>::new(), "{who}: forge called");
    };
    let refusal = |d: &Json| d["error"]["id"].as_str().unwrap_or_default().to_string();

    forget();
    let n = rev.to_string();
    let end = [
        "agents",
        "chantier",
        "end",
        "--chantier",
        "alpha",
        "--rev",
        &n,
    ];
    let (code, d) = f.run(&end, &[]);
    assert_eq!((code, failure(&d).2.as_str()), (1, "pilot_only"), "{d}");
    untouched("command line");
    let (code, d) = f.as_session(session, &end);
    assert_eq!((code, failure(&d).2.as_str()), (1, "pilot_only"), "{d}");
    untouched("command line of a session");

    let input = serde_json::json!({"chantier": "alpha", "rev": rev});
    let mut client = mcp::Client::start(&env);
    let tools = client.tools();
    assert!(tools.iter().any(|t| t == "agents_chantier_show"));
    assert!(!tools.iter().any(|t| t == "agents_chantier_end"));
    let r = client.call("agents_chantier_end", input.clone());
    assert_eq!(refusal(&r["structuredContent"]), "pilot_only", "{r}");
    client.close();
    untouched("mcp");

    let server = gui::Server::start(&env, &[]);
    let port = server.port;
    // the reconcile `serve` runs at its start is over
    std::thread::sleep(std::time::Duration::from_secs(1));
    forget();
    let r = gui::page(port, "POST", "/api/agents.chantier.end", &input.to_string());
    assert_eq!(refusal(&r.json()), "presence_required", "{}", r.body);
    untouched("plain http");
    let body = serde_json::json!({ "input": input }).to_string();
    let r = gui::page(port, "POST", "/api/pilot/agents.chantier.end", &body);
    assert_eq!(refusal(&r.json()), "presence_required", "{}", r.body);
    untouched("pilot route without a window");
}
