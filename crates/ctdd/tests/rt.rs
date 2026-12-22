//! ST-133 T-1 red tests: the runtime of tagged tests. One hits directory for the binary; each test its own ids.
use anvil_ctdd::rt::{self, Side};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

fn dir() -> &'static Path {
    static D: OnceLock<PathBuf> = OnceLock::new();
    D.get_or_init(|| {
        let d = Path::new(env!("CARGO_TARGET_TMPDIR")).join("rt-hits");
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        rt::record_to(&d);
        rt::laws_from(&Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/laws"));
        d
    })
}

/// Lines of the hits file for `id`, split on tabs.
fn lines(id: &str) -> Vec<Vec<String>> {
    let text = std::fs::read_to_string(dir().join("hits.tsv")).unwrap_or_default();
    text.lines()
        .map(|l| l.split('\t').map(String::from).collect::<Vec<_>>())
        .filter(|f| f.get(1).map(String::as_str) == Some(id))
        .collect()
}

#[test]
fn case_key_is_16_hex_literal() {
    assert_eq!(rt::case(&42).as_str(), "73475cb40a568e8d");
    assert_eq!(rt::case(&42u8).as_str(), "73475cb40a568e8d");
    assert_eq!(rt::case(&(1, "a")).as_str(), "6eb8c3a9c349e69a");
    assert_eq!(rt::case(&1).as_str(), "6b86b273ff34fce1");
    assert_ne!(rt::case(&1), rt::case(&2));
    assert_eq!(rt::case(&"x"), rt::case(&"x"));
}

#[test]
fn case_key_of_an_unsized_input_is_its_debug_form() {
    let s: &str = "a";
    assert_eq!(rt::case(s), rt::case(&String::from("a")));
}

#[test]
fn when_returns_the_guard_and_records_the_key_on_a_hit_only() {
    dir();
    let got = [
        rt::when("REF-01", rt::case(&1), true),
        rt::when("REF-01", rt::case(&2), false),
    ];
    assert_eq!(got, [true, false]);
    let l = lines("REF-01");
    assert_eq!(
        l,
        vec![
            vec!["call", "REF-01"],
            vec!["hit", "REF-01", "6b86b273ff34fce1"],
            vec!["call", "REF-01"]
        ],
        "{l:?}"
    );
}

#[test]
fn examples_come_from_the_spec() {
    dir();
    let e = rt::examples("REF-01");
    assert_eq!(e.len(), 2);
    assert_eq!((e[0].index, e[0].kind), (0, Side::Out));
    assert_eq!(
        e[0].values,
        vec![("discount".to_string(), "50%".to_string())]
    );
    assert_eq!((e[1].index, e[1].kind), (1, Side::In));
    assert_eq!(
        e[1].values,
        vec![("discount".to_string(), "51%".to_string())]
    );
}

#[test]
fn reading_an_example_records_it() {
    dir();
    let e = rt::examples("TMP-01");
    assert_eq!(e.len(), 3);
    assert_eq!(e[1].get("expires_in"), "7200000ms");
    let l = lines("TMP-01");
    assert_eq!(l, vec![vec!["example", "TMP-01", "1"]], "{l:?}");
}

#[test]
fn an_unknown_id_gives_no_example() {
    dir();
    assert!(rt::examples("REF-99").is_empty());
}
