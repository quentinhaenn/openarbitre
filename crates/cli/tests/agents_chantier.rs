//! ST-39 T-6, T-8: the launch gate, the hand-over of a real session and the review through the
//! real binary, real git and a fake `claude` at the process boundary (matrix rows 1 to 4, 9, 11,
//! 12, 27, 40, 71). Pilot-only actions have no surface yet: they are tested in-process in
//! `crates/cli/src/wiring/agents_chantier_tests.rs`.
mod support;

use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

use serde_json::Value as Json;
use support::agents::*;
use support::*;

const FAKE: &str = r#"#!/bin/sh
F="$FAKE_CLAUDE_DIR"
case "$1" in
  --bg)
    echo "$ARBITRE_SESSION $ARBITRE_SESSION_TOKEN" >> "$F/env.log"
    if [ -f "$F/refuse" ]; then echo 'Error: nope' >&2; exit 1; fi
    n=$(( $(cat "$F/agents.ndjson" 2>/dev/null | wc -l) + 1 ))
    printf '{"id":"fk%s","name":"%s","kind":"background","status":"busy","state":"blocked"}\n' "$n" "$3" >> "$F/agents.ndjson"
    echo "backgrounded · fk$n · $3"
    ;;
  agents) printf '['; paste -sd, "$F/agents.ndjson" 2>/dev/null; printf ']\n' ;;
  stop) echo "stopped $2" ;;
esac
"#;

struct Fx {
    c: Ctx,
    dir: PathBuf,
    bin: String,
}

fn fx(tag: &str) -> Fx {
    let c = ctx(tag);
    let dir = c.store.parent().unwrap().join("fake");
    std::fs::create_dir_all(&dir).unwrap();
    let bin = dir.join("claude");
    std::fs::write(&bin, FAKE).unwrap();
    std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o755)).unwrap();
    Fx {
        bin: bin.display().to_string(),
        c,
        dir,
    }
}

impl Fx {
    fn vars<'a>(&'a self, extra: &[(&'a str, &'a str)]) -> Vec<(&'a str, &'a str)> {
        let dir = self.dir.to_str().unwrap();
        let mut v = vec![
            ("ARBITRE_CLAUDE", self.bin.as_str()),
            ("FAKE_CLAUDE_DIR", dir),
        ];
        v.extend_from_slice(extra);
        v
    }

    fn run(&self, args: &[&str], extra: &[(&str, &str)]) -> (i32, Json) {
        self.c.with(args, &self.vars(extra))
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
        let log = std::fs::read_to_string(self.dir.join("env.log")).unwrap_or_default();
        let prefix = format!("{session} ");
        let line = log.lines().find(|l| l.starts_with(&prefix));
        line.unwrap_or_else(|| panic!("no env line for {session}: {log}"))
            .split(' ')
            .nth(1)
            .unwrap()
            .to_string()
    }

    /// As the session `id`: `(exit code, data or error)`.
    fn as_session(&self, id: &str, args: &[&str]) -> (i32, Json) {
        let token = self.token_of(id);
        self.run(
            args,
            &[("ARBITRE_SESSION", id), ("ARBITRE_SESSION_TOKEN", &token)],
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
    assert_eq!(shown["current"], "story");
    assert_eq!(shown["phases"].as_array().unwrap().len(), 6);
    // row 2: the story is current, a coder is still refused, with the phase and the roles
    let (code, d) = f.run(&f.launch_args("alpha", "codeur"), &[]);
    assert_eq!(code, 1);
    assert!(
        d["error"]["message"].as_str().unwrap().contains("story"),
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
        (Some("story"), Some("to_validate"))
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
    assert_eq!(f.show("alpha")["current"], "story");
    assert_eq!(f.show("alpha")["phases"][0]["state"], "in_progress");
}

#[test]
fn a_session_gives_the_review_once_and_the_pilot_may_change_it_row_40() {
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
    assert_eq!(code, 0, "{d}");
    let (code, _) = f.as_session(&a, &give("acme/app#1"));
    assert_eq!(code, 0, "the same value again is not a change");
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
    f.launch("alpha", "story-writer");
    assert_eq!(f.chantiers(), ["alpha"]);
    // with a session present, a later failed launch keeps the record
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
    assert_eq!(
        (a.status.code(), b.status.code()),
        (Some(0), Some(0)),
        "{} {}",
        say(&a),
        say(&b)
    );
    assert_eq!(f.chantiers(), ["alpha"]);
    let created = f.show("alpha")["history"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|e| e["kind"] == "created")
        .count();
    assert_eq!(created, 1);
}
