//! Forge reads bound to the GitHub account of an environment, never the ambient `gh` login
//! (ST-148; `.ctdd/stories/ST-148/`).

use std::path::Path;

use anvil_core::{ForgeKind, ForgeObject, LocalBoxFuture, PortError, RecordId, Status, Store};
use anvil_memory::membership::Request;
use anvil_memory::record::Project;
use anvil_sources::forge::AccountForge;
use anvil_sqlite::SqliteStore;

use super::foundation::item_project::{Fact, resolve};
use super::foundation::memory::same_dir;
use crate::store::block_on;

/// Token of the account bound to `env`: the login of record `prs/account/<env>`, then
/// `token_of(login)`. `None` when no login is bound or the port fails.
pub(crate) fn account_token(
    store: &SqliteStore,
    env: &str,
    token_of: &dyn Fn(&str) -> Option<String>,
) -> Option<String> {
    let record = RecordId {
        module: "prs".into(),
        category: "account".into(),
        id: env.into(),
    };
    let state = block_on(store.state(&record)).ok()?.ok()??;
    let login = Some(state)
        .filter(|s| s.status == Status::Present)
        .and_then(|s| s.text("login"))?;
    token_of(&login)
}

/// `employer` or `personal` for the repository at `repo`; `None` when no declared project owns
/// it or its environment is neither.
pub(crate) fn environment_of(repo: &str, projects: &[Project]) -> Option<&'static str> {
    let fact = Fact {
        id: repo.into(),
        stored: None,
        gesture: Some(Request {
            id: repo.into(),
            verified: false,
            session_repo: None,
            declared_repo: repo.into(),
        }),
    };
    let row = resolve(&[fact], projects, &same_dir).remove(0);
    ["employer", "personal"]
        .into_iter()
        .find(|e| *e == row.environment)
}

/// The `gh` token of the account bound to `env` (`gh auth token --user` per call).
pub(crate) fn gh_token(store: &SqliteStore, env: &str, timeout_ms: u64) -> Option<String> {
    account_token(store, env, &|login| {
        use super::pulls::GhPulls;
        use anvil_prs::PullForge;
        GhPulls::new(timeout_ms, timeout_ms)
            .token(login)
            .ok()
            .map(|t| t.expose().to_string())
    })
}

/// A forge reading as the account of `env`; `None` without one.
pub(crate) fn forge_for(store: &SqliteStore, env: &str, timeout_ms: u64) -> Option<AccountForge> {
    let token = gh_token(store, env, timeout_ms)?;
    Some(AccountForge::new(timeout_ms, &token))
}

/// The fixed merge of a pull request, ready to start (ST-208 N-a).
#[derive(Clone, PartialEq, Eq)]
pub(crate) struct MergeCall {
    pub program: String,
    pub args: Vec<String>,
    /// The token it acts with, never written in `args`.
    pub token: String,
}

/// The forge of a work item's repository: its account is the one of the repository's environment
/// (ST-148). Any `Forge` is one that ignores the repository.
pub(crate) trait RepoForge {
    fn read<'a>(
        &'a self,
        repo: &'a str,
        kind: ForgeKind,
        locator: &'a str,
    ) -> LocalBoxFuture<'a, Result<ForgeObject, PortError>>;

    /// What merges the pull request `locator` at `head`, as the account of `repo`. Nothing runs.
    fn merge_call(&self, repo: &str, locator: &str, head: &str) -> Result<MergeCall, PortError>;

    /// What GitHub holds the merge into `branch` back for, checks apart. Another branch is an error.
    fn held_back(
        &self,
        repo: &str,
        locator: &str,
        branch: &str,
    ) -> Result<Option<anvil_prs::Refusal>, PortError>;
}

