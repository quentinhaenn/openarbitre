//! Structure facts of the Rust reader on in-memory snapshots (ST-26 RG-ST26-3 to 5).

use arbitre_diff::Reader;
use arbitre_diff::facts::{Snapshot, Structure};
use arbitre_diff::rust::Rust;

fn facts(files: &[(&str, &str)], wanted: &[&str]) -> Structure {
    let wanted: Vec<String> = wanted.iter().map(|s| (*s).to_string()).collect();
    Rust.structure(&Snapshot::from_files(files), &wanted)
}

fn items(lib: &str) -> Vec<(String, String, String)> {
    let f = facts(
        &[
            ("Cargo.toml", "[package]\nname = \"c\"\n"),
            ("src/lib.rs", lib),
        ],
        &["src/lib.rs"],
    );
    f.public_items
        .into_iter()
        .map(|i| (i.kind.to_string(), i.path, i.signature))
        .collect()
}

fn item(kind: &str, path: &str, sig: &str) -> (String, String, String) {
    (kind.to_string(), path.to_string(), sig.to_string())
}

#[test]
fn dependencies_by_section_with_sorted_specs_and_first_line() {
    let toml = "[package]\nname = \"c\"\n\n[dependencies]\nserde = \"1\"\n\n[dev-dependencies]\nserde = \"1\"\n\n[target.'cfg(unix)'.dependencies]\nlibc = { version = \"0.2\", features = [\"x\"] }\n\n[workspace.dependencies]\nw = \"3\"\n";
    let f = facts(&[("Cargo.toml", toml)], &["Cargo.toml"]);
    let got: Vec<(&str, Vec<&str>, u32)> = f
        .dependencies
        .iter()
        .map(|d| {
            (
                d.name.as_str(),
                d.specs.iter().map(String::as_str).collect(),
                d.line,
            )
        })
        .collect();
    assert_eq!(
        got,
        [
            (
                "libc",
                vec!["target.cfg(unix).dependencies={\"features\"=[\"x\"],\"version\"=\"0.2\"}"],
                11
            ),
            (
                "serde",
                vec!["dependencies=\"1\"", "dev-dependencies=\"1\""],
                5
            ),
            ("w", vec!["workspace.dependencies=\"3\""], 14),
        ]
    );
}

#[test]
fn table_form_and_inline_form_of_a_dependency_agree() {
    let a = "[dependencies]\nx = { version = \"1\", optional = true }\n";
    let b = "[dependencies.x]\noptional = true\nversion = \"1\"\n";
    let (fa, fb) = (
        facts(&[("Cargo.toml", a)], &["Cargo.toml"]),
        facts(&[("Cargo.toml", b)], &["Cargo.toml"]),
    );
    assert_eq!(fa.dependencies[0].specs, fb.dependencies[0].specs);
}

#[test]
fn settings_ignore_dependencies_and_layout_but_not_other_keys() {
    let base = "[package]\nname = \"c\"\nversion = \"1\"\n[dependencies]\na = \"1\"\n";
    let dep_only =
        "[package]\n# c\nname = \"c\"\nversion = \"1\"\n[dependencies]\na = \"1\"\nb = \"1\"\n";
    let bumped = "[package]\nname = \"c\"\nversion = \"2\"\n[dependencies]\na = \"1\"\n";
    let s = |t: &str| {
        facts(&[("Cargo.toml", t)], &["Cargo.toml"]).manifests[0]
            .settings
            .clone()
    };
    assert_eq!(s(base), s(dep_only));
    assert_ne!(s(base), s(bumped));
    assert_eq!(s("[package"), None);
}

#[test]
fn only_wanted_existing_manifests_are_read() {
    let f = facts(
        &[
            ("Cargo.toml", "[package]\nname = \"c\"\n"),
            ("a/Cargo.toml", "[package]\nname = \"a\"\n"),
        ],
        &["a/Cargo.toml", "gone/Cargo.toml", "README.md"],
    );
    let paths: Vec<&str> = f.manifests.iter().map(|m| m.path.as_str()).collect();
    assert_eq!(paths, ["a/Cargo.toml"]);
}

#[test]
fn public_items_of_every_kind_by_bare_pub() {
    let src = "pub fn f(a: u8) -> u8 { a }\npub struct S { pub a: u8 }\npub enum E { A }\npub union U { a: u8 }\npub trait T { fn m(&self); }\npub type A = u8;\npub const C: u8 = 1;\npub static ST: u8 = 2;\npub mod m { pub fn inner() {} }\npub use std::fmt::Debug;\nfn private() {}\npub(crate) fn k() {}\n";
    let got = items(src);
    let want = [
        item("fn", "f", "pub fn f ( a : u8 ) -> u8"),
        item("struct", "S", "pub struct S { pub a : u8 }"),
        item("enum", "E", "pub enum E { A }"),
        item("union", "U", "pub union U { a : u8 }"),
        item("trait", "T", "pub trait T"),
        item("fn", "T::m", "fn m ( & self ) ;"),
        item("type", "A", "pub type A = u8 ;"),
        item("const", "C", "pub const C : u8 = 1 ;"),
        item("static", "ST", "pub static ST : u8 = 2 ;"),
        item("mod", "m", "pub mod m"),
        item("fn", "m::inner", "pub fn inner ( )"),
        item(
            "use",
            "std :: fmt :: Debug",
            "pub use std :: fmt :: Debug ;",
        ),
    ];
    assert_eq!(got, want);
}

#[test]
fn restricted_visibility_and_test_modules_are_not_public() {
    assert_eq!(
        items("pub(crate) fn a() {}\npub(super) fn b() {}\npub(in crate::x) fn c() {}\n"),
        []
    );
    assert_eq!(
        items("#[cfg(test)]\nmod tests {\n    pub fn helper() {}\n}\n"),
        []
    );
    // a different attribute does not hide the next item
    assert_eq!(items("#[inline]\npub fn f() {}\n").len(), 1);
}

