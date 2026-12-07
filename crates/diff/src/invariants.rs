//! `.arbitre/invariants.toml`: parsing, every problem with its position (RG-ST22-1.x).

use std::collections::BTreeMap;
use std::fmt;

use toml_edit::{Document, Item, Key, Table};

use crate::facts::{Location, QName, Reader};

pub const PATH: &str = ".arbitre/invariants.toml";

const RULES: &str = "never_imports, never_calls, never_typed_as";
const KEYS: [&str; 7] = [
    "name",
    "description",
    "from",
    "never_imports",
    "never_calls",
    "never_typed_as",
    "values_named",
];

/// One problem of the file; `line == 0` means no position.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Issue {
    pub line: u32,
    pub column: u32,
    pub text: String,
}

impl fmt::Display for Issue {
    /// `.arbitre/invariants.toml:<line>:<column>: <text>` (no position: `…toml: <text>`).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.line == 0 {
            write!(f, "{PATH}: {}", self.text)
        } else {
            write!(f, "{PATH}:{}:{}: {}", self.line, self.column, self.text)
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Invariant {
    pub name: String,
    pub description: String,
    pub from: QName,
    pub rule: Rule,
}

/// The one rule an invariant carries (RG-ST23-1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Rule {
    Imports(Vec<QName>),
    Calls(Vec<QName>),
    /// Values whose name holds one of `words` are never of one of `types`.
    Typed {
        words: Vec<String>,
        types: Vec<QName>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bypass {
    pub file: String,
    pub invariant: String,
    pub reason: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Invariants {
    pub invariants: Vec<Invariant>,
    pub bypasses: Vec<Bypass>,
}

/// Parses the file. Empty or comments-only text is `Ok(default)` (RG-ST22-1.2).
/// Any problem refuses the whole file: `Err` holds every problem, sorted (RG-ST22-1.6).
pub fn parse(text: &str, readers: &[&dyn Reader]) -> Result<Invariants, Vec<Issue>> {
    let doc = match Document::parse(text) {
        Ok(d) => d,
        Err(e) => {
            let at = e.span().map_or(0, |s| s.start);
            return Err(vec![issue(
                text,
                at,
                format!("invalid TOML: {}", e.message()),
            )]);
        }
    };
    let root = doc.as_table();
    if root.is_empty() {
        return Ok(Invariants::default());
    }
    let mut p = Parser {
        text,
        readers,
        issues: Vec::new(),
    };
    let out = p.file(root);
    if p.issues.is_empty() {
        return Ok(out);
    }
    p.issues.sort();
    Err(p.issues)
}

fn issue(text: &str, offset: usize, msg: String) -> Issue {
    let l = Location::at("", text, offset);
    Issue {
        line: l.line,
        column: l.column,
        text: msg,
    }
}

struct Parser<'a> {
    text: &'a str,
    readers: &'a [&'a dyn Reader],
    issues: Vec<Issue>,
}

fn start(span: Option<std::ops::Range<usize>>) -> usize {
    span.map_or(0, |s| s.start)
}

fn item_start(item: &Item) -> usize {
    start(item.span())
}

impl Parser<'_> {
    fn add(&mut self, offset: usize, msg: String) {
        self.issues.push(issue(self.text, offset, msg));
    }

    fn file(&mut self, root: &Table) -> Invariants {
        let mut out = Invariants::default();
        self.format(root);
        for (key, item) in root {
            match key {
                "format" => {}
                "invariant" => out.invariants = self.invariants(item),
                "bypass" => {}
                k => self.add(
                    start(root.key(k).and_then(Key::span)),
                    format!("unknown field \"{k}\""),
                ),
            }
        }
        if let Some(item) = root.get("bypass") {
            out.bypasses = self.bypasses(item, &out.invariants);
        }
        out
    }

    fn format(&mut self, root: &Table) {
        let Some(item) = root.get("format") else {
            return self.add(0, "missing field \"format\"".into());
        };
        let at = item_start(item);
        match item.as_integer() {
            Some(1) => {}
            Some(n) => self.add(
                at,
                format!("format {n} is not supported by this arbitre (supported: 1)"),
            ),
            None => self.add(at, "\"format\" must be an integer".into()),
        }
    }

    fn tables<'t>(&mut self, item: &'t Item, what: &str) -> Vec<&'t Table> {
        match item.as_array_of_tables() {
            Some(a) => a.iter().collect(),
            None => {
                self.add(
                    item_start(item),
                    format!("\"{what}\" must be an array of tables"),
                );
                Vec::new()
            }
        }
    }

    fn invariants(&mut self, item: &Item) -> Vec<Invariant> {
        let mut out: Vec<Invariant> = Vec::new();
        let mut first: BTreeMap<String, usize> = BTreeMap::new();
        for (k, t) in self.tables(item, "invariant").into_iter().enumerate() {
            let header = start(t.span());
            let Some(inv) = self.invariant(t, k + 1, header) else {
                continue;
            };
            if let Some(line) = first.get(&inv.name) {
                self.add(
                    header,
                    format!(
                        "invariant \"{}\" is declared twice (first at line {line})",
                        inv.name
                    ),
                );
            } else {
                first.insert(
                    inv.name.clone(),
                    Location::at("", self.text, header).line as usize,
                );
            }
            out.push(inv);
        }
        out
    }

    /// The invariant if its name is usable (so bypasses and duplicates can refer to it).
    fn invariant(&mut self, t: &Table, rank: usize, header: usize) -> Option<Invariant> {
        let name = self.string_field(t, "name", &format!("invariant #{rank}"), header);
        let label = name.as_ref().map_or(format!("invariant #{rank}"), |n| {
            format!("invariant \"{n}\"")
        });
        let description = self.string_field(t, "description", &label, header);
        let from = self.module_field(t, "from", &label, header);
        let rule = self.rule(t, &label, from.as_ref(), header);
        for (k, _) in t {
            if !KEYS.contains(&k) {
                self.add(
                    start(t.key(k).and_then(Key::span)),
                    format!(
                        "{label}: unknown field \"{k}\" (rules known to this arbitre: {RULES})"
                    ),
                );
            }
        }
        Some(Invariant {
            name: name?,
            description: description?,
            from: from?,
            rule: rule?,
        })
    }

    /// The single rule of the table; every problem of the keys present is reported.
    fn rule(
        &mut self,
        t: &Table,
        label: &str,
        from: Option<&QName>,
        header: usize,
    ) -> Option<Rule> {
        let has = |k: &str| t.get(k).is_some();
        let imports =
            has("never_imports").then(|| self.modules(t, "never_imports", label, from, 1));
        let calls = has("never_calls").then(|| self.modules(t, "never_calls", label, from, 2));
        let typed = (has("never_typed_as") || has("values_named")).then(|| {
            for (k, other) in [
                ("never_typed_as", "values_named"),
                ("values_named", "never_typed_as"),
            ] {
                if has(k) && !has(other) {
                    self.add(header, format!("{label}: \"{k}\" needs \"{other}\""));
                }
            }
            let types = self.modules(t, "never_typed_as", label, from, 1);
            let words = self.words(t, label);
            types
                .zip(words)
                .map(|(types, words)| Rule::Typed { words, types })
        });
        let present: Vec<&str> = [
            (imports.is_some(), "never_imports"),
            (calls.is_some(), "never_calls"),
            (typed.is_some(), "never_typed_as"),
        ]
        .into_iter()
        .filter_map(|(p, k)| p.then_some(k))
        .collect();
        match present.len() {
            0 => self.add(
                header,
                format!("{label}: no rule (expected one of: {RULES})"),
            ),
            1 => {
                return imports
                    .flatten()
                    .map(Rule::Imports)
                    .or(calls.flatten().map(Rule::Calls))
                    .or(typed.flatten());
            }
            _ => self.add(
                header,
                format!("{label}: more than one rule ({})", present.join(", ")),
            ),
        }
        None
    }

    /// A required, non-empty string; `None` after reporting why not.
    fn string_field(&mut self, t: &Table, key: &str, label: &str, header: usize) -> Option<String> {
        let Some(item) = t.get(key) else {
            self.add(header, format!("{label}: missing field \"{key}\""));
            return None;
        };
        let at = item_start(item);
        let Some(s) = item.as_str() else {
            self.add(at, format!("{label}: \"{key}\" must be a string"));
            return None;
        };
        if s.trim().is_empty() {
            self.add(at, format!("{label}: \"{key}\" is empty"));
            return None;
        }
        if key == "name" && s.chars().any(char::is_control) {
            self.add(
                at,
                format!("{label}: \"name\" must not contain control characters"),
            );
            return None;
        }
        Some(s.to_string())
    }

    fn module_field(&mut self, t: &Table, key: &str, label: &str, header: usize) -> Option<QName> {
        let Some(item) = t.get(key) else {
            self.add(header, format!("{label}: missing field \"{key}\""));
            return None;
        };
        let Some(s) = item.as_str() else {
            self.add(
                item_start(item),
                format!("{label}: \"{key}\" must be a string"),
            );
            return None;
        };
        self.module_name(s, key, label, item_start(item))
    }

    fn module_name(&mut self, s: &str, field: &str, label: &str, at: usize) -> Option<QName> {
        let lang_and_path = s.split_once(':');
        let reader =
            lang_and_path.and_then(|(l, _)| self.readers.iter().find(|r| r.language() == l));
        if let (Some((lang, _)), None) = (lang_and_path, reader) {
            let supported: Vec<&str> = self.readers.iter().map(|r| r.language()).collect();
            self.add(
                at,
                format!(
                    "{label}: language \"{lang}\" is not read by this arbitre (supported: {})",
                    supported.join(", ")
                ),
            );
            return None;
        }
        let segs: Option<Vec<&str>> = lang_and_path
            .zip(reader)
            .map(|((_, path), r)| path.split(r.separator()).collect());
        if let (Some(segs), Some(r)) = (&segs, reader)
            && segs.iter().all(|g| r.segment_ok(g))
        {
            return Some(QName::new(r.language(), r.separator(), segs));
        }
        let example = reader.or(self.readers.first()).map_or(String::new(), |r| {
            format!("{}:{}", r.language(), r.example())
        });
        self.add(
            at,
            format!("{label}: \"{field}\" must look like \"{example}\", got \"{s}\""),
        );
        None
    }

    /// The strings of a list field with their offsets; the flag is false after a problem.
    fn strings(&mut self, t: &Table, key: &str, label: &str) -> (Vec<(String, usize)>, bool) {
        let Some(item) = t.get(key) else {
            return (Vec::new(), false);
        };
        let at = item_start(item);
        let Some(arr) = item.as_array() else {
            self.add(at, format!("{label}: \"{key}\" must be a list of strings"));
            return (Vec::new(), false);
        };
        if arr.is_empty() {
            self.add(at, format!("{label}: \"{key}\" is empty"));
            return (Vec::new(), false);
        }
        let mut out = Vec::new();
        let mut ok = true;
        for v in arr {
            if let Some(s) = v.as_str() {
                out.push((s.to_string(), start(v.span())));
            } else {
                self.add(
                    start(v.span()),
                    format!("{label}: \"{key}\" must be a list of strings"),
                );
                ok = false;
            }
        }
        (out, ok)
    }

    /// Module names of a list field; `min_segments` 2 for functions (a method name cannot fire).
    fn modules(
        &mut self,
        t: &Table,
        key: &str,
        label: &str,
        from: Option<&QName>,
        min_segments: usize,
    ) -> Option<Vec<QName>> {
        let (items, mut ok) = self.strings(t, key, label);
        let mut out = Vec::new();
        for (s, at) in items {
            match self.module_name(&s, key, label, at) {
                Some(q) if q.segments.len() < min_segments => {
                    self.add(
                        at,
                        format!("{label}: \"{key}\" entry \"{s}\" must name a function from a crate, like \"rust:std::process::exit\""),
                    );
                    ok = false;
                }
                Some(q) if self.entry_ok(&q, from, label, &s, at) => out.push(q),
                _ => ok = false,
            }
        }
        ok.then_some(out)
    }

    /// `values_named`: lowercase words of letters and digits (RG-ST23-1, D-2).
    fn words(&mut self, t: &Table, label: &str) -> Option<Vec<String>> {
        let (items, mut ok) = self.strings(t, "values_named", label);
        let mut out = Vec::new();
        for (s, at) in items {
            if s.is_empty() || !s.chars().all(|c| c.is_ascii_alphanumeric()) {
                self.add(
                    at,
                    format!("{label}: \"values_named\" entry \"{s}\" must be one word (letters and digits)"),
                );
                ok = false;
            } else {
                out.push(s.to_ascii_lowercase());
            }
        }
        (ok && t.get("values_named").is_some()).then_some(out)
    }

    fn entry_ok(
        &mut self,
        q: &QName,
        from: Option<&QName>,
        label: &str,
        s: &str,
        at: usize,
    ) -> bool {
        let Some(from) = from else { return true };
        if q.lang != from.lang {
            self.add(
                at,
                format!("{label}: \"{s}\" is not in the language of \"from\""),
            );
            return false;
        }
        if q.covers(from) {
            self.add(
                at,
                format!("{label}: \"{s}\" contains the rule's own scope"),
            );
            return false;
        }
        true
    }

    fn bypasses(&mut self, item: &Item, declared: &[Invariant]) -> Vec<Bypass> {
        let mut out = Vec::new();
        let mut first: BTreeMap<(String, String), usize> = BTreeMap::new();
        for (k, t) in self.tables(item, "bypass").into_iter().enumerate() {
            let header = start(t.span());
            let Some(b) = self.bypass(t, k + 1, header, declared) else {
                continue;
            };
            let key = (b.file.clone(), b.invariant.clone());
            if let Some(line) = first.get(&key) {
                self.add(
                    header,
                    format!(
                        "bypass of \"{}\" for \"{}\" is declared twice (first at line {line})",
                        b.file, b.invariant
                    ),
                );
            } else {
                first.insert(key, Location::at("", self.text, header).line as usize);
            }
            out.push(b);
        }
        out
    }

    fn bypass(
        &mut self,
        t: &Table,
        rank: usize,
        header: usize,
        declared: &[Invariant],
    ) -> Option<Bypass> {
        let file = t.get("file").and_then(Item::as_str).map(str::to_string);
        let label = file
            .as_ref()
            .map_or(format!("bypass #{rank}"), |f| format!("bypass of \"{f}\""));
        for (k, _) in t {
            if !["file", "invariant", "reason"].contains(&k) {
                self.add(
                    start(t.key(k).and_then(Key::span)),
                    format!("{label}: unknown field \"{k}\""),
                );
            }
        }
        let file = self.file_field(t, &label, header);
        let invariant = self.string_field(t, "invariant", &label, header);
        if let (Some(i), Some(item)) = (&invariant, t.get("invariant"))
            && !declared.iter().any(|d| &d.name == i)
        {
            self.add(
                item_start(item),
                format!("{label}: invariant \"{i}\" is not declared"),
            );
        }
        let reason = self.string_field(t, "reason", &label, header);
        Some(Bypass {
            file: file?,
            invariant: invariant?,
            reason: reason?,
        })
    }

    fn file_field(&mut self, t: &Table, label: &str, header: usize) -> Option<String> {
        let Some(item) = t.get("file") else {
            self.add(header, format!("{label}: missing field \"file\""));
            return None;
        };
        let s = item.as_str().unwrap_or("");
        let ok = !s.is_empty()
            && !s.starts_with('/')
            && !s.ends_with('/')
            && s.split('/').all(|g| !g.is_empty() && g != "." && g != "..");
        if !ok {
            self.add(
                item_start(item),
                format!("{label}: \"file\" must be a repository-relative path like \"src/x.rs\""),
            );
            return None;
        }
        Some(s.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rust::Rust;

    fn parse_rust(text: &str) -> Result<Invariants, Vec<String>> {
        let r = Rust;
        parse(text, &[&r]).map_err(|v| v.iter().map(ToString::to_string).collect())
    }

    fn problems(text: &str) -> Vec<String> {
        parse_rust(text).expect_err("refused")
    }

    const OK: &str = "format = 1\n\n[[invariant]]\nname = \"core-alone\"\ndescription = \"d\"\nfrom = \"rust:demo_core\"\nnever_imports = [\"rust:demo_store\", \"rust:demo_app\"]\n";

    #[test]
    fn accepted_file() {
        let i = parse_rust(OK).unwrap();
        assert_eq!(i.invariants.len(), 1);
        assert_eq!(i.invariants[0].name, "core-alone");
        assert_eq!(i.invariants[0].from.to_string(), "rust:demo_core");
        let Rule::Imports(list) = &i.invariants[0].rule else {
            panic!("imports rule expected")
        };
        assert_eq!(list.len(), 2);
    }

    #[test]
    fn empty_and_comment_only_are_nothing_declared() {
        for t in ["", "  \n", "# only a comment\n"] {
            assert_eq!(parse_rust(t).unwrap(), Invariants::default());
        }
        assert_eq!(parse_rust("format = 1\n").unwrap(), Invariants::default());
    }

    #[test]
    fn format_problems() {
        assert!(
            problems("[[invariant]]\nname = \"a\"\n")
                .contains(&".arbitre/invariants.toml:1:1: missing field \"format\"".to_string())
        );
        assert_eq!(
            problems("format = 2\n"),
            [
                ".arbitre/invariants.toml:1:10: format 2 is not supported by this arbitre (supported: 1)"
            ]
        );
        assert_eq!(
            problems("format = \"1\"\n"),
            [".arbitre/invariants.toml:1:10: \"format\" must be an integer"]
        );
        assert_eq!(
            problems("format = 1\nextends = \"../org\"\n"),
            [".arbitre/invariants.toml:2:1: unknown field \"extends\""]
        );
    }

    #[test]
    fn missing_description_and_duplicate_are_both_reported_in_order() {
        // A-5.
        let text = "format = 1\n\n[[invariant]]\nname = \"core-alone\"\ndescription = \"d\"\nfrom = \"rust:demo_core\"\nnever_imports = [\"rust:demo_store\"]\n\n[[invariant]]\nname = \"core-no-std\"\nfrom = \"rust:demo_core\"\nnever_imports = [\"rust:std\"]\n\n[[invariant]]\nname = \"core-alone\"\ndescription = \"d\"\nfrom = \"rust:demo_core\"\nnever_imports = [\"rust:std\"]\n";
        assert_eq!(
            problems(text),
            [
                ".arbitre/invariants.toml:9:1: invariant \"core-no-std\": missing field \"description\"",
                ".arbitre/invariants.toml:14:1: invariant \"core-alone\" is declared twice (first at line 3)",
            ]
        );
    }

    #[test]
    fn unknown_rule_family_and_no_rule() {
        let t = "format = 1\n[[invariant]]\nname = \"a\"\ndescription = \"d\"\nfrom = \"rust:x\"\nnever_exports = [\"rust:y\"]\n";
        let p = problems(t);
        assert!(p.contains(&".arbitre/invariants.toml:6:1: invariant \"a\": unknown field \"never_exports\" (rules known to this arbitre: never_imports, never_calls, never_typed_as)".to_string()), "{p:?}");
        assert!(p.contains(&".arbitre/invariants.toml:2:1: invariant \"a\": no rule (expected one of: never_imports, never_calls, never_typed_as)".to_string()), "{p:?}");
    }

    #[test]
    fn module_name_problems() {
        let t = |from: &str, imp: &str| {
            format!(
                "format = 1\n[[invariant]]\nname = \"a\"\ndescription = \"d\"\nfrom = \"{from}\"\nnever_imports = [\"{imp}\"]\n"
            )
        };
        assert_eq!(
            problems(&t("python:billing", "rust:y")),
            [
                ".arbitre/invariants.toml:5:8: invariant \"a\": language \"python\" is not read by this arbitre (supported: rust)"
            ]
        );
        assert_eq!(
            problems(&t("arbitre_core", "rust:y")),
            [
                ".arbitre/invariants.toml:5:8: invariant \"a\": \"from\" must look like \"rust:crate::module\", got \"arbitre_core\""
            ]
        );
        assert_eq!(
            problems(&t("rust:crate::store", "rust:y"))[0],
            ".arbitre/invariants.toml:5:8: invariant \"a\": \"from\" must look like \"rust:crate::module\", got \"rust:crate::store\""
        );
        assert_eq!(
            problems(&t("rust:a::b", "rust:a"))[0],
            ".arbitre/invariants.toml:6:18: invariant \"a\": \"rust:a\" contains the rule's own scope"
        );
    }

    #[test]
    fn broken_toml_is_one_problem() {
        let p = problems("name = \"x\n");
        assert_eq!(p.len(), 1);
        assert!(p[0].starts_with(".arbitre/invariants.toml:1:"), "{p:?}");
        assert!(p[0].contains(": invalid TOML: "), "{p:?}");
    }

    fn inv_with(extra: &str) -> String {
        format!("format = 1\n[[invariant]]\n{extra}")
    }

    #[test]
    fn field_problems_one_text_each() {
        let cases: [(&str, &str); 9] = [
            (
                "description = \"d\"\nfrom = \"rust:x\"\nnever_imports = [\"rust:y\"]\n",
                "2:1: invariant #1: missing field \"name\"",
            ),
            (
                "name = \" \"\ndescription = \"d\"\nfrom = \"rust:x\"\nnever_imports = [\"rust:y\"]\n",
                "3:8: invariant #1: \"name\" is empty",
            ),
            (
                "name = \"a\"\ndescription = \"\"\nfrom = \"rust:x\"\nnever_imports = [\"rust:y\"]\n",
                "4:15: invariant \"a\": \"description\" is empty",
            ),
            (
                "name = \"a\"\ndescription = 3\nfrom = \"rust:x\"\nnever_imports = [\"rust:y\"]\n",
                "4:15: invariant \"a\": \"description\" must be a string",
            ),
            (
                "name = \"a\\u0001\"\ndescription = \"d\"\nfrom = \"rust:x\"\nnever_imports = [\"rust:y\"]\n",
                "3:8: invariant #1: \"name\" must not contain control characters",
            ),
            (
                "name = \"a\"\ndescription = \"d\"\nfrom = \"rust:x\"\nnever_imports = []\n",
                "6:17: invariant \"a\": \"never_imports\" is empty",
            ),
            (
                "name = \"a\"\ndescription = \"d\"\nfrom = \"rust:x\"\nnever_imports = \"rust:y\"\n",
                "6:17: invariant \"a\": \"never_imports\" must be a list of strings",
            ),
            (
                "name = \"a\"\ndescription = \"d\"\nfrom = \"rust:x\"\nnever_imports = [3]\n",
                "6:18: invariant \"a\": \"never_imports\" must be a list of strings",
            ),
            (
                "name = \"a\"\ndescription = \"d\"\nfrom = \"rust:x\"\nnever_imports = [\"fake:y\"]\n",
                "6:18: invariant \"a\": language \"fake\" is not read by this arbitre (supported: rust)",
            ),
        ];
        for (extra, want) in cases {
            let p = problems(&inv_with(extra));
            let want = format!(".arbitre/invariants.toml:{want}");
            assert!(p.contains(&want), "want {want}\n got {p:?}");
        }
    }

    #[test]
    fn bypass_structure_problems() {
        let base = inv_with(
            "name = \"a\"\ndescription = \"d\"\nfrom = \"rust:x\"\nnever_imports = [\"rust:y\"]\n",
        );
        let cases: [(&str, &str); 6] = [
            (
                "[[bypass]]\nfile = \"x.rs\"\ninvariant = \"a\"\nreason = \" \"\n",
                "10:10: bypass of \"x.rs\": \"reason\" is empty",
            ),
            (
                "[[bypass]]\nfile = \"/x.rs\"\ninvariant = \"a\"\nreason = \"r\"\n",
                "8:8: bypass of \"/x.rs\": \"file\" must be a repository-relative path like \"src/x.rs\"",
            ),
            (
                "[[bypass]]\nfile = \"a/../x.rs\"\ninvariant = \"a\"\nreason = \"r\"\n",
                "8:8: bypass of \"a/../x.rs\": \"file\" must be a repository-relative path like \"src/x.rs\"",
            ),
            (
                "[[bypass]]\nfile = \"x.rs\"\ninvariant = \"a\"\n",
                "7:1: bypass of \"x.rs\": missing field \"reason\"",
            ),
            (
                "[[bypass]]\nfile = \"x.rs\"\ninvariant = \"a\"\nreason = \"r\"\nglob = 1\n",
                "11:1: bypass of \"x.rs\": unknown field \"glob\"",
            ),
            (
                "[[bypass]]\nfile = \"x.rs\"\ninvariant = \"a\"\nreason = \"r\"\n[[bypass]]\nfile = \"x.rs\"\ninvariant = \"a\"\nreason = \"r\"\n",
                "11:1: bypass of \"x.rs\" for \"a\" is declared twice (first at line 7)",
            ),
        ];
        for (extra, want) in cases {
            let p = problems(&format!("{base}{extra}"));
            let want = format!(".arbitre/invariants.toml:{want}");
            assert!(p.contains(&want), "want {want}\n got {p:?}");
        }
    }

    #[test]
    fn own_scope_and_mixed_language_entries() {
        let p = problems(&inv_with(
            "name = \"a\"\ndescription = \"d\"\nfrom = \"rust:x\"\nnever_imports = [\"rust:x::y\", \"rust:x\"]\n",
        ));
        assert_eq!(
            p,
            [
                ".arbitre/invariants.toml:6:31: invariant \"a\": \"rust:x\" contains the rule's own scope"
            ]
        );
    }

    #[test]
    fn issue_without_position_and_unknown_top_level_type() {
        let i = Issue {
            line: 0,
            column: 0,
            text: "cannot read the file (symbolic link)".into(),
        };
        assert_eq!(
            i.to_string(),
            ".arbitre/invariants.toml: cannot read the file (symbolic link)"
        );
        let p = problems("format = 1\ninvariant = 3\n");
        assert_eq!(
            p,
            [".arbitre/invariants.toml:2:13: \"invariant\" must be an array of tables"]
        );
    }

    const HEAD: &str =
        "format = 1\n[[invariant]]\nname = \"a\"\ndescription = \"d\"\nfrom = \"rust:x\"\n";

    #[test]
    fn three_families_parse() {
        let t = format!(
            "{HEAD}never_calls = [\"rust:std::process::exit\", \"rust:std::dbg\"]\n[[invariant]]\nname = \"b\"\ndescription = \"d\"\nfrom = \"rust:x\"\nvalues_named = [\"Amount\", \"price2\"]\nnever_typed_as = [\"rust:f64\"]\n"
        );
        let i = parse_rust(&t).unwrap().invariants;
        let Rule::Calls(c) = &i[0].rule else {
            panic!("calls expected")
        };
        assert_eq!(c[1].to_string(), "rust:std::dbg");
        let Rule::Typed { words, types } = &i[1].rule else {
            panic!("typed expected")
        };
        assert_eq!(words, &["amount", "price2"]);
        assert_eq!(types[0].to_string(), "rust:f64");
    }

    #[test]
    fn rule_refusals_with_position() {
        let p = ".arbitre/invariants.toml";
        let cases: [(&str, String); 9] = [
            (
                "never_imports = [\"rust:y\"]\nnever_calls = [\"rust:y::z\"]\n",
                format!(
                    "{p}:2:1: invariant \"a\": more than one rule (never_imports, never_calls)"
                ),
            ),
            (
                "never_calls = [\"rust:y::z\"]\nvalues_named = [\"a\"]\nnever_typed_as = [\"rust:f64\"]\n",
                format!(
                    "{p}:2:1: invariant \"a\": more than one rule (never_calls, never_typed_as)"
                ),
            ),
            (
                "never_typed_as = [\"rust:f64\"]\n",
                format!("{p}:2:1: invariant \"a\": \"never_typed_as\" needs \"values_named\""),
            ),
            (
                "values_named = [\"amount\"]\n",
                format!("{p}:2:1: invariant \"a\": \"values_named\" needs \"never_typed_as\""),
            ),
            (
                "never_calls = []\n",
                format!("{p}:6:15: invariant \"a\": \"never_calls\" is empty"),
            ),
            (
                "never_calls = [\"rust:unwrap\"]\n",
                format!(
                    "{p}:6:16: invariant \"a\": \"never_calls\" entry \"rust:unwrap\" must name a function from a crate, like \"rust:std::process::exit\""
                ),
            ),
            (
                "values_named = [\"total_amount\"]\nnever_typed_as = [\"rust:f64\"]\n",
                format!(
                    "{p}:6:17: invariant \"a\": \"values_named\" entry \"total_amount\" must be one word (letters and digits)"
                ),
            ),
            (
                "values_named = []\nnever_typed_as = [\"rust:f64\"]\n",
                format!("{p}:6:16: invariant \"a\": \"values_named\" is empty"),
            ),
            (
                "never_calls = [\"python:a::b\"]\n",
                format!(
                    "{p}:6:16: invariant \"a\": language \"python\" is not read by this arbitre (supported: rust)"
                ),
            ),
        ];
        for (extra, want) in cases {
            let got = problems(&format!("{HEAD}{extra}"));
            assert!(got.contains(&want), "want {want}\n got {got:?}");
        }
    }

    #[test]
    fn two_segments_are_enough_for_a_call() {
        assert!(parse_rust(&format!("{HEAD}never_calls = [\"rust:std::dbg\"]\n")).is_ok());
    }

    #[test]
    fn bypass_problems() {
        let base = "format = 1\n[[invariant]]\nname = \"a\"\ndescription = \"d\"\nfrom = \"rust:x\"\nnever_imports = [\"rust:y\"]\n";
        let p = problems(&format!(
            "{base}[[bypass]]\nfile = \"src/x.rs\"\ninvariant = \"nope\"\nreason = \"r\"\n"
        ));
        assert_eq!(
            p,
            [
                ".arbitre/invariants.toml:9:13: bypass of \"src/x.rs\": invariant \"nope\" is not declared"
            ]
        );
        let ok = format!(
            "{base}[[bypass]]\nfile = \"src/x.rs\"\ninvariant = \"a\"\nreason = \"checked\"\n"
        );
        assert_eq!(parse_rust(&ok).unwrap().bypasses[0].reason, "checked");
    }
}
