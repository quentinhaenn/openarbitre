//! `extract` on in-memory snapshots: ST-26 cases 1 to 29 and the property of case 38.

use arbitre_diff::Reader;
use arbitre_diff::extract::{
    Category, Coverage, Decision, ExtractError, Extracted, MAX_CHANGED_FILES, Risk, extract,
};
use arbitre_diff::facts::Snapshot;
use arbitre_diff::rust::Rust;
use proptest::prelude::*;

const PKG: &str = "[package]\nname = \"c\"\nversion = \"0.1.0\"\n\n[dependencies]\nregex = \"1\"\n";

fn run(base: &[(&str, &str)], head: &[(&str, &str)], changed: &[&str]) -> Extracted {
    let readers: [&dyn Reader; 1] = [&Rust];
    let changed: Vec<String> = changed.iter().map(|s| (*s).to_string()).collect();
    extract(
        &Snapshot::from_files(base),
        &Snapshot::from_files(head),
        &changed,
        &readers,
    )
    .unwrap()
}

/// `(id, summary, files, locations)` of each decision.
type Row = (String, String, Vec<String>, Vec<(String, u32)>);

fn rows(e: &Extracted) -> Vec<Row> {
    e.decisions
        .iter()
        .map(|d| {
            (
                d.id.clone(),
                d.summary.clone(),
                d.files.clone(),
                d.locations.clone(),
            )
        })
        .collect()
}

fn row(id: &str, summary: &str, file: &str, line: u32) -> Row {
    (
        id.to_string(),
        summary.to_string(),
        vec![file.to_string()],
        vec![(file.to_string(), line)],
    )
}

fn manifest_with(deps: &str) -> String {
    format!("[package]\nname = \"c\"\nversion = \"0.1.0\"\n\n{deps}")
}

/// A library crate `c` whose `src/lib.rs` is `lib`.
fn krate(lib: &str) -> Vec<(&str, String)> {
    vec![
        ("Cargo.toml", PKG.to_string()),
        ("src/lib.rs", lib.to_string()),
    ]
}

