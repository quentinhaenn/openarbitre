//! Forge reads bound to the GitHub account of an environment, never the ambient `gh` login
//! (ST-148; `.ctdd/stories/ST-148/`).

use arbitre_memory::record::Project;
use arbitre_sources::forge::AccountForge;
use arbitre_sqlite::SqliteStore;

/// Token of the account bound to `env`: the login of record `prs/account/<env>`, then
/// `token_of(login)`. `None` when no login is bound or the port fails.
pub(crate) fn account_token(
    _store: &SqliteStore,
    _env: &str,
    _token_of: &dyn Fn(&str) -> Option<String>,
) -> Option<String> {
    todo!("ST-148 T-2")
}

/// `employer` or `personal` for the repository at `repo`; `None` when no declared project owns
/// it or its environment is neither.
pub(crate) fn environment_of(_repo: &str, _projects: &[Project]) -> Option<&'static str> {
    todo!("ST-148 T-2")
}

/// A forge reading as the account of `env` (`gh auth token --user` per call); `None` without one.
pub(crate) fn forge_for(
    _store: &SqliteStore,
    _env: &str,
    _timeout_ms: u64,
) -> Option<AccountForge> {
    todo!("ST-148 T-2")
}

#[cfg(test)]
#[path = "envforge_tests.rs"]
mod tests;
