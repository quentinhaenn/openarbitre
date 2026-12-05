//! The Rust reader (RG-ST22-4.x): the only language-aware code.

mod cargo;
mod parse;

use std::collections::BTreeSet;

use crate::facts::{Extraction, Location, QName, Reader, Reference, Scope, Snapshot, Unreadable};

pub struct Rust;

fn qname(segments: Vec<String>) -> QName {
    QName {
        lang: "rust",
        sep: "::",
        segments,
    }
}

fn whole_file(path: &str, detail: &str, scope: Scope) -> Unreadable {
    Unreadable {
        path: path.to_string(),
        at: Location {
            path: path.to_string(),
            line: 1,
            column: 1,
        },
        detail: detail.to_string(),
        scope,
    }
}

impl Reader for Rust {
    fn language(&self) -> &'static str {
        "rust"
    }

    fn separator(&self) -> &'static str {
        "::"
    }

    /// An identifier that is not `crate`, `self` or `super`.
    fn segment_ok(&self, segment: &str) -> bool {
        let mut c = segment.chars();
        c.next().is_some_and(|f| f == '_' || f.is_alphabetic())
            && c.all(|c| c == '_' || c.is_alphanumeric())
            && !["crate", "self", "super"].contains(&segment)
    }

    fn example(&self) -> &'static str {
        "crate::module"
    }

    fn handles(&self, path: &str) -> bool {
        path.ends_with(".rs")
    }

    fn read(&self, snapshot: &Snapshot) -> Extraction {
        let layout = cargo::layout(snapshot);
        let mut out = Extraction {
            not_checked: layout.not_checked,
            ..Extraction::default()
        };
        for (path, krate) in &layout.other_targets {
            out.checked
                .push((path.clone(), Scope::Module(qname(vec![krate.clone()]))));
        }
        for path in &layout.broken {
            out.checked
                .push((path.clone(), Scope::AnyOfLanguage("rust")));
            out.unreadable.push(whole_file(
                path,
                "the reader could not read Cargo.toml (not valid TOML)",
                Scope::AnyOfLanguage("rust"),
            ));
        }
        for krate in &layout.crates {
            read_crate(snapshot, krate, &mut out);
        }
        out
    }
}

struct Parsed {
    path: String,
    text: String,
    module: Vec<String>,
    facts: parse::FileFacts,
}

fn read_crate(snapshot: &Snapshot, krate: &cargo::Crate, out: &mut Extraction) {
    let full = |m: &[String]| -> Vec<String> {
        std::iter::once(krate.name.clone())
            .chain(m.iter().cloned())
            .collect()
    };
    let mut known: BTreeSet<Vec<String>> = BTreeSet::new();
    let mut parsed: Vec<Parsed> = Vec::new();
    for (path, module) in &krate.files {
        let scope = Scope::Module(qname(full(module)));
        out.checked.push((path.clone(), scope.clone()));
        known.insert(full(module));
        match snapshot.read(path) {
            Err(p) => out.unreadable.push(whole_file(path, p.detail(), scope)),
            Ok(text) => {
                let facts = parse::parse_file(&text);
                for inline in &facts.inline {
                    known.insert(full(&[module.as_slice(), inline].concat()));
                }
                if let Some((at, detail)) = &facts.error {
                    out.unreadable.push(Unreadable {
                        path: path.clone(),
                        at: Location::at(path, &text, *at),
                        detail: detail.clone(),
                        scope,
                    });
                }
                parsed.push(Parsed {
                    path: path.clone(),
                    text,
                    module: module.clone(),
                    facts,
                });
            }
        }
    }
    out.modules.extend(known.iter().cloned().map(qname));
    for f in &parsed {
        for r in &f.facts.refs {
            let cur = full(&[f.module.as_slice(), r.module.as_slice()].concat());
            if let Some(target) = resolve(&r.segs, &cur, r.code, &known, &krate.prelude) {
                out.references.push(Reference {
                    at: Location::at(&f.path, &f.text, r.at),
                    from: qname(cur),
                    target: qname(target),
                });
            }
        }
    }
}

/// Edition-2018 uniform paths (D-12). `cur` starts with the crate name. `code`: a path written
/// in code counts only when it starts at a crate or a known module.
// ponytail: only local modules shadow a crate name, not local items or `use` aliases; real name resolution if false violations show up.
fn resolve(
    segs: &[String],
    cur: &[String],
    code: bool,
    known: &BTreeSet<Vec<String>>,
    prelude: &BTreeSet<String>,
) -> Option<Vec<String>> {
    let first = segs.first()?;
    let rest = |n: usize| segs[n..].to_vec();
    let rooted = |base: &[String], n: usize| [base, &rest(n)].concat();
    let out = match first.as_str() {
        "" => rest(1),
        "crate" | "$crate" => rooted(&cur[..1], 1),
        "self" | "super" => {
            let mut base = cur.to_vec();
            let mut n = 0;
            while n < segs.len() && matches!(segs[n].as_str(), "self" | "super") {
                if segs[n] == "super" && base.len() > 1 {
                    base.pop();
                }
                n += 1;
            }
            rooted(&base, n)
        }
        name => {
            let local: Vec<String> = cur.iter().cloned().chain([name.to_string()]).collect();
            if known.contains(&local) {
                rooted(cur, 0)
            } else if !code || prelude.contains(name) {
                segs.to_vec()
            } else {
                return None;
            }
        }
    };
    (!out.is_empty()).then_some(out)
}
