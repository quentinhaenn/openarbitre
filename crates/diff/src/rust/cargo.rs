//! Packages, targets, crate names, extern prelude (RG-ST22-4.1).

use std::collections::{BTreeMap, BTreeSet};

use toml_edit::{Document, Item};

use crate::facts::Snapshot;

/// A crate and its files with their module path inside the crate.
pub struct Crate {
    pub name: String,
    /// The package has a lib target of this name.
    pub lib: bool,
    pub prelude: BTreeSet<String>,
    pub files: Vec<(String, Vec<String>)>,
}

#[derive(Default)]
pub struct Layout {
    pub crates: Vec<Crate>,
    /// Test, bench, example and build targets: (path, crate segment no rule can name).
    pub other_targets: Vec<(String, String)>,
    /// Files under a `Cargo.toml` that does not parse.
    pub broken: Vec<String>,
    /// `.rs` files in no standard target.
    pub not_checked: Vec<String>,
}

enum Manifest {
    Package(Package),
    Broken,
}

struct Package {
    name: String,
    lib_name: Option<String>,
    deps: BTreeSet<String>,
}

fn underscored(s: &str) -> String {
    s.replace('-', "_")
}

/// `None`: a manifest without `[package]` (a workspace root).
fn parse_manifest(text: &str) -> Option<Manifest> {
    let Ok(doc) = Document::parse(text) else {
        return Some(Manifest::Broken);
    };
    let root = doc.as_table();
    let pkg = root.get("package")?;
    let Some(name) = pkg.get("name").and_then(Item::as_str) else {
        return Some(Manifest::Broken);
    };
    let lib_name = root
        .get("lib")
        .and_then(|l| l.get("name"))
        .and_then(Item::as_str)
        .map(underscored);
    let mut deps = BTreeSet::new();
    let mut add = |item: Option<&Item>| {
        if let Some(t) = item.and_then(Item::as_table_like) {
            deps.extend(t.iter().map(|(k, _)| underscored(k)));
        }
    };
    for table in ["dependencies", "dev-dependencies"] {
        add(root.get(table));
    }
    if let Some(targets) = root.get("target").and_then(Item::as_table_like) {
        for (_, t) in targets.iter() {
            for table in ["dependencies", "dev-dependencies"] {
                add(t.get(table));
            }
        }
    }
    Some(Manifest::Package(Package {
        name: underscored(name),
        lib_name,
        deps,
    }))
}

fn dir_of(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(d, _)| d)
}

fn under<'a>(path: &'a str, dir: &str) -> Option<&'a str> {
    if dir.is_empty() {
        Some(path)
    } else {
        path.strip_prefix(dir)?.strip_prefix('/')
    }
}

/// Module path of `parts` (file path below the crate root), `root` = name of the root file.
fn module_path(parts: &[&str], root: &str) -> Vec<String> {
    let Some((last, dirs)) = parts.split_last() else {
        return Vec::new();
    };
    let stem = last.strip_suffix(".rs").unwrap_or(last);
    let mut out: Vec<String> = dirs.iter().map(|s| (*s).to_string()).collect();
    if !((dirs.is_empty() && *last == root) || stem == "mod") {
        out.push(stem.to_string());
    }
    out
}

