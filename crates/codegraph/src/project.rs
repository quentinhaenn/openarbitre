//! Project graph (ST-113): per-file indexes resolved into one graph. Exact for modules, `use` and qualified paths; methods by name and arity.

use crate::{EdgeKind, FileIndex, Kind, SymbolNode};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

/// How an edge target was found. `Exact`: module structure, explicit types, `use`, qualified paths.
/// `Heuristic`: method name plus arity, one candidate. `Ambiguous`: several candidates (listed).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Resolution {
    Exact,
    Heuristic,
    Ambiguous,
}

impl Resolution {
    /// The literal wire form: `"exact"`, `"heuristic"`, `"ambiguous"`.
    pub fn as_str(self) -> &'static str {
        match self {
            Resolution::Exact => "exact",
            Resolution::Heuristic => "heuristic",
            Resolution::Ambiguous => "ambiguous",
        }
    }
}

/// A resolved edge. `to` is a project `symbol_id`, `ext:<path as written>` when it leaves the project,
/// or `.name` for an ambiguous method call (then `candidates` lists the ids, sorted).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Edge {
    pub from: String,
    pub to: String,
    pub kind: EdgeKind,
    pub resolution: Resolution,
    pub candidates: Vec<String>,
}

/// A symbol with its file and project id.
#[derive(Debug)]
pub(crate) struct Sym {
    pub id: String,
    pub file: String,
    pub node: SymbolNode,
}

impl Sym {
    /// Skeleton on one line: doc comment and attribute lines dropped, whitespace collapsed.
    pub fn one_line(&self) -> String {
        // ponytail: line-based; a multi-line attribute leaks into the skeleton, parse it if that shows up.
        let kept: Vec<&str> = self
            .node
            .signature_skeleton
            .lines()
            .filter(|l| {
                let t = l.trim_start();
                !(t.starts_with("//") || t.starts_with("#[") || t.starts_with("#!["))
            })
            .collect();
        kept.join(" ")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
    }
}

/// The resolved project. Ids: `rust:<crate>::<module path>::<local symbol_id>`.
#[derive(Debug)]
pub struct Project {
    pub(crate) symbols: Vec<Sym>,
    pub(crate) by_id: HashMap<String, usize>,
    edges: Vec<Edge>,
}

const TYPE_KINDS: [Kind; 4] = [Kind::Struct, Kind::Enum, Kind::Trait, Kind::Type];

/// Crate-relative module path of a file: prefix, `src/`, `.rs` dropped; `lib`/`main`/`mod` = their directory.
fn module_of(path: &str, prefix: &str) -> Vec<String> {
    let rel = path.strip_prefix(prefix).unwrap_or(path);
    let rel = rel.strip_prefix("src/").unwrap_or(rel);
    let rel = rel.strip_suffix(".rs").unwrap_or(rel);
    let mut segs: Vec<String> = rel
        .split('/')
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .collect();
    if matches!(
        segs.last().map(String::as_str),
        Some("lib" | "main" | "mod")
    ) {
        segs.pop();
    }
    segs
}

/// Number of parameters of the `fn` in a one-line skeleton, `self` excluded.
fn arity(skeleton: &str, name: &str) -> usize {
    let Some(at) = skeleton.find(&format!("fn {name}")) else {
        return 0;
    };
    let rest = &skeleton[at + 3 + name.len()..];
    let (mut angle, mut depth, mut started) = (0i32, 0i32, false);
    let (mut n, mut cur) = (0usize, String::new());
    let mut prev = ' ';
    let flush = |cur: &mut String, n: &mut usize| {
        let head = cur.split(':').next().unwrap_or("").trim();
        if !cur.trim().is_empty() && !head.ends_with("self") {
            *n += 1;
        }
        cur.clear();
    };
    for c in rest.chars() {
        let before = prev;
        prev = c;
        if !started {
            match c {
                '<' => angle += 1,
                '>' if before != '-' => angle -= 1,
                '(' if angle == 0 => started = true,
                _ => {}
            }
            continue;
        }
        match c {
            '(' | '[' | '{' | '<' => depth += 1,
            '>' if before == '-' => {}
            ')' | ']' | '}' | '>' => {
                if depth == 0 {
                    break;
                }
                depth -= 1;
            }
            ',' if depth == 0 => {
                flush(&mut cur, &mut n);
                continue;
            }
            _ => {}
        }
        cur.push(c);
    }
    flush(&mut cur, &mut n);
    n
}

