//! ST-117 T-2 red tests for `top_level_items`. Wrong case: hash only `#[test]` fns, or hash the body only.

use arbitre_codegraph::rust::items::{Item, top_level_items};

const SRC: &str = "#![cfg(any())]\nuse helpers::check as verify;\nmacro_rules! assert_eq { ($a:expr) => {} }\nconst LIMIT: u32 = 3;\nfn helper() {}\n#[test]\nfn adds() { verify(1); }\n";

fn hash_of(src: &str, key: &str) -> String {
    let items = top_level_items(src);
    items
        .iter()
        .find(|i| i.key == key)
        .unwrap_or_else(|| panic!("no item {key} in {items:?}"))
        .hash
        .clone()
}

fn keys(src: &str) -> Vec<String> {
    top_level_items(src)
        .into_iter()
        .map(|Item { key, .. }| key)
        .collect()
}

#[test]
fn every_top_level_item_has_a_key_in_source_order() {
    assert_eq!(
        keys(SRC),
        [
            "#![cfg(any())]",
            "verify",
            "assert_eq",
            "LIMIT",
            "helper",
            "adds"
        ]
    );
}

#[test]
fn hash_is_64_lowercase_hex() {
    let h = hash_of(SRC, "adds");
    assert_eq!(h.len(), 64);
    assert!(h.chars().all(|c| matches!(c, '0'..='9' | 'a'..='f')));
}

#[test]
fn comment_and_whitespace_keep_the_hash() {
    let edited = SRC.replace(
        "fn adds() { verify(1); }",
        "fn adds() {\n    // note\n    verify(1);\n}",
    );
    assert_eq!(hash_of(&edited, "adds"), hash_of(SRC, "adds"));
}

#[test]
fn body_edit_changes_the_hash() {
    let edited = SRC.replace("verify(1)", "verify(2)");
    assert_ne!(hash_of(&edited, "adds"), hash_of(SRC, "adds"));
}

#[test]
fn attribute_is_part_of_the_hash() {
    let edited = SRC.replace("#[test]\n", "#[test]\n#[ignore]\n");
    assert_ne!(hash_of(&edited, "adds"), hash_of(SRC, "adds"));
}

#[test]
fn use_alias_target_is_part_of_the_hash() {
    let edited = SRC.replace("helpers::check", "helpers::noop");
    assert_eq!(keys(&edited), keys(SRC));
    assert_ne!(hash_of(&edited, "verify"), hash_of(SRC, "verify"));
}

#[test]
fn macro_body_is_part_of_the_hash() {
    let edited = SRC.replace("=> {}", "=> { 1 }");
    assert_ne!(hash_of(&edited, "assert_eq"), hash_of(SRC, "assert_eq"));
}
