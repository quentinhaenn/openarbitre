//! Referenced ids (`kg-traversal.md` 2.1): one text form per referenced entity.

use alloc::format;
use alloc::string::String;

use super::tbox::Class;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Ref {
    /// `sym:<repo>:<project-wide symbol id>` (codegraph's `rust:..` / `ts:..`; may hold `::` and spaces).
    Symbol { repo: String, id: String },
    /// `file:<repo>:<path>`, a clean relative path.
    File { repo: String, path: String },
    /// `repo:<repo>`
    Repo(String),
    /// `slot:<plan item id>`
    Slot(String),
    /// `spec:<spec item id>`
    Spec(String),
    /// `project:<name>`
    Project(String),
}

fn clean_path(path: &str) -> bool {
    !path.contains('\\')
        && path
            .split('/')
            .all(|c| !c.is_empty() && c != "." && c != "..")
}

impl Ref {
    /// `None` for any other form, an empty part, or a path with `..`, `.`, an empty component or `\`.
    pub fn parse(text: &str) -> Option<Ref> {
        let (kind, rest) = text.split_once(':')?;
        let two = |rest: &str| {
            let (repo, tail) = rest.split_once(':')?;
            (!repo.is_empty() && !tail.is_empty()).then(|| (String::from(repo), String::from(tail)))
        };
        let one = |rest: &str| (!rest.is_empty()).then(|| String::from(rest));
        match kind {
            "sym" => two(rest).map(|(repo, id)| Ref::Symbol { repo, id }),
            "file" => two(rest)
                .filter(|(_, path)| clean_path(path))
                .map(|(repo, path)| Ref::File { repo, path }),
            "repo" => one(rest).map(Ref::Repo),
            "slot" => one(rest).map(Ref::Slot),
            "spec" => one(rest).map(Ref::Spec),
            "project" => one(rest).map(Ref::Project),
            _ => None,
        }
    }

    pub fn text(&self) -> String {
        match self {
            Ref::Symbol { repo, id } => format!("sym:{repo}:{id}"),
            Ref::File { repo, path } => format!("file:{repo}:{path}"),
            Ref::Repo(r) => format!("repo:{r}"),
            Ref::Slot(s) => format!("slot:{s}"),
            Ref::Spec(s) => format!("spec:{s}"),
            Ref::Project(p) => format!("project:{p}"),
        }
    }

    pub fn class(&self) -> Class {
        match self {
            Ref::Symbol { .. } => Class::Symbol,
            Ref::File { .. } => Class::File,
            Ref::Repo(_) => Class::Repository,
            Ref::Slot(_) => Class::Slot,
            Ref::Spec(_) => Class::SpecItem,
            Ref::Project(_) => Class::Project,
        }
    }
}
