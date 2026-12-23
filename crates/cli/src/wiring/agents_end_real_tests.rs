//! The end with real git (ST-39 T-8; matrix rows 46, 48, 50, 59, 62, 63, N-9, R-1 and R-3). The
//! work item, its sessions and the forge are planted; the copies, the branches and the removal
//! are the real thing. The binary with a fake tool is in `crates/cli/tests/agents_chantier.rs`.

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::rc::Rc;

use anvil_agents::change::Change;
use anvil_agents::chantier::{Alert, Chantier};
use anvil_agents::key::scoped;
use anvil_core::{
    Author, ForgeKind, ForgeObject, ForgeState, LocalBoxFuture, Module, ModuleStore, SimClock,
    SimForge,
};
use anvil_sources::git::Git;

use super::super::change::read_change;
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

type During = Rc<RefCell<Option<Box<dyn FnOnce()>>>>;

/// A forge that runs `during` once, while it is being read.
#[derive(Clone)]
struct Moving {
    inner: Shared,
    during: During,
}

impl anvil_core::Forge for Moving {
    fn read<'a>(
        &'a self,
        kind: ForgeKind,
        locator: &'a str,
    ) -> LocalBoxFuture<'a, Result<ForgeObject, PortError>> {
        if let Some(f) = self.during.borrow_mut().take() {
            f();
        }
        anvil_core::Forge::read(&self.inner, kind, locator)
    }
}

struct Real {
    dir: PathBuf,
    repo: PathBuf,
    store: anvil_sqlite::SqliteStore,
    clock: SimClock,
    agents: Agents<Git>,
    forge: Rc<SimForge>,
    reader: Moving,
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
    let reader = Moving {
        inner: Shared(forge.clone()),
        during: Rc::default(),
    };
    let agents = Agents::new(Git, reader.clone()).with_data(dir.clone());
    let store = crate::store::open(&dir.join("s.db")).expect("store");
    Real {
        dir,
        repo,
        store,
        clock: SimClock::new(1_000),
        agents,
        forge,
        reader,
    }
}

impl Real {
    fn ctx(&self) -> Context<'_, anvil_sqlite::SqliteStore> {
        self.clock.advance(1);
        let author = Author::UiUser;
        Context {
            projects: super::super::chantier::tests::one_world(
                [self.repo.clone(), self.dir.join("other")]
                    .iter()
                    .filter(|r| r.exists())
                    .map(|r| r.display().to_string())
                    .collect(),
            ),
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
        self.validated(c, 6, "");
    }

