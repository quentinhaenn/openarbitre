//! ST-50 T-2 to T-5 through the real binary: what an in-process test cannot do, a proven caller by
//! the environment, the command line's catalogue and the deposit (matrix rows 7, 8, 33, 42, 63, 65,
//! 66, 73). The other rows are in `crates/cli/src/wiring/agents_orchestrator_tests.rs`.
mod support;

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
    n=$(( $(cat "$F/agents.ndjson" 2>/dev/null | wc -l) + 1 ))
    printf '{"id":"fk%s","name":"%s","kind":"background","status":"busy","state":"blocked"}\n' "$n" "$3" >> "$F/agents.ndjson"
    echo "backgrounded · fk$n · $3"
    ;;
  agents)
    printf '['; paste -sd, "$F/agents.ndjson" 2>/dev/null; printf ']\n'
    ;;
esac
"#;

struct Fx {
    c: Ctx,
    dir: PathBuf,
    bin: String,
}

fn fx(tag: &str) -> Fx {
    let c = ctx(tag);
    c.own_repo();
    let dir = c.store.parent().unwrap().join("fake");
    std::fs::create_dir_all(&dir).unwrap();
    let bin = dir.join("claude");
    write_exec(&bin, FAKE, &[]);
    Fx {
        bin: bin.display().to_string(),
        c,
        dir,
    }
}

impl Fx {
    fn vars<'a>(&'a self, extra: &[(&'a str, &'a str)]) -> Vec<(&'a str, &'a str)> {
        let mut v = vec![
            ("ANVIL_CLAUDE", self.bin.as_str()),
            ("FAKE_CLAUDE_DIR", self.dir.to_str().unwrap()),
        ];
        v.extend_from_slice(extra);
        v
    }

    fn run(&self, args: &[&str], extra: &[(&str, &str)]) -> (i32, Json) {
        self.c.with(args, &self.vars(extra))
    }

    /// `(session id, its token)` of a launched story session.
    fn launch(&self, chantier: &str) -> (String, String) {
        let repo = self.c.copy.to_str().unwrap();
        let args = [
            "agents",
            "session",
            "launch",
            "--chantier",
            chantier,
            "--repo",
            repo,
            "--role",
            "story-writer",
        ];
        let (code, d) = self.run(&args, &[]);
        assert_eq!(code, 0, "{d}");
        let id = d["session"].as_str().unwrap().to_string();
        let log = std::fs::read_to_string(self.dir.join("args.log")).unwrap();
        let token = settings_token(&log, &id);
        (id, token)
    }

    fn as_session(&self, args: &[&str], id: &str, token: &str) -> (i32, Json) {
        self.run(
            args,
            &[("ANVIL_SESSION", id), ("ANVIL_SESSION_TOKEN", token)],
        )
    }

    fn put(&self, category: &str, id: &str, fields: &[(&str, &str)]) {
        let s = SqliteStore::open(&self.c.store, &Options::default()).unwrap();
        let lcs: Vec<LocalChange> = fields
            .iter()
            .map(|(k, v)| LocalChange {
                record: RecordId {
                    module: "agents".into(),
                    category: category.into(),
                    id: id.into(),
                },
                change: Change::field(k, v.as_bytes()),
                author: Author::System,
            })
            .collect();
        ready(s.apply_local(NOW, &lcs)).expect("record");
    }

    /// A launched session that the store says orchestrates `project`.
    fn orchestrator(&self, project: &str) -> (String, String) {
        let (id, token) = self.launch(&format!("orchestra-{project}"));
        self.put(
            "session",
            &id,
            &[
                ("orchestrates", project),
                ("role", "orchestrator"),
                ("card", &stamp_of("orchestrator")),
            ],
        );
        (id, token)
    }
}

fn code_of((code, d): &(i32, Json)) -> (i32, String) {
    (
        *code,
        if *code == 0 {
            String::new()
        } else {
            failure(d).2
        },
    )
}

#[test]
fn start_and_retire_are_hidden_and_refused_on_the_command_line_rows_7_73() {
    let f = fx("pilot-only");
    for args in [
        vec![
            "agents",
            "orchestrator",
            "start",
            "--project",
            "acme",
            "--repo",
            "x",
        ],
        vec!["agents", "orchestrator", "retire", "--project", "acme"],
    ] {
        let r = f.run(&args, &[]);
        assert_eq!(code_of(&r), (1, "pilot_only".into()), "{args:?}");
    }
    let help = support::run(&mut f.c.cmd(&["agents", "orchestrator", "--help"], &f.vars(&[])));
    let text = doc(&help)["data"]["help"].as_str().unwrap().to_string();
    let listed = |w: &str| text.lines().any(|l| l.trim_start().starts_with(w));
    for shown in ["say", "list"] {
        assert!(listed(shown), "{shown} missing: {text}");
    }
    for hidden in ["start", "retire", "thread"] {
        assert!(!listed(hidden), "{hidden} listed: {text}");
    }
}