#[test]
fn impl_and_trait_members() {
    let src = "pub struct S;\nimpl S {\n    pub fn a(&self) {}\n    fn hidden(&self) {}\n}\nimpl Clone for S {\n    fn clone(&self) -> S { S }\n}\ntrait Private { fn p(&self); }\n";
    assert_eq!(
        items(src),
        [
            item("struct", "S", "pub struct S ;"),
            item("fn", "S::a", "pub fn a ( & self )"),
        ]
    );
}

#[test]
fn comments_and_bodies_are_not_in_the_signature() {
    let got = items("/// doc\npub fn f(/* a */ x: u8) -> u8 { // body\n    x\n}\n");
    assert_eq!(got, [item("fn", "f", "pub fn f ( x : u8 ) -> u8")]);
}

#[test]
fn a_file_that_does_not_parse_gives_no_item() {
    assert_eq!(items("pub fn f( {"), []);
}

#[test]
fn items_come_from_library_crates_and_wanted_files_only() {
    let pkg = "[package]\nname = \"c\"\n";
    let bin = facts(
        &[("Cargo.toml", pkg), ("src/main.rs", "pub fn f() {}\n")],
        &["src/main.rs"],
    );
    assert_eq!(bin.public_items, []);
    let bin_module = facts(
        &[
            ("Cargo.toml", pkg),
            ("src/main.rs", "mod a;\n"),
            ("src/a.rs", "pub fn f() {}\n"),
        ],
        &["src/a.rs"],
    );
    assert_eq!(bin_module.public_items, []);
    let lib_and_bin = facts(
        &[
            ("Cargo.toml", pkg),
            ("src/lib.rs", ""),
            ("src/main.rs", "pub fn f() {}\n"),
        ],
        &["src/lib.rs", "src/main.rs"],
    );
    assert_eq!(lib_and_bin.public_items, []);
    let unwanted = facts(
        &[
            ("Cargo.toml", pkg),
            ("src/lib.rs", "pub fn f() {}\n"),
            ("src/a.rs", "pub fn g() {}\n"),
        ],
        &["src/a.rs"],
    );
    let files: Vec<&str> = unwanted
        .public_items
        .iter()
        .map(|i| i.file.as_str())
        .collect();
    assert_eq!(files, ["src/a.rs"]);
    assert_eq!(unwanted.public_items[0].module, "rust:c::a");
    assert_eq!(unwanted.public_items[0].line, 1);
}

#[test]
fn modules_are_file_modules_of_lib_and_bin_targets_over_the_whole_snapshot() {
    let f = facts(
        &[
            ("Cargo.toml", "[package]\nname = \"demo-core\"\n"),
            ("src/lib.rs", "mod a;\n"),
            ("src/a/mod.rs", ""),
            ("src/a/b.rs", ""),
            ("src/bin/tool.rs", ""),
            ("tests/it.rs", ""),
            ("benches/b.rs", ""),
            ("examples/e.rs", ""),
            ("build.rs", ""),
        ],
        &[],
    );
    let got: Vec<(String, &str)> = f
        .modules
        .iter()
        .map(|m| (m.name.to_string(), m.file.as_str()))
        .collect();
    assert_eq!(
        got,
        [
            ("rust:demo_core".to_string(), "src/lib.rs"),
            ("rust:demo_core::a".to_string(), "src/a/mod.rs"),
            ("rust:demo_core::a::b".to_string(), "src/a/b.rs"),
            ("rust:tool".to_string(), "src/bin/tool.rs"),
        ]
    );
}

#[test]
fn a_language_without_structure_adds_nothing() {
    struct Plain;
    impl Reader for Plain {
        fn language(&self) -> &'static str {
            "plain"
        }
        fn separator(&self) -> &'static str {
            "/"
        }
        fn segment_ok(&self, _: &str) -> bool {
            true
        }
        fn example(&self) -> &'static str {
            "a"
        }
        fn handles(&self, _: &str) -> bool {
            false
        }
        fn read(&self, _: &Snapshot) -> arbitre_diff::Extraction {
            arbitre_diff::Extraction::default()
        }
    }
    let s = Snapshot::from_files(&[("Cargo.toml", "x")]);
    assert_eq!(
        Plain.structure(&s, &["Cargo.toml".to_string()]),
        Structure::default()
    );
}

#[test]
fn cfg_all_test_module_is_hidden_from_public_api() {
    assert_eq!(
        items("#[cfg(all(test, unix))]\npub mod t { pub fn a() {} }\n"),
        []
    );
    // Wrong case: `.contains("cfg(test)")` misses `all(test, ..)`.
}

#[test]
fn cfg_not_test_module_is_kept() {
    assert_eq!(
        items("#[cfg(not(test))]\npub mod v { pub fn c() {} }\n"),
        [
            item("mod", "v", "pub mod v"),
            item("fn", "v::c", "pub fn c ( )")
        ]
    );
    // Wrong case: `not(test)` taken as test. Pin: passes before the change.
}

#[test]
fn doc_text_is_not_a_cfg() {
    assert_eq!(
        items("#[doc = \"cfg(test)\"]\npub fn f() {}\n"),
        [item("fn", "f", "pub fn f ( )")]
    );
    // Wrong case: substring match hides `f`.
}

#[test]
fn cfg_any_test_is_kept() {
    assert_eq!(
        items("#[cfg(any(test, unix))]\npub fn d() {}\n"),
        [item("fn", "d", "pub fn d ( )")]
    );
    // Wrong case: `any(test, ..)` taken as test. Pin: passes before the change.
}