fn as_refs<'a>(v: &'a [(&'a str, String)]) -> Vec<(&'a str, &'a str)> {
    v.iter().map(|(p, t)| (*p, t.as_str())).collect()
}

fn api(base_lib: &str, head_lib: &str) -> Extracted {
    let (b, h) = (krate(base_lib), krate(head_lib));
    run(&as_refs(&b), &as_refs(&h), &["src/lib.rs"])
}

const NO_DECISION_1: &str = "no structural decision in 1 changed files";

#[test]
fn case_1_dependency_added() {
    let head = format!("{PKG}serde = \"1\"\n");
    let e = run(
        &[("Cargo.toml", PKG)],
        &[("Cargo.toml", &head)],
        &["Cargo.toml"],
    );
    assert_eq!(
        rows(&e),
        [row(
            "dependency:Cargo.toml:serde",
            "adds dependency \"serde\" to Cargo.toml",
            "Cargo.toml",
            7
        )]
    );
    assert_eq!(e.note, None);
    let d = &e.decisions[0];
    assert_eq!(
        (d.category, d.coverage, d.risk),
        (Category::Dependency, Coverage::Uncovered, Risk::Unrated)
    );
}

#[test]
fn case_2_dependency_removed_line_of_base() {
    let head = manifest_with("[dependencies]\n");
    let e = run(
        &[("Cargo.toml", PKG)],
        &[("Cargo.toml", &head)],
        &["Cargo.toml"],
    );
    assert_eq!(
        rows(&e),
        [row(
            "dependency:Cargo.toml:regex",
            "removes dependency \"regex\" from Cargo.toml",
            "Cargo.toml",
            6
        )]
    );
}

#[test]
fn case_3_dependency_bumped() {
    let head = PKG.replace("\"1\"", "\"2\"");
    let e = run(
        &[("Cargo.toml", PKG)],
        &[("Cargo.toml", &head)],
        &["Cargo.toml"],
    );
    assert_eq!(
        rows(&e),
        [row(
            "dependency:Cargo.toml:regex",
            "changes dependency \"regex\" in Cargo.toml",
            "Cargo.toml",
            6
        )]
    );
}

#[test]
fn case_4_moved_section_is_one_change() {
    let head = manifest_with("[dependencies]\n\n[dev-dependencies]\nregex = \"1\"\n");
    let e = run(
        &[("Cargo.toml", PKG)],
        &[("Cargo.toml", &head)],
        &["Cargo.toml"],
    );
    assert_eq!(
        rows(&e),
        [row(
            "dependency:Cargo.toml:regex",
            "changes dependency \"regex\" in Cargo.toml",
            "Cargo.toml",
            8
        )]
    );
}

#[test]
fn case_5_reformatted_manifest_decides_nothing() {
    let head = "[package]\nname=\"c\"  \n# a comment\n\nversion  =  \"0.1.0\"\n\n[dependencies]\nregex   =   \"1\"\n";
    let e = run(
        &[("Cargo.toml", PKG)],
        &[("Cargo.toml", head)],
        &["Cargo.toml"],
    );
    assert_eq!(e.decisions, []);
    assert_eq!(e.note.as_deref(), Some(NO_DECISION_1));
}

#[test]
fn case_6_residual_build_settings() {
    let head = PKG.replace("0.1.0", "0.2.0");
    let e = run(
        &[("Cargo.toml", PKG)],
        &[("Cargo.toml", &head)],
        &["Cargo.toml"],
    );
    assert_eq!(
        rows(&e),
        [row(
            "config:Cargo.toml",
            "changes build settings of Cargo.toml",
            "Cargo.toml",
            1
        )]
    );
}

#[test]
fn case_6b_a_dependency_decision_replaces_the_residual() {
    let head = format!("{}serde = \"1\"\n", PKG.replace("0.1.0", "0.2.0"));
    let e = run(
        &[("Cargo.toml", PKG)],
        &[("Cargo.toml", &head)],
        &["Cargo.toml"],
    );
    let ids: Vec<&str> = e.decisions.iter().map(|d| d.id.as_str()).collect();
    assert_eq!(ids, ["dependency:Cargo.toml:serde"]);
}

#[test]
fn case_7_unparsable_head_manifest_is_a_config_decision() {
    let e = run(
        &[("Cargo.toml", PKG)],
        &[("Cargo.toml", "[dependencies")],
        &["Cargo.toml"],
    );
    assert_eq!(
        rows(&e),
        [row(
            "config:Cargo.toml",
            "changes build settings of Cargo.toml",
            "Cargo.toml",
            1
        )]
    );
}

#[test]
fn case_8_new_crate_is_one_module_decision() {
    let x = "[package]\nname = \"x\"\n\n[dependencies]\na = \"1\"\nb = \"1\"\n";
    let base = krate("");
    let mut head = krate("");
    head.push(("x/Cargo.toml", x.to_string()));
    head.push(("x/src/lib.rs", "pub fn f() {}\n".to_string()));
    head.push(("x/src/more.rs", "pub fn g() {}\n".to_string()));
    let e = run(
        &as_refs(&base),
        &as_refs(&head),
        &["x/Cargo.toml", "x/src/lib.rs", "x/src/more.rs"],
    );
    assert_eq!(
        rows(&e),
        [row(
            "module:rust:x",
            "creates module rust:x",
            "x/src/lib.rs",
            1
        )]
    );
}

#[test]
fn case_8b_removed_crate_is_one_module_decision() {
    let x = "[package]\nname = \"x\"\n";
    let mut base = krate("");
    base.push(("x/Cargo.toml", x.to_string()));
    base.push(("x/src/lib.rs", "pub fn f() {}\n".to_string()));
    let head = krate("");
    let e = run(
        &as_refs(&base),
        &as_refs(&head),
        &["x/Cargo.toml", "x/src/lib.rs"],
    );
    assert_eq!(
        rows(&e),
        [row(
            "module:rust:x",
            "removes module rust:x",
            "x/src/lib.rs",
            1
        )]
    );
}

#[test]
fn case_8c_added_workspace_manifest_is_a_configuration() {
    let e = run(
        &[],
        &[("Cargo.toml", "[workspace]\nmembers = []\n")],
        &["Cargo.toml"],
    );
    assert_eq!(
        rows(&e),
        [row(
            "config:Cargo.toml",
            "adds configuration Cargo.toml",
            "Cargo.toml",
            1
        )]
    );
}

#[test]
fn case_9_lockfile_only() {
    let e = run(
        &[("Cargo.lock", "a")],
        &[("Cargo.lock", "b")],
        &["Cargo.lock"],
    );
    assert_eq!(e.decisions, []);
    assert_eq!(
        e.note.as_deref(),
        Some("no structural decision in 0 changed files")
    );
}

const API_ADDED: &str = "changes the public API of src/lib.rs: adds 1, removes 0, changes 0";

#[test]
fn case_10_pub_fn_added() {
    let e = api("// lib\n", "// lib\npub fn f() {}\n");
    assert_eq!(
        rows(&e),
        [row("public_api:src/lib.rs", API_ADDED, "src/lib.rs", 2)]
    );
}

#[test]
fn case_11_signature_changed() {
    let e = api("pub fn f(a: u8) {}\n", "pub fn f(a: u16) {}\n");
    assert_eq!(
        rows(&e),
        [row(
            "public_api:src/lib.rs",
            "changes the public API of src/lib.rs: adds 0, removes 0, changes 1",
            "src/lib.rs",
            1
        )]
    );
}

#[test]
fn case_12_body_only_decides_nothing() {
    let e = api("pub fn f() -> u8 { 1 }\n", "pub fn f() -> u8 { 2 }\n");
    assert_eq!(e.decisions, []);
    assert_eq!(e.note.as_deref(), Some(NO_DECISION_1));
}

#[test]
fn case_13_comment_inside_a_pub_struct() {
    let e = api(
        "pub struct S {\n    pub a: u8,\n}\n",
        "pub struct S {\n    // note\n    /// doc\n    pub a: u8, /* x */\n}\n",
    );
    assert_eq!(e.decisions, []);
}

#[test]
fn case_13b_a_pub_struct_field_is_api() {
    let e = api(
        "pub struct S {\n    pub a: u8,\n}\n",
        "pub struct S {\n    pub a: u16,\n}\n",
    );
    assert_eq!(e.decisions.len(), 1);
}

#[test]
fn case_14_private_rename_vs_public_rename() {
    assert_eq!(api("fn g() {}\n", "fn h() {}\n").decisions, []);
    let e = api("pub fn g() {}\n", "pub fn h() {}\n");
    assert_eq!(
        rows(&e),
        [row(
            "public_api:src/lib.rs",
            "changes the public API of src/lib.rs: adds 1, removes 1, changes 0",
            "src/lib.rs",
            1
        )]
    );
}

#[test]
fn case_15_restricted_visibility_is_not_public() {
    let head = "pub(crate) fn k() {}\npub(super) fn l() {}\npub(in crate) fn m() {}\n";
    assert_eq!(api("", head).decisions, []);
}

#[test]
fn case_16_binary_only_crate_exports_nothing() {
    let main = ("src/main.rs", "mod a;\nfn main() {}\n");
    let base = vec![("Cargo.toml", PKG), main, ("src/a.rs", "")];
    let head = vec![("Cargo.toml", PKG), main, ("src/a.rs", "pub fn f() {}\n")];
    assert_eq!(run(&base, &head, &["src/a.rs"]).decisions, []);
}

#[test]
fn case_17_trait_members() {
    let t = |body: &str| format!("pub trait T {{\n    fn m(&self){body}\n}}\n");
    assert_eq!(api(&t(" {}"), &t(" { let _ = 1; }")).decisions, []);
    let e = api(&t(";"), "pub trait T {\n    fn m(&self, a: u8);\n}\n");
    assert_eq!(
        rows(&e),
        [row(
            "public_api:src/lib.rs",
            "changes the public API of src/lib.rs: adds 0, removes 0, changes 1",
            "src/lib.rs",
            2
        )]
    );
}

#[test]
fn case_17b_inherent_impl_members_need_their_own_pub() {
    let base = "pub struct S;\nimpl S {\n    fn a(&self) {}\n}\n";
    let head = "pub struct S;\nimpl S {\n    fn a(&self) {}\n    pub fn b(&self) {}\n}\n";
    assert_eq!(rows(&api(base, head)).len(), 1);
    assert_eq!(
        api(
            base,
            "pub struct S;\nimpl S {\n    fn a(&self) {}\n    fn b(&self) {}\n}\n"
        )
        .decisions,
        []
    );
}

#[test]
fn case_18_module_created_owns_its_file() {
    let (b, mut h) = (krate(""), krate("mod new;\n"));
    h.push(("src/new.rs", "pub fn n() {}\n".to_string()));
    let e = run(&as_refs(&b), &as_refs(&h), &["src/lib.rs", "src/new.rs"]);
    assert_eq!(
        rows(&e),
        [row(
            "module:rust:c::new",
            "creates module rust:c::new",
            "src/new.rs",
            1
        )]
    );
}

#[test]
fn case_19_module_moved() {
    let mut b = krate("mod a;\n");
    b.push(("src/a.rs", "pub fn n() {}\n".to_string()));
    let mut h = krate("mod b;\n");
    h.push(("src/b.rs", "pub fn n() {}\n".to_string()));
    let e = run(
        &as_refs(&b),
        &as_refs(&h),
        &["src/lib.rs", "src/a.rs", "src/b.rs"],
    );
    let got: Vec<(String, String)> = e
        .decisions
        .iter()
        .map(|d| (d.id.clone(), d.summary.clone()))
        .collect();
    assert_eq!(
        got,
        [
            (
                "module:rust:c::a".to_string(),
                "removes module rust:c::a".to_string()
            ),
            (
                "module:rust:c::b".to_string(),
                "creates module rust:c::b".to_string()
            ),
        ]
    );
}

#[test]
fn case_20_layout_switch_decides_nothing() {
    let mut b = krate("mod foo;\n");
    b.push(("src/foo.rs", "pub fn a() {}\n".to_string()));
    let mut h = krate("mod foo;\n");
    h.push(("src/foo/mod.rs", "pub fn a() {}\n".to_string()));
    let e = run(
        &as_refs(&b),
        &as_refs(&h),
        &["src/foo.rs", "src/foo/mod.rs"],
    );
    assert_eq!(e.decisions, []);
}

#[test]
fn case_21_migration() {
    let e = run(
        &[],
        &[("migrations/001.sql", "create table t();")],
        &["migrations/001.sql"],
    );
    assert_eq!(
        rows(&e),
        [row(
            "migration:migrations/001.sql",
            "adds migration migrations/001.sql",
            "migrations/001.sql",
            1
        )]
    );
    let e = run(
        &[("migrations/001.sql", "create table t();\n")],
        &[("migrations/001.sql", "-- note\ncreate table t();  \n\n")],
        &["migrations/001.sql"],
    );
    assert_eq!(e.decisions, []);
    let e = run(
        &[("migrations/001.sql", "create table t();\n")],
        &[("migrations/001.sql", "create table u();\n")],
        &["migrations/001.sql"],
    );
    assert_eq!(
        e.decisions[0].summary,
        "changes migration migrations/001.sql"
    );
}

#[test]
fn case_22_yaml_config() {
    let ci = ".github/workflows/ci.yml";
    let e = run(&[(ci, "a: 1\n")], &[(ci, "a: 1\n# x\n")], &[ci]);
    assert_eq!(e.decisions, []);
    let e = run(&[(ci, "a: 1\n")], &[(ci, "a: 2\n")], &[ci]);
    assert_eq!(
        rows(&e),
        [row(
            "config:.github/workflows/ci.yml",
            "changes configuration .github/workflows/ci.yml",
            ci,
            1
        )]
    );
    let e = run(&[(ci, "a: 1\n")], &[], &[ci]);
    assert_eq!(
        e.decisions[0].summary,
        "removes configuration .github/workflows/ci.yml"
    );
}

#[test]
fn case_23_toml_config() {
    let e = run(
        &[("clippy.toml", "a=1\n")],
        &[("clippy.toml", "a = 1\n")],
        &["clippy.toml"],
    );
    assert_eq!(e.decisions, []);
    let e = run(
        &[("clippy.toml", "a=1\n")],
        &[("clippy.toml", "a = 2\n")],
        &["clippy.toml"],
    );
    assert_eq!(e.decisions[0].summary, "changes configuration clippy.toml");
    // parses on one side only: changed
    let e = run(
        &[("clippy.toml", "a=1\n")],
        &[("clippy.toml", "a=\n")],
        &["clippy.toml"],
    );
    assert_eq!(e.decisions.len(), 1);
}

#[test]
fn case_24_the_tools_own_file_is_never_a_decision() {
    let p = ".arbitre/decisions/b.toml";
    let e = run(&[], &[(p, "format = 1\n")], &[p]);
    assert_eq!(e.decisions, []);
    assert_eq!(
        e.note.as_deref(),
        Some("no structural decision in 0 changed files")
    );
}

#[test]
fn case_25_invariants_file_is_a_config_decision() {
    let p = ".arbitre/invariants.toml";
    let e = run(&[(p, "format = 1\n")], &[(p, "format = 2\n")], &[p]);
    assert_eq!(
        rows(&e),
        [row(
            "config:.arbitre/invariants.toml",
            "changes configuration .arbitre/invariants.toml",
            p,
            1
        )]
    );
}

#[test]
fn case_26_order_is_category_then_first_file_then_id() {
    let deps = |a: &str, b: &str| {
        let mut v = krate("");
        v.push((
            "a/Cargo.toml",
            format!("[package]\nname = \"a\"\n\n[dependencies]\n{a}"),
        ));
        v.push(("a/src/lib.rs", String::new()));
        v.push((
            "b/Cargo.toml",
            format!("[package]\nname = \"b\"\n\n[dependencies]\n{b}"),
        ));
        v.push(("b/src/lib.rs", String::new()));
        v.push(("m/Cargo.toml", "[package]\nname = \"m\"\n".to_string()));
        v.push(("m/src/lib.rs", String::new()));
        v
    };
    let mut base = deps("", "");
    base.retain(|(p, _)| !p.starts_with("m/"));
    let mut head = deps("x = \"1\"\n", "y = \"1\"\n");
    head[3].1 = "pub fn f() {}\n".to_string();
    head.push(("migrations/1.sql", "x".to_string()));
    head.push(("clippy.toml", "a = 1\n".to_string()));
    let changed = [
        "b/Cargo.toml",
        "clippy.toml",
        "m/Cargo.toml",
        "m/src/lib.rs",
        "migrations/1.sql",
        "a/src/lib.rs",
        "a/Cargo.toml",
    ];
    let e = run(&as_refs(&base), &as_refs(&head), &changed);
    let ids: Vec<&str> = e.decisions.iter().map(|d| d.id.as_str()).collect();
    assert_eq!(
        ids,
        [
            "dependency:a/Cargo.toml:x",
            "dependency:b/Cargo.toml:y",
            "public_api:a/src/lib.rs",
            "module:rust:m",
            "migration:migrations/1.sql",
            "config:clippy.toml",
        ]
    );
}

#[test]
fn case_27_line_shift_moves_only_the_line() {
    let a = api("", "pub fn f() {}\n");
    let b = api("", "\n\n\npub fn f() {}\n");
    let strip = |e: &Extracted| -> Vec<(String, String, Vec<String>, Category)> {
        e.decisions
            .iter()
            .map(|d| (d.id.clone(), d.summary.clone(), d.files.clone(), d.category))
            .collect()
    };
    assert_eq!(strip(&a), strip(&b));
    assert_eq!(a.decisions[0].locations, [("src/lib.rs".to_string(), 1)]);
    assert_eq!(b.decisions[0].locations, [("src/lib.rs".to_string(), 4)]);
}

#[test]
fn case_28_limit_boundary() {
    let readers: [&dyn Reader; 1] = [&Rust];
    let md = |n: usize| -> Vec<String> { (0..n).map(|i| format!("docs/{i}.md")).collect() };
    let s = Snapshot::from_files(&[]);
    let ok = extract(&s, &s, &md(MAX_CHANGED_FILES), &readers).unwrap();
    assert_eq!(
        ok.note.as_deref(),
        Some("no structural decision in 1000 changed files")
    );
    assert_eq!(
        extract(&s, &s, &md(MAX_CHANGED_FILES + 1), &readers),
        Err(ExtractError::ChangeTooLarge {
            files: 1001,
            limit: 1000
        })
    );
    // excluded paths do not count toward the limit
    let mut many = md(MAX_CHANGED_FILES);
    many.push("Cargo.lock".to_string());
    assert!(extract(&s, &s, &many, &readers).is_ok());
}

type Files = Vec<(&'static str, String)>;

fn mixed() -> (Files, Files, Vec<&'static str>) {
    let base = krate("");
    let mut head = krate("pub fn f() {}\nmod n;\n");
    head[0].1 = format!("{PKG}serde = \"1\"\n");
    head.push(("src/n.rs", "pub fn g() {}\n".to_string()));
    head.push(("migrations/1.sql", "x".to_string()));
    head.push((".github/ci.yml", "a: 1\n".to_string()));
    (
        base,
        head,
        vec![
            "Cargo.toml",
            "src/lib.rs",
            "src/n.rs",
            "migrations/1.sql",
            ".github/ci.yml",
        ],
    )
}

#[test]
fn case_29_order_independence() {
    let (base, head, changed) = mixed();
    let forward = run(&as_refs(&base), &as_refs(&head), &changed);
    let (rb, rh): (Vec<_>, Vec<_>) = (
        base.iter().rev().cloned().collect(),
        head.iter().rev().cloned().collect(),
    );
    let rc: Vec<&str> = changed.iter().rev().copied().collect();
    let backward = run(&as_refs(&rb), &as_refs(&rh), &rc);
    assert_eq!(forward.decisions.len(), 5);
    assert_eq!(forward, backward);
    assert_eq!(format!("{forward:?}"), format!("{backward:?}"));
}

#[test]
fn ids_are_unique_and_every_decision_has_a_location() {
    let (base, head, changed) = mixed();
    let e = run(&as_refs(&base), &as_refs(&head), &changed);
    let mut ids: Vec<&str> = e
        .decisions
        .iter()
        .map(|d: &Decision| d.id.as_str())
        .collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), e.decisions.len());
    assert!(
        e.decisions
            .iter()
            .all(|d| !d.locations.is_empty() && !d.files.is_empty())
    );
}

