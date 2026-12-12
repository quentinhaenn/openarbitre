//! ST-105 T-2 (CASE-105-4): `principal_of` maps each surface's author and session.

use arbitre_core::{Author, Principal};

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

    use arbitre_core::{ActionDescriptor, Author, LoggedAs, Principal, Schema};

    use crate::call::execute;
    use crate::clock::SystemClock;

    fn run(name: &str, sandbox: bool) -> Result<arbitre_core::Value, arbitre_core::ActionError> {
        let dir = std::env::temp_dir().join(format!(
            "arbitre-cut-{name}-{sandbox}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        let db = if sandbox {
            assert_eq!(
                crate::sandbox::run(&["init", "--store", dir.to_str().unwrap()]),
                0
            );
            dir.join("arbitre.db")
        } else {
            std::fs::create_dir_all(&dir).unwrap();
            dir.join("arbitre.db")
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
            arbitre_core::Value::Object(Default::default()),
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
    fn a_real_store_is_not_cut() {
        for name in ["prs.refresh", "calendar.refresh", "plan.calendar.refresh"] {
            let id = run(name, false).err().map(|e| e.id().to_string());
            assert_ne!(id.as_deref(), Some("sandbox_no_write"), "{name}");
        }
    }
}
