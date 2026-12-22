//! The end with real git (ST-39 T-8; matrix rows 46, 48, 50, 59, 62, 63, N-9, R-1 and R-3). The
//! work item, its sessions and the forge are planted; the copies, the branches and the removal
//! are the real thing. The binary with a fake tool is in `crates/cli/tests/agents_chantier.rs`.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::rc::Rc;

use anvil_agents::chantier::Chantier;
use anvil_core::{
    Author, ForgeKind, ForgeObject, ForgeState, LocalBoxFuture, Module, ModuleStore, SimClock,
    SimForge,
};
use anvil_sources::git::Git;

use super::super::chantier::tests::{Shared, legacy_specs, txt};
use super::super::chantier::writes;
use super::*;
use crate::store::block_on;

const REVIEW_AT: &str = "acme/app#7";

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_SYSTEM", "/dev/null")
        .env("LC_ALL", "C")
        .output()
        .expect("git");
    assert!(out.status.success(), "{args:?}: {out:?}");
    String::from_utf8(out.stdout).unwrap().trim().to_string()
}

struct Real {
    dir: PathBuf,
    repo: PathBuf,
    store: anvil_sqlite::SqliteStore,
    clock: SimClock,
    agents: Agents<Git>,
    forge: Rc<SimForge>,
}

