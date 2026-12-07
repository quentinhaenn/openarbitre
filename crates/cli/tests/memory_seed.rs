//! ST-68: `scripts/seed/seed-knowledge.sh` is idempotent and keyed by its tag line.
mod support;

use std::path::{Path, PathBuf};
use std::process::Command;

use arbitre_core::{Author, SimClock, ready};
use arbitre_memory::ops::{self, Ctx};
use arbitre_sqlite::{Options, SqliteStore};
use serde_json::Value as Json;
use support::tmp;

const SOURCES: [&str; 4] = [
    ".ctdd/stories/ST-45/wireframe/README.md",
    ".ctdd/stories/ST-45/wireframe/jargon.md",
    ".ctdd/stories/ST-45/wireframe/notifications.md",
    "AGENTS.md",
];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn git(dir: &Path, args: &[&str]) {
    let s = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_SYSTEM", "/dev/null")
        .status()
        .unwrap();
    assert!(s.success(), "git {args:?}");
}

struct Seed {
    store: PathBuf,
    repo: PathBuf,
}

/// A store with project `openarbitre` (personal) over a repository holding copies of the sources.
fn seed(tag: &str) -> Seed {
    let home = tmp(tag);
    let repo = home.join("repo");
    for f in SOURCES {
        let to = repo.join(f);
        std::fs::create_dir_all(to.parent().unwrap()).unwrap();
        std::fs::copy(root().join(f), to).unwrap();
    }
    git(&repo, &["init", "-q", "-b", "main"]);
    for (k, v) in [("user.name", "t"), ("user.email", "t@example.com")] {
        git(&repo, &["config", k, v]);
    }
    git(&repo, &["add", "."]);
    git(&repo, &["commit", "-q", "-m", "sources"]);
    let store = home.join("arbitre.db");
    let clock = SimClock::new(1_800_000_000_000);
    let ctx = Ctx::new(&clock, Author::UiUser, "declare");
    let db = SqliteStore::open(&store, &Options::default()).unwrap();
    let repos = [repo.display().to_string()];
    ready(ops::set_project(
        &db,
        &ctx,
        "openarbitre",
        "personal",
        &repos,
    ))
    .unwrap();
    Seed { store, repo }
}

impl Seed {
    fn seed(&self) -> String {
        let out = Command::new("bash")
            .arg(root().join("scripts/seed/seed-knowledge.sh"))
            .env("ARBITRE", env!("CARGO_BIN_EXE_arbitre"))
            .env("ARBITRE_STORE", &self.store)
            .env("REPO", &self.repo)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).unwrap().trim().into()
    }

    /// `(id, statement)` of the active pieces of a scope, every page.
    fn pieces(&self, scope: &str) -> Vec<(String, String)> {
        let (mut all, mut page) = (Vec::new(), String::new());
        loop {
            let mut c = Command::new(env!("CARGO_BIN_EXE_arbitre"));
            c.args(["memory", "search", "--project", scope, "--json"])
                .env("ARBITRE_STORE", &self.store);
            if !page.is_empty() {
                c.args(["--page", &page]);
            }
            let out: Json = serde_json::from_slice(&c.output().unwrap().stdout).unwrap();
            for r in out["data"]["results"].as_array().unwrap() {
                let text = |k: &str| r[k].as_str().unwrap().to_string();
                if text("statement").starts_with("[seed:") {
                    all.push((text("id"), text("statement")));
                }
            }
            match out["data"]["next"].as_str() {
                Some(n) => page = n.into(),
                None => return all,
            }
        }
    }

    /// Edits a source and commits it (freshness reads the default branch).
    fn edit(&self, file: &str, from: &str, to: &str) {
        let p = self.repo.join(file);
        let text = std::fs::read_to_string(&p).unwrap();
        assert!(text.contains(from));
        std::fs::write(&p, text.replacen(from, to, 1)).unwrap();
        git(&self.repo, &["commit", "-qam", "edit"]);
    }
}

#[test]
fn a_second_run_changes_nothing_and_an_edited_source_updates_its_piece() {
    let s = seed("seed");
    assert_eq!(
        s.seed(),
        "seed: created=27 corrected=0 confirmed=0 unchanged=0"
    );
    let (wire, global) = (s.pieces("openarbitre"), s.pieces("global:personal"));
    assert_eq!((wire.len(), global.len()), (24, 3));
    let tag = "[seed:.ctdd/stories/ST-45/wireframe/";
    assert!(wire.iter().all(|(_, t)| t.starts_with(tag)));
    let design = "[seed:AGENTS.md#design]\nDesign\n";
    assert!(global.iter().any(|(_, t)| t.starts_with(design)));

    // Second run: nothing written, same ids.
    assert_eq!(
        s.seed(),
        "seed: created=0 corrected=0 confirmed=0 unchanged=27"
    );
    assert_eq!(
        (s.pieces("openarbitre"), s.pieces("global:personal")),
        (wire.clone(), global)
    );

    // One line of one source changes: one piece corrected, none added.
    s.edit(SOURCES[2], "Closed list", "Closed list, changed");
    assert_eq!(
        s.seed(),
        "seed: created=0 corrected=1 confirmed=0 unchanged=26"
    );
    let after = s.pieces("openarbitre");
    assert_eq!(after.len(), 24);
    let changed: Vec<_> = after.iter().filter(|p| !wire.contains(p)).collect();
    assert_eq!(changed.len(), 1);
    assert!(changed[0].1.contains("Closed list, changed"));

    // A section that is not seeded changes: same statements, the pieces are re-confirmed once.
    s.edit(
        SOURCES[3],
        "Everything in the repository",
        "All of the repository",
    );
    assert_eq!(
        s.seed(),
        "seed: created=0 corrected=0 confirmed=3 unchanged=24"
    );
    assert_eq!(
        s.seed(),
        "seed: created=0 corrected=0 confirmed=0 unchanged=27"
    );
}