enum Target {
    Crate(String, Vec<String>),
    Other(&'static str),
}

/// Standard targets only (m-A): `None` = no standard target.
fn classify(rel: &str, pkg: &Package, has_lib: bool, has_main: bool) -> Option<Target> {
    let parts: Vec<&str> = rel.split('/').collect();
    let lib = pkg.lib_name.clone().unwrap_or_else(|| pkg.name.clone());
    match parts.as_slice() {
        ["build.rs"] => Some(Target::Other("build")),
        ["tests", ..] => Some(Target::Other("tests")),
        ["benches", ..] => Some(Target::Other("benches")),
        ["examples", ..] => Some(Target::Other("examples")),
        ["src", "bin", file] if file.ends_with(".rs") => Some(Target::Crate(
            underscored(file.trim_end_matches(".rs")),
            Vec::new(),
        )),
        ["src", "bin", dir, rest @ ..] if !rest.is_empty() => Some(Target::Crate(
            underscored(dir),
            module_path(rest, "main.rs"),
        )),
        ["src", "main.rs"] => Some(Target::Crate(pkg.name.clone(), Vec::new())),
        ["src", rest @ ..] if has_lib => Some(Target::Crate(lib, module_path(rest, "lib.rs"))),
        ["src", rest @ ..] if has_main => Some(Target::Crate(
            pkg.name.clone(),
            module_path(rest, "main.rs"),
        )),
        _ => None,
    }
}

/// Nearest directory at or above `path` holding a manifest.
fn enclosing<'m>(
    path: &str,
    manifests: &'m BTreeMap<String, Manifest>,
) -> Option<(String, &'m Manifest)> {
    let mut dir = dir_of(path);
    loop {
        if let Some(m) = manifests.get(dir) {
            return Some((dir.to_string(), m));
        }
        if dir.is_empty() {
            return None;
        }
        dir = dir_of(dir);
    }
}

