//! Real-git context of the agents acceptance tests (ST-33, ST-44): a temporary store and a
//! temporary repository with one commit.
#![allow(dead_code)]

use std::path::PathBuf;
use std::process::Command;

use anvil_core::{
    Actor, Author, Change, ItemOp, LocalChange, RecordId, SimClock, Store, StoredStatus,
    apply_items, ready,
};
use anvil_sqlite::{Options, SqliteStore};
use serde_json::Value as Json;

use super::*;

pub const NOW: u64 = 1_768_485_900_000;

pub struct Ctx {
    pub store: PathBuf,
    pub copy: PathBuf,
    pub tick: std::cell::Cell<u64>,
}

pub fn git(dir: &std::path::Path, args: &[&str]) {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_SYSTEM", "/dev/null")
        .output()
        .expect("git");
    assert!(out.status.success(), "{args:?}: {out:?}");
}

/// The live closure of the hand-run tests: `(exit code, data or error document)` of one call.
pub type Live<'a> = &'a dyn Fn(&[&str]) -> (i32, Json);

/// `run` without the hang limit: a real launch takes as long as the tool does.
pub fn run_untimed(c: &mut Command) -> Run {
    let out = c.output().unwrap();
    Run {
        code: out.status.code().unwrap_or(-1),
        stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
    }
}

/// The pilot's declaration of a role's model and effort, written directly (ST-38b).
pub fn declare(store: &std::path::Path, role: &str, model: &str, effort: &str) {
    let s = SqliteStore::open(store, &Options::default()).unwrap();
    let lcs: Vec<LocalChange> = [("model", model), ("effort", effort), ("set_at", "1")]
        .iter()
        .map(|(k, v)| LocalChange {
            record: RecordId {
                module: "agents".into(),
                category: "role".into(),
                id: role.into(),
            },
            change: Change::field(k, v.as_bytes()),
            author: Author::System,
        })
        .collect();
    ready(s.apply_local(1, &lcs)).expect("role");
}

/// The pilot's acceptance of a card for `project`, as `agents.card.accept` records it
/// (ST-192 RG-192-9): the fields of `agents/card/<scoped(project, role)>`.
/// The card stamp a session of `role` carries when launched with the current card.
pub fn stamp_of(role: &str) -> String {
    anvil_agents::card::card_of(role, "p")
        .map(anvil_agents::card::digest)
        .unwrap_or_default()
}

pub fn plant_card(store: &std::path::Path, project: &str, role: &str, digest: &str) {
    use anvil_agents::key::scoped;
    let s = SqliteStore::open(store, &Options::default()).unwrap();
    let record = RecordId {
        module: "agents".into(),
        category: "card".into(),
        id: scoped(project, role),
    };
    let fields = [
        ("project", project),
        ("role", role),
        ("digest", digest),
        ("at", "1"),
    ];
    let lcs: Vec<LocalChange> = fields
        .iter()
        .map(|(k, v)| LocalChange {
            record: record.clone(),
            change: Change::field(k, v.as_bytes()),
            author: Author::System,
        })
        .collect();
    ready(s.apply_local(NOW, &lcs)).expect("plant card");
}

/// Every card accepted for `project` (the current digests).
pub fn accept_cards(store: &std::path::Path, project: &str) {
    for c in &anvil_agents::card::CARDS {
        plant_card(store, project, c.role, &anvil_agents::card::digest(c));
    }
}

/// The latest text of `field` of the record `agents/<category>/<id>`, `None` when never written.
pub fn field_of(store: &std::path::Path, category: &str, id: &str, field: &str) -> Option<String> {
    snapshot(store).0.iter().rev().find_map(|(_, w)| {
        let same =
            w.record.module == "agents" && w.record.category == category && w.record.id == id;
        match (&w.change, same) {
            (Change::Field { name, value }, true) if name.0 == field => {
                Some(String::from_utf8_lossy(&value.0).into_owned())
            }
            _ => None,
        }
    })
}

/// `ctx` with no card accepted: for the tests of the gate itself.
pub fn ctx_bare(tag: &str) -> Ctx {
    let home = tmp(tag);
    let copy = home.join("copy dir");
    std::fs::create_dir_all(&copy).unwrap();
    git(&copy, &["init", "-q", "-b", "main"]);
    for (k, v) in [("user.name", "t"), ("user.email", "t@example.com")] {
        git(&copy, &["config", k, v]);
    }
    std::fs::write(copy.join("a.txt"), "one").unwrap();
    git(&copy, &["add", "a.txt"]);
    git(&copy, &["commit", "-q", "-m", "one"]);
    let c = Ctx {
        store: home.join("anvil.db"),
        copy,
        tick: 0.into(),
    };
    assert_eq!(c.go(&["module", "enable", "--module", "agents"]).0, 0);
    c
}

/// `ctx_bare` with the cards accepted for the test project `p` and for `unassigned`.
pub fn ctx(tag: &str) -> Ctx {
    let c = ctx_bare(tag);
    accept_cards(&c.store, "p");
    accept_cards(&c.store, "unassigned");
    c
}

