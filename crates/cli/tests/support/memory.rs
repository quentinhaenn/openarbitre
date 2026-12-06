//! Shared fixture of the memory acceptance tests (ST-42): a store with the `agents` module, a real
//! repository declared as project `p`, sessions launched by a fake `claude`, the pilot's calls
//! through the GUI surface.
#![allow(dead_code)]

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use arbitre_core::{Author, SimClock, ready};
use arbitre_memory::ops::{self, Ctx as MemCtx};
use arbitre_sqlite::{Options, SqliteStore};
use serde_json::Value as Json;

use super::agents::{Ctx, ctx};
use super::*;

const FAKE: &str = r#"#!/bin/sh
F="$FAKE_CLAUDE_DIR"
case "$1" in
  --bg)
    echo "$ARBITRE_SESSION $ARBITRE_SESSION_TOKEN" >> "$F/env.log"
    echo "$*" >> "$F/args.log"
    n=$(( $(cat "$F/agents.ndjson" 2>/dev/null | wc -l) + 1 ))
    printf '{"id":"fk%s","name":"%s","kind":"background","status":"busy","state":"blocked"}\n' "$n" "$3" >> "$F/agents.ndjson"
    echo "backgrounded · fk$n · $3"
    ;;
esac
"#;

pub struct Fx {
    pub c: Ctx,
    pub dir: PathBuf,
    pub bin: String,
    /// The directory of the clone, never a repository.
    pub elsewhere: PathBuf,
}

pub fn fx(tag: &str) -> Fx {
    let c = ctx(tag);
    let dir = c.store.parent().unwrap().join("fake");
    std::fs::create_dir_all(&dir).unwrap();
    let bin = dir.join("claude");
    std::fs::write(&bin, FAKE).unwrap();
    std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o755)).unwrap();
    let elsewhere = dir.join("elsewhere");
    std::fs::create_dir_all(&elsewhere).unwrap();
    let f = Fx {
        bin: bin.display().to_string(),
        c,
        dir,
        elsewhere,
    };
    f.declare("p", &[&f.c.copy()]);
    f
}

pub fn sh(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_SYSTEM", "/dev/null")
        .output()
        .expect("git");
    assert!(out.status.success(), "{args:?}: {out:?}");
    String::from_utf8(out.stdout).unwrap().trim().to_string()
}

impl Fx {
    pub fn store(&self) -> SqliteStore {
        SqliteStore::open(&self.c.store, &Options::default()).unwrap()
    }

    /// The pilot declares a project from the interface, in process.
    pub fn declare(&self, name: &str, repos: &[&str]) {
        let clock = SimClock::new(1_800_000_000_000);
        let ctx = MemCtx::new(&clock, Author::UiUser, "declare");
        let repos: Vec<String> = repos.iter().map(|r| r.to_string()).collect();
        ready(ops::set_project(
            &self.store(),
            &ctx,
            name,
            "employer",
            &repos,
        ))
        .unwrap();
    }

    /// Starts a session and returns `(id, token)`.
    pub fn launch(&self, chantier: &str) -> (String, String) {
        let (_, id, token) = self.launch_on(chantier, &self.c.copy(), &[]);
        (id, token)
    }

    /// Starts a session on `repo` with `extra` flags: `(result, id, token)`.
    pub fn launch_on(&self, chantier: &str, repo: &str, extra: &[&str]) -> (Json, String, String) {
        let mut args = vec![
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
        args.extend(extra);
        let vars = [
            ("ARBITRE_CLAUDE", self.bin.as_str()),
            ("FAKE_CLAUDE_DIR", self.dir.to_str().unwrap()),
        ];
        let (code, d) = self.c.with(&args, &vars);
        assert_eq!(code, 0, "{d}");
        let id = d["session"].as_str().unwrap().to_string();
        let log = std::fs::read_to_string(self.dir.join("env.log")).unwrap();
        let line = log
            .lines()
            .find(|l| l.starts_with(&format!("{id} ")))
            .unwrap();
        let token = line.split(' ').nth(1).unwrap().to_string();
        (d, id, token)
    }

    /// A repository with one commit, next to the clone: its path.
    pub fn repo(&self, name: &str) -> String {
        let dir = self.elsewhere.join(name);
        std::fs::create_dir_all(&dir).unwrap();
        sh(&dir, &["init", "-q", "-b", "main"]);
        sh(&dir, &["config", "user.name", "t"]);
        sh(&dir, &["config", "user.email", "t@example.com"]);
        std::fs::write(dir.join("b.txt"), "b one").unwrap();
        sh(&dir, &["add", "b.txt"]);
        sh(&dir, &["commit", "-q", "-m", "b one"]);
        dir.display().to_string()
    }

    /// The working copy of a session (from `agents session list`).
    pub fn copy_of(&self, id: &str) -> PathBuf {
        let d = self.c.ok(&["agents", "session", "list"]);
        let row = d["sessions"]
            .as_array()
            .unwrap()
            .iter()
            .find(|s| s["id"] == id)
            .unwrap();
        PathBuf::from(row["copy"].as_str().unwrap())
    }

    /// `(exit code, data or error)` of `args` run from `cwd` as the given session variables.
    pub fn mem(&self, who: &[(&str, &str)], cwd: &Path, args: &[&str]) -> (i32, Json) {
        let mut c = self.c.cmd(args, who);
        c.current_dir(cwd);
        let r = run(&mut c);
        let d = doc(&r);
        (r.code, if r.code == 0 { success(&d) } else { d })
    }

    pub fn ok(&self, who: &[(&str, &str)], cwd: &Path, args: &[&str]) -> Json {
        let (code, d) = self.mem(who, cwd, args);
        assert_eq!(code, 0, "{args:?}: {d}");
        d
    }

    pub fn assert_on(
        &self,
        who: &[(&str, &str)],
        cwd: &Path,
        statement: &str,
        concerns: &[String],
    ) -> String {
        let mut a = vec!["memory", "assert", "--project", "p", "--kinds", "finding"];
        a.extend(["--statement", statement]);
        for c in concerns {
            a.extend(["--concerns", c]);
        }
        self.ok(who, cwd, &a)["id"].as_str().unwrap().to_string()
    }

    pub fn file(&self) -> String {
        format!("{}:a.txt", self.c.copy())
    }

    /// Freshness of `id` as a sibling reads it, from outside any repository.
    pub fn fresh(&self, id: &str) -> (String, Option<String>) {
        let d = self.ok(
            &[],
            &self.elsewhere,
            &["memory", "read", "--project", "p", "--id", id],
        );
        let reason = d["freshness_reason"].as_str().map(String::from);
        (d["freshness"].as_str().unwrap().to_string(), reason)
    }

    pub fn commit(&self, content: &str) {
        std::fs::write(self.c.copy.join("a.txt"), content).unwrap();
        sh(&self.c.copy, &["commit", "-q", "-am", content]);
    }
}
