//! Stored format of the project record (`project/<name>`: `environment`, `repos`).

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use arbitre_core::{
    Author, Change, LocalChange, RecordId, RecordState, Status, Value, decode, encode,
};

pub const MODULE: &str = "arbitre";
pub const PROJECT: &str = "project";

pub const ENVIRONMENTS: [&str; 2] = ["employer", "personal"];

/// Name of the global scope; no project can take it.
pub const GLOBAL: &str = "global";

pub fn record(category: &str, id: &str) -> RecordId {
    RecordId {
        module: MODULE.into(),
        category: category.into(),
        id: id.into(),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Project {
    pub name: String,
    pub environment: String,
    pub repos: Vec<String>,
}

struct Fields<'a>(&'a RecordState);

impl Fields<'_> {
    fn val(&self, name: &str) -> Option<Value> {
        self.0.text(name).as_deref().and_then(decode)
    }

    fn text(&self, name: &str) -> Option<String> {
        match self.val(name) {
            Some(Value::Str(s)) if !s.is_empty() => Some(s),
            _ => None,
        }
    }

    fn req(&self, name: &str) -> Result<String, String> {
        self.text(name)
            .ok_or_else(|| format!("field {name} is missing"))
    }

    fn strings(&self, name: &str) -> Vec<String> {
        match self.val(name) {
            Some(Value::List(l)) => l
                .into_iter()
                .filter_map(|v| if let Value::Str(s) = v { Some(s) } else { None })
                .collect(),
            _ => Vec::new(),
        }
    }
}

fn present(st: &RecordState) -> Result<Fields<'_>, String> {
    if st.status == Status::Present {
        Ok(Fields(st))
    } else {
        Err("the record is deleted".into())
    }
}

pub fn decode_project(name: &str, st: &RecordState) -> Result<Project, String> {
    let f = present(st)?;
    Ok(Project {
        name: name.into(),
        environment: f.req("environment")?,
        repos: f.strings("repos"),
    })
}

/// Collects the changes of one batch for `author`.
pub struct Out {
    author: Author,
    pub changes: Vec<LocalChange>,
}

impl Out {
    pub fn new(author: Author) -> Self {
        Self {
            author,
            changes: Vec::new(),
        }
    }

    fn put(&mut self, category: &str, id: &str, field: &str, v: Value) {
        self.changes.push(LocalChange {
            record: record(category, id),
            change: Change::field(field, encode(&v).as_bytes()),
            author: self.author,
        });
    }

    fn put_text(&mut self, category: &str, id: &str, field: &str, v: &str) {
        self.put(category, id, field, Value::Str(v.into()));
    }

    pub fn project(&mut self, name: &str, environment: &str, repos: &[String]) {
        self.put_text(PROJECT, name, "environment", environment);
        let list = Value::List(repos.iter().map(|r| Value::Str(r.clone())).collect());
        self.put(PROJECT, name, "repos", list);
    }
}