#[test]
fn a_proven_orchestrator_says_and_lists_row_33_35() {
    let f = fx("say");
    let (a, token) = f.orchestrator("acme");
    let (story, story_token) = f.launch("alpha");
    let say = |id: &str, token: &str, text: &str| {
        let args = [
            "agents",
            "orchestrator",
            "say",
            "--text",
            text,
            "--doing",
            "on it",
        ];
        f.as_session(&args, id, token)
    };
    let (code, d) = say(&a, &token, "Plan ready");
    assert_eq!(code, 0, "{d}");
    assert!(d["message"].as_str().unwrap().starts_with("m-"));
    // a story session is refused by its card (ST-192: `role_forbidden`, was `not_orchestrator`),
    // the pilot by the handler, a wrong token by its identity
    assert_eq!(
        code_of(&say(&story, &story_token, "x")),
        (1, "role_forbidden".into())
    );
    let args = ["agents", "orchestrator", "say", "--text", "x"];
    assert_eq!(code_of(&f.run(&args, &[])), (1, "not_orchestrator".into()));
    assert_eq!(
        code_of(&say(&a, "nope", "x")),
        (1, "identity_mismatch".into())
    );
    let (_, d) = f.run(&["agents", "orchestrator", "list"], &[]);
    let rows = d["orchestrators"].as_array().unwrap();
    assert_eq!(
        (rows[0]["project"].as_str(), rows[0]["doing"].as_str()),
        (Some("acme"), Some("on it"))
    );
}

#[test]
fn no_session_and_sessions_are_refused_the_thread_row_42() {
    let f = fx("thread-forbidden");
    let (a, token) = f.orchestrator("acme");
    let (story, story_token) = f.launch("alpha");
    let args = ["agents", "orchestrator", "thread", "--project", "acme"];
    for (id, t) in [(&a, &token), (&story, &story_token)] {
        assert_eq!(
            code_of(&f.as_session(&args, id, t)),
            (1, "pilot_only".into())
        );
    }
    assert_eq!(code_of(&f.run(&args, &[])), (1, "pilot_only".into()));
}

#[test]
fn the_plain_launch_refuses_the_role_and_the_reserved_name_even_to_a_proven_session_rows_8_63() {
    let f = fx("plain");
    let repo = f.c.copy.to_str().unwrap().to_string();
    let launch = |chantier: &str, role: &str| {
        vec![
            "agents".to_string(),
            "session".into(),
            "launch".into(),
            "--chantier".into(),
            chantier.into(),
            "--repo".into(),
            repo.clone(),
            "--role".into(),
            role.into(),
        ]
    };
    let run = |a: &[String], who: Option<(&str, &str)>| {
        let a: Vec<&str> = a.iter().map(String::as_str).collect();
        match who {
            Some((id, t)) => f.as_session(&a, id, t),
            None => f.run(&a, &[]),
        }
    };
    let (story, token) = f.launch("alpha");
    let (orch, orch_token) = f.orchestrator("acme");
    assert_eq!(
        code_of(&run(&launch("beta", "orchestrator"), None)),
        (1, "use_orchestrator_start".into())
    );
    // the orchestrator keeps `agents.session.launch` (ST-192 D-9); a story session has none
    for who in [None, Some((orch.as_str(), orch_token.as_str()))] {
        let r = run(&launch("orch-0724d383f4f6", "story-writer"), who);
        assert_eq!(code_of(&r), (1, "chantier_invalid".into()));
    }
    let r = run(
        &launch("orch-0724d383f4f6", "story-writer"),
        Some((story.as_str(), token.as_str())),
    );
    assert_eq!(code_of(&r), (1, "role_forbidden".into()));
    let sessions = f.c.rows("agents", "session");
    assert_eq!(
        sessions, 2,
        "only the story and the orchestrator sessions exist"
    );
}

#[test]
fn the_orchestrator_deposits_no_merge_gesture_but_other_scopes_rows_65_66() {
    let f = fx("merge");
    let (a, token) = f.orchestrator("acme");
    let (story, story_token) = f.launch("alpha");
    let deposit = |scope: &str, title: &str, who: (&str, &str)| {
        let mut flags = vec![
            "--title",
            title,
            "--object",
            "code_review:acme/app#36",
            "--scope",
            scope,
        ];
        if scope != "merge" {
            flags.extend(["--command", "make deploy"]);
        }
        let args = f.c.deposit_args("authorize", &flags);
        f.as_session(&args, who.0, who.1)
    };
    let gestures = f.c.rows("agents", "gesture");
    // the orchestrator card lists `authorize` (ST-192 D-12): the handler's refusal stays reachable
    let r = deposit("merge", "Merge PR 36 of app", (&a, &token));
    assert_eq!(code_of(&r), (1, "orchestrator_no_merge".into()));
    assert_eq!(f.c.rows("agents", "gesture"), gestures, "no gesture stored");
    // another scope, and a story session's merge
    let r = deposit("production", "Deploy app to production", (&a, &token));
    assert_eq!(r.0, 0, "{}", r.1);
    let r = deposit("merge", "Merge PR 37 of app", (&story, &story_token));
    assert_eq!(r.0, 0, "{}", r.1);
}