fn real(tag: &str) -> Real {
    let dir = std::env::temp_dir().join(format!("anvil-end-real-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let repo = dir.join("repo");
    std::fs::create_dir_all(&repo).unwrap();
    git(&repo, &["init", "-q", "-b", "main"]);
    for (k, v) in [("user.name", "t"), ("user.email", "t@example.com")] {
        git(&repo, &["config", k, v]);
    }
    std::fs::write(repo.join("a.txt"), "one").unwrap();
    git(&repo, &["add", "a.txt"]);
    git(&repo, &["commit", "-q", "-m", "one"]);
    let forge = Rc::new(SimForge::default());
    let agents = Agents::new(Git, Shared(forge.clone())).with_data(dir.clone());
    let store = crate::store::open(&dir.join("s.db")).expect("store");
    Real {
        dir,
        repo,
        store,
        clock: SimClock::new(1_000),
        agents,
        forge,
    }
}

impl Real {
    fn ctx(&self) -> Context<'_, anvil_sqlite::SqliteStore> {
        self.clock.advance(1);
        let author = Author::UiUser;
        Context {
            projects: super::super::chantier::tests::one_world(vec![
                self.repo.display().to_string(),
            ]),
            author,
            clock: &self.clock,
            store: ModuleStore::new(&self.store, "agents", author, &self.clock),
            ai: None,
            principal: anvil_core::Principal::Pilot,
        }
    }

    fn run(&self, name: &str, kv: &[(&str, &str)]) -> Result<Value, ActionError> {
        let strs = kv.iter().map(|(k, v)| (*k, Value::Str((*v).into())));
        let ctx = self.ctx();
        let args = super::super::chantier::tests::pilot_rev(&ctx, name, object(strs));
        let run: LocalBoxFuture<'_, _> = self.agents.execute(name, args, &ctx);
        block_on(run).expect("ready")
    }

    /// A copy and its branch as `launch` makes them, with a stopped session record.
    fn copy(&self, c: &str, id: &str) -> PathBuf {
        let data = self.dir.to_string_lossy();
        let path = PathBuf::from(anvil_agents::session::scoped_copy_path(&data, "p", c, id));
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        let branch = format!("an/{c}/{id}");
        git(
            &self.repo,
            &[
                "worktree",
                "add",
                "-q",
                "-b",
                &branch,
                path.to_str().unwrap(),
            ],
        );
        let ctx = self.ctx();
        let fields = [
            ("chantier", c),
            ("repo", self.repo.to_str().unwrap()),
            ("copy", path.to_str().unwrap()),
            ("state", "stopped"),
            ("tool_ref", "fk"),
        ];
        let w: Vec<_> = fields
            .iter()
            .flat_map(|(k, v)| record("session", id, vec![(k, (*v).into())]))
            .collect();
        block_on(ctx.store.apply(&w)).unwrap().unwrap();
        path
    }

    /// `c` with every phase validated, `repo` as its repository and the review given.
    fn finished(&self, c: &str) {
        let mut rec = Chantier::create(&legacy_specs(), "system", 1);
        while let Some(i) = rec.current() {
            let role = rec.phases[i].roles[0].clone();
            let sub = rec.submit(&role, "s", 1).unwrap().next;
            rec = sub.decide("validate", 1).unwrap().next;
        }
        let extra = vec![
            ("repo", self.repo.display().to_string()),
            ("decision", String::new()),
        ];
        let ctx = self.ctx();
        block_on(ctx.store.apply(&writes(c, &rec, extra)))
            .unwrap()
            .unwrap();
        self.run(
            "agents.chantier.review",
            &[("chantier", c), ("locator", REVIEW_AT)],
        )
        .unwrap();
    }

    fn review(&self, state: ForgeState, head: &str) {
        let o = ForgeObject {
            state,
            version: 1,
            head: Some(head.into()),
            passed: false,
        };
        self.forge.put(ForgeKind::Review, REVIEW_AT, o);
    }

    fn worktrees(&self) -> usize {
        git(&self.repo, &["worktree", "list", "--porcelain"])
            .lines()
            .filter(|l| l.starts_with("worktree "))
            .count()
    }

    fn end(&self, c: &str) -> Value {
        self.run("agents.chantier.end", &[("chantier", c)]).unwrap()
    }

    fn settle(&self, c: &str, answer: &str) -> Value {
        self.run(
            "agents.chantier.settle",
            &[("chantier", c), ("answer", answer)],
        )
        .unwrap()
    }
}

fn commit(copy: &Path, file: &str, text: &str) -> String {
    std::fs::write(copy.join(file), text).unwrap();
    git(copy, &["add", file]);
    git(copy, &["commit", "-q", "-m", text]);
    git(copy, &["rev-parse", "HEAD"])
}

fn kept(v: &Value) -> Vec<String> {
    let Value::Object(o) = v else { panic!() };
    let Some(Value::List(l)) = o.get("kept") else {
        panic!()
    };
    l.iter()
        .map(|i| txt(&object([("k", i.clone())]), "k"))
        .collect()
}

fn branch_has(r: &Real, branch: &str) -> bool {
    !git(&r.repo, &["branch", "--list", branch]).is_empty()
}

#[test]
fn a_squash_merged_copy_is_returned_by_the_review_head_and_its_branch_stays_row_46() {
    let r = real("squash");
    let copy = r.copy("c", "s-1");
    let head = commit(&copy, "f.txt", "feature");
    git(&r.repo, &["merge", "--squash", "an/c/s-1"]);
    git(&r.repo, &["commit", "-q", "-m", "squash"]);
    r.finished("c");
    r.review(ForgeState::Merged, &head);
    let out = r.end("c");
    assert_eq!(kept(&out), Vec::<String>::new());
    assert!(!copy.exists(), "the copy is gone");
    assert_eq!(r.worktrees(), 1);
    assert!(
        branch_has(&r, "an/c/s-1"),
        "a squash leaves the branch unmerged: it stays"
    );
}

#[test]
fn a_copy_with_only_untracked_files_is_kept_by_gits_own_refusal_row_50_r1() {
    // R-1: `tracked_clean` ignores untracked files; `worktree remove` without force must refuse
    let r = real("untracked");
    let copy = r.copy("c", "s-1");
    r.finished("c");
    r.review(ForgeState::Merged, &git(&copy, &["rev-parse", "HEAD"]));
    std::fs::write(copy.join("new.txt"), "unsaved").unwrap();
    let out = r.end("c");
    let path = copy.canonicalize().unwrap().display().to_string();
    assert_eq!(kept(&out), [format!("copy {path}: changes")]);
    assert_eq!(
        std::fs::read_to_string(copy.join("new.txt")).unwrap(),
        "unsaved"
    );
    assert_eq!(r.worktrees(), 2);
    // the accord changes nothing: git refuses again
    let after = r.settle("c", "release");
    assert_eq!(kept(&after), [format!("copy {path}: changes")]);
    assert_eq!(
        std::fs::read_to_string(copy.join("new.txt")).unwrap(),
        "unsaved"
    );
}

#[test]
fn an_unpushed_commit_waits_for_the_accord_and_survives_it_on_its_branch_rows_48_63() {
    let r = real("unpushed");
    let base = git(&r.repo, &["rev-parse", "HEAD"]);
    let copy = r.copy("c", "s-1");
    commit(&copy, "wip.txt", "wip");
    r.finished("c");
    r.review(ForgeState::Merged, &base);
    let out = r.end("c");
    let path = copy.canonicalize().unwrap().display().to_string();
    assert_eq!(kept(&out), [format!("copy {path}: not_proven")]);
    assert!(copy.exists());
    let after = r.settle("c", "release");
    assert_eq!(kept(&after), Vec::<String>::new());
    assert!(!copy.exists());
    assert_eq!(
        git(&r.repo, &["log", "-1", "--format=%s", "an/c/s-1"]),
        "wip",
        "the commit is on the branch"
    );
}

#[test]
fn a_dirty_tracked_copy_is_never_removed_even_on_the_accord_row_62() {
    let r = real("dirty");
    let copy = r.copy("c", "s-1");
    r.finished("c");
    r.review(ForgeState::Merged, &git(&copy, &["rev-parse", "HEAD"]));
    std::fs::write(copy.join("a.txt"), "edited").unwrap();
    r.end("c");
    let after = r.settle("c", "release");
    let path = copy.canonicalize().unwrap().display().to_string();
    assert_eq!(kept(&after), [format!("copy {path}: changes")]);
    assert_eq!(
        std::fs::read_to_string(copy.join("a.txt")).unwrap(),
        "edited"
    );
}

#[test]
fn a_push_between_the_question_and_the_return_is_seen_at_the_return_row_59() {
    let r = real("push");
    let base = git(&r.repo, &["rev-parse", "HEAD"]);
    let copy = r.copy("c", "s-1");
    let pushed = commit(&copy, "w.txt", "w");
    r.finished("c");
    r.review(ForgeState::Merged, &base);
    assert_eq!(kept(&r.end("c")).len(), 1);
    // the work reaches the forge: the review head is now the copy's head
    r.review(ForgeState::Merged, &pushed);
    assert_eq!(kept(&r.end("c")), Vec::<String>::new());
    assert!(!copy.exists());
}

#[test]
fn a_review_head_unknown_locally_keeps_the_copy_unreadable_r3() {
    let r = real("unknown-head");
    let copy = r.copy("c", "s-1");
    r.finished("c");
    r.review(ForgeState::Merged, &"f".repeat(40));
    let out = r.end("c");
    let path = copy.canonicalize().unwrap().display().to_string();
    assert_eq!(kept(&out), [format!("copy {path}: unreadable")]);
    assert!(copy.exists());
    let _ = Module::<anvil_sqlite::SqliteStore>::id(&r.agents);
}

/// R-6: the time `resources` takes on a copy with a build directory. Run by hand:
/// `cargo test -p anvil --all-features --bin anvil -- --ignored --nocapture timing`.
#[test]
#[ignore = "ST-39: local timing, creates 40,000 files"]
fn timing_of_resources_on_a_copy_with_a_build_directory() {
    let r = real("timing");
    let copy = r.copy("c", "s-1");
    r.finished("c");
    let target = copy.join("target/debug");
    std::fs::create_dir_all(&target).unwrap();
    for i in 0..40_000 {
        std::fs::write(target.join(format!("f{i}")), [0u8; 64]).unwrap();
    }
    let start = std::time::Instant::now();
    let out = r
        .run("agents.chantier.resources", &[("chantier", "c")])
        .unwrap();
    println!("resources over 40,000 files: {:?}", start.elapsed());
    let Value::Object(o) = out else { panic!() };
    assert!(matches!(o.get("space"), Some(Value::Int(n)) if *n >= 40_000 * 64));
}

#[test]
fn two_ends_at_once_ask_one_question_and_return_once_prop_5() {
    let r = real("two-ends");
    let copy = r.copy("c", "s-1");
    r.finished("c");
    // the review head is unknown here: the copy is kept (`unreadable`), the session goes
    let head = "f".repeat(40);
    r.review(ForgeState::Merged, &head);
    let (dir, repo) = (r.dir.clone(), r.repo.clone());
    let end = || {
        let forge = Rc::new(SimForge::default());
        let me = Real {
            store: crate::store::open(&dir.join("s.db")).expect("store"),
            agents: Agents::new(Git, Shared(forge.clone())).with_data(dir.clone()),
            clock: SimClock::new(5_000),
            dir: dir.clone(),
            repo: repo.clone(),
            forge,
        };
        me.review(ForgeState::Merged, &head);
        let ended = me.end("c");
        let Value::Object(o) = &ended else { panic!() };
        let Some(Value::Int(n)) = o.get("released") else {
            panic!()
        };
        (*n, txt(&ended, "question"))
    };
    let held = lock(&dir).unwrap();
    let mut got = std::thread::scope(|s| {
        let two = [s.spawn(end), s.spawn(end)];
        std::thread::sleep(std::time::Duration::from_millis(300));
        assert!(
            two.iter().all(|t| !t.is_finished()),
            "both wait for the lock"
        );
        drop(held);
        two.map(|t| t.join().expect("an end"))
    });
    got.sort();
    let q = "cl-c-1".to_string();
    assert_eq!(got, [(0, q.clone()), (1, q)], "returned once, asked once");
    assert!(copy.exists());
}
