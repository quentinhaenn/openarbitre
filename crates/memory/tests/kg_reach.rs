//! ST-120 T-4 red tests: read and write scopes per principal (INV-KG-4; pilot decision on
//! `LocalCli`, `.ctdd/cadre/refonte-3-epics.md`). Locked: a coder never edits them.

use arbitre_core::Principal;
use arbitre_memory::kg::Scope;
use arbitre_memory::kg::reach::{SCOPE_FORBIDDEN, SCOPE_REQUIRED, may_write, readable};

fn projects() -> Vec<String> {
    vec!["P".into(), "Q".into()]
}

fn agent() -> Principal {
    Principal::Agent {
        session: Some("s1".into()),
    }
}

fn env() -> Scope {
    Scope::env("employer")
}

fn p() -> Scope {
    Scope::project("employer", "P")
}

fn q() -> Scope {
    Scope::project("employer", "Q")
}

#[test]
fn readable_scopes_per_principal() {
    let all = vec![env(), p(), q()];
    let cases: [(Principal, Option<&str>, Vec<Scope>); 6] = [
        (Principal::Pilot, None, all.clone()),
        (Principal::LocalCli, None, all),
        (agent(), Some("P"), vec![env(), p()]),
        (agent(), None, vec![env()]),
        (Principal::Agent { session: None }, Some("P"), vec![]),
        (Principal::UntrustedClient, None, vec![]),
    ];
    for (who, bound, want) in cases {
        assert_eq!(
            readable(&who, bound, "employer", &projects()),
            want,
            "{who:?} {bound:?}"
        );
    }
}

/// `(principal, bound project, scope written, refusal id)`.
type WriteCase = (
    Principal,
    Option<&'static str>,
    Option<Scope>,
    Option<&'static str>,
);

#[test]
fn writable_scopes_per_principal() {
    let id = |r: Result<(), arbitre_memory::kg::Refusal>| r.err().map(|e| e.id);
    let cases: [WriteCase; 13] = [
        (Principal::Pilot, None, Some(p()), None),
        (Principal::Pilot, None, Some(env()), None),
        (Principal::Pilot, None, None, Some(SCOPE_REQUIRED)),
        (Principal::LocalCli, None, Some(q()), None),
        (Principal::LocalCli, None, Some(env()), None),
        (Principal::LocalCli, None, None, Some(SCOPE_REQUIRED)),
        (agent(), Some("P"), Some(p()), None),
        (agent(), Some("P"), Some(env()), Some(SCOPE_FORBIDDEN)),
        (agent(), Some("P"), Some(q()), Some(SCOPE_FORBIDDEN)),
        (agent(), Some("P"), None, Some(SCOPE_REQUIRED)),
        (agent(), None, Some(env()), Some(SCOPE_FORBIDDEN)),
        (
            Principal::Agent { session: None },
            Some("P"),
            Some(p()),
            Some(SCOPE_FORBIDDEN),
        ),
        (
            Principal::UntrustedClient,
            None,
            Some(p()),
            Some(SCOPE_FORBIDDEN),
        ),
    ];
    for (who, bound, scope, want) in cases {
        assert_eq!(
            id(may_write(&who, bound, scope.as_ref())),
            want,
            "{who:?} {bound:?} {scope:?}"
        );
    }
}
