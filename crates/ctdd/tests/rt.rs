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
fn when_returns_the_guard_and_records() {
    dir();
    let got: Vec<bool> = [true, false, true]
        .into_iter()
        .enumerate()
        .map(|(i, g)| rt::when("REF-01", &format!("c{i}"), g))
        .collect();
    assert_eq!(got, vec![true, false, true]);
    let l = lines("REF-01");
    assert_eq!(l.iter().filter(|f| f[0] == "call").count(), 3, "{l:?}");
    assert_eq!(l.iter().filter(|f| f[0] == "hit").count(), 2, "{l:?}");
    assert!(
        l.iter().filter(|f| f[0] == "call").all(|f| f.len() == 2),
        "{l:?}"
    );
    // E-1 RG-E1-1. RED until T-4: the hit line carries no key yet.
    let hits: Vec<&Vec<String>> = l.iter().filter(|f| f[0] == "hit").collect();
    assert_eq!(
        hits,
        vec![&["hit", "REF-01", "c0"], &["hit", "REF-01", "c2"]],
        "{l:?}"
    );
}

// E-1 RG-E1-1. RED until T-4: nothing validates the key yet.
#[test]
#[should_panic(expected = "bad case key")]
fn an_empty_case_key_panics() {
    rt::when("REF-02", "", true);
}

// E-1 RG-E1-1. RED until T-4.
#[test]
fn a_case_key_with_tab_or_newline_panics() {
    for bad in ["a\tb", "a\nb", "a\rb"] {
        let r = std::panic::catch_unwind(|| rt::when("REF-03", bad, true));
        assert!(r.is_err(), "{bad:?}");
    }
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
