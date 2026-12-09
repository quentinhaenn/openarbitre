//! Referenced ids (`kg-traversal.md` 2.1): one text form per referenced entity.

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

impl Ref {
    /// `None` for any other form, an empty part, or a path with `..`, `.`, an empty component or `\`.
    pub fn parse(text: &str) -> Option<Ref> {
        let _ = text;
        todo!()
    }

    pub fn text(&self) -> String {
        todo!()
    }

    pub fn class(&self) -> Class {
        todo!()
    }
}
