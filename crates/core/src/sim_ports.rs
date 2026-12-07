//! Simulators of the shared ports, feature `sim` (ST-A1 specs RG-STA1-11.1).

use alloc::boxed::Box;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::cell::RefCell;

use crate::module::LocalBoxFuture;
use crate::ports::{Forge, ForgeKind, ForgeObject, ForgeState, Place, PortError, Repo};

#[derive(Debug, Default)]
struct Data {
    default_branch: String,
    head: String,
    clean: bool,
    protected: bool,
    ancestry: BTreeSet<(String, String)>,
    prints: BTreeMap<(Place, String), String>,
    worktrees: BTreeSet<String>,
    starts: BTreeMap<String, String>,
}

#[derive(Debug, Default)]
struct State {
    repos: BTreeMap<String, Data>,
    failures: BTreeMap<&'static str, PortError>,
}

/// In-memory `Repo`: repositories with a head, a clean flag, ancestry pairs, a protected flag,
/// fingerprints per place and worktrees; a failure can be injected per method.
#[derive(Debug, Default)]
pub struct SimRepo {
    state: RefCell<State>,
}

impl SimRepo {
    /// A repository `repo` on `default_branch` at commit `head`, clean, unprotected.
    pub fn add(&self, repo: &str, default_branch: &str, head: &str) {
        let data = Data {
            default_branch: default_branch.into(),
            head: head.into(),
            clean: true,
            ..Data::default()
        };
        self.state.borrow_mut().repos.insert(repo.into(), data);
    }

    fn edit(&self, repo: &str, f: impl FnOnce(&mut Data)) {
        let mut st = self.state.borrow_mut();
        f(st.repos.get_mut(repo).expect("a repository added first"));
    }

    pub fn set_head(&self, repo: &str, head: &str) {
        self.edit(repo, |d| d.head = head.into());
    }

    pub fn set_clean(&self, repo: &str, clean: bool) {
        self.edit(repo, |d| d.clean = clean);
    }

    pub fn set_protected(&self, repo: &str, protected: bool) {
        self.edit(repo, |d| d.protected = protected);
    }

    /// `ancestor` is an ancestor of `commit`.
    pub fn add_ancestry(&self, repo: &str, ancestor: &str, commit: &str) {
        self.edit(repo, |d| {
            d.ancestry.insert((ancestor.into(), commit.into()));
        });
    }

    pub fn set_fingerprint(&self, repo: &str, place: &Place, path: &str, fingerprint: &str) {
        self.edit(repo, |d| {
            d.prints
                .insert((place.clone(), path.into()), fingerprint.into());
        });
    }

    /// The commit the worktree `path` of `repo` was started at (`worktree_add_at`), if any.
    pub fn worktree_start(&self, repo: &str, path: &str) -> Option<String> {
        let st = self.state.borrow();
        st.repos.get(repo)?.starts.get(path).cloned()
    }

    /// The next call of `method` (`head`, `tracked_clean`, ...) returns `error`.
    pub fn fail_next(&self, method: &'static str, error: PortError) {
        self.state.borrow_mut().failures.insert(method, error);
    }

    /// The injected failure of `method`, else `f` on `repo`.
    fn call<'a, T: 'a>(
        &self,
        method: &'static str,
        repo: &str,
        f: impl FnOnce(&mut Data) -> Result<T, PortError>,
    ) -> LocalBoxFuture<'a, Result<T, PortError>> {
        let mut st = self.state.borrow_mut();
        let r = match st.failures.remove(method) {
            Some(e) => Err(e),
            None => st
                .repos
                .get_mut(repo)
                .ok_or(PortError::NotFound)
                .and_then(f),
        };
        Box::pin(core::future::ready(r))
    }
}

impl Repo for SimRepo {
    fn head<'a>(&'a self, repo: &'a str) -> LocalBoxFuture<'a, Result<String, PortError>> {
        self.call("head", repo, |d| Ok(d.head.clone()))
    }

    fn tracked_clean<'a>(&'a self, repo: &'a str) -> LocalBoxFuture<'a, Result<bool, PortError>> {
        self.call("tracked_clean", repo, |d| Ok(d.clean))
    }

