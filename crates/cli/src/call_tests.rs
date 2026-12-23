//! ST-105 T-2 (CASE-105-4): `principal_of` maps each surface's author and session.

use anvil_core::{Author, Principal};

use super::principal_of;

fn agent(session: Option<&str>) -> Principal {
    Principal::Agent {
        session: session.map(Into::into),
    }
}

#[test]
fn principal_of_maps_surfaces() {
    for (author, session, want) in [
        (Author::CliUser, None, Principal::LocalCli),
        (Author::CliUser, Some(""), Principal::LocalCli),
        (Author::CliUser, Some("user"), agent(Some("user"))),
        (Author::Assistant, None, agent(None)),
        (Author::Assistant, Some("s1"), agent(Some("s1"))),
        (Author::UiUser, Some("x"), Principal::Pilot),
        (Author::UiUser, None, Principal::Pilot),
    ] {
        assert_eq!(
            principal_of(author, session.map(String::from)),
            want,
            "{author:?} {session:?}"
        );
    }
}

mod sandbox_cut {
    use std::collections::BTreeSet;

    use anvil_core::{ActionDescriptor, Author, LoggedAs, Principal, Schema};

    use crate::call::execute;
    use crate::clock::SystemClock;

    fn run(name: &str, sandbox: bool) -> Result<anvil_core::Value, anvil_core::ActionError> {
        let dir =
            std::env::temp_dir().join(format!("anvil-cut-{name}-{sandbox}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let db = if sandbox {
            assert_eq!(
                crate::sandbox::run(&["init", "--store", dir.to_str().unwrap()]),
                0
            );
            dir.join("anvil.db")
        } else {
            std::fs::create_dir_all(&dir).unwrap();
            dir.join("anvil.db")
        };
        let store = crate::store::open(&db).unwrap();
        let action = ActionDescriptor {
            name: name.into(),
            summary: "s".into(),
            input: Schema::Object(vec![]),
            output: Schema::Object(vec![]),
            mutating: true,
            logged_as: LoggedAs::None,
            requires_network: BTreeSet::new(),
            pilot_only: false,
        };
        execute(
            &action,
            anvil_core::Value::Object(Default::default()),
            Author::System,
            Principal::LocalCli,
            &crate::modules::all(),
            &store,
            &SystemClock,
        )
    }

    #[test]
    fn prs_refresh_in_a_sandbox_answers_sandbox_no_write() {
        assert_eq!(
            run("prs.refresh", true).unwrap_err().id(),
            "sandbox_no_write"
        );
    }

    #[test]
    fn calendar_refresh_in_a_sandbox_answers_sandbox_no_write() {
        assert_eq!(
            run("calendar.refresh", true).unwrap_err().id(),
            "sandbox_no_write"
        );
    }

    #[test]
    fn the_real_calendar_refresh_in_a_sandbox_answers_sandbox_no_write() {
        assert_eq!(
            run("plan.calendar.refresh", true).unwrap_err().id(),
            "sandbox_no_write"
        );
    }

    #[test]
    fn an_interpretation_in_a_sandbox_answers_sandbox_no_write() {
        assert_eq!(
            run("diff.interpret", true).unwrap_err().id(),
            "sandbox_no_write"
        );
    }

    #[test]
    fn a_real_store_is_not_cut() {
        for name in ["prs.refresh", "calendar.refresh", "plan.calendar.refresh"] {
            let id = run(name, false).err().map(|e| e.id().to_string());
            assert_ne!(id.as_deref(), Some("sandbox_no_write"), "{name}");
        }
    }
}

/// ST-206 PR 1: `declared()` runs inside `execute` for a session principal, whatever its card says.
mod st206_declared_in_execute {
    use std::path::{Path, PathBuf};
    use std::process::Command;

    use anvil_core::{Author, Principal, SimClock, Value, ready};
    use anvil_memory::ops::{self, Ctx};

    use crate::call::execute;
    use crate::clock::SystemClock;
    use crate::modules;

    fn git(dir: &Path, args: &[&str]) -> String {
        let o = Command::new("git")
            .current_dir(dir)
            .args([
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@t",
                "-c",
                "commit.gpgsign=false",
            ])
            .args(args)
            .output()
            .unwrap();
        assert!(o.status.success(), "git {args:?}");
        String::from_utf8_lossy(&o.stdout).trim().to_string()
    }

