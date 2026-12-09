//! `slice` (ST-113).

use crate::{EdgeKind, Project};
use std::collections::BTreeSet;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QueryError {
    Unknown(String),
}

/// `notes` and `rules` stay empty until chantiers 3 and 4.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Slice {
    /// Source text of the targets (read through `read`), joined by `\n`, cut to `max_bytes`.
    pub body: String,
    /// Used types, then called functions, of the targets (depth 1): their `signature_skeleton`.
    pub skeletons: Vec<String>,
    /// Direct callers (ids, sorted).
    pub callers: Vec<String>,
    /// Test symbols in the reverse closure of the targets (ids, sorted).
    pub tests: Vec<String>,
    pub notes: Vec<String>,
    pub rules: Vec<String>,
    pub truncated: bool,
}

impl Project {
    /// `read(path)` gives a file's text. `depth` 0: no skeletons; 1: depth-1 neighbours.
    pub fn slice(
        &self,
        targets: &[&str],
        depth: usize,
        max_bytes: usize,
        read: &dyn Fn(&str) -> Option<String>,
    ) -> Result<Slice, QueryError> {
        let mut syms = Vec::new();
        for t in targets {
            syms.push(
                self.sym(t)
                    .ok_or_else(|| QueryError::Unknown(t.to_string()))?,
            );
        }
        let bodies: Vec<String> = syms
            .iter()
            .map(|s| {
                read(&s.file)
                    .and_then(|t| {
                        t.get(s.node.span.start_byte..s.node.span.end_byte)
                            .map(str::to_string)
                    })
                    .unwrap_or_default()
            })
            .collect();
        let mut body = bodies.join("\n");
        let truncated = body.len() > max_bytes;
        if truncated {
            let mut cut = max_bytes;
            while !body.is_char_boundary(cut) {
                cut -= 1;
            }
            body.truncate(cut);
        }

        let mut skeletons = Vec::new();
        if depth >= 1 {
            // Used types first, then called functions; each sorted by id.
            for kind in [EdgeKind::UsesType, EdgeKind::Calls] {
                let ids: BTreeSet<&str> = self
                    .edges()
                    .iter()
                    .filter(|e| e.kind == kind && targets.contains(&e.from.as_str()))
                    .map(|e| e.to.as_str())
                    .filter(|t| !targets.contains(t))
                    .collect();
                skeletons.extend(
                    ids.into_iter()
                        .filter_map(|i| self.sym(i))
                        .map(|s| s.one_line()),
                );
            }
            let mut seen = BTreeSet::new();
            skeletons.retain(|s| seen.insert(s.clone()));
        }
        let callers: BTreeSet<&str> = self
            .edges()
            .iter()
            .filter(|e| e.kind == EdgeKind::Calls && targets.contains(&e.to.as_str()))
            .map(|e| e.from.as_str())
            .collect();
        let tests = self
            .dependents(targets)
            .into_iter()
            .filter(|i| self.sym(i).is_some_and(|s| s.node.is_test))
            .collect();
        Ok(Slice {
            body,
            skeletons,
            callers: callers.into_iter().map(str::to_string).collect(),
            tests,
            truncated,
            ..Slice::default()
        })
    }
}