/// The token of `session`: read from the settings file the launch passed (`--settings`), the
/// only place the identity is left once the launch env carries none (ST-192 RG-192-19).
pub fn settings_token(argv_log: &str, session: &str) -> String {
    let line = argv_log
        .lines()
        .find(|l| l.contains(&format!("--name an-{session} ")))
        .unwrap_or_else(|| panic!("no launch line for {session}: {argv_log}"));
    let words: Vec<&str> = line.split(' ').collect();
    let at = words
        .iter()
        .position(|w| *w == "--settings")
        .expect("--settings");
    let text = std::fs::read_to_string(words[at + 1]).expect("settings file");
    let v: Json = serde_json::from_str(&text).unwrap();
    v["env"]["ANVIL_SESSION_TOKEN"]
        .as_str()
        .expect("token")
        .to_string()
}

/// Project `p` owns `repo` (ST-134: records belong to the project of their repo).
pub fn own_repo(store: &std::path::Path, repo: &str) {
    use anvil_memory::ops::{self, Ctx as MemCtx};
    let clock = SimClock::new(1_800_000_000_000);
    let ctx = MemCtx::new(&clock, Author::UiUser, "declare");
    let s = SqliteStore::open(store, &Options::default()).unwrap();
    ready(ops::set_project(
        &s,
        &ctx,
        "p",
        "employer",
        &[repo.to_string()],
    ))
    .unwrap();
}

impl Ctx {
    /// Project `p` owns the test repository (ST-134: records belong to the project of their repo).
    pub fn own_repo(&self) {
        own_repo(&self.store, &self.copy());
    }

    pub fn cmd(&self, args: &[&str], vars: &[(&str, &str)]) -> Command {
        let args = [args, &["--json"]].concat();
        let mut c = on(&self.store, &[], &args);
        self.tick.set(self.tick.get() + 1);
        c.env("ANVIL_TEST_NOW", (NOW + self.tick.get()).to_string());
        c.env_remove("ANVIL_SESSION");
        c.envs(vars.iter().copied());
        c
    }

    /// `(exit code, data or error document)`.
    pub fn with(&self, args: &[&str], vars: &[(&str, &str)]) -> (i32, Json) {
        let r = run(&mut self.cmd(args, vars));
        let d = doc(&r);
        (r.code, if r.code == 0 { success(&d) } else { d })
    }

    pub fn go(&self, args: &[&str]) -> (i32, Json) {
        self.with(args, &[])
    }

    pub fn ok(&self, args: &[&str]) -> Json {
        let (code, d) = self.go(args);
        assert_eq!(code, 0, "{args:?}: {d}");
        d
    }

    pub fn refused(&self, args: &[&str]) -> String {
        let (code, d) = self.go(args);
        assert_eq!(code, 1, "{args:?}: {d}");
        failure(&d).2
    }

    pub fn copy(&self) -> String {
        self.copy.display().to_string()
    }

    /// `agents gesture <form> <flags>` with the common flags.
    pub fn deposit(&self, form: &str, flags: &[&str]) -> (i32, Json) {
        self.go(&self.deposit_args(form, flags))
    }

    pub fn deposit_args<'a>(&'a self, form: &'a str, flags: &[&'a str]) -> Vec<&'a str> {
        let mut a = vec![
            "agents", "gesture", form, "--tool", "claude", "--repo", "app",
        ];
        a.extend(["--copy", self.copy.to_str().unwrap()]);
        a.extend(flags);
        a
    }

    pub fn authorize(&self, title: &str, extra: &[&str]) -> (i32, Json) {
        let base = ["--title", title, "--command", "gh pr merge 36"];
        let object = ["--object", "code_review:acme/app#36"];
        self.deposit("authorize", &[&base[..], &object[..], extra].concat())
    }

    pub fn rows(&self, module: &str, category: &str) -> usize {
        let mut seen = std::collections::BTreeSet::new();
        for (_, w) in snapshot(&self.store).0 {
            if w.record.module == module && w.record.category == category {
                seen.insert(w.record.id);
            }
        }
        seen.len()
    }

    pub fn writes(&self) -> usize {
        snapshot(&self.store).0.len()
    }

    pub fn close(&self, id: &str) {
        let s = SqliteStore::open(&self.store, &Options::default()).unwrap();
        let ops = [ItemOp::SetStatus {
            id: id.into(),
            to: StoredStatus::Done,
        }];
        let clock = SimClock::new(NOW + 10_000 + self.tick.get());
        self.tick.set(self.tick.get() + 100);
        let r = apply_items(&s, &clock, Author::CliUser, Actor::Pilot, vec![], &ops, &[]);
        ready(r).expect("close");
    }

    pub fn settings(&self, targets: &str) {
        let s = SqliteStore::open(&self.store, &Options::default()).unwrap();
        let lc = LocalChange {
            record: RecordId {
                module: "agents".into(),
                category: "settings".into(),
                id: "pilot".into(),
            },
            change: Change::field("critical_targets", targets.as_bytes()),
            author: Author::System,
        };
        ready(s.apply_local(NOW, &[lc])).expect("settings");
    }

    pub fn gestures(&self) -> Vec<Json> {
        let d = self.ok(&["agents", "gesture", "list"]);
        d["gestures"].as_array().unwrap().clone()
    }
}

pub fn id_of(d: &Json) -> String {
    d["id"].as_str().expect("id").to_string()
}
