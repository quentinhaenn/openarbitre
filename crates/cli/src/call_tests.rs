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
