//! Who reads and writes which scope (`kg-model.md` INV-KG-4; pilot decision on `LocalCli`).

use alloc::string::String;
use alloc::vec::Vec;

use arbitre_core::Principal;

use super::{Refusal, Scope};

pub const SCOPE_FORBIDDEN: &str = "kg_scope_forbidden";
pub const SCOPE_REQUIRED: &str = "kg_scope_required";

/// Scopes `principal` may read in `environment`, sorted. `bound` is the project an agent session
/// is bound to; `projects` the projects of the environment.
pub fn readable(
    principal: &Principal,
    bound: Option<&str>,
    environment: &str,
    projects: &[String],
) -> Vec<Scope> {
    let mut out = Vec::new();
    let names: Vec<&str> = match principal {
        Principal::Pilot | Principal::LocalCli => projects.iter().map(String::as_str).collect(),
        Principal::Agent { session: Some(_) } => bound.into_iter().collect(),
        Principal::Agent { session: None } | Principal::UntrustedClient => return out,
    };
    out.push(Scope::env(environment));
    out.extend(names.into_iter().map(|p| Scope::project(environment, p)));
    out.sort();
    out.dedup();
    out
}

/// Whether `principal` may write into `scope`; `None` (no scope named) is always refused.
pub fn may_write(
    principal: &Principal,
    bound: Option<&str>,
    scope: Option<&Scope>,
) -> Result<(), Refusal> {
    let Some(scope) = scope else {
        return Err(refusal(SCOPE_REQUIRED, "no scope named"));
    };
    let allowed = match principal {
        Principal::Pilot | Principal::LocalCli => true,
        Principal::Agent { session: Some(_) } => {
            scope.project.is_some() && scope.project.as_deref() == bound
        }
        Principal::Agent { session: None } | Principal::UntrustedClient => false,
    };
    if allowed {
        Ok(())
    } else {
        Err(refusal(
            SCOPE_FORBIDDEN,
            "scope outside the principal's reach",
        ))
    }
}

fn refusal(id: &'static str, detail: &str) -> Refusal {
    Refusal {
        id,
        detail: detail.into(),
    }
}
