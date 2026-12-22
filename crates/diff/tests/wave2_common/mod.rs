//! ST-207 wave 2 helpers: a real repository, its comparison with every analyzer, and a hand-written answer.
#![allow(dead_code)]

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use anvil_core::Value;
use anvil_diff::comparison::{Analyzer, Outcome, build_with};
use anvil_diff::compose::{Composed, Inputs, candidates, compose};
use anvil_diff::declared::{Sources, collect};
use anvil_diff::interpret::{Built, Policy, PrMeta, build_request, validate};
use anvil_diff::model::{Comparison, Decision, Side};
use anvil_diff::zones::{self, Zones};

pub const REPO: &str = "o/r";
/// A crate whose modules `a`, `b` and `admin` the code graph resolves.
pub const CRATE: &str = "[package]\nname = \"k\"\nversion = \"0.1.0\"\nedition = \"2024\"\n";
pub const LIB: &str = "pub mod a;\npub mod admin;\npub mod b;\n";

pub fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .current_dir(dir)
        .args([
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "-c",
            "commit.gpgsign=false",
        ])
        .args(args)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim_end().to_string()
}

pub fn commit(d: &Path, files: &[(&str, &str)], message: &str) -> String {
    for (p, b) in files {
        fs::create_dir_all(d.join(p).parent().unwrap()).unwrap();
        fs::write(d.join(p), b).unwrap();
    }
    git(d, &["add", "-A"]);
    git(d, &["commit", "-q", "--allow-empty", "-m", message]);
    git(d, &["rev-parse", "HEAD"])
}

pub fn repo(tag: &str) -> PathBuf {
    let d = crate::eval_support::tmp(tag);
    git(&d, &["init", "-q", "-b", "main"]);
    d
}

/// Everything `Inputs` borrows, for one `base..head`.
pub struct Scene {
    pub root: PathBuf,
    pub c: Comparison,
    pub zones: Zones,
    pub sources: Sources,
}

pub fn zones_of(text: &str) -> Zones {
    zones::parse(&[(".ctdd/stories/ST-1/zones.toml", text)]).unwrap()
}

/// `src/**` is `Gen`, so the importance floor stays out of the way unless a test wants it.
pub fn scene(root: &Path, base: &str, head: &str) -> Scene {
    let all = anvil_diff::analyzers::all();
    let refs: Vec<&dyn Analyzer> = all.iter().map(|a| a.as_ref()).collect();
    let c = match build_with(root, base, head, &refs, &anvil_codegraph::extract_rust).unwrap() {
        Outcome::Built(c) => c,
        other => panic!("{other:?}"),
    };
    let sources = collect(root, &c);
    Scene {
        root: root.into(),
        c,
        zones: zones_of("Gen = [\"src/**\"]\n"),
        sources,
    }
}

impl Scene {
    pub fn inputs(&self) -> Inputs<'_> {
        Inputs {
            root: &self.root,
            comparison: &self.c,
            zones: &self.zones,
            sources: &self.sources,
            repo: REPO,
        }
    }

    /// Fragment id at `path`, `side`, `line`; panics when the line did not change.
    pub fn frag(&self, path: &str, side: Side, line: u32) -> String {
        self.c
            .blocks
            .iter()
            .filter(|b| b.path == path)
            .flat_map(|b| &b.fragments)
            .find(|f| f.side == side && f.line == line)
            .unwrap_or_else(|| panic!("no changed line {path} {side:?} {line}"))
            .id
            .clone()
    }

    pub fn all_of(&self, paths: &[&str]) -> Vec<String> {
        self.c
            .blocks
            .iter()
            .filter(|b| paths.contains(&b.path.as_str()))
            .flat_map(|b| b.fragments.iter().map(|f| f.id.clone()))
            .collect()
    }

    pub fn built(&self, policy: Policy) -> Built {
        let c = candidates(&self.inputs(), &BTreeSet::new());
        let meta = PrMeta {
            number: Some(1),
            title: None,
        };
        build_request(REPO, &meta, &c, &policy).unwrap()
    }

    /// The composition of `answer` on a request built with `policy`; the answer must pass the validator.
    pub fn composed(&self, policy: Policy, answer: impl Fn(&Built) -> Vec<Value>) -> Composed {
        self.composed_with(policy, &[], answer)
    }

    pub fn composed_with(
        &self,
        policy: Policy,
        taken: &[&str],
        answer: impl Fn(&Built) -> Vec<Value>,
    ) -> Composed {
        let b = self.built(policy);
        let v = obj(&[
            ("schema", Value::Int(1)),
            ("decisions", Value::List(answer(&b))),
        ]);
        let a = validate(&v, &b.request).unwrap_or_else(|e| panic!("test answer invalid: {e:?}"));
        let taken = taken.iter().map(|t| t.to_string()).collect();
        compose(&self.inputs(), &a, &b, &taken)
    }
}

pub const CYCLE_DOCS: Policy = Policy {
    allow_memory_notes: false,
    allow_cycle_docs: true,
};

pub fn s(x: &str) -> Value {
    Value::Str(x.into())
}

pub fn obj(kv: &[(&str, Value)]) -> Value {
    Value::Object(kv.iter().map(|(k, v)| (k.to_string(), v.clone())).collect())
}

pub fn strs(x: &[String]) -> Value {
    Value::List(x.iter().map(|x| s(x)).collect())
}

pub fn inferred(text: &str) -> Value {
    obj(&[("text", s(text)), ("basis", s("inferred"))])
}

pub fn declared(text: &str, source: &str) -> Value {
    obj(&[
        ("text", s(text)),
        ("basis", s("declared")),
        ("source", s(source)),
    ])
}

pub fn cite(item: &str, role: &str, claim: &str) -> Value {
    obj(&[("item", s(item)), ("role", s(role)), ("claim", s(claim))])
}

/// A complete answer decision; `over` replaces keys.
pub fn answer(id: &str, fragments: &[String], over: &[(&str, Value)]) -> Value {
    let none = || Value::List(vec![]);
    let mut v = obj(&[
        ("id", s(id)),
        ("category", s("behaviour")),
        ("importance", s("normal")),
        ("before", inferred("old state")),
        ("after", inferred("new state")),
        ("rationale", s("unknown")),
        ("alternatives", none()),
        ("risks", none()),
        ("questions", none()),
        ("fragments", strs(fragments)),
        ("evidence", none()),
    ]);
    if let Value::Object(m) = &mut v {
        m.extend(over.iter().map(|(k, x)| (k.to_string(), x.clone())));
    }
    v
}

/// Id sent for the item whose text contains `needle`; panics unless exactly one does.
pub fn item(b: &Built, kind: &str, needle: &str) -> String {
    let Value::Object(r) = &b.request else {
        panic!()
    };
    let Value::List(items) = &r["items"] else {
        panic!()
    };
    let hits: Vec<String> = items
        .iter()
        .filter_map(|i| match i {
            Value::Object(m) if m["kind"] == s(kind) => match (&m["text"], &m["id"]) {
                (Value::Str(t), Value::Str(id)) if t.contains(needle) => Some(id.clone()),
                _ => None,
            },
            _ => None,
        })
        .collect();
    assert_eq!(hits.len(), 1, "{kind} items with {needle:?}: {hits:?}");
    hits[0].clone()
}

pub fn one(c: &Composed) -> &Decision {
    assert_eq!(c.decisions.len(), 1, "{:?}", c.decisions);
    &c.decisions[0]
}
