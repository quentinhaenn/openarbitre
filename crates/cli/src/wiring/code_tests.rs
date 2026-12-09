//! ST-114 red tests: module `code` on a small git repository (crate `fx`, two files).
//! Locked: a coder never edits them. Specs: `.ctdd/stories/ST-114/02_specs.md`.

use std::path::{Path, PathBuf};
use std::process::Command;

use arbitre_core::{Module, Principal, Schema, Value};
use arbitre_sqlite::SqliteStore;

use super::*;
use crate::clock::SystemClock;
use crate::dispatch::{DispatchError, Dispatcher};
use crate::modules;

const A_RS: &str = "pub struct Block { pub id: u32 }\npub fn reconcile(b: &Block) -> u32 { helper(b) }\nfn helper(b: &Block) -> u32 { b.id }";
const B_RS: &str =
    "use crate::a::reconcile;\npub fn run() { reconcile(&todo) }\n#[test]\nfn runs() { run(); }";

/// A fresh directory; `repo` makes it a git repository holding crate `fx` (files tracked).
fn dir(tag: &str, repo: bool) -> PathBuf {
    let d = std::env::temp_dir().join(format!("arbitre-code-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(d.join("src")).unwrap();
    if repo {
        std::fs::write(
            d.join("Cargo.toml"),
            "[package]\nname = \"fx\"\nversion = \"0.1.0\"\n",
        )
        .unwrap();
        std::fs::write(d.join("src/a.rs"), A_RS).unwrap();
        std::fs::write(d.join("src/b.rs"), B_RS).unwrap();
        for args in [&["init", "-q"][..], &["add", "-A"]] {
            assert!(
                Command::new("git")
                    .current_dir(&d)
                    .args(args)
                    .status()
                    .unwrap()
                    .success()
            );
        }
    }
    d
}

fn s(x: &str) -> Value {
    Value::Str(x.into())
}

fn strs(xs: &[&str]) -> Value {
    Value::List(xs.iter().map(|x| s(x)).collect())
}

/// An input as the Dispatcher hands it over: omitted lists are filled with `[]`.
fn input(action: &str, given: &[(&str, Value)]) -> Value {
    let lists: &[&str] = match action {
        "code.slice" => &["symbols", "files"],
        "code.impact" => &["changed_symbols"],
        _ => &[],
    };
    let mut m: std::collections::BTreeMap<String, Value> = lists
        .iter()
        .map(|k| (k.to_string(), Value::List(vec![])))
        .collect();
    m.extend(given.iter().map(|(k, v)| (k.to_string(), v.clone())));
    Value::Object(m)
}

fn call(
    action: &str,
    given: &[(&str, Value)],
    cwd: &Path,
    db: &Path,
) -> Result<Value, ActionError> {
    run(action, &input(action, given), cwd, db)
}

fn get(v: &Value, k: &str) -> Value {
    let Value::Object(o) = v else {
        panic!("object")
    };
    o.get(k).cloned().unwrap_or_else(|| panic!("no key {k}"))
}

fn refused(r: Result<Value, ActionError>) -> String {
    r.expect_err("refused").id().to_string()
}

// ---- T-1: module and schemas

fn actions() -> Vec<ActionDescriptor> {
    let mut a = Module::<SqliteStore>::actions(&Code);
    a.sort_by(|x, y| x.name.cmp(&y.name));
    a
}

fn action(name: &str) -> ActionDescriptor {
    actions().into_iter().find(|a| a.name == name).expect(name)
}

/// (name, required, type tag) of an object schema's properties.
fn shape(s: &Schema) -> Vec<(String, bool, &'static str)> {
    let Schema::Object(props) = s else {
        panic!("object schema")
    };
    props
        .iter()
        .map(|p| {
            let tag = match &p.schema {
                Schema::String { .. } => "string",
                Schema::Integer { .. } => "int",
                Schema::Boolean => "bool",
                Schema::List(i) if matches!(**i, Schema::String { .. }) => "list<string>",
                Schema::List(i) if matches!(**i, Schema::Object(_)) => "list<object>",
                Schema::Object(_) => "object",
                other => panic!("unexpected {other:?}"),
            };
            (p.name.clone(), p.required, tag)
        })
        .collect()
}

fn sh(items: &[(&str, bool, &'static str)]) -> Vec<(String, bool, &'static str)> {
    items
        .iter()
        .map(|(n, r, t)| (n.to_string(), *r, *t))
        .collect()
}

#[test]
fn four_actions_all_read_only() {
    let names: Vec<_> = actions().iter().map(|a| a.name.clone()).collect();
    assert_eq!(
        names,
        ["code.impact", "code.map", "code.slice", "code.symbol"]
    );
    for a in actions() {
        assert!(!a.mutating && !a.pilot_only, "{}", a.name);
    }
    // Wrong case: one action marked mutating (it would then be refused to agents and the CLI's read path).
}

#[test]
fn input_and_output_schemas() {
    let stats = ("stats", true, "object");
    let (map, symbol) = (action("code.map"), action("code.symbol"));
    assert_eq!(shape(&map.input), sh(&[("path_prefix", false, "string")]));
    assert_eq!(
        shape(&map.output),
        sh(&[
            ("text", true, "string"),
            ("files", true, "int"),
            ("truncated", true, "bool"),
            stats
        ])
    );
    assert_eq!(shape(&symbol.input), sh(&[("query", true, "string")]));
    assert_eq!(
        shape(&symbol.output),
        sh(&[("matches", true, "list<object>"), stats])
    );
    let (slice, impact) = (action("code.slice"), action("code.impact"));
    assert_eq!(
        shape(&slice.input),
        sh(&[
            ("symbols", true, "list<string>"),
            ("files", true, "list<string>"),
            ("depth", false, "int"),
            ("max_bytes", false, "int"),
        ])
    );
    assert_eq!(
        shape(&slice.output),
        sh(&[
            ("bodies", true, "string"),
            ("skeletons", true, "list<string>"),
            ("callers", true, "list<string>"),
            ("tests", true, "list<string>"),
            ("notes", true, "list<string>"),
            ("rules", true, "list<string>"),
            ("truncated", true, "bool"),
            stats
        ])
    );
    assert_eq!(
        shape(&impact.input),
        sh(&[("changed_symbols", true, "list<string>")])
    );
    assert_eq!(
        shape(&impact.output),
        sh(&[
            ("symbols", true, "list<string>"),
            ("files", true, "list<string>"),
            ("tests", true, "list<string>"),
            ("unknown", true, "list<string>"),
            stats
        ])
    );
}

#[test]
fn slice_schema_has_depth_and_cap() {
    let Schema::Object(props) = action("code.slice").input else {
        panic!("object")
    };
    let of = |n: &str| props.iter().find(|p| p.name == n).expect(n).schema.clone();
    assert_eq!(
        of("depth"),
        Schema::Integer {
            minimum: Some(0),
            maximum: Some(2)
        }
    );
    assert_eq!(
        of("max_bytes"),
        Schema::Integer {
            minimum: Some(1),
            maximum: None
        }
    );
    // The depth bound lives in the schema: the Dispatcher refuses depth 3 (`slice_depth_3_refused_by_the_dispatcher`).
}

#[test]
fn module_is_registered() {
    assert!(modules::ids(&modules::all()).contains(&"code"));
    let c = modules::catalog(&modules::all(), |_| true).expect("catalogue valid");
    assert!(c.actions().iter().any(|a| a.name == "code.symbol"));
}

// ---- T-2: map and symbol

#[test]
fn map_of_the_fixture() {
    let (d, db) = (dir("map", true), dir("map-db", false).join("c.sqlite"));
    let out = call("code.map", &[], &d, &db).expect("map");
    assert_eq!(
        get(&out, "text"),
        s(
            "src/a.rs\n  pub struct Block { pub id: u32 }\n  pub fn reconcile(b: &Block) -> u32\nsrc/b.rs\n  pub fn run()\n"
        )
    );
    assert_eq!(get(&out, "files"), Value::Int(2));
    assert_eq!(get(&out, "truncated"), Value::Bool(false));
    let out = call("code.map", &[("path_prefix", s("src/b"))], &d, &db).expect("map");
    assert_eq!(get(&out, "text"), s("src/b.rs\n  pub fn run()\n"));
    assert_eq!(get(&out, "files"), Value::Int(1));
    // Wrong case: ignore path_prefix, or count every indexed file.
}

#[test]
fn map_refuses_parent_path() {
    let (d, db) = (
        dir("dotdot", true),
        dir("dotdot-db", false).join("c.sqlite"),
    );
    let r = call("code.map", &[("path_prefix", s("../x"))], &d, &db);
    assert_eq!(refused(r), "code_path_invalid");
    // Wrong case: skip the `..` check.
}

#[test]
fn map_refuses_absolute_path() {
    let (d, db) = (dir("abs", true), dir("abs-db", false).join("c.sqlite"));
    let r = call("code.map", &[("path_prefix", s("/etc"))], &d, &db);
    assert_eq!(refused(r), "code_path_invalid");
}

#[test]
fn symbol_finds_by_name() {
    let (d, db) = (dir("sym", true), dir("sym-db", false).join("c.sqlite"));
    let out = call("code.symbol", &[("query", s("reconcile"))], &d, &db).expect("symbol");
    let Value::List(matches) = get(&out, "matches") else {
        panic!("list")
    };
    assert_eq!(matches.len(), 1);
    assert_eq!(get(&matches[0], "id"), s("rust:fx::a::reconcile"));
    assert_eq!(get(&matches[0], "kind"), s("fn"));
    assert_eq!(get(&matches[0], "file"), s("src/a.rs"));
    assert_eq!(get(&matches[0], "line"), Value::Int(2));
    // Wrong case: 0-based line, or the kind in another spelling than the lowercase Debug name.
}

#[test]
fn unknown_symbol_name_gives_no_match() {
    let (d, db) = (
        dir("nomatch", true),
        dir("nomatch-db", false).join("c.sqlite"),
    );
    let out = call("code.symbol", &[("query", s("zzzz"))], &d, &db).expect("symbol");
    assert_eq!(get(&out, "matches"), Value::List(vec![]));
}

#[test]
fn repeat_call_hits_cache() {
    let (d, db) = (dir("cache", true), dir("cache-db", false).join("c.sqlite"));
    let first = call("code.map", &[], &d, &db).expect("map");
    assert_eq!(get(&get(&first, "stats"), "parsed"), Value::Int(2));
    assert_eq!(get(&get(&first, "stats"), "hits"), Value::Int(0));
    let second = call("code.map", &[], &d, &db).expect("map");
    assert_eq!(get(&get(&second, "stats"), "parsed"), Value::Int(0));
    assert_eq!(get(&get(&second, "stats"), "hits"), Value::Int(2));
    // Wrong case: never open the cache; the second call parses 2 again.
}

#[test]
fn an_unusable_cache_is_not_an_error() {
    let d = dir("badcache", true);
    let db = d.join("no/such/dir/c.sqlite");
    let out = call("code.map", &[], &d, &db).expect("map still works");
    assert_eq!(get(&get(&out, "stats"), "parsed"), Value::Int(2));
}

// ---- T-3: slice and impact

#[test]
fn slice_of_a_symbol() {
    let (d, db) = (dir("slice", true), dir("slice-db", false).join("c.sqlite"));
    let out = call(
        "code.slice",
        &[("symbols", strs(&["rust:fx::a::reconcile"]))],
        &d,
        &db,
    )
    .expect("slice");
    assert_eq!(
        get(&out, "bodies"),
        s("pub fn reconcile(b: &Block) -> u32 { helper(b) }")
    );
    assert_eq!(
        get(&out, "skeletons"),
        strs(&[
            "pub struct Block { pub id: u32 }",
            "fn helper(b: &Block) -> u32"
        ])
    );
    assert_eq!(get(&out, "callers"), strs(&["rust:fx::b::run"]));
    assert_eq!(get(&out, "tests"), strs(&["rust:fx::b::runs"]));
    assert_eq!(get(&out, "notes"), strs(&[]));
    assert_eq!(get(&out, "rules"), strs(&[]));
    assert_eq!(get(&out, "truncated"), Value::Bool(false));
    // Wrong case: depth default 0 (no skeletons).
}

#[test]
fn slice_depth_0_and_cap() {
    let (d, db) = (dir("cap", true), dir("cap-db", false).join("c.sqlite"));
    let sym = ("symbols", strs(&["rust:fx::a::reconcile"]));
    let out = call(
        "code.slice",
        &[sym.clone(), ("depth", Value::Int(0))],
        &d,
        &db,
    )
    .expect("slice");
    assert_eq!(get(&out, "skeletons"), strs(&[]));
    let out = call("code.slice", &[sym, ("max_bytes", Value::Int(10))], &d, &db).expect("slice");
    assert_eq!(get(&out, "bodies"), s("pub fn rec"));
    assert_eq!(get(&out, "truncated"), Value::Bool(true));
    // Wrong case: ignore max_bytes (the default 20000 applies).
}

#[test]
fn slice_of_a_file() {
    let (d, db) = (dir("file", true), dir("file-db", false).join("c.sqlite"));
    let out = call("code.slice", &[("files", strs(&["src/b.rs"]))], &d, &db).expect("slice");
    assert_eq!(
        get(&out, "bodies"),
        s("pub fn run() { reconcile(&todo) }\nfn runs() { run(); }")
    );
    assert_eq!(
        get(&out, "skeletons"),
        strs(&["pub fn reconcile(b: &Block) -> u32"])
    );
    assert_eq!(get(&out, "callers"), strs(&["rust:fx::b::runs"]));
    // Wrong case: slice every file, or none.
}

#[test]
fn slice_needs_one_target_kind() {
    let (d, db) = (dir("kind", true), dir("kind-db", false).join("c.sqlite"));
    let both = [
        ("symbols", strs(&["rust:fx::a::reconcile"])),
        ("files", strs(&["src/a.rs"])),
    ];
    assert_eq!(
        refused(call("code.slice", &both, &d, &db)),
        "code_input_invalid"
    );
    assert_eq!(
        refused(call("code.slice", &[], &d, &db)),
        "code_input_invalid"
    );
}

#[test]
fn slice_unknown_symbol() {
    let (d, db) = (dir("unk", true), dir("unk-db", false).join("c.sqlite"));
    let r = call(
        "code.slice",
        &[("symbols", strs(&["rust:fx::a::nope"]))],
        &d,
        &db,
    );
    assert_eq!(refused(r), "code_symbol_unknown");
}

#[test]
fn slice_refuses_a_bad_file_path() {
    let (d, db) = (dir("fpath", true), dir("fpath-db", false).join("c.sqlite"));
    let r = call("code.slice", &[("files", strs(&["../a.rs"]))], &d, &db);
    assert_eq!(refused(r), "code_path_invalid");
}

#[test]
fn impact_of_a_type() {
    let (d, db) = (dir("imp", true), dir("imp-db", false).join("c.sqlite"));
    let out = call(
        "code.impact",
        &[("changed_symbols", strs(&["rust:fx::a::Block"]))],
        &d,
        &db,
    )
    .expect("impact");
    assert_eq!(
        get(&out, "symbols"),
        strs(&[
            "rust:fx::a::helper",
            "rust:fx::a::reconcile",
            "rust:fx::b::run",
            "rust:fx::b::runs"
        ])
    );
    assert_eq!(get(&out, "files"), strs(&["src/a.rs", "src/b.rs"]));
    assert_eq!(get(&out, "tests"), strs(&["rust:fx::b::runs"]));
    assert_eq!(get(&out, "unknown"), strs(&[]));
}

#[test]
fn impact_lists_unknown() {
    let (d, db) = (dir("impu", true), dir("impu-db", false).join("c.sqlite"));
    let out = call(
        "code.impact",
        &[("changed_symbols", strs(&["rust:fx::zz"]))],
        &d,
        &db,
    )
    .expect("impact");
    assert_eq!(get(&out, "unknown"), strs(&["rust:fx::zz"]));
    assert_eq!(get(&out, "symbols"), strs(&[]));
    // Wrong case: refuse with code_symbol_unknown instead of listing.
}

#[test]
fn outside_a_repo_is_unreadable() {
    let (d, db) = (dir("plain", false), dir("plain-db", false).join("c.sqlite"));
    assert_eq!(
        refused(call("code.map", &[], &d, &db)),
        "code_repo_unreadable"
    );
    assert_eq!(
        refused(call("code.symbol", &[("query", s("x"))], &d, &db)),
        "code_repo_unreadable"
    );
}

// ---- Dispatcher: the refusals come from the single path

fn dispatch(tag: &str, name: &str, input: Value) -> Result<Value, DispatchError> {
    let d = dir(tag, false);
    let store = crate::store::open(&d.join("s.db")).expect("store");
    let modules = modules::all();
    Dispatcher {
        modules: &modules,
        store: &store,
        clock: &SystemClock,
        author: Principal::LocalCli.author(),
    }
    .call(&Principal::LocalCli, name, input)
}

#[test]
fn the_dispatcher_refuses_a_missing_or_undeclared_key() {
    let missing = dispatch(
        "d-missing",
        "code.symbol",
        Value::Object(Default::default()),
    );
    assert_eq!(
        missing,
        Err(DispatchError::Input("missing key \"query\"".into()))
    );
    let extra = dispatch(
        "d-extra",
        "code.map",
        Value::Object([("zzz".to_string(), Value::Int(1))].into()),
    );
    assert_eq!(
        extra,
        Err(DispatchError::Input("undeclared key \"zzz\"".into()))
    );
}

#[test]
fn the_dispatcher_carries_the_actions_own_refusals() {
    let both = Value::Object(
        [
            ("symbols".to_string(), strs(&["rust:fx::a::reconcile"])),
            ("files".to_string(), strs(&["src/a.rs"])),
        ]
        .into(),
    );
    let Err(DispatchError::Action(e)) = dispatch("d-both", "code.slice", both) else {
        panic!("expected an action refusal")
    };
    assert_eq!(e.id(), "code_input_invalid");
    let up = Value::Object([("path_prefix".to_string(), s("../x"))].into());
    let Err(DispatchError::Action(e)) = dispatch("d-up", "code.map", up) else {
        panic!("expected an action refusal")
    };
    assert_eq!(e.id(), "code_path_invalid");
}

#[test]
fn slice_depth_3_refused_by_the_dispatcher() {
    let raw = Value::Object(
        [
            ("symbols".to_string(), strs(&["rust:fx::a::reconcile"])),
            ("depth".to_string(), Value::Int(3)),
        ]
        .into(),
    );
    let r = dispatch("d-depth", "code.slice", raw);
    assert!(
        matches!(&r, Err(DispatchError::Input(m)) if m.contains("depth")),
        "{r:?}"
    );
    // Wrong case: range-check depth inside the action, or leave the schema unbounded.
}

#[test]
fn package_name_reads_the_quoted_value_only() {
    let toml =
        "[workspace]\nname = \"w\"\n[package]\nversion = \"1\"\nname = \"arbitre-x\" # the crate\n";
    assert_eq!(package_name(toml).as_deref(), Some("arbitre-x"));
    assert_eq!(package_name("[package]\nname.workspace = true\n"), None);
    assert_eq!(package_name("[dependencies]\nname = \"d\"\n"), None);
}
