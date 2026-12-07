//! The path-only extractor the structural one must beat: no file content read (ST-26 RG-ST26-11).

use super::paths::{self, Class, Status};
use super::{Category, Decision, ExtractError, Extracted, decision, finish, path_set, prepare};
use crate::facts::Snapshot;

pub fn baseline(
    base: &Snapshot,
    head: &Snapshot,
    changed: &[String],
) -> Result<Extracted, ExtractError> {
    let paths = prepare(changed)?;
    let (in_base, in_head) = (path_set(base), path_set(head));
    let mut out: Vec<Decision> = Vec::new();
    for p in &paths {
        let Some(status) =
            paths::status(in_base.contains(p.as_str()), in_head.contains(p.as_str()))
        else {
            continue;
        };
        let name = paths::file_name(p);
        let moved = status != Status::Modified;
        let mut push = |category: Category| {
            let summary = format!("changes {} {p}", category.as_str());
            // The baseline reads no facts: empty substance (eval only, never stored).
            out.push(decision(category, p, summary, "", &[(p, 1)]));
        };
        if paths::is_manifest(p) {
            push(Category::Dependency);
        }
        if p.ends_with(".rs") {
            push(Category::PublicApi);
        }
        if moved && ["mod.rs", "lib.rs", "main.rs", "Cargo.toml"].contains(&name) {
            push(Category::Module);
        }
        match paths::class(p) {
            Some(Class::Migration) => push(Category::Migration),
            Some(Class::Config) => push(Category::Config),
            None => {}
        }
    }
    Ok(finish(out, paths.len()))
}