/// Project id of `<module>::<name>` as written in the TS file `file`: a relative module is tried as
/// `.ts`, `.tsx`, `.mts`, `/index.ts`, `/index.tsx`; a bare name is a symbol of the same file.
fn ts_lookup(ids: &HashSet<String>, file: &str, path: &str) -> Option<String> {
    let Some((module, name)) = path.rsplit_once("::") else {
        return Some(format!("ts:{file}::{path}")).filter(|id| ids.contains(id));
    };
    if !module.starts_with('.') {
        return None;
    }
    let mut dir: Vec<&str> = file.split('/').collect();
    dir.pop();
    for seg in module.split('/') {
        match seg {
            "." | "" => {}
            ".." => {
                dir.pop();
            }
            s => dir.push(s),
        }
    }
    let base = dir.join("/");
    ["{}.ts", "{}.tsx", "{}.mts", "{}/index.ts", "{}/index.tsx"]
        .iter()
        .map(|t| format!("ts:{}::{name}", t.replace("{}", &base)))
        .find(|id| ids.contains(id))
}

/// Project id of a path as written in a file of `krate` at `module`, if it names a known symbol.
fn lookup(
    ids: &HashSet<String>,
    crates: &[&str],
    krate: &str,
    module: &[String],
    path: &str,
) -> Option<String> {
    let segs: Vec<&str> = path.split("::").collect();
    let mut full: Vec<&str> = Vec::new();
    match segs[0] {
        "crate" => {
            full.push(krate);
            full.extend(&segs[1..]);
        }
        "self" => {
            full.push(krate);
            full.extend(module.iter().map(String::as_str));
            full.extend(&segs[1..]);
        }
        "super" => {
            let ups = segs.iter().take_while(|s| **s == "super").count();
            let keep = module.len().checked_sub(ups)?;
            full.push(krate);
            full.extend(module[..keep].iter().map(String::as_str));
            full.extend(&segs[ups..]);
        }
        first if crates.contains(&first) => full.extend(&segs),
        _ if segs.len() == 1 => {
            full.push(krate);
            full.extend(module.iter().map(String::as_str));
            full.push(segs[0]);
        }
        _ => return None,
    }
    let id = format!("rust:{}", full.join("::"));
    ids.contains(&id).then_some(id)
}

impl Project {
    /// `files`: (path, index). `crates`: (crate name, directory prefix of its files); longest prefix wins.
    /// Module path = path under the prefix, `src/` and `.rs` dropped, `lib`/`main`/`mod` = their directory.
    /// A file under no crate prefix is left out.
    pub fn build(files: Vec<(String, FileIndex)>, crates: &[(&str, &str)]) -> Project {
        let names: Vec<&str> = crates.iter().map(|c| c.0).collect();
        // (file idx, krate, module, id prefix)
        let mut placed = Vec::new();
        let mut symbols = Vec::new();
        for (fi, (path, idx)) in files.iter().enumerate() {
            let ts = matches!(crate::lang_of(path), Some("ts" | "tsx"));
            let (krate, module, pre) = if ts {
                (String::new(), Vec::new(), format!("ts:{path}::"))
            } else {
                let Some((krate, prefix)) = crates
                    .iter()
                    .filter(|c| path.starts_with(c.1))
                    .max_by_key(|c| c.1.len())
                else {
                    continue;
                };
                let module = module_of(path, prefix);
                let segs: Vec<&str> = std::iter::once(*krate)
                    .chain(module.iter().map(String::as_str))
                    .collect();
                let pre = format!("rust:{}::", segs.join("::"));
                (krate.to_string(), module, pre)
            };
            let mut nodes: Vec<&SymbolNode> = idx.symbols.iter().collect();
            nodes.sort_by_key(|n| n.span.start_byte);
            for n in nodes {
                symbols.push(Sym {
                    id: format!("{pre}{}", n.symbol_id),
                    file: path.clone(),
                    node: n.clone(),
                });
            }
            placed.push((fi, krate, module, pre));
        }
        let by_id: HashMap<String, usize> = symbols
            .iter()
            .enumerate()
            .map(|(i, s)| (s.id.clone(), i))
            .collect();
        let ids: HashSet<String> = by_id.keys().cloned().collect();

        // Methods by name: (id, arity, id of the owning type, file).
        let mut methods: HashMap<&str, Vec<(&str, usize, String, &str)>> = HashMap::new();
        for s in &symbols {
            let n = &s.node;
            if n.kind != Kind::Fn || n.path.len() != 2 {
                continue;
            }
            let owner_id = s.id.strip_suffix(&format!("::{}", n.path[1])).unwrap_or("");
            if by_id
                .get(owner_id)
                .is_some_and(|&i| TYPE_KINDS.contains(&symbols[i].node.kind))
            {
                methods.entry(n.path[1].as_str()).or_default().push((
                    s.id.as_str(),
                    arity(&Sym::one_line(s), &n.path[1]),
                    owner_id.to_string(),
                    s.file.as_str(),
                ));
            }
        }

        let mut edges = Vec::new();
        for (fi, krate, module, pre) in &placed {
            let (path, idx) = &files[*fi];
            let ts = pre.starts_with("ts:");
            let look = |p: &str| {
                if ts {
                    ts_lookup(&ids, path, p)
                } else {
                    lookup(&ids, &names, krate, module, p)
                }
            };
            let local = |l: &str| {
                if l.is_empty() {
                    String::new()
                } else {
                    format!("{pre}{l}")
                }
            };
            let imported: HashSet<String> = idx
                .edges
                .iter()
                .filter(|e| e.kind == EdgeKind::Imports)
                .filter_map(|e| look(&e.to))
                .collect();
            let exact = |from: String, to: &str, kind| {
                let to = look(to).unwrap_or_else(|| format!("ext:{to}"));
                Edge {
                    from,
                    to,
                    kind,
                    resolution: Resolution::Exact,
                    candidates: vec![],
                }
            };
            for e in &idx.edges {
                match e.kind {
                    EdgeKind::Imports => {}
                    EdgeKind::TestedBy => {
                        let from = look(&e.from).unwrap_or_else(|| format!("ext:{}", e.from));
                        edges.push(Edge {
                            from,
                            to: local(&e.to),
                            kind: e.kind,
                            resolution: Resolution::Exact,
                            candidates: vec![],
                        });
                    }
                    EdgeKind::Calls if e.to.starts_with('.') && !e.to.contains("::") => {
                        let (name, n) = e.to[1..].rsplit_once('/').unwrap_or((&e.to[1..], "0"));
                        let n: usize = n.parse().unwrap_or(0);
                        let mut cands: Vec<String> = methods
                            .get(name)
                            .into_iter()
                            .flatten()
                            .filter(|m| m.1 == n && (imported.contains(&m.2) || m.3 == path))
                            .map(|m| m.0.to_string())
                            .collect();
                        cands.sort();
                        let from = local(&e.from);
                        edges.push(match cands.len() {
                            0 => Edge {
                                from,
                                to: format!("ext:.{name}"),
                                kind: e.kind,
                                resolution: Resolution::Heuristic,
                                candidates: vec![],
                            },
                            1 => Edge {
                                from,
                                to: cands.remove(0),
                                kind: e.kind,
                                resolution: Resolution::Heuristic,
                                candidates: vec![],
                            },
                            _ => Edge {
                                from,
                                to: format!(".{name}"),
                                kind: e.kind,
                                resolution: Resolution::Ambiguous,
                                candidates: cands,
                            },
                        });
                    }
                    _ => edges.push(exact(local(&e.from), &e.to, e.kind)),
                }
            }
        }
        Project {
            symbols,
            by_id,
            edges,
        }
    }

