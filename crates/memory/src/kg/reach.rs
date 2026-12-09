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
    let _ = (principal, bound, environment, projects);
    todo!()
}

/// Whether `principal` may write into `scope`; `None` (no scope named) is always refused.
pub fn may_write(
    principal: &Principal,
    bound: Option<&str>,
    scope: Option<&Scope>,
) -> Result<(), Refusal> {
    let _ = (principal, bound, scope);
    todo!()
}
