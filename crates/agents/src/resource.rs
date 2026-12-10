//! What a work item created, and what may be returned (ST-39 RG-ST39-3.x, 4.x). Pure rules and
//! the `Kind` port; the real kinds live in the wiring. Specs: `.ctdd/stories/ST-39/02_specs.md`.

use std::path::{Component, Path, PathBuf};

use arbitre_core::LocalBoxFuture;

use crate::session::{State, valid_name};

/// Why a resource is kept.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reason {
    NotProven,
    Unreadable,
    Changes,
    GoAuthorized,
    GoRunning,
    SessionLive,
    Shared,
    NoRule,
}

impl Reason {
    pub fn as_str(self) -> &'static str {
        match self {
            Reason::NotProven => "not_proven",
            Reason::Unreadable => "unreadable",
            Reason::Changes => "changes",
            Reason::GoAuthorized => "go_authorized",
            Reason::GoRunning => "go_running",
            Reason::SessionLive => "session_live",
            Reason::Shared => "shared",
            Reason::NoRule => "no_rule",
        }
    }

    /// RG-ST39-4.4: the pilot's accord covers these; every other reason is a hard refusal.
    pub fn covered(self) -> bool {
        matches!(
            self,
            Reason::NotProven | Reason::GoAuthorized | Reason::NoRule
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    Recoverable,
    Kept(Reason),
}

/// One thing a work item created. `size` is `None` when unknown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resource {
    pub kind: &'static str,
    pub id: String,
    pub chantiers: Vec<String>,
    pub size: Option<u64>,
}

/// The inventory of a kind cannot be read: its resources are unknown, never "none".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unavailable;

/// A kind of resource. The end rules take only `verdict` and `release`; a kind that gives no
/// rule is `kept(no_rule)` and cannot be released.
pub trait Kind {
    fn name(&self) -> &'static str;
    fn inventory<'a>(
        &'a self,
        chantier: &'a str,
    ) -> LocalBoxFuture<'a, Result<Vec<Resource>, Unavailable>>;
    /// Judged from the facts read now.
    fn verdict<'a>(&'a self, _: &'a Resource) -> LocalBoxFuture<'a, Verdict> {
        Box::pin(async { Verdict::Kept(Reason::NoRule) })
    }
    /// Idempotent: absent is `Ok`. `Err` says why it stays.
    fn release<'a>(&'a self, _: &'a Resource) -> LocalBoxFuture<'a, Result<(), Reason>> {
        Box::pin(async { Err(Reason::NoRule) })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Go {
    None,
    Authorized,
    Executing,
}

/// The state of the main review of the copy's work item, per the forge.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Merge {
    NoReview,
    NotMerged,
    Merged,
    Unreadable,
}

/// Where the copy's head stands against the review head.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Head {
    Equal,
    Ancestor,
    Other,
    Unreadable,
}

/// Facts about a copy; `clean` is `None` when git could not say (tracked files only).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CopyFacts {
    pub clean: Option<bool>,
    pub merge: Merge,
    pub head: Head,
    pub go: Go,
    pub session_live: bool,
}

/// RG-ST39-4.1 as a truth table. Hard refusals come first so a covered reason never hides one.
pub fn copy_verdict(f: &CopyFacts) -> Verdict {
    use Reason::*;
    let kept = Verdict::Kept;
    if f.go == Go::Executing {
        return kept(GoRunning);
    }
    if f.session_live {
        return kept(SessionLive);
    }
    match f.clean {
        Some(false) => return kept(Changes),
        None => return kept(Unreadable),
        Some(true) => {}
    }
    if f.merge == Merge::Unreadable {
        return kept(Unreadable);
    }
    if f.go == Go::Authorized {
        return kept(GoAuthorized);
    }
    if f.merge != Merge::Merged {
        return kept(NotProven);
    }
    match f.head {
        Head::Equal | Head::Ancestor => Verdict::Recoverable,
        Head::Other => kept(NotProven),
        Head::Unreadable => kept(Unreadable),
    }
}

