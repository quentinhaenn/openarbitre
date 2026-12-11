//! Real-git context of the agents acceptance tests (ST-33, ST-44): a temporary store and a
//! temporary repository with one commit.
#![allow(dead_code)]

use std::path::PathBuf;
use std::process::Command;

use arbitre_core::{
    Actor, Author, Change, ItemOp, LocalChange, RecordId, SimClock, Store, StoredStatus,
    apply_items, ready,
};
use arbitre_sqlite::{Options, SqliteStore};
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

pub fn ctx(tag: &str) -> Ctx {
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
        store: home.join("arbitre.db"),
        copy,
        tick: 0.into(),
    };
    assert_eq!(c.go(&["module", "enable", "--module", "agents"]).0, 0);
    c
}

impl Ctx {
    /// Project `p` owns the test repository (ST-134: records belong to the project of their repo).
    pub fn own_repo(&self) {
        use arbitre_memory::ops::{self, Ctx as MemCtx};
        let clock = SimClock::new(1_800_000_000_000);
        let ctx = MemCtx::new(&clock, Author::UiUser, "declare");
        let s = SqliteStore::open(&self.store, &Options::default()).unwrap();
        let repos = [self.copy()];
        ready(ops::set_project(&s, &ctx, "p", "employer", &repos)).unwrap();
    }

    pub fn cmd(&self, args: &[&str], vars: &[(&str, &str)]) -> Command {
        let args = [args, &["--json"]].concat();
        let mut c = on(&self.store, &[], &args);
        self.tick.set(self.tick.get() + 1);
        c.env("ARBITRE_TEST_NOW", (NOW + self.tick.get()).to_string());
        c.env_remove("ARBITRE_SESSION");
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
