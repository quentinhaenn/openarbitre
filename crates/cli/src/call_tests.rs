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
        let told = |name: &str, pr: &str| with_forge(name, asked(pr), &store);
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