/// RG-ST39-4.2: stopped, or never started in the tool; a live or unknown session is kept.
pub fn session_verdict(state: Option<State>, has_tool_ref: bool) -> Verdict {
    match (has_tool_ref, state) {
        (false, _) | (_, Some(State::Stopped | State::NotFound)) => Verdict::Recoverable,
        _ => Verdict::Kept(Reason::SessionLive),
    }
}

/// RG-ST39-4.7: some work item of the resource has not ended.
pub fn shared(r: &Resource, ended: &dyn Fn(&str) -> bool) -> bool {
    r.chantiers.iter().any(|c| !ended(c))
}

/// Sum of the known sizes.
pub fn space(rs: &[Resource]) -> u64 {
    rs.iter().filter_map(|r| r.size).sum()
}

/// The two paths name the same place once symbolic links are resolved (`/var`, `/private/var`).
pub fn same_path(a: &str, b: &str) -> bool {
    canonical(Path::new(a)) == canonical(Path::new(b))
}

/// The path with its longest existing prefix resolved (symbolic links, `/private/var`).
fn canonical(p: &Path) -> PathBuf {
    let mut rest = Vec::new();
    let mut cur = p;
    loop {
        if let Ok(c) = cur.canonicalize() {
            return rest.iter().rev().fold(c, |acc, part| acc.join(part));
        }
        match (cur.parent(), cur.file_name()) {
            (Some(parent), Some(name)) => {
                rest.push(name.to_owned());
                cur = parent;
            }
            _ => return p.to_path_buf(),
        }
    }
}

/// RG-ST39-3.1: the work item whose directory `<data>/worktrees/<c>/` contains `path`.
pub fn chantier_of_path(data: &str, path: &str) -> Option<String> {
    if Path::new(path)
        .components()
        .any(|c| c == Component::ParentDir)
    {
        return None;
    }
    let root = canonical(&Path::new(data).join("worktrees"));
    let below = canonical(Path::new(path));
    let first = below.strip_prefix(&root).ok()?.components().next()?;
    let name = first.as_os_str().to_str()?;
    valid_name(name).then(|| name.to_string())
}

/// `chantier_of_path` that also returns the optional `p-<16hex>` first component (ST-134).
pub fn scoped_chantier_of_path(data: &str, path: &str) -> Option<(Option<String>, String)> {
    if Path::new(path)
        .components()
        .any(|c| c == Component::ParentDir)
    {
        return None;
    }
    let root = canonical(&Path::new(data).join("worktrees"));
    let below = canonical(Path::new(path));
    let mut parts = below.strip_prefix(&root).ok()?.components();
    let first = parts.next()?.as_os_str().to_str()?;
    let (project, name) = if crate::key::is_prefix(first) {
        (Some(first.to_string()), parts.next()?.as_os_str().to_str()?)
    } else {
        (None, first)
    };
    valid_name(name).then(|| (project, name.to_string()))
}

/// What `release_pass` did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pass {
    pub released: Vec<Resource>,
    pub kept: Vec<(Resource, Reason)>,
}

/// RG-ST39-4.5: for each resource, read the verdict now, release it or keep it; a failure of one
/// never stops the others. With `accord`, the covered reasons are released too (RG-ST39-4.4).
pub async fn release_pass(
    kind: &dyn Kind,
    resources: &[Resource],
    ended: &dyn Fn(&str) -> bool,
    accord: bool,
) -> Pass {
    let mut pass = Pass {
        released: Vec::new(),
        kept: Vec::new(),
    };
    for r in resources {
        let verdict = match shared(r, ended) {
            true => Verdict::Kept(Reason::Shared),
            false => kind.verdict(r).await,
        };
        match verdict {
            Verdict::Kept(why) if !(accord && why.covered()) => pass.kept.push((r.clone(), why)),
            _ => match kind.release(r).await {
                Ok(()) => pass.released.push(r.clone()),
                Err(why) => pass.kept.push((r.clone(), why)),
            },
        }
    }
    pass
}
