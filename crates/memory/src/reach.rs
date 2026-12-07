//! The read rule: which scope a caller may use (RG-ST55-2.1, INV-ST55-1).

use alloc::format;

use arbitre_core::ActionError;

use crate::record::Scope;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Access {
    Read,
    Write,
}

/// A bound caller (a launched session proven by its token) writes its own scope and reads it plus
/// the global scope of its environment; any other caller is not limited here.
pub fn allowed(
    bound: Option<&Scope>,
    requested: &Scope,
    access: Access,
) -> Result<(), ActionError> {
    let Some(own) = bound else {
        return Ok(());
    };
    if requested == own || (access == Access::Read && *requested == Scope::global(&own.environment))
    {
        return Ok(());
    }
    Err(ActionError::refusal(
        "memory_scope_forbidden",
        format!(
            "this session writes the memory of {:?} and reads it with the global notes",
            own.project
        ),
    ))
}

/// My agent (ST-71): reads any one scope, writes none.
pub fn everywhere(_requested: &Scope, access: Access) -> Result<(), ActionError> {
    match access {
        Access::Read => Ok(()),
        Access::Write => Err(ActionError::refusal(
            "memory_scope_forbidden",
            "my agent reads every scope and writes none",
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scope(p: &str, e: &str) -> Scope {
        Scope {
            project: p.into(),
            environment: e.into(),
        }
    }

    fn denied(bound: &Scope, req: &Scope, a: Access) -> bool {
        allowed(Some(bound), req, a).is_err_and(|e| e.id() == "memory_scope_forbidden")
    }

    #[test]
    fn bound_session_scopes() {
        let a = scope("A", "employer");
        for acc in [Access::Read, Access::Write] {
            assert!(allowed(Some(&a), &a, acc).is_ok());
            assert!(denied(&a, &scope("B", "employer"), acc));
            assert!(denied(&a, &scope("A", "personal"), acc));
        }
        assert!(allowed(Some(&a), &Scope::global("employer"), Access::Read).is_ok());
        assert!(denied(&a, &Scope::global("personal"), Access::Read));
        assert!(denied(&a, &Scope::global("employer"), Access::Write));
    }

    #[test]
    fn everywhere_reads_every_scope_and_writes_none() {
        for s in [
            scope("A", "employer"),
            scope("P", "personal"),
            Scope::global("employer"),
            Scope::global("personal"),
        ] {
            assert!(everywhere(&s, Access::Read).is_ok());
            let e = everywhere(&s, Access::Write).unwrap_err();
            assert_eq!(e.id(), "memory_scope_forbidden");
        }
    }

    #[test]
    fn unbound_caller_is_not_limited() {
        for acc in [Access::Read, Access::Write] {
            assert!(allowed(None, &scope("B", "personal"), acc).is_ok());
            assert!(allowed(None, &Scope::global("employer"), acc).is_ok());
        }
    }

    #[test]
    fn bound_write_reaches_exactly_one_scope() {
        let a = scope("A", "employer");
        let all = [
            a.clone(),
            scope("B", "employer"),
            scope("A", "personal"),
            Scope::global("employer"),
            Scope::global("personal"),
        ];
        let ok: alloc::vec::Vec<_> = all
            .iter()
            .filter(|s| allowed(Some(&a), s, Access::Write).is_ok())
            .collect();
        assert_eq!(ok, [&a]);
    }
}