    fn is_ancestor<'a>(
        &'a self,
        repo: &'a str,
        ancestor: &'a str,
        commit: &'a str,
    ) -> LocalBoxFuture<'a, Result<bool, PortError>> {
        self.call("is_ancestor", repo, |d| {
            Ok(ancestor == commit || d.ancestry.contains(&(ancestor.into(), commit.into())))
        })
    }

    fn on_protected_branch<'a>(
        &'a self,
        repo: &'a str,
    ) -> LocalBoxFuture<'a, Result<bool, PortError>> {
        self.call("on_protected_branch", repo, |d| Ok(d.protected))
    }

    fn fingerprints<'a>(
        &'a self,
        repo: &'a str,
        place: &'a Place,
        paths: &'a [String],
    ) -> LocalBoxFuture<'a, Result<BTreeMap<String, Option<String>>, PortError>> {
        self.call("fingerprints", repo, |d| {
            Ok(paths
                .iter()
                .map(|p| {
                    (
                        p.clone(),
                        d.prints.get(&(place.clone(), p.clone())).cloned(),
                    )
                })
                .collect())
        })
    }

    fn worktree_add<'a>(
        &'a self,
        repo: &'a str,
        path: &'a str,
        _branch: &'a str,
    ) -> LocalBoxFuture<'a, Result<(), PortError>> {
        self.call("worktree_add", repo, |d| {
            d.worktrees
                .insert(path.to_string())
                .then_some(())
                .ok_or_else(|| PortError::Failed(alloc::format!("{path} is already a worktree")))
        })
    }

    fn worktree_add_at<'a>(
        &'a self,
        repo: &'a str,
        path: &'a str,
        _branch: &'a str,
        start: &'a str,
    ) -> LocalBoxFuture<'a, Result<(), PortError>> {
        self.call("worktree_add_at", repo, |d| {
            if !d.worktrees.insert(path.to_string()) {
                return Err(PortError::Failed(alloc::format!(
                    "{path} is already a worktree"
                )));
            }
            if !start.is_empty() {
                d.starts.insert(path.to_string(), start.to_string());
            }
            Ok(())
        })
    }

    fn worktree_remove<'a>(
        &'a self,
        repo: &'a str,
        path: &'a str,
    ) -> LocalBoxFuture<'a, Result<(), PortError>> {
        self.call("worktree_remove", repo, |d| {
            d.starts.remove(path);
            d.worktrees
                .remove(path)
                .then_some(())
                .ok_or(PortError::NotFound)
        })
    }

    fn worktree_list<'a>(
        &'a self,
        repo: &'a str,
    ) -> LocalBoxFuture<'a, Result<Vec<String>, PortError>> {
        self.call("worktree_list", repo, |d| {
            Ok(d.worktrees.iter().cloned().collect())
        })
    }

    fn default_branch<'a>(
        &'a self,
        repo: &'a str,
    ) -> LocalBoxFuture<'a, Result<String, PortError>> {
        self.call("default_branch", repo, |d| Ok(d.default_branch.clone()))
    }
}

#[derive(Debug, Default)]
struct ForgeData {
    objects: BTreeMap<(ForgeKind, String), ForgeObject>,
    failure: Option<PortError>,
}

/// In-memory `Forge`: objects by `(kind, locator)`; the next `read` can be made to fail.
#[derive(Debug, Default)]
pub struct SimForge {
    state: RefCell<ForgeData>,
}

impl SimForge {
    /// Sets (or replaces) the object `(kind, locator)`.
    pub fn put(&self, kind: ForgeKind, locator: &str, object: ForgeObject) {
        let key = (kind, locator.to_string());
        self.state.borrow_mut().objects.insert(key, object);
    }

    /// Moves an existing object to `state` and bumps its version.
    pub fn set_state(&self, kind: ForgeKind, locator: &str, state: ForgeState) {
        let mut st = self.state.borrow_mut();
        let o = st
            .objects
            .get_mut(&(kind, locator.to_string()))
            .expect("an object put first");
        o.state = state;
        o.version += 1;
    }

    pub fn fail_next(&self, error: PortError) {
        self.state.borrow_mut().failure = Some(error);
    }
}

impl Forge for SimForge {
    fn read<'a>(
        &'a self,
        kind: ForgeKind,
        locator: &'a str,
    ) -> LocalBoxFuture<'a, Result<ForgeObject, PortError>> {
        let mut st = self.state.borrow_mut();
        let r = match st.failure.take() {
            Some(e) => Err(e),
            None => st
                .objects
                .get(&(kind, locator.to_string()))
                .cloned()
                .ok_or(PortError::NotFound),
        };
        Box::pin(core::future::ready(r))
    }
}