    /// `c` with `n` phases validated, the last submission made by `s-1` with `change`.
    fn validated(&self, c: &str, n: usize, head: &str) {
        let change = (!head.is_empty()).then(|| self.change(head)).flatten();
        let mut rec = Chantier::create(&legacy_specs(), "system", 1);
        for i in 0..n {
            let role = rec.phases[i].roles[0].clone();
            let mut sub = rec.submit(&role, "s-1", 1).unwrap().next;
            let last = sub.history.iter_mut().rfind(|e| e.kind == "submitted");
            let last = last.unwrap();
            (last.head, last.change) = (head.into(), change.clone());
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

    /// The repository's `origin` is `acme/app`, served from a directory; `gh` is a clone of it
    /// where the forge merges. The copy of `c`, one commit pushed as pull request 7.
    fn on_github(&self) -> (PathBuf, String) {
        let bare = self.dir.join("origin.git");
        let (from, to) = (self.repo.to_str().unwrap(), bare.to_str().unwrap());
        git(&self.dir, &["clone", "-q", "--bare", from, to]);
        let url = "https://github.com/acme/app.git";
        git(&self.repo, &["remote", "add", "origin", url]);
        git(&self.repo, &["config", &format!("url.{to}.insteadOf"), url]);
        git(&self.repo, &["fetch", "-q", "origin"]);
        git(&self.dir, &["clone", "-q", to, "gh"]);
        for (k, v) in [("user.name", "t"), ("user.email", "t@example.com")] {
            git(&self.dir.join("gh"), &["config", k, v]);
        }
        let copy = self.copy("c", "s-1");
        self.put_branch(&copy);
        let head = commit(&copy, "f.txt", "feature");
        self.push(&copy);
        (copy, head)
    }

    fn put_branch(&self, copy: &Path) {
        let ctx = self.ctx();
        let branch = git(copy, &["branch", "--show-current"]);
        let w = record("session", "s-1", vec![("branch", branch)]);
        block_on(ctx.store.apply(&w)).unwrap().unwrap();
    }

    fn push(&self, copy: &Path) {
        git(copy, &["push", "-q", "origin", "HEAD:refs/pull/7/head"]);
    }

    /// The change `head` brings to `main`.
    fn change(&self, head: &str) -> Option<Change> {
        let main = git(&self.repo, &["rev-parse", "origin/main"]);
        let mut read = read_change(&self.repo, &main, head).expect("readable");
        read.target = "main".into();
        Some(read)
    }

    /// The forge merges pull request 7, at `head`, into `main`, with `how`.
    fn forge_merges(&self, head: &str, how: &[&str]) {
        let gh = self.dir.join("gh");
        git(&gh, &["fetch", "-q", "origin", "refs/pull/7/head"]);
        git(&gh, &[&["merge", "-q"], how, &["FETCH_HEAD"]].concat());
        if how == ["--squash"] {
            git(&gh, &["commit", "-q", "-m", "squash"]);
        }
        git(&gh, &["push", "-q", "origin", "main"]);
        self.on_main(ForgeState::Merged, head);
    }

    fn on_main(&self, state: ForgeState, head: &str) {
        let o = ForgeObject {
            state,
            version: 1,
            head: Some(head.into()),
            base: Some("main".into()),
            passed: false,
        };
        self.forge.put(ForgeKind::Review, REVIEW_AT, o);
    }

    /// While the forge is read, the lock is free and `c` gets one more history entry.
    fn moves_during_the_read(&self, c: &str) {
        let (dir, c) = (self.dir.clone(), c.to_string());
        let f = move || {
            let lock = std::fs::File::create(dir.join("sessions.lock")).unwrap();
            lock.try_lock().expect("not held while the forge is read");
            let store = crate::store::open(&dir.join("s.db")).expect("store");
            let clock = SimClock::new(9_000);
            let view = ModuleStore::new(&store, "agents", Author::UiUser, &clock);
            let mut st = block_on(load(&view, &scoped("p", &c)))
                .unwrap()
                .unwrap()
                .unwrap();
            let e = st.rec.history.last().unwrap().clone();
            st.rec.history.push(e);
            let w = record(CAT, &st.key, st.rec.fields());
            block_on(view.apply(&w)).unwrap().unwrap();
        };
        *self.reader.during.borrow_mut() = Some(Box::new(f));
    }

    fn rec(&self, c: &str) -> Chantier {
        let ctx = self.ctx();
        block_on(load(&ctx.store, &scoped("p", c)))
            .unwrap()
            .unwrap()
            .unwrap()
            .rec
    }

    /// `end`, the alert and the reasons of the `cycle_bypassed` entry of `c`.
    fn ending(&self, c: &str) -> (End, Alert, Vec<String>) {
        let rec = self.rec(c);
        let e = rec.history.iter().find(|e| e.kind == "cycle_bypassed");
        (rec.end, rec.alert, e.map_or(vec![], |e| e.warnings.clone()))
    }

    fn close(&self) -> Closed {
        let ctx = self.ctx();
        let merged = Merged {
            target: REVIEW_AT,
            head_ref: "an/c/s-1",
            fork: false,
        };
        let to = close_merged(&ctx, &self.dir, &merged, &self.reader);
        block_on(to).expect("ready")
    }

    fn review(&self, state: ForgeState, head: &str) {
        let o = ForgeObject {
            state,
            version: 1,
            head: Some(head.into()),
            base: None,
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

fn bypassed(why: &str) -> (End, Alert, Vec<String>) {
    (End::OutsideCycle, Alert::CycleBypassed, vec![why.into()])
}

const MERGE: &[&str] = &["--no-ff", "--no-edit"];

// CTDD: RG-208-27, RG-208-34
#[test]
fn a_pull_request_merged_at_its_validated_change_ends_the_work_item() {
    let r = real("at-patch");
    let (_, head) = r.on_github();
    r.validated("c", 6, &head);
    // main moves elsewhere before the merge, and this clone has not seen it
    let gh = r.dir.join("gh");
    commit(&gh, "other.txt", "other");
    git(&gh, &["push", "-q", "origin", "main"]);
    r.forge_merges(&head, MERGE);
    assert_eq!(txt(&r.end("c"), "end"), "ended");
    assert_eq!(r.ending("c"), (End::Ended, Alert::None, vec![]));
}

// CTDD: RG-208-27
#[test]
fn what_was_merged_and_is_not_the_validated_change_ends_outside_the_cycle() {
    let after = |r: &Real, copy: &Path| {
        let head = commit(copy, "g.txt", "pushed after the validation");
        r.push(copy);
        r.forge_merges(&head, MERGE);
    };
    let squash = |r: &Real, copy: &Path| {
        r.forge_merges(&git(copy, &["rev-parse", "HEAD"]), &["--squash"]);
    };
    let no_target = |r: &Real, copy: &Path| {
        let head = git(copy, &["rev-parse", "HEAD"]);
        r.forge_merges(&head, MERGE);
        r.review(ForgeState::Merged, &head);
    };
    let elsewhere = |r: &Real, copy: &Path| {
        r.forge_merges(&git(copy, &["rev-parse", "HEAD"]), MERGE);
        let url = "https://github.com/acme/other.git";
        git(&r.repo, &["remote", "set-url", "origin", url]);
        let served = format!("url.{}.insteadOf", r.dir.join("origin.git").display());
        git(&r.repo, &["config", "--add", &served, url]);
    };
    type Merge<'a> = &'a dyn Fn(&Real, &Path);
    let cases: [(&str, Merge<'_>, &str); 4] = [
        ("after", &after, "pr_patch_changed"),
        ("squashed", &squash, "patch_unreadable"),
        ("no-target", &no_target, "patch_unreadable"),
        ("elsewhere", &elsewhere, "patch_unreadable"),
    ];
    for (tag, merge, why) in cases {
        let r = real(tag);
        let (copy, head) = r.on_github();
        r.validated("c", 6, &head);
        merge(&r, &copy);
        assert_eq!(txt(&r.end("c"), "end"), "outside_cycle", "{tag}");
        assert_eq!(r.ending("c"), bypassed(why), "{tag}");
    }
}

// CTDD: ST-208 RG-208-28: two repositories, the session works on the one that was merged
#[test]
fn the_validated_change_is_read_in_the_session_s_clone_not_the_work_item_s_repository() {
    // the reconciler's end, then the pilot's `end`
    for by_hand in [false, true] {
        let r = real(&format!("two-repos-{by_hand}"));
        let (_, head) = r.on_github();
        r.validated("c", 6, &head);
        let other = r.dir.join("other");
        std::fs::create_dir_all(&other).unwrap();
        git(&other, &["init", "-q", "-b", "main"]);
        let url = "https://github.com/acme/other.git";
        git(&other, &["remote", "add", "origin", url]);
        let ctx = r.ctx();
        let extra = vec![("repo", other.display().to_string())];
        // the review moved the record under its project's key
        let w = writes(&scoped("p", "c"), &r.rec("c"), extra);
        block_on(ctx.store.apply(&w)).unwrap().unwrap();
        r.forge_merges(&head, MERGE);
        if by_hand {
            assert_eq!(txt(&r.end("c"), "end"), "ended");
        } else {
            assert_eq!(r.close(), Closed::Ended("c".into()));
        }
        assert_eq!(r.ending("c"), (End::Ended, Alert::None, vec![]));
    }
}

// CTDD: RG-208-20, review F4 of PR 2a
#[test]
fn a_work_item_that_moves_while_the_forge_is_read_is_not_ended() {
    let r = real("end-moved");
    let (_, head) = r.on_github();
    r.validated("c", 6, &head);
    r.forge_merges(&head, MERGE);
    let next = (r.rec("c").rev() + 1) as i64;
    r.moves_during_the_read("c");
    // the pilot's `rev` is the one the move gives: only the read is out of date
    let args = object([
        ("chantier", Value::Str("c".into())),
        ("rev", Value::Int(next)),
    ]);
    let ctx = r.ctx();
    let run: LocalBoxFuture<'_, _> = r.agents.execute("agents.chantier.end", args, &ctx);
    let e = block_on(run).expect("ready").unwrap_err();
    assert_eq!(e.id(), "phase_changed");
    assert_eq!(r.ending("c"), (End::None, Alert::None, vec![]));
}

// CTDD: RG-208-28, arbitration 1
#[test]
fn a_merge_from_the_interface_closes_by_the_change_it_brought() {
    let at = |tag: &str, n: usize| {
        let r = real(tag);
        let (copy, head) = r.on_github();
        r.validated("c", n, &head);
        (r, copy, head)
    };
    let (r, _, head) = at("close-same", 6);
    r.forge_merges(&head, MERGE);
    assert_eq!(r.close(), Closed::Ended("c".into()));
    assert_eq!(r.ending("c"), (End::Ended, Alert::None, vec![]));

    let (r, copy, _) = at("close-after", 6);
    let head = commit(&copy, "g.txt", "pushed after the validation");
    r.push(&copy);
    r.forge_merges(&head, MERGE);
    assert_eq!(r.close(), Closed::Outside("c".into()));
    assert_eq!(r.ending("c"), bypassed("pr_patch_changed"));

    let (r, _, head) = at("close-moved", 6);
    r.forge_merges(&head, MERGE);
    r.moves_during_the_read("c");
    assert_eq!(r.close(), Closed::Failed("c".into()), "read out of date");
    assert_eq!(r.ending("c"), (End::None, Alert::None, vec![]));

    let (r, _, head) = at("close-open", 6);
    r.on_main(ForgeState::Open, &head);
    assert_eq!(r.close(), Closed::Failed("c".into()), "not merged");

    let (r, _, head) = at("close-early", 5);
    r.forge_merges(&head, MERGE);
    assert_eq!(r.close(), Closed::NotReady("c".into()), "a phase is left");
    assert_eq!(r.ending("c"), (End::None, Alert::None, vec![]));
}

impl Real {
    /// The go on a merge gesture deposited from `copy`, displayed as `head` into `branch`.
    fn go(&self, copy: &Path, head: &str, branch: &str) -> Result<Value, ActionError> {
        let s = |v: &str| Value::Str(v.into());
        let one = |v: &str| Value::List(vec![s(v)]);
        let args = object([
            ("title", s("Merge pull request 7")),
            ("tool", s("t")),
            ("repo", s(self.repo.to_str().unwrap())),
            ("copy", s(copy.to_str().unwrap())),
            ("scope", s("merge")),
            ("unblocks", Value::List(vec![])),
            ("object", one(&format!("code_review:{REVIEW_AT}"))),
        ]);
        let ctx = self.ctx();
        let run: LocalBoxFuture<'_, _> =
            self.agents.execute("agents.gesture.authorize", args, &ctx);
        let id = txt(&block_on(run).expect("ready").expect("deposited"), "id");
        let st = block_on(ctx.store.state("gesture", &id)).unwrap().unwrap();
        let fp = st.unwrap().text("fingerprint").unwrap();
        let kv = [
            ("id", &*id),
            ("fingerprint", &*fp),
            ("target_branch", branch),
            ("head", head),
        ];
        self.run("agents.gesture.grant", &kv)
    }
}

// CTDD: RG-208-34, RG-208-40, RG-208-41, review F4 and F5 of PR 2a
#[test]
fn a_merge_go_is_refused_unless_the_pull_request_is_the_validated_change() {
    let at = |tag: &str| {
        let r = real(tag);
        let (copy, head) = r.on_github();
        r.validated("c", 6, &head);
        r.on_main(ForgeState::Open, &head);
        (r, copy, head)
    };
    let id = |r: Result<Value, ActionError>| {
        let e = r.unwrap_err();
        (e.id().to_string(), e.message().to_string())
    };
    let (r, copy, head) = at("go-same");
    r.go(&copy, &head, "main").expect("the validated change");

    // main moves elsewhere and is merged into the branch: another head, the same change
    let gh = r.dir.join("gh");
    commit(&gh, "other.txt", "other");
    git(&gh, &["push", "-q", "origin", "main"]);
    git(&copy, &["fetch", "-q", "origin"]);
    git(&copy, &["merge", "-q", "--no-edit", "origin/main"]);
    r.push(&copy);
    let head = git(&copy, &["rev-parse", "HEAD"]);
    r.on_main(ForgeState::Open, &head);
    r.go(&copy, &head, "main").expect("only main moved");

    let head = commit(&copy, "g.txt", "pushed after the validation");
    r.push(&copy);
    r.on_main(ForgeState::Open, &head);
    let (what, why) = id(r.go(&copy, &head, "main"));
    assert_eq!(what, "pr_patch_changed", "{why}");

    // `main` and `release` at one commit: same head, same merge base, same patch
    let (r, copy, head) = at("go-release");
    git(&r.dir.join("gh"), &["push", "-q", "origin", "main:release"]);
    let mut o = ForgeObject {
        state: ForgeState::Open,
        version: 2,
        head: Some(head.clone()),
        base: Some("release".into()),
        passed: false,
    };
    r.forge.put(ForgeKind::Review, REVIEW_AT, o.clone());
    let (what, why) = id(r.go(&copy, &head, "release"));
    assert_eq!(what, "pr_patch_changed");
    assert!(why.contains("another branch"), "{why}");
    o.head = Some("f".repeat(40));
    o.base = Some("main".into());
    r.forge.put(ForgeKind::Review, REVIEW_AT, o);
    let (what, why) = id(r.go(&copy, &"f".repeat(40), "main"));
    assert_eq!(what, "pr_patch_changed", "a head no one can fetch");
    assert!(why.contains("fetch"), "{why}");

    let (r, copy, head) = at("go-moved");
    r.moves_during_the_read("c");
    let (what, why) = id(r.go(&copy, &head, "main"));
    assert_eq!(what, "phase_changed", "{why}");
}

// ST-223 RG-19: a merge from the pull request page reads the change too, as a gesture does
#[test]
fn the_cycle_refuses_a_pull_request_that_is_no_longer_the_validated_change() {
    let r = real("cycle-of");
    let (copy, first) = r.on_github();
    r.validated("c", 6, &first);
    let at = |head: &str, base: &str| {
        let o = ForgeObject {
            state: ForgeState::Open,
            version: 0,
            head: Some(head.into()),
            base: Some(base.into()),
            passed: false,
        };
        let ctx = r.ctx();
        let of = super::super::chantier::cycle_of(&ctx.store, REVIEW_AT, Some(&o));
        block_on(of).unwrap().unwrap().expect("a work item")
    };
    assert_eq!(at(&first, "main"), [""; 0]);
    let head = commit(&copy, "g.txt", "pushed after the validation");
    r.push(&copy);
    let why = at(&head, "main");
    assert_eq!(why.len(), 1, "{why:?}");
    assert!(why[0].contains("patch differs"), "{why:?}");
    let why = at(&"f".repeat(40), "main").join(" ");
    assert!(why.contains("fetch"), "{why}");
}

// CTDD: RG-208-42, RG-208-43, T-c
#[test]
fn a_changed_pull_request_is_shown_then_accepted_by_rebind() {
    let r = real("rebind");
    let (copy, first) = r.on_github();
    r.validated("c", 6, &first);
    r.on_main(ForgeState::Open, &first);
    let show = || r.run("agents.chantier.show", &[("chantier", "c")]).unwrap();
    let of = |v: &Value, k: &str| match v {
        Value::Object(o) => o.get(k).cloned(),
        _ => None,
    };
    let list = |v: &Value, k: &str| match of(v, k) {
        Some(Value::List(l)) => l,
        other => panic!("{k}: {other:?}"),
    };
    let ids = |v: &Value| -> Vec<String> {
        list(v, "actions")
            .iter()
            .map(|a| txt(a, "action"))
            .collect()
    };
    let s = show();
    assert_eq!(of(&s, "change"), None, "the validated change");
    assert!(!ids(&s).contains(&"rebind".into()));

    // main moves, is merged, and the merge brings one more line
    let gh = r.dir.join("gh");
    commit(&gh, "other.txt", "other");
    git(&gh, &["push", "-q", "origin", "main"]);
    let main = git(&gh, &["rev-parse", "main"]);
    git(&copy, &["fetch", "-q", "origin"]);
    git(&copy, &["merge", "-q", "--no-edit", "origin/main"]);
    let merge = git(&copy, &["rev-parse", "HEAD"]);
    let head = commit(&copy, "g.txt", "after");
    r.push(&copy);
    r.on_main(ForgeState::Open, &head);
    let e = r.go(&copy, &head, "main").unwrap_err();
    assert_eq!(e.id(), "pr_patch_changed");
    let s = show();
    let c = of(&s, "change").expect("it differs");
    let read = ["differs", "head", "base", "target"].map(|k| txt(&c, k));
    assert_eq!(read, ["patch", &head, &main, "main"]);
    let line = |l: &Value| (txt(l, "path"), txt(l, "side"), txt(l, "text"));
    let lines: Vec<_> = list(&c, "lines").iter().map(line).collect();
    assert_eq!(lines, [("g.txt".into(), "added".into(), "+after".into())]);
    let commit_of = |c: &Value| {
        (
            txt(c, "sha"),
            of(c, "merge"),
            txt(c, "session"),
            of(c, "fenced"),
        )
    };
    let yes = |b| Some(Value::Bool(b));
    let commits: Vec<_> = list(&c, "commits").iter().map(commit_of).collect();
    let by_s1 = |sha: &str, merge| (sha.to_string(), yes(merge), "s-1".to_string(), yes(false));
    assert_eq!(
        commits,
        [by_s1(&merge, true), by_s1(&head, false)],
        "not main's own commit"
    );
    assert_eq!(of(&c, "truncated"), yes(false));
    assert!(ids(&s).contains(&"rebind".into()));

    // each of what the pilot saw is checked, then the change is the validated one
    let rebind = |head: &str, base: &str, target: &str| {
        let kv = [
            ("chantier", "c"),
            ("head", head),
            ("base", base),
            ("target", target),
        ];
        r.run("agents.chantier.rebind", &kv)
    };
    for (h, b, t) in [
        (&*first, &*main, "main"),
        (&head, &first, "main"),
        (&head, &main, "release"),
    ] {
        assert_eq!(
            rebind(h, b, t).unwrap_err().id(),
            "phase_changed",
            "{h} {b} {t}"
        );
    }
    rebind(&head, &main, "main").expect("accepted");
    r.go(&copy, &head, "main").expect("the accepted change");
    let s = show();
    assert_eq!(of(&s, "change"), None);
    let last = list(&s, "history").pop().unwrap();
    assert_eq!(
        (txt(&last, "kind"), txt(&last, "by")),
        ("rebound".into(), "pilot".into())
    );
    assert_eq!(
        rebind(&head, &main, "main").unwrap_err().id(),
        "patch_unchanged"
    );
}

// CTDD: RG-208-42: the pull request is read before the lock
#[test]
fn a_rebind_of_an_item_that_moved_while_the_pull_request_was_read_is_refused() {
    let r = real("rebind-moved");
    let (copy, first) = r.on_github();
    r.validated("c", 6, &first);
    let head = commit(&copy, "g.txt", "after");
    r.push(&copy);
    r.on_main(ForgeState::Open, &head);
    r.moves_during_the_read("c");
    let base = git(&r.repo, &["rev-parse", "origin/main"]);
    let kv = [
        ("chantier", "c"),
        ("head", &*head),
        ("base", &*base),
        ("target", "main"),
    ];
    let e = r.run("agents.chantier.rebind", &kv).unwrap_err();
    assert_eq!(e.id(), "rev_stale");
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
            reader: Moving {
                inner: Shared(forge.clone()),
                during: Rc::default(),
            },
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

impl Real {
    /// The project's second repository, on another forge project.
    fn second_repo(&self) -> PathBuf {
        let other = self.dir.join("other");
        std::fs::create_dir_all(&other).unwrap();
        git(&other, &["init", "-q", "-b", "main"]);
        let url = "https://github.com/acme/other.git";
        git(&other, &["remote", "add", "origin", url]);
        other
    }

    /// A stopped session `id` of `c` on `repo`.
    fn session_on(&self, id: &str, c: &str, repo: &Path) {
        let ctx = self.ctx();
        let fields = [
            ("chantier", c),
            ("repo", repo.to_str().unwrap()),
            ("state", "stopped"),
            ("tool_ref", "fk"),
        ];
        let w: Vec<_> = fields
            .iter()
            .flat_map(|(k, v)| record("session", id, vec![(k, (*v).into())]))
            .collect();
        block_on(ctx.store.apply(&w)).unwrap().unwrap();
    }

    /// `c` kept on `repo`: its last hand-over is by `last` and records no change, the ones
    /// before it (the change among them) are by `first`.
    fn handed(&self, c: &str, first: &str, last: &str, repo: &Path) {
        let mut rec = self.rec(c);
        let mut subs: Vec<_> = rec
            .history
            .iter_mut()
            .filter(|e| e.kind == "submitted")
            .collect();
        let end = subs.pop().unwrap();
        (end.by, end.head, end.change) = (last.into(), String::new(), None);
        for e in subs {
            e.by = first.into();
        }
        let extra = vec![("repo", repo.display().to_string())];
        let ctx = self.ctx();
        block_on(ctx.store.apply(&writes(&scoped("p", c), &rec, extra)))
            .unwrap()
            .unwrap();
    }

    /// What the envelope checks before it runs the merge gesture `go` granted.
    fn take(&self, go: &Value) -> Result<(), ActionError> {
        let ctx = self.ctx();
        let id = txt(go, "id");
        let who = super::super::exec_ticket::for_call(&ctx.principal, &id, 0);
        let store = self.dir.join("s.db");
        block_on(self.agents.take(&ctx, &id, &who, &store))
            .expect("ready")
            .map(drop)
    }

    fn shown_change(&self, c: &str) -> Option<Value> {
        match self.run("agents.chantier.show", &[("chantier", c)]) {
            Ok(Value::Object(o)) => o.get("change").cloned(),
            other => panic!("show: {other:?}"),
        }
    }
}

/// Item `c` of a two-repository project: `code` was handed over by `s-1` from the merged
/// repository, `review` last by `s-b` from the other one, which is also the item's.
fn two_repositories(tag: &str) -> (Real, PathBuf, String) {
    let r = real(tag);
    let (copy, head) = r.on_github();
    r.validated("c", 6, &head);
    let other = r.second_repo();
    r.session_on("s-b", "c", &other);
    r.handed("c", "s-1", "s-b", &other);
    (r, copy, head)
}

// CTDD: ST-208 RG-208-28: the change is read where the session that submitted it worked
#[test]
fn a_later_phase_handed_over_from_another_repository_does_not_move_the_read() {
    let (r, _, head) = two_repositories("later-other-repo");
    r.forge_merges(&head, MERGE);
    assert_eq!(txt(&r.end("c"), "end"), "ended");
    assert_eq!(r.ending("c"), (End::Ended, Alert::None, vec![]));
}

// CTDD: ST-208 RG-208-28, RG-208-34: no record of that session, no other repository instead
#[test]
fn a_change_whose_submitter_has_no_record_is_unreadable_never_read_elsewhere() {
    let r = real("lost-submitter");
    let (copy, head) = r.on_github();
    r.validated("c", 6, &head);
    // the item's repository and the last submitter's could both read it
    r.handed("c", "s-gone", "s-1", &r.repo);
    r.on_main(ForgeState::Open, &head);
    let refused = r.go(&copy, &head, "main").unwrap_err();
    assert_eq!(refused.id(), "pr_patch_changed");
    r.forge_merges(&head, MERGE);
    assert_eq!(txt(&r.end("c"), "end"), "outside_cycle");
    assert_eq!(r.ending("c"), bypassed("patch_unreadable"));
}

// CTDD: ST-208 RG-208-40, RG-208-41, RG-208-43: two repositories, the go, `show` and `rebind`
#[test]
fn a_two_repository_item_reads_the_change_where_it_was_recorded_at_the_go_show_and_rebind() {
    let (r, copy, head) = two_repositories("two-repos-go");
    r.on_main(ForgeState::Open, &head);
    let go = r.go(&copy, &head, "main").expect("the validated change");
    // the reading at the run passes; this forge only reads, so the merge stops at its start
    assert_eq!(r.take(&go).unwrap_err().id(), "gesture_exec_unavailable");
    assert_eq!(r.shown_change("c"), None);

    let main = git(&r.repo, &["rev-parse", "origin/main"]);
    let pushed = commit(&copy, "g.txt", "pushed after the validation");
    r.push(&copy);
    r.on_main(ForgeState::Open, &pushed);
    let refused = r.go(&copy, &pushed, "main").unwrap_err();
    assert_eq!(refused.id(), "pr_patch_changed");
    let change = r.shown_change("c").expect("it differs");
    let read = ["differs", "head", "base", "target", "unreadable"].map(|k| txt(&change, k));
    assert_eq!(read, ["patch", &pushed, &main, "main", ""]);

    let seen = [
        ("chantier", "c"),
        ("head", &*pushed),
        ("base", &*main),
        ("target", "main"),
    ];
    r.run("agents.chantier.rebind", &seen).expect("accepted");
    assert_eq!(r.shown_change("c"), None);
    r.go(&copy, &pushed, "main").expect("the accepted change");
    r.forge_merges(&pushed, MERGE);
    assert_eq!(txt(&r.end("c"), "end"), "ended");
}