/// Inserts `noise` lines (blank or `prefix`-comment) before the lines picked by `at` (indices modulo line count).
fn noisy(text: &str, prefix: &str, at: &[(usize, bool)]) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let mut out: Vec<String> = Vec::new();
    for (i, l) in lines.iter().enumerate() {
        for (pos, comment) in at {
            if pos % lines.len() == i {
                out.push(if *comment {
                    format!("{prefix} noise")
                } else {
                    String::new()
                });
            }
        }
        out.push((*l).to_string());
    }
    out.join("\n") + "\n"
}

fn core(e: &Extracted) -> Vec<(String, String, Vec<String>)> {
    e.decisions
        .iter()
        .map(|d| (d.id.clone(), d.summary.clone(), d.files.clone()))
        .collect()
}

proptest! {
    // INV-ST26-3 (case 38): blank and comment lines at line starts decide nothing and move nothing but lines.
    #[test]
    fn case_38_cosmetic_noise_changes_no_decision(at in proptest::collection::vec((0usize..40, any::<bool>()), 0..8)) {
        // case 10: public API added
        let lib = "pub struct S {\n    pub a: u8,\n}\npub fn f() {}\n";
        let plain = api("pub struct S {\n    pub a: u8,\n}\n", lib);
        let noised = api(
            &noisy("pub struct S {\n    pub a: u8,\n}\n", "//", &at),
            &noisy(lib, "//", &at),
        );
        prop_assert_eq!(core(&plain), core(&noised));
        // case 3: dependency bumped
        let head = PKG.replace("\"1\"", "\"2\"");
        let plain = run(&[("Cargo.toml", PKG)], &[("Cargo.toml", &head)], &["Cargo.toml"]);
        let (nb, nh) = (noisy(PKG, "#", &at), noisy(&head, "#", &at));
        let noised = run(&[("Cargo.toml", &nb)], &[("Cargo.toml", &nh)], &["Cargo.toml"]);
        prop_assert_eq!(core(&plain), core(&noised));
        // case 22: yaml changed value
        let ci = ".github/ci.yml";
        let plain = run(&[(ci, "a: 1\nb: 2\n")], &[(ci, "a: 1\nb: 3\n")], &[ci]);
        let (nb, nh) = (noisy("a: 1\nb: 2\n", "#", &at), noisy("a: 1\nb: 3\n", "#", &at));
        let noised = run(&[(ci, &nb)], &[(ci, &nh)], &[ci]);
        prop_assert_eq!(core(&plain), core(&noised));
        // and with no real change, noise on the head side alone decides nothing
        let (nb, nh) = (noisy("a: 1\nb: 2\n", "#", &[]), noisy("a: 1\nb: 2\n", "#", &at));
        prop_assert_eq!(run(&[(ci, &nb)], &[(ci, &nh)], &[ci]).decisions, vec![]);
        prop_assert_eq!(api("pub fn f() {}\n", &noisy("pub fn f() {}\n", "//", &at)).decisions, vec![]);
    }
}