    fn repo(home: &Path, name: &str) -> (PathBuf, String) {
        let d = home.join(name);
        std::fs::create_dir_all(&d).unwrap();
        git(&d, &["init", "-q", "-b", "main"]);
        std::fs::write(d.join("AGENTS.md"), "hello\nworld\n").unwrap();
        git(&d, &["add", "-A"]);
        git(&d, &["commit", "-q", "-m", "c"]);
        let sha = git(&d, &["rev-parse", "HEAD"]);
        (d, sha)
    }

    fn obj(pairs: &[(&str, Value)]) -> Value {
        Value::Object(
            pairs
                .iter()
                .map(|(k, v)| (k.to_string(), v.clone()))
                .collect(),
        )
    }

    fn reads(repo: &str, rev: &str) -> [(&'static str, Value); 3] {
        let s = |x: &str| Value::Str(x.into());
        [
            (
                "repo.files",
                obj(&[("repo", s(repo)), ("rev", s(rev)), ("under", s(""))]),
            ),
            (
                "repo.file",
                obj(&[("repo", s(repo)), ("rev", s(rev)), ("path", s("AGENTS.md"))]),
            ),
            (
                "diff.excerpt",
                obj(&[
                    ("repo", s(repo)),
                    ("ref", s(rev)),
                    ("path", s("AGENTS.md")),
                    ("side", s("new")),
                    ("start", Value::Int(1)),
                    ("end", Value::Int(1)),
                    ("context", Value::Int(0)),
                ]),
            ),
        ]
    }

    fn as_session(
        store: &anvil_sqlite::SqliteStore,
        name: &str,
        input: Value,
    ) -> Result<Value, anvil_core::ActionError> {
        let m = modules::all();
        let catalog = modules::catalog(&m, |_| true).unwrap();
        let action = catalog.actions().iter().find(|a| a.name == name).unwrap();
        execute(
            action,
            input,
            Author::Assistant,
            Principal::Agent {
                session: Some("s-1".into()),
            },
            &m,
            store,
            &SystemClock,
        )
    }

    #[test]
    fn st206_a_session_is_refused_on_an_undeclared_repository_and_passes_on_a_declared_one() {
        let home =
            std::env::temp_dir().join(format!("anvil-st206-declared-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&home);
        std::fs::create_dir_all(&home).unwrap();
        let home = home.canonicalize().unwrap();
        let (declared, sha) = repo(&home, "declared");
        let (other, _) = repo(&home, "other");
        let store = crate::store::open(&home.join("anvil.db")).unwrap();
        let clock = SimClock::new(1_800_000_000_000);
        let ctx = Ctx::new(&clock, Author::UiUser, "declare");
        ready(ops::set_project(
            &store,
            &ctx,
            "p",
            "employer",
            &[declared.display().to_string()],
        ))
        .unwrap();

        for (name, input) in reads(&other.display().to_string(), "-x") {
            let e = as_session(&store, name, input).unwrap_err();
            assert_eq!(e.id(), "repo_not_declared", "{name}");
        }
        for (name, input) in reads(&declared.display().to_string(), &sha) {
            let r = as_session(&store, name, input);
            assert!(r.is_ok(), "{name}: {r:?}");
        }
    }
}

/// ST-209 RG-209-36: the repository rule of `law.verify`, per caller.
/// `execute` only ever gets a fixture repository here: without `repo` it would run on this one.
mod st209_verify_in_execute {
    use std::path::{Path, PathBuf};
    use std::process::Command;

    use anvil_core::{
        ActionError, Author, Category, Change, LocalChange, Principal, RecordId, SimClock, Store,
        Value, ready,
    };
    use anvil_memory::ops::{self, Ctx};
    use anvil_sqlite::SqliteStore;

    use crate::call::execute;
    use crate::clock::SystemClock;
    use crate::dispatch::{DispatchError, Dispatcher};
    use crate::modules;

    const TOKEN: &str = "kg-token";

    fn git(dir: &Path, args: &[&str]) {
        let o = Command::new("git")
            .current_dir(dir)
            .args(["-c", "user.name=t", "-c", "user.email=t@t"])
            .args(["-c", "commit.gpgsign=false"])
            .args(args)
            .output()
            .unwrap();
        assert!(o.status.success(), "git {args:?}");
    }

    /// An empty `laws/` and no `.spec`: a run that passes the rule runs no cargo and returns `Ok`.
    fn repo(home: &Path, name: &str) -> PathBuf {
        let d = home.join(name);
        std::fs::create_dir_all(d.join("laws")).unwrap();
        std::fs::write(d.join("laws/README.md"), "none\n").unwrap();
        git(&d, &["init", "-q", "-b", "main"]);
        git(&d, &["add", "-A"]);
        git(&d, &["commit", "-q", "-m", "c"]);
        d
    }

    fn worktree(of: &Path, home: &Path, name: &str) -> PathBuf {
        let d = home.join(name);
        git(
            of,
            &["worktree", "add", "-q", "-b", name, d.to_str().unwrap()],
        );
        d
    }

    struct Fx {
        store: SqliteStore,
        declared: PathBuf,
        /// Declared in project `q`.
        theirs: PathBuf,
        other: PathBuf,
        /// A registered worktree of `declared`, no session's copy.
        wt: PathBuf,
        mine: PathBuf,
        peer: PathBuf,
        their_copy: PathBuf,
        home: PathBuf,
    }

    fn fx(tag: &str) -> Fx {
        // SAFETY: the value never changes; only token-proving tests read it.
        unsafe { std::env::set_var("ANVIL_SESSION_TOKEN", TOKEN) };
        let home =
            std::env::temp_dir().join(format!("anvil-st209-verify-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&home);
        std::fs::create_dir_all(&home).unwrap();
        let home = home.canonicalize().unwrap();
        let (declared, theirs, other) = (
            repo(&home, "declared"),
            repo(&home, "theirs"),
            repo(&home, "other"),
        );
        let store = crate::store::open(&home.join("anvil.db")).unwrap();
        let clock = SimClock::new(1_800_000_000_000);
        let ctx = Ctx::new(&clock, Author::UiUser, "declare");
        for (name, r) in [("p", &declared), ("q", &theirs)] {
            let repos = [r.display().to_string()];
            ready(ops::set_project(&store, &ctx, name, "employer", &repos)).unwrap();
        }
        let f = Fx {
            wt: worktree(&declared, &home, "wt"),
            mine: worktree(&declared, &home, "mine"),
            peer: worktree(&declared, &home, "peer"),
            their_copy: worktree(&theirs, &home, "their-copy"),
            store,
            declared,
            theirs,
            other,
            home,
        };
        f.session("s-mine", &f.declared, &f.mine, TOKEN);
        f.session("s-peer", &f.declared, &f.peer, TOKEN);
        f.session("s-q", &f.theirs, &f.their_copy, TOKEN);
        f
    }

    impl Fx {
        /// A started session of `repo` whose working copy is `copy`.
        fn session(&self, id: &str, repo: &Path, copy: &Path, token: &str) {
            use sha2::{Digest, Sha256};
            use std::fmt::Write;
            let digest = Sha256::digest(token.as_bytes())
                .iter()
                .fold(String::new(), |mut a, b| {
                    let _ = write!(a, "{b:02x}");
                    a
                });
            let record = RecordId {
                module: "agents".into(),
                category: "session".into(),
                id: id.into(),
            };
            let changes: Vec<LocalChange> = [
                ("digest", digest.as_str()),
                ("role", "codeur"),
                ("repo", repo.to_str().unwrap()),
                ("copy", copy.to_str().unwrap()),
            ]
            .iter()
            .map(|(k, v)| LocalChange {
                record: record.clone(),
                change: Change::field(k, v.as_bytes()),
                author: Author::System,
            })
            .collect();
            crate::store::block_on(self.store.apply_local(1_000, &changes))
                .expect("poll")
                .expect("session record");
        }

        /// The role and card stamp the Dispatcher reads for session `id`.
        fn stamp(&self, id: &str, role: &str, card: &str) {
            if !["s-mine", "s-peer", "s-q"].contains(&id) {
                self.session(id, &self.declared, &self.mine, TOKEN);
            }
            let record = RecordId {
                module: "agents".into(),
                category: "session".into(),
                id: id.into(),
            };
            let changes = [("role", role), ("card", card)].map(|(k, v)| LocalChange {
                record: record.clone(),
                change: Change::field(k, v.as_bytes()),
                author: Author::System,
            });
            crate::store::block_on(self.store.apply_local(2_000, &changes))
                .expect("poll")
                .expect("card stamp");
        }

        fn input(&self, repo: Option<&Path>) -> Value {
            let target = self.home.join("law-target").display().to_string();
            let mut o = vec![("target_dir".to_string(), Value::Str(target))];
            if let Some(r) = repo {
                o.push(("repo".into(), Value::Str(r.display().to_string())));
            }
            Value::Object(o.into_iter().collect())
        }

        fn run(&self, who: &Principal, repo: &Path) -> Result<Value, ActionError> {
            self.act("law.verify", who, self.input(Some(repo)))
        }

        /// `law.compile` of `repo`, which writes its `.spec` files unless `check`.
        fn compile(&self, who: &Principal, repo: &Path, check: bool) -> Result<Value, ActionError> {
            let Value::Object(mut o) = self.input(Some(repo)) else {
                panic!("object")
            };
            o.remove("target_dir");
            o.insert("check".into(), Value::Bool(check));
            self.act("law.compile", who, Value::Object(o))
        }

        fn act(&self, name: &str, who: &Principal, input: Value) -> Result<Value, ActionError> {
            let m = modules::all();
            let catalog = modules::catalog(&m, |_| true).unwrap();
            let action = catalog.actions().iter().find(|a| a.name == name).unwrap();
            execute(
                action,
                input,
                who.author(),
                who.clone(),
                &m,
                &self.store,
                &SystemClock,
            )
        }

        /// The rule with `cwd` as the current directory and no `repo` input.
        fn from(&self, who: &Principal, cwd: &Path) -> Result<Option<String>, ActionError> {
            modules::repo::verifiable(&self.input(None), cwd, who, &self.store, &SystemClock)
        }

        /// Whether `law.verify` got as far as running tests, or wrote a verdict.
        fn ran(&self) -> bool {
            let records = crate::store::block_on(self.store.records("law", "verdict"))
                .expect("poll")
                .expect("records");
            self.home.join("law-target/law-hits").exists() || !records.is_empty()
        }

        fn refused(&self, who: &Principal, dir: &Path) {
            let e = self.run(who, dir).expect_err("refused");
            assert_eq!(e.id(), "repo_not_declared", "{who:?} {dir:?}");
            assert!(!self.ran(), "{who:?} {dir:?}");
            let e = self.from(who, dir).expect_err("refused from cwd");
            assert_eq!(e.id(), "repo_not_declared", "cwd {who:?} {dir:?}");
        }

        fn passes(&self, who: &Principal, dir: &Path) {
            let r = self.run(who, dir);
            assert!(r.is_ok(), "{who:?} {dir:?}: {r:?}");
            assert!(self.ran(), "a passing run reaches the tests");
            std::fs::remove_dir_all(self.home.join("law-target")).unwrap();
            let r = self.from(who, &dir.join("laws"));
            let top = (*who != Principal::LocalCli).then(|| dir.display().to_string());
            assert_eq!(r, Ok(top), "cwd {who:?} {dir:?}");
        }
    }

    fn agent(session: Option<&str>) -> Principal {
        Principal::Agent {
            session: session.map(Into::into),
        }
    }

    #[test]
    fn the_pilot_and_an_agent_without_session_verify_declared_repositories_and_their_worktrees() {
        let f = fx("declared");
        let clone = f.home.join("clone");
        let from = f.declared.to_str().unwrap();
        git(&f.home, &["clone", "-q", from, "clone"]);
        let forged = f.home.join("forged");
        std::fs::create_dir_all(forged.join("laws")).unwrap();
        let link = format!("gitdir: {}\n", f.declared.join(".git").display());
        std::fs::write(forged.join(".git"), link).unwrap();
        for who in [Principal::Pilot, agent(None), agent(Some("s-unstarted"))] {
            for dir in [&f.declared, &f.wt, &f.mine] {
                f.passes(&who, dir);
            }
            for dir in [&f.other, &clone, &forged] {
                f.refused(&who, dir);
            }
        }
    }

    #[test]
    fn a_session_verifies_its_own_working_copy_only() {
        let f = fx("session");
        let me = agent(Some("s-mine"));
        f.passes(&me, &f.mine);
        for dir in [
            &f.peer,
            &f.their_copy,
            &f.declared,
            &f.theirs,
            &f.wt,
            &f.other,
        ] {
            f.refused(&me, dir);
        }
    }

    #[test]
    fn a_session_copy_outside_its_project_is_refused() {
        let f = fx("project");
        // its own copy, but of the other project's repository, or of an undeclared one
        f.session("s-astray", &f.declared, &f.their_copy, TOKEN);
        f.refused(&agent(Some("s-astray")), &f.their_copy);
        f.session("s-lost", &f.other, &f.other, TOKEN);
        f.refused(&agent(Some("s-lost")), &f.other);
    }

    #[test]
    fn a_session_with_another_token_is_refused() {
        let f = fx("token");
        f.session("s-forged", &f.declared, &f.wt, "not-the-token");
        f.refused(&agent(Some("s-forged")), &f.wt);
    }

    #[test]
    fn without_repo_the_gate_applies_the_rule_to_the_current_directory() {
        let f = fx("cwd");
        // the test process runs in this crate, in no declared project of this store;
        // the gate alone: it runs no test
        for who in [Principal::Pilot, agent(None), agent(Some("s-mine"))] {
            let e =
                modules::repo::declared("law.verify", f.input(None), &f.store, &who, &SystemClock)
                    .expect_err("refused");
            assert_eq!(e.id(), "repo_not_declared", "{who:?}");
        }
    }

    #[test]
    fn the_directory_checked_is_the_one_the_action_gets() {
        let f = fx("pinned");
        let link = f.home.join("link");
        std::os::unix::fs::symlink(f.declared.join("laws"), &link).unwrap();
        let top = f.declared.display().to_string();
        let rule = |repo: &str, cwd: &Path| {
            let o = [("repo".to_string(), Value::Str(repo.into()))];
            let input = Value::Object(o.into_iter().collect());
            modules::repo::verifiable(&input, cwd, &Principal::Pilot, &f.store, &SystemClock)
        };
        // relative, subdirectory, symlink; an empty `repo` is no `repo`
        for (repo, cwd) in [
            ("declared", &f.home),
            ("declared/laws", &f.home),
            ("link", &f.home),
            ("", &f.declared.join("laws")),
        ] {
            assert_eq!(rule(repo, cwd), Ok(Some(top.clone())), "{repo:?} {cwd:?}");
        }
        assert_eq!(f.from(&Principal::Pilot, &link), Ok(Some(top.clone())));
        let gate = |who: &Principal| {
            modules::repo::declared(
                "law.verify",
                f.input(Some(&link)),
                &f.store,
                who,
                &SystemClock,
            )
        };
        assert_eq!(gate(&Principal::Pilot), Ok(f.input(Some(&f.declared))));
        // no limit, nothing rewritten
        assert_eq!(gate(&Principal::LocalCli), Ok(f.input(Some(&link))));
    }

    /// F7: through the Dispatcher, the role card answers first, then the repository rule.
    #[test]
    fn the_dispatcher_refuses_a_proven_session_on_another_copy() {
        let f = fx("dispatch");
        for id in ["s-mine", "s-writer"] {
            let role = if id == "s-writer" {
                "story-writer"
            } else {
                "codeur"
            };
            let card = anvil_agents::card::card_of(role, "").unwrap();
            f.stamp(id, role, &anvil_agents::card::digest(card));
        }
        let m = modules::all();
        let d = Dispatcher {
            modules: &m,
            store: &f.store,
            clock: &SystemClock,
            author: Author::Assistant,
        };
        let refusal = |id: &str| {
            let repo = Value::Str(f.peer.display().to_string());
            let input = Value::Object([("repo".to_string(), repo)].into());
            d.call(&agent(Some(id)), "law.verify", input)
                .map_err(DispatchError::into_action_error)
                .expect_err("refused")
                .id()
                .to_string()
        };
        // a card with `law.verify`: the repository rule answers
        assert_eq!(refusal("s-mine"), "repo_not_declared");
        // a card without it: refused before the repository is looked at
        assert_eq!(refusal("s-writer"), "role_forbidden");
        assert!(!f.ran());
    }

    /// G3: the project the copy was cut for, though the repository has moved since.
    #[test]
    fn a_session_answers_to_the_project_its_copy_was_cut_for() {
        let f = fx("cut");
        let data = f.home.display().to_string();
        let copy = PathBuf::from(anvil_agents::session::scoped_copy_path(
            &data, "p", "c", "s-cut",
        ));
        std::fs::create_dir_all(copy.parent().unwrap()).unwrap();
        git(
            &f.declared,
            &["worktree", "add", "-q", "-b", "cut", copy.to_str().unwrap()],
        );
        f.session("s-cut", &f.declared, &copy, TOKEN);
        let me = agent(Some("s-cut"));
        f.passes(&me, &copy);
        // `declared` leaves project `p` for project `q`
        let clock = SimClock::new(1_800_000_000_001);
        let ctx = Ctx::new(&clock, Author::UiUser, "move");
        for (name, repos) in [("p", vec![&f.other]), ("q", vec![&f.theirs, &f.declared])] {
            let repos: Vec<String> = repos.iter().map(|r| r.display().to_string()).collect();
            ready(ops::set_project(&f.store, &ctx, name, "employer", &repos)).unwrap();
        }
        f.refused(&me, &copy);
    }

    #[test]
    fn the_local_command_line_has_no_limit() {
        let f = fx("cli");
        f.passes(&Principal::LocalCli, &f.other);
    }

    /// `law.compile` writes in the repository: the rule of `law.verify` holds for it, per caller.
    #[test]
    fn law_compile_writes_only_where_law_verify_may_run() {
        let f = fx("compile");
        let law = "\\domain pricing\n\\rigor Std\n\n\\refusal REF-01 \"No discount above half\"\n\\when discount > 50%\n\\reject \\with discount\n";
        let code = "pub struct Quote { pub discount: u8 }\npub enum Refused { Discount }\n// CTDD: REF-01\n#[test]\nfn refused() {}\n";
        let manifest = "[package]\nname = \"pricing\"\nversion = \"0.1.0\"\n";
        let all = [
            &f.declared,
            &f.theirs,
            &f.other,
            &f.wt,
            &f.mine,
            &f.peer,
            &f.their_copy,
        ];
        for d in all {
            std::fs::write(d.join("laws/pricing.law"), law).unwrap();
            std::fs::create_dir_all(d.join("src")).unwrap();
            std::fs::write(d.join("Cargo.toml"), manifest).unwrap();
            std::fs::write(d.join("src/lib.rs"), code).unwrap();
        }
        let me = agent(Some("s-mine"));
        let refused = [
            (Principal::Pilot, &f.other),
            (agent(None), &f.other),
            (agent(Some("s-unstarted")), &f.other),
            (me.clone(), &f.declared),
            (me.clone(), &f.peer),
            (me.clone(), &f.their_copy),
            (me.clone(), &f.other),
        ];
        for (who, dir) in refused {
            for check in [false, true] {
                let e = f.compile(&who, dir, check).expect_err("refused");
                assert_eq!(e.id(), "repo_not_declared", "{who:?} {dir:?} {check}");
            }
            assert!(!dir.join("laws/pricing.spec").exists(), "{who:?} {dir:?}");
        }
        let passing = [
            (Principal::Pilot, &f.declared),
            (Principal::Pilot, &f.wt),
            (agent(None), &f.theirs),
            (me, &f.mine),
            (Principal::LocalCli, &f.other),
        ];
        for (who, dir) in passing {
            for check in [false, true] {
                f.compile(&who, dir, check)
                    .unwrap_or_else(|e| panic!("{who:?} {dir:?} {check}: {e:?}"));
                assert!(dir.join("laws/pricing.spec").exists(), "{who:?} {dir:?}");
            }
        }
    }

    /// Without `repo`, the current directory is held to the rule; what was checked is what runs.
    #[test]
    fn law_compile_without_repo_is_held_to_the_current_directory() {
        let f = fx("compile-cwd");
        let gate = |who: &Principal, repo: Option<&Path>| {
            let input = f.input(repo);
            modules::repo::declared("law.compile", input, &f.store, who, &SystemClock)
        };
        for who in [Principal::Pilot, agent(None), agent(Some("s-mine"))] {
            assert_eq!(gate(&who, None).unwrap_err().id(), "repo_not_declared");
        }
        let laws = f.declared.join("laws");
        assert_eq!(
            gate(&Principal::Pilot, Some(&laws)),
            Ok(f.input(Some(&f.declared)))
        );
        assert_eq!(gate(&Principal::LocalCli, None), Ok(f.input(None)));
    }

    #[test]
    fn law_check_reads_declared_repositories_only() {
        let f = fx("check");
        let m = modules::all();
        let catalog = modules::catalog(&m, |_| true).unwrap();
        let action = catalog.actions().iter().find(|a| a.name == "law.check");
        let action = action.unwrap();
        let input = |repo: Option<&Path>| {
            let mut o = vec![("domain", "nope"), ("text", "")];
            let repo = repo.map(|r| r.display().to_string());
            o.extend(repo.as_deref().map(|r| ("repo", r)));
            Value::Object(
                o.into_iter()
                    .map(|(k, v)| (k.to_string(), Value::Str(v.into())))
                    .collect(),
            )
        };
        assert!(anvil_core::conforms(&action.input, &input(Some(&f.declared))).is_ok());
        let missing = anvil_core::conforms(&action.input, &input(None)).unwrap_err();
        assert!(missing.contains("repo"), "{missing}");
        let check = |repo: &Path| {
            execute(
                action,
                input(Some(repo)),
                Author::UiUser,
                Principal::Pilot,
                &m,
                &f.store,
                &SystemClock,
            )
            .expect_err("refused")
        };
        for dir in [&f.other, &f.wt, &f.declared.join("laws")] {
            assert_eq!(check(dir).id(), "repo_not_declared", "{dir:?}");
        }
        // past the gate: the action's own refusal
        assert_eq!(check(&f.declared).id(), "domain_unknown");
    }

    #[test]
    fn law_verify_is_mutating_so_an_untrusted_client_is_refused() {
        let f = fx("untrusted");
        let m = modules::all();
        let d = Dispatcher {
            modules: &m,
            store: &f.store,
            clock: &SystemClock,
            author: Author::Assistant,
        };
        let input = Value::Object(
            [(
                "repo".to_string(),
                Value::Str(f.other.display().to_string()),
            )]
            .into(),
        );
        let refused = |action: &str, input: Value| {
            let e = d
                .call(&Principal::UntrustedClient, action, input)
                .map_err(DispatchError::into_action_error)
                .expect_err("refused");
            assert_eq!(
                (e.category(), e.id()),
                (Category::Refusal, "principal_forbidden"),
                "{action}"
            );
        };
        let Value::Object(mut check) = input.clone() else {
            panic!("object")
        };
        check.insert("check".into(), Value::Bool(true));
        refused("law.verify", input);
        // ST-209 G2: the flag is on the action, `check` or not
        refused("law.compile", Value::Object(check));
    }
}

/// ST-207 T-13: which action gets the model, and what the wiring tells `diff` (`02c_wave2b.md` I2, S1).
mod st207_interpret {
    use std::path::PathBuf;

    use anvil_core::{Author, Change, ModuleStore, Network, SimClock, Value, encode};
    use anvil_sqlite::SqliteStore;

    use crate::call::{AI_ACTIONS, ai_for_in};
    use crate::modules::{self, with_forge};
    use crate::store::block_on;

    #[test]
    fn only_the_interpretation_gets_a_model() {
        let mut with = vec![];
        let mut declared = vec![];
        for m in modules::all() {
            for a in m.actions() {
                if ai_for_in(&a.name, &AI_ACTIONS).is_some() {
                    with.push(a.name.clone());
                }
                if a.requires_network.contains(&Network::Ai) {
                    declared.push(a.name);
                }
            }
        }
        assert_eq!(with, ["diff.interpret"]);
        assert_eq!(declared, ["diff.interpret"]);
        assert!(ai_for_in("diff.interpret", &[]).is_none());
        assert!(ai_for_in("diff.interpret.x", &AI_ACTIONS).is_none());
    }

    fn open(tag: &str) -> (PathBuf, SqliteStore) {
        let dir = std::env::temp_dir().join(format!("anvil-forge-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let store = crate::store::open(&dir.join("s.db")).unwrap();
        (dir, store)
    }

    fn s(x: &str) -> Value {
        Value::Str(x.into())
    }

    fn obj(kv: &[(&str, Value)]) -> Value {
        Value::Object(kv.iter().map(|(k, v)| (k.to_string(), v.clone())).collect())
    }

    /// A snapshot as `prs.refresh` leaves it: `locator` at `head` on `main`.
    fn snapshot(store: &SqliteStore, env: &str, at: u64, locator: &str, head: &str) {
        let clock = SimClock::new(at);
        let view = ModuleStore::new(store, "prs", Author::System, &clock);
        let row = obj(&[
            ("locator", s(locator)),
            ("head", s(head)),
            ("base", s("main")),
            ("base_oid", s("b0")),
        ]);
        let body = encode(&obj(&[("prs", Value::List(vec![row]))]));
        let put = |category: &str, field: &str, text: &str| {
            let change = Change::field(field, text.as_bytes());
            (category.to_string(), env.to_string(), change)
        };
        block_on(view.apply(&[
            put("account", "login", "me"),
            put("snapshot", "account", "me"),
            put("snapshot", "body", &body),
            put("snapshot", "fetched_at", &at.to_string()),
        ]))
        .unwrap()
        .unwrap();
    }

    fn asked(pr: &str) -> Value {
        obj(&[
            ("pr", s(pr)),
            ("data_dir", s("/evil")),
            ("forge", obj(&[("head", s("evil"))])),
        ])
    }

    fn facts(head: &str) -> Value {
        obj(&[
            ("head", s(head)),
            ("base_ref", s("main")),
            ("base_oid", s("b0")),
        ])
    }

    #[test]
    fn the_wiring_replaces_what_the_caller_says_of_the_forge() {
        let (dir, store) = open("facts");
        let dir = s(&dir.to_string_lossy());
        // `prepared` is only for `diff.report`, and has its own test (ST-225)
        let told = |name: &str, pr: &str| {
            let Value::Object(mut m) = with_forge(name, asked(pr), &store) else {
                panic!()
            };
            assert_eq!(m.remove("prepared").is_some(), name == "diff.report");
            Value::Object(m)
        };
        assert_eq!(
            told("diff.report", "o/r#7"),
            obj(&[("pr", s("o/r#7")), ("data_dir", dir.clone())])
        );
        snapshot(&store, "employer", 5_000, "O/r#7", "h-old");
        snapshot(&store, "personal", 6_000, "o/R#7", "h-new");
        for name in ["diff.report", "diff.interpret"] {
            let want = [
                ("pr", s("o/r#7")),
                ("data_dir", dir.clone()),
                ("forge", facts("h-new")),
            ];
            assert_eq!(told(name, "o/r#7"), obj(&want), "{name}");
        }
        assert_eq!(
            told("diff.report", "o/r#8"),
            obj(&[("pr", s("o/r#8")), ("data_dir", dir)])
        );
        assert_eq!(told("diff.summary", "o/r#7"), asked("o/r#7"));
    }

    #[test]
    fn a_snapshot_of_another_login_says_nothing() {
        let (_, store) = open("login");
        snapshot(&store, "personal", 6_000, "o/r#7", "h1");
        let clock = SimClock::new(7_000);
        let view = ModuleStore::new(&store, "prs", Author::System, &clock);
        let change = Change::field("login", b"someone-else");
        block_on(view.apply(&[("account".into(), "personal".into(), change)]))
            .unwrap()
            .unwrap();
        let Value::Object(m) = with_forge("diff.report", asked("o/r#7"), &store) else {
            panic!()
        };
        assert_eq!(m.get("forge"), None);
    }
}

/// A store opened as a copy: its original lies beside it.
fn a_copy(tag: &str) -> (std::path::PathBuf, anvil_sqlite::SqliteStore) {
    let dir = std::env::temp_dir().join(format!("anvil-copy-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let copy = dir.join("copy.db");
    let original = crate::store::open(&dir.join("anvil.db")).unwrap();
    original.backup_to(&copy).unwrap();
    let store = crate::store::open(&copy).unwrap();
    (dir, store)
}

/// ST-243 step 0: the check is at the one door, so an action added later meets it too.
#[test]
fn every_writing_action_of_the_catalogue_is_refused_on_a_copy() {
    let (dir, store) = a_copy("door");
    let modules = crate::modules::all();
    let catalog = crate::modules::catalog(&modules, |_| true).expect("catalogue");
    let mut seen = 0;
    for a in catalog.actions().iter().filter(|a| a.mutating) {
        if a.name == "anvil.store.adopt" {
            continue;
        }
        seen += 1;
        let e = crate::call::execute(
            a,
            anvil_core::Value::Object(Default::default()),
            Author::System,
            Principal::Pilot,
            &modules,
            &store,
            &crate::clock::SystemClock,
        );
        assert_eq!(e.expect_err(&a.name).id(), "store_is_copy", "{}", a.name);
    }
    assert!(seen > 50, "{seen} writing actions");
    let _ = std::fs::remove_dir_all(&dir);
}

/// The second lock: an action wrongly declared as reading still writes nothing in a copy.
#[test]
fn a_direct_write_in_a_copy_fails() {
    let (dir, store) = a_copy("lock");
    let write = anvil_core::LocalChange {
        record: anvil_core::RecordId {
            module: "seed".into(),
            category: "item".into(),
            id: "a".into(),
        },
        change: anvil_core::Change::field("v", b"1"),
        author: Author::System,
    };
    let r =
        crate::store::block_on(anvil_core::Store::apply_local(&store, 1_000, &[write])).unwrap();
    assert!(matches!(r, Err(anvil_core::ApplyError::Store(_))), "{r:?}");
    let _ = std::fs::remove_dir_all(&dir);
}