impl<F: anvil_core::Forge> RepoForge for F {
    fn read<'a>(
        &'a self,
        _repo: &'a str,
        kind: ForgeKind,
        locator: &'a str,
    ) -> LocalBoxFuture<'a, Result<ForgeObject, PortError>> {
        anvil_core::Forge::read(self, kind, locator)
    }

    fn merge_call(&self, _: &str, _: &str, _: &str) -> Result<MergeCall, PortError> {
        Err(PortError::Failed("this forge only reads".into()))
    }

    // it can start no merge
    fn held_back(
        &self,
        _: &str,
        _: &str,
        _: &str,
    ) -> Result<Option<anvil_prs::Refusal>, PortError> {
        Ok(None)
    }
}

/// Forge of the agents module and the exec envelope: each read finds the environment of the work
/// item's repository, then reads as its account (`ponytail:` one store open and one
/// `gh auth token` per read).
pub(crate) struct EnvForge {
    timeout_ms: u64,
}

impl EnvForge {
    pub(crate) fn new(timeout_ms: u64) -> Self {
        Self { timeout_ms }
    }

    fn no_account(repo: &str) -> PortError {
        PortError::Failed(format!("no GitHub account for {repo}"))
    }

    /// The token of the account of `repo`'s environment, as the store at `path` says.
    fn token_of(&self, path: &Path, repo: &str) -> Result<String, PortError> {
        let found = || {
            let store = crate::store::open_existing(path).ok().flatten()?;
            let projects = block_on(anvil_memory::ops::projects(&store)).ok()?.ok()?;
            let env = environment_of(repo, &projects)?;
            gh_token(&store, env, self.timeout_ms)
        };
        found().ok_or_else(|| Self::no_account(repo))
    }

    fn read_now(
        &self,
        repo: &str,
        kind: ForgeKind,
        locator: &str,
    ) -> Result<ForgeObject, PortError> {
        // ponytail: opens the store and runs `gh auth token` on every read; cache per call site if reads grow.
        let path = super::agents::store_path().map_err(|_| Self::no_account(repo))?;
        let token = self.token_of(&path, repo)?;
        let forge = AccountForge::new(self.timeout_ms, &token);
        block_on(anvil_core::Forge::read(&forge, kind, locator))
            .map_err(|_| Self::no_account(repo))?
    }
}

impl RepoForge for EnvForge {
    fn read<'a>(
        &'a self,
        repo: &'a str,
        kind: ForgeKind,
        locator: &'a str,
    ) -> LocalBoxFuture<'a, Result<ForgeObject, PortError>> {
        let r = self.read_now(repo, kind, locator);
        Box::pin(async move { r })
    }

    fn merge_call(&self, repo: &str, locator: &str, head: &str) -> Result<MergeCall, PortError> {
        let args = super::pulls::merge_argv(locator, head, None)?;
        let path = super::agents::store_path().map_err(|_| Self::no_account(repo))?;
        if crate::sandbox::is_sandbox(&path) {
            let why = "a sandbox store cannot reach the outside";
            return Err(PortError::Failed(why.into()));
        }
        Ok(MergeCall {
            program: "gh".into(),
            args,
            token: self.token_of(&path, repo)?,
        })
    }

    fn held_back(
        &self,
        repo: &str,
        locator: &str,
        branch: &str,
    ) -> Result<Option<anvil_prs::Refusal>, PortError> {
        use super::pulls::GhPulls;
        use anvil_prs::{PullForge, Token};
        let path = super::agents::store_path().map_err(|_| Self::no_account(repo))?;
        let token = Token::new(&self.token_of(&path, repo)?);
        let pr = GhPulls::new(self.timeout_ms, self.timeout_ms)
            .get(&token, locator)
            .map_err(|_| PortError::Failed("the pull request cannot be read".into()))?;
        if pr.base != branch {
            return Err(PortError::Failed("the pull request just moved".into()));
        }
        Ok(anvil_prs::held_back(&pr))
    }
}

#[cfg(test)]
#[path = "envforge_tests.rs"]
mod tests;