    /// Every symbol id, sorted.
    pub fn ids(&self) -> Vec<String> {
        let mut v: Vec<String> = self.symbols.iter().map(|s| s.id.clone()).collect();
        v.sort();
        v
    }

    /// Every resolved edge.
    pub fn edges(&self) -> &[Edge] {
        &self.edges
    }

    /// The file and node of a symbol id.
    pub fn node_of(&self, id: &str) -> Option<(&str, &SymbolNode)> {
        self.sym(id).map(|s| (s.file.as_str(), &s.node))
    }

    pub(crate) fn sym(&self, id: &str) -> Option<&Sym> {
        self.by_id.get(id).map(|&i| &self.symbols[i])
    }

    /// Reverse closure over Calls, UsesType and Implements, seeds excluded.
    pub(crate) fn dependents(&self, seeds: &[&str]) -> BTreeSet<String> {
        let mut rev: HashMap<&str, Vec<&str>> = HashMap::new();
        for e in &self.edges {
            if matches!(
                e.kind,
                EdgeKind::Calls | EdgeKind::UsesType | EdgeKind::Implements
            ) {
                rev.entry(e.to.as_str()).or_default().push(e.from.as_str());
                for c in &e.candidates {
                    rev.entry(c.as_str()).or_default().push(e.from.as_str());
                }
            }
        }
        let mut seen: BTreeSet<&str> = seeds.iter().copied().collect();
        let mut out = BTreeSet::new();
        let mut todo: Vec<&str> = seeds.to_vec();
        while let Some(t) = todo.pop() {
            for &f in rev.get(t).into_iter().flatten() {
                if self.by_id.contains_key(f) && seen.insert(f) {
                    out.insert(f.to_string());
                    todo.push(f);
                }
            }
        }
        out
    }

    /// Symbol indexes per file, in source order.
    pub(crate) fn by_file(&self) -> BTreeMap<&str, Vec<&Sym>> {
        let mut m: BTreeMap<&str, Vec<&Sym>> = BTreeMap::new();
        for s in &self.symbols {
            m.entry(s.file.as_str()).or_default().push(s);
        }
        m
    }
}
