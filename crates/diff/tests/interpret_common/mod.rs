//! Shared helpers of the ST-207 PR 1a red tests. The fragment id shape `path#n:side:line` is an assumption
//! (ST-206 RG-ST206-26 unmerged): it lives ONLY in `fid` and the placeholders `@F1@`..`@F3@` below.
#![allow(dead_code)]

use std::collections::BTreeMap;

use anvil_core::{Value, decode};
use anvil_diff::interpret::{Candidate, Kind};

pub const REPO: &str = "o/r";

/// The only place that knows the B.1 fragment id shape.
pub fn fid(path: &str, n: u32, side: &str, line: u32) -> String {
    format!("{path}#{n}:{side}:{line}")
}

pub fn f1() -> String {
    fid("src/a.rs", 1, "new", 10)
}
pub fn f2() -> String {
    fid("src/a.rs", 2, "new", 20)
}
pub fn f3() -> String {
    fid("src/b.rs", 1, "new", 5)
}
/// An id that appears only inside the text of `f3`, never as an item.
pub fn ghost() -> String {
    fid("ghost.rs", 9, "new", 1)
}

pub fn fill(template: &str) -> String {
    template
        .replace("@F1@", &f1())
        .replace("@F2@", &f2())
        .replace("@F3@", &f3())
        .replace("@GHOST@", &ghost())
}

pub fn parse(json: &str) -> Value {
    decode(json).unwrap_or_else(|| panic!("not canonical-subset JSON: {json}"))
}

pub fn s(x: &str) -> Value {
    Value::Str(x.into())
}
pub fn int(n: i64) -> Value {
    Value::Int(n)
}
pub fn obj(pairs: &[(&str, Value)]) -> Value {
    Value::Object(
        pairs
            .iter()
            .map(|(k, v)| ((*k).to_string(), v.clone()))
            .collect::<BTreeMap<_, _>>(),
    )
}
pub fn list(v: Vec<Value>) -> Value {
    Value::List(v)
}

/// The request the validator tests run against (hand written, independent of `build_request`):
/// fragments f1, f2, f3 (f3's text mentions `ghost`), excerpt x1 (range 1..40), rationale r1,
/// cycle doc c1, memory note m1.
pub fn request_valid() -> Value {
    parse(&fill(
        r#"{"items":[
 {"id":"@F1@","kind":"fragment","path":"src/a.rs","side":"new","line":10,"text":"let a = helper();"},
 {"id":"@F2@","kind":"fragment","path":"src/a.rs","side":"new","line":20,"text":"let b = 2;"},
 {"id":"@F3@","kind":"fragment","path":"src/b.rs","side":"new","line":5,"text":"see @GHOST@ for details"},
 {"id":"x1","kind":"context_excerpt","path":"src/a.rs","side":"new","range":{"start":1,"end":40},"text":"..."},
 {"id":"r1","kind":"declared_rationale","source":"commit_message","ref":{"id":"87f4fefe","revision":"87f4fefe","type":"git_commit"},"text":"remove duplication"},
 {"id":"c1","kind":"cycle_doc","ref":{"id":"doc","revision":"1","type":"cycle_doc"},"text":"the cycle says so"},
 {"id":"m1","kind":"memory_note","ref":{"id":"mem","revision":"1","type":"memory_note"},"text":"a memory"}
],"pr":{"number":476,"repo":"o/r"},"schema":1,"task":"interpret"}"#,
    ))
}

pub fn answer_valid() -> Value {
    parse(&fill(include_str!(
        "../fixtures/interpret/answer-valid.json"
    )))
}

/// `a.b.0.c`: numeric segments index lists. Panics when the path does not exist (a wrong test, not wrong code).
fn walk<'a>(v: &'a mut Value, path: &str) -> &'a mut Value {
    let mut cur = v;
    for seg in path.split('.').filter(|p| !p.is_empty()) {
        cur = match cur {
            Value::Object(m) => m
                .get_mut(seg)
                .unwrap_or_else(|| panic!("no key {seg} in {path}")),
            Value::List(l) => {
                let i: usize = seg.parse().unwrap_or_else(|_| panic!("bad index {seg}"));
                l.get_mut(i)
                    .unwrap_or_else(|| panic!("no index {i} in {path}"))
            }
            _ => panic!("cannot descend into a scalar at {seg} of {path}"),
        };
    }
    cur
}

/// Copy of `v` with the value at `path` replaced.
pub fn set(v: &Value, path: &str, new: Value) -> Value {
    let mut c = v.clone();
    *walk(&mut c, path) = new;
    c
}

/// Copy of `v` with `key` added (or replaced) in the object at `path` (`""` = root).
pub fn add(v: &Value, path: &str, key: &str, new: Value) -> Value {
    let mut c = v.clone();
    match walk(&mut c, path) {
        Value::Object(m) => {
            m.insert(key.into(), new);
        }
        _ => panic!("{path} is not an object"),
    }
    c
}

/// Copy of `v` with `key` removed from the object at `path`.
pub fn del(v: &Value, path: &str, key: &str) -> Value {
    let mut c = v.clone();
    match walk(&mut c, path) {
        Value::Object(m) => {
            m.remove(key)
                .unwrap_or_else(|| panic!("no key {key} at {path}"));
        }
        _ => panic!("{path} is not an object"),
    }
    c
}

pub fn items(request_json: &str) -> Vec<Value> {
    match parse(request_json) {
        Value::Object(mut m) => match m.remove("items") {
            Some(Value::List(l)) => l,
            other => panic!("no items list: {other:?}"),
        },
        other => panic!("not an object: {other:?}"),
    }
}

/// `{kind: count}` recounted from the stdin document, only kinds present.
pub fn recount(bytes: &str) -> BTreeMap<String, i64> {
    let mut out = BTreeMap::new();
    for it in items(bytes) {
        let Value::Object(m) = it else {
            panic!("item not an object")
        };
        let Some(Value::Str(k)) = m.get("kind") else {
            panic!("item without kind")
        };
        *out.entry(k.clone()).or_insert(0) += 1;
    }
    out
}

pub fn cand(kind: Kind, repo: &str, path: Option<&str>, id: &str, text: &str) -> Candidate {
    Candidate {
        kind,
        repo: repo.into(),
        path: path.map(Into::into),
        id: id.into(),
        text: text.into(),
        side: matches!(kind, Kind::Fragment | Kind::ContextExcerpt).then(|| "new".into()),
        line: matches!(kind, Kind::Fragment).then_some(1),
        range: matches!(kind, Kind::ContextExcerpt).then_some((1, 5)),
        source: matches!(kind, Kind::DeclaredRationale).then(|| "commit_message".into()),
        reference: matches!(
            kind,
            Kind::DeclaredRationale | Kind::MemoryNote | Kind::CycleDoc
        )
        .then(|| obj(&[("id", s("ab12")), ("revision", s("ab12")), ("type", s("x"))])),
    }
}

/// A fragment candidate in the main repository whose id is `fid(path, 1, "new", 1)`.
pub fn frag(path: &str, text: &str) -> Candidate {
    cand(
        Kind::Fragment,
        REPO,
        Some(path),
        &fid(path, 1, "new", 1),
        text,
    )
}
