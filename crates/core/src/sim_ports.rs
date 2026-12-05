//! Simulators of the shared ports, feature `sim` (ST-A1 specs RG-STA1-11.1).

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;
use core::cell::RefCell;

use crate::module::LocalBoxFuture;
use crate::ports::{Place, PortError, Repo};

#[derive(Debug, Default)]
struct SimRepoState {
    _todo: BTreeMap<String, String>,
}

/// In-memory `Repo`: repositories with a head, a clean flag, ancestry pairs, a protected flag,
/// fingerprints per place and worktrees; a failure can be injected per method.
#[derive(Debug, Default)]
pub struct SimRepo {
    _state: RefCell<SimRepoState>,
}

impl SimRepo {
    /// A repository `repo` on `default_branch` at commit `head`, clean, unprotected.
    pub fn add(&self, _repo: &str, _default_branch: &str, _head: &str) {
        todo!("T-6: SimRepo::add, RG-STA1-11.1")
    }

    pub fn set_head(&self, _repo: &str, _head: &str) {
        todo!("T-6: SimRepo::set_head, RG-STA1-11.1")
    }

    pub fn set_clean(&self, _repo: &str, _clean: bool) {
        todo!("T-6: SimRepo::set_clean, RG-STA1-11.1")
    }

    pub fn set_protected(&self, _repo: &str, _protected: bool) {
        todo!("T-6: SimRepo::set_protected, RG-STA1-11.1")
    }

    /// `ancestor` is an ancestor of `commit`.
    pub fn add_ancestry(&self, _repo: &str, _ancestor: &str, _commit: &str) {
        todo!("T-6: SimRepo::add_ancestry, RG-STA1-11.1")
    }

    pub fn set_fingerprint(&self, _repo: &str, _place: &Place, _path: &str, _fingerprint: &str) {
        todo!("T-6: SimRepo::set_fingerprint, RG-STA1-11.1")
    }

    /// The next call of `method` (`head`, `tracked_clean`, ...) returns `error`.
    pub fn fail_next(&self, _method: &'static str, _error: PortError) {
        todo!("T-6: SimRepo::fail_next, RG-STA1-11.1")
    }
}

macro_rules! todo_repo {
    ($($name:ident($($arg:ident: $ty:ty),*) -> $ret:ty;)*) => {$(
        fn $name<'a>(&'a self, repo: &'a str $(, $arg: $ty)*) -> LocalBoxFuture<'a, Result<$ret, PortError>> {
            let _ = (repo $(, $arg)*);
            todo!("T-6: SimRepo::{}, RG-STA1-11.1", stringify!($name))
        }
    )*};
}

impl Repo for SimRepo {
    todo_repo! {
        head() -> String;
        tracked_clean() -> bool;
        is_ancestor(ancestor: &'a str, commit: &'a str) -> bool;
        on_protected_branch() -> bool;
        fingerprints(place: &'a Place, paths: &'a [String]) -> BTreeMap<String, Option<String>>;
        worktree_add(path: &'a str, branch: &'a str) -> ();
        worktree_remove(path: &'a str) -> ();
        worktree_list() -> Vec<String>;
        default_branch() -> String;
    }
}
