//! Path rules of the extractor: exclusions, migration and config classes, cosmetic comparisons (ST-26 RG-ST26-2, 6).

use toml_edit::{Document, Item, TableLike, Value};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Added,
    Deleted,
    Modified,
}

/// `None`: the path is in neither snapshot.
pub fn status(in_base: bool, in_head: bool) -> Option<Status> {
    match (in_base, in_head) {
        (false, true) => Some(Status::Added),
        (true, false) => Some(Status::Deleted),
        (true, true) => Some(Status::Modified),
        (false, false) => None,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Class {
    Migration,
    Config,
}

/// The tool's own decisions file and lockfiles are never decisions.
pub fn excluded(path: &str) -> bool {
    path.starts_with(".arbitre/decisions/") || file_name(path) == "Cargo.lock"
}

pub fn file_name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

pub fn is_manifest(path: &str) -> bool {
    file_name(path) == "Cargo.toml"
}

/// First match wins; `Cargo.toml` is the manifest rules' business, not a config here.
pub fn class(path: &str) -> Option<Class> {
    if is_manifest(path) {
        None
    } else if path.split('/').any(|s| s == "migrations") || path.ends_with(".sql") {
        Some(Class::Migration)
    } else if path.starts_with(".github/")
        || [".yml", ".yaml", ".toml"].iter().any(|e| path.ends_with(e))
    {
        Some(Class::Config)
    } else {
        None
    }
}

/// Lines without blank lines, trailing spaces and, with a prefix, comment lines.
fn norm_text(t: &str, comment: Option<&str>) -> Vec<String> {
    t.lines()
        .map(str::trim_end)
        .filter(|l| !l.is_empty() && comment.is_none_or(|c| !l.trim_start().starts_with(c)))
        .map(str::to_string)
        .collect()
}

/// Equal once blank lines, trailing spaces and, with a prefix, comment lines are dropped.
pub fn same_text(a: &str, b: &str, comment: Option<&str>) -> bool {
    norm_text(a, comment) == norm_text(b, comment)
}

/// The text `same_content` compares, as one string: a file's substance (ST-28 RG-ST28-1).
pub fn normalised(class: Class, path: &str, text: &str) -> String {
    let lines = |c| norm_text(text, c).join("\n");
    match class {
        Class::Migration => lines(Some("--")),
        Class::Config if path.ends_with(".toml") => match Document::parse(text) {
            Ok(d) => canon_table(d.as_table()),
            Err(_) => lines(Some("#")),
        },
        Class::Config if path.ends_with(".yml") || path.ends_with(".yaml") => lines(Some("#")),
        Class::Config => lines(None),
    }
}

/// Same parsed tree (comments, layout, key order ignored); one side unparsable counts as different.
pub fn same_toml(a: &str, b: &str) -> bool {
    match (Document::parse(a), Document::parse(b)) {
        (Ok(a), Ok(b)) => canon_table(a.as_table()) == canon_table(b.as_table()),
        (Err(_), Err(_)) => same_text(a, b, Some("#")),
        _ => false,
    }
}

/// Canonical text of a table: sorted keys, no decoration; inline and dotted forms agree.
pub fn canon_table(t: &dyn TableLike) -> String {
    let mut pairs: Vec<(&str, String)> = t.iter().map(|(k, v)| (k, canon_item(v))).collect();
    pairs.sort();
    let body: Vec<String> = pairs
        .into_iter()
        .map(|(k, v)| format!("{k:?}={v}"))
        .collect();
    format!("{{{}}}", body.join(","))
}

pub fn canon_item(item: &Item) -> String {
    if let Some(t) = item.as_table_like() {
        return canon_table(t);
    }
    match item {
        Item::Value(v) => canon_value(v),
        Item::ArrayOfTables(a) => {
            let parts: Vec<String> = a.iter().map(|t| canon_table(t)).collect();
            format!("[{}]", parts.join(","))
        }
        _ => String::new(),
    }
}

fn canon_value(v: &Value) -> String {
    match v {
        Value::String(s) => format!("{:?}", s.value()),
        Value::Integer(i) => i.value().to_string(),
        Value::Float(f) => format!("{:?}", f.value()),
        Value::Boolean(b) => b.value().to_string(),
        Value::Datetime(d) => d.value().to_string(),
        Value::Array(a) => {
            let parts: Vec<String> = a.iter().map(canon_value).collect();
            format!("[{}]", parts.join(","))
        }
        Value::InlineTable(t) => canon_table(t),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exclusions_are_the_decisions_dir_and_lockfiles() {
        assert!(excluded(".arbitre/decisions/b.toml"));
        assert!(excluded("Cargo.lock"));
        assert!(excluded("crates/x/Cargo.lock"));
        assert!(!excluded(".arbitre/invariants.toml"));
        assert!(!excluded(".arbitre/decisionsx/a.toml"));
    }

    #[test]
    fn classes_first_match_wins() {
        assert_eq!(class("migrations/001.sql"), Some(Class::Migration));
        assert_eq!(class("db/migrations/a.toml"), Some(Class::Migration));
        assert_eq!(class("x.sql"), Some(Class::Migration));
        assert_eq!(class(".github/workflows/ci.yml"), Some(Class::Config));
        assert_eq!(class(".github/CODEOWNERS"), Some(Class::Config));
        assert_eq!(class("clippy.toml"), Some(Class::Config));
        assert_eq!(class("a/b.yaml"), Some(Class::Config));
        assert_eq!(class("Cargo.toml"), None);
        assert_eq!(class("a/Cargo.toml"), None);
        assert_eq!(class("README.md"), None);
        assert_eq!(class("my_migrations/a.md"), None);
    }

    #[test]
    fn text_comparison_drops_blank_comment_and_trailing_space_only() {
        assert!(same_text("a: 1\n", "a: 1  \n\n# x\n", Some("#")));
        assert!(!same_text("a: 1\n", "a: 2\n", Some("#")));
        assert!(!same_text("a\n", "a\n# x\n", None));
        assert!(!same_text("a\n b\n", "a\nb\n", None));
    }

    #[test]
    fn toml_comparison_ignores_layout_and_order() {
        assert!(same_toml("a=1\n", "a = 1 # c\n"));
        assert!(same_toml("a=1\nb=2\n", "b = 2\na = 1\n"));
        assert!(same_toml("[t]\nx = 1\n", "t.x = 1\n"));
        assert!(same_toml("t = {x = 1}\n", "[t]\nx=1\n"));
        assert!(!same_toml("a=1\n", "a=2\n"));
        assert!(!same_toml("a=1\n", "a=[\n"));
        assert!(same_toml("a=[\n", "a=[\n# x\n"));
        assert!(!same_toml("a=1\n", "a=\"1\"\n"));
    }
}