pub fn layout(snapshot: &Snapshot) -> Layout {
    let mut manifests: BTreeMap<String, Manifest> = BTreeMap::new();
    for p in &snapshot.paths {
        if p == "Cargo.toml" || p.ends_with("/Cargo.toml") {
            let m = match snapshot.read(p) {
                Ok(text) => parse_manifest(&text),
                Err(_) => Some(Manifest::Broken),
            };
            if let Some(m) = m {
                manifests.insert(dir_of(p).to_string(), m);
            }
        }
    }
    let paths: BTreeSet<&str> = snapshot.paths.iter().map(String::as_str).collect();
    let mut crates: BTreeMap<(String, String), Crate> = BTreeMap::new();
    let mut out = Layout::default();
    for path in snapshot.paths.iter().filter(|p| p.ends_with(".rs")) {
        let Some((dir, manifest)) = enclosing(path, &manifests) else {
            out.not_checked.push(path.clone());
            continue;
        };
        let Manifest::Package(pkg) = manifest else {
            out.broken.push(path.clone());
            continue;
        };
        let rel = under(path, &dir).unwrap_or(path);
        let has = |f: &str| {
            let full = if dir.is_empty() {
                f.to_string()
            } else {
                format!("{dir}/{f}")
            };
            paths.contains(full.as_str())
        };
        match classify(rel, pkg, has("src/lib.rs"), has("src/main.rs")) {
            None => out.not_checked.push(path.clone()),
            Some(Target::Other(kind)) => {
                let lib = pkg.lib_name.clone().unwrap_or_else(|| pkg.name.clone());
                out.other_targets
                    .push((path.clone(), format!("{lib}#{kind}")));
            }
            Some(Target::Crate(name, module)) => {
                let lib = pkg.lib_name.as_ref().unwrap_or(&pkg.name) == &name && has("src/lib.rs");
                let c = crates.entry((dir, name.clone())).or_insert_with(|| Crate {
                    name,
                    lib,
                    prelude: ["std", "core", "alloc"]
                        .iter()
                        .map(ToString::to_string)
                        .chain(pkg.deps.iter().cloned())
                        .collect(),
                    files: Vec::new(),
                });
                c.files.push((path.clone(), module));
            }
        }
    }
    out.crates = crates.into_values().collect();
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lay(files: &[(&str, &str)]) -> Layout {
        layout(&Snapshot::from_files(files))
    }

    fn m(p: &[&str]) -> Vec<String> {
        p.iter().map(ToString::to_string).collect()
    }

    const PKG: &str = "[package]\nname = \"demo-core\"\n[dependencies]\nserde-json = \"1\"\n[target.'cfg(unix)'.dependencies]\nlibc = \"1\"\n[dev-dependencies]\nproptest = \"1\"\n";

    #[test]
    fn crate_names_modules_and_prelude() {
        let l = lay(&[
            ("core/Cargo.toml", PKG),
            ("core/src/lib.rs", ""),
            ("core/src/money.rs", ""),
            ("core/src/a/mod.rs", ""),
            ("core/src/a/b.rs", ""),
            ("core/src/bin/tool.rs", ""),
            ("core/src/bin/multi/main.rs", ""),
            ("core/src/bin/multi/x.rs", ""),
        ]);
        let by = |n: &str| l.crates.iter().find(|c| c.name == n).unwrap();
        let lib = by("demo_core");
        assert_eq!(
            lib.files,
            [
                ("core/src/lib.rs".to_string(), m(&[])),
                ("core/src/money.rs".to_string(), m(&["money"])),
                ("core/src/a/mod.rs".to_string(), m(&["a"])),
                ("core/src/a/b.rs".to_string(), m(&["a", "b"])),
            ]
        );
        assert_eq!(
            lib.prelude.iter().map(String::as_str).collect::<Vec<_>>(),
            ["alloc", "core", "libc", "proptest", "serde_json", "std"]
        );
        assert_eq!(
            by("tool").files,
            [("core/src/bin/tool.rs".to_string(), m(&[]))]
        );
        assert_eq!(
            by("multi").files,
            [
                ("core/src/bin/multi/main.rs".to_string(), m(&[])),
                ("core/src/bin/multi/x.rs".to_string(), m(&["x"])),
            ]
        );
    }

    #[test]
    fn main_only_package_is_a_bin_crate_and_lib_shares_name_with_bin() {
        let l = lay(&[
            ("Cargo.toml", "[package]\nname = \"app\"\n"),
            ("src/main.rs", ""),
            ("src/a.rs", ""),
        ]);
        assert_eq!(l.crates.len(), 1);
        assert_eq!(l.crates[0].name, "app");
        assert_eq!(l.crates[0].files[1], ("src/a.rs".to_string(), m(&["a"])));
        let both = lay(&[
            ("Cargo.toml", "[package]\nname = \"app\"\n"),
            ("src/lib.rs", ""),
            ("src/main.rs", ""),
        ]);
        let names: Vec<&str> = both.crates.iter().map(|c| c.name.as_str()).collect();
        assert_eq!(names, ["app"]);
    }

    #[test]
    fn lib_name_overrides_package_name() {
        let l = lay(&[
            (
                "Cargo.toml",
                "[package]\nname = \"demo-core\"\n[lib]\nname = \"core_lib\"\n",
            ),
            ("src/lib.rs", ""),
            ("tests/it.rs", ""),
        ]);
        assert_eq!(l.crates[0].name, "core_lib");
        assert_eq!(
            l.other_targets,
            [("tests/it.rs".to_string(), "core_lib#tests".to_string())]
        );
    }

    #[test]
    fn other_targets_and_unclassified_files() {
        let l = lay(&[
            ("Cargo.toml", "[package]\nname = \"p\"\n"),
            ("src/lib.rs", ""),
            ("build.rs", ""),
            ("benches/b.rs", ""),
            ("examples/e/main.rs", ""),
            ("custom/x.rs", ""),
        ]);
        let kinds: Vec<&str> = l.other_targets.iter().map(|(_, k)| k.as_str()).collect();
        assert_eq!(kinds, ["p#build", "p#benches", "p#examples"]);
        assert_eq!(l.not_checked, ["custom/x.rs"]);
    }

    #[test]
    fn no_package_and_malformed_manifest() {
        let l = lay(&[
            ("Cargo.toml", "[workspace]\nmembers = [\"a\"]\n"),
            ("stray.rs", ""),
            ("a/Cargo.toml", "[package\nname"),
            ("a/src/lib.rs", ""),
            ("a/sub/Cargo.toml", "[package]\nname = \"sub\"\n"),
            ("a/sub/src/lib.rs", ""),
        ]);
        assert_eq!(l.not_checked, ["stray.rs"]);
        assert_eq!(l.broken, ["a/src/lib.rs"]);
        assert_eq!(l.crates.len(), 1);
        assert_eq!(l.crates[0].name, "sub");
    }

    #[test]
    fn nameless_package_is_broken() {
        let l = lay(&[
            ("Cargo.toml", "[package]\nversion = \"1\"\n"),
            ("src/lib.rs", ""),
        ]);
        assert_eq!(l.broken, ["src/lib.rs"]);
    }
}
