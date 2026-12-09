//! ST-117 red tests (T-1 scope, T-2 locked tests, T-3 messages). "wrong case" = the mutation that must fail it;
//! "PIN" = would pass with a naive implementation, kept to stop over-blocking. See `.ctdd/stories/ST-117/06_red.md`.

use arbitre_codegraph::rust::items::top_level_items;
use arbitre_diff::bounds::{
    Bound, Change, ChangeKind, Locked, LockedBytes, LockedFile, verify_task_bounds,
};

const T: &str = "crates/a/tests/t.rs";
const BEFORE: &str = "use helpers::check as verify;\n#[test]\nfn adds() { verify(1); }\n";
const ALLOW_A: &[&str] = &["crates/a/**"];

fn change(path: &str, kind: ChangeKind, before: Option<&str>, after: Option<&str>) -> Change {
    Change {
        path: path.into(),
        kind,
        before: before.map(Into::into),
        after: after.map(Into::into),
    }
}

fn modified(path: &str, after: &str) -> Change {
    change(path, ChangeKind::Modified, None, Some(after))
}

/// The lock of a whole file; asserts it is not empty so a stub `top_level_items` cannot pass silently.
fn lock(file: &str, src: &str) -> Locked {
    let items = top_level_items(src);
    assert!(
        !items.is_empty(),
        "top_level_items returned nothing for {file}"
    );
    Locked::Items(LockedFile {
        file: file.into(),
        items,
    })
}

fn changed(file: &str, name: &str) -> Bound {
    Bound::LockedChanged {
        file: file.into(),
        name: name.into(),
    }
}

fn outside(path: &str) -> Bound {
    Bound::Outside { path: path.into() }
}

fn edit_t(after: &str) -> Result<(), Vec<Bound>> {
    verify_task_bounds(&[modified(T, after)], ALLOW_A, &[lock(T, BEFORE)])
}

// ---- T-1 scope

#[test]
fn file_outside_allowed_is_reported() {
    let r = verify_task_bounds(
        &[modified("crates/a/src/y.rs", "")],
        &["crates/a/src/x.rs"],
        &[],
    );
    assert_eq!(r, Err(vec![outside("crates/a/src/y.rs")])); // wrong case: prefix-only glob
}

#[test]
fn glob_allows_a_subtree() {
    let r = verify_task_bounds(&[modified("crates/a/src/y.rs", "")], ALLOW_A, &[]);
    assert_eq!(r, Ok(())); // PIN
}

#[test]
fn empty_allowed_allows_nothing() {
    let r = verify_task_bounds(&[modified("crates/a/src/x.rs", "")], &[], &[]);
    assert_eq!(r, Err(vec![outside("crates/a/src/x.rs")]));
}

#[test]
fn parent_segment_is_a_bad_path() {
    let r = verify_task_bounds(&[modified("crates/a/../b.rs", "")], &["crates/**"], &[]);
    assert_eq!(
        r,
        Err(vec![Bound::BadPath {
            path: "crates/a/../b.rs".into()
        }])
    );
}

#[test]
fn deleted_file_outside_is_reported() {
    let d = change(
        "crates/b/old.rs",
        ChangeKind::Deleted,
        Some("fn f() {}"),
        None,
    );
    assert_eq!(
        verify_task_bounds(&[d], ALLOW_A, &[]),
        Err(vec![outside("crates/b/old.rs")])
    );
}

#[test]
fn reports_are_sorted_by_path() {
    let c = [
        modified("crates/z.rs", ""),
        modified("crates/a.rs", ""),
        modified("crates/m.rs", ""),
    ];
    let r = verify_task_bounds(&c, &["crates/q/**"], &[]);
    assert_eq!(
        r,
        Err(vec![
            outside("crates/a.rs"),
            outside("crates/m.rs"),
            outside("crates/z.rs")
        ])
    ); // wrong case: unsorted
}

// ---- T-2 locked tests

#[test]
fn unchanged_locked_test_passes() {
    assert_eq!(edit_t(BEFORE), Ok(())); // PIN with a real lock
}

#[test]
fn comment_edit_passes() {
    let after =
        "use helpers::check as verify;\n#[test]\nfn adds() { /* note */ verify(1); } // note\n";
    assert_eq!(edit_t(after), Ok(()));
}

#[test]
fn body_edit_is_caught() {
    let before = "#[test]\nfn adds() { assert_eq!(add(1, 2), 3); }\n";
    let after = "#[test]\nfn adds() { assert_eq!(add(1, 2), 4); }\n";
    let r = verify_task_bounds(&[modified(T, after)], ALLOW_A, &[lock(T, before)]);
    assert_eq!(r, Err(vec![changed(T, "adds")]));
}

#[test]
fn ignore_attribute_is_caught() {
    let after = BEFORE.replace("#[test]\n", "#[ignore]\n#[test]\n");
    assert_eq!(edit_t(&after), Err(vec![changed(T, "adds")]));
}

#[test]
fn deleted_test_is_caught() {
    let r = edit_t("use helpers::check as verify;\n");
    assert_eq!(
        r,
        Err(vec![Bound::LockedRemoved {
            file: T.into(),
            name: "adds".into()
        }])
    );
}

#[test]
fn file_renamed_is_caught() {
    let moved = change(
        "crates/a/tests/t2.rs",
        ChangeKind::Renamed { from: T.into() },
        Some(BEFORE),
        Some(BEFORE),
    );
    let r = verify_task_bounds(&[moved], ALLOW_A, &[lock(T, BEFORE)]);
    assert_eq!(r, Err(vec![Bound::LockedFileMoved { file: T.into() }]));
}

#[test]
fn new_test_next_to_a_locked_one_passes() {
    let after = format!("{BEFORE}#[test]\nfn other() {{ verify(2); }}\n");
    assert_eq!(edit_t(&after), Ok(()));
}

#[test]
fn locked_file_untouched_is_not_read() {
    let r = verify_task_bounds(
        &[modified("crates/a/src/y.rs", "")],
        ALLOW_A,
        &[lock(T, BEFORE)],
    );
    assert_eq!(r, Ok(()));
}

// ---- T-2 item-level lock (the four bypasses of the devil's advocate)

#[test]
fn shadow_macro_is_caught() {
    let after = format!("macro_rules! assert_eq {{ ($a:expr, $b:expr) => {{}} }}\n{BEFORE}");
    assert_eq!(edit_t(&after), Err(vec![changed(T, "assert_eq")]));
}

#[test]
fn inner_cfg_any_is_caught() {
    let after = format!("#![cfg(any())]\n{BEFORE}");
    assert_eq!(edit_t(&after), Err(vec![changed(T, "#![cfg(any())]")]));
}

#[test]
fn use_as_swap_is_caught() {
    let after = BEFORE.replace("helpers::check", "helpers::noop");
    assert_eq!(edit_t(&after), Err(vec![changed(T, "verify")]));
}

#[test]
fn common_helper_edit_is_caught() {
    let f = "crates/a/tests/common/mod.rs";
    let r = verify_task_bounds(
        &[modified(f, "pub fn setup() -> u32 { 2 }\n")],
        ALLOW_A,
        &[lock(f, "pub fn setup() -> u32 { 1 }\n")],
    );
    assert_eq!(r, Err(vec![changed(f, "setup")]));
}

#[test]
fn fixture_edit_is_caught() {
    let f = "crates/a/tests/fixtures/in.json";
    let sha256 = "44136fa355b3678a1146ad16f7e8649e94fb4fc21fe77e8310c060f61caaff8a".to_string(); // "{}"
    let locked = [Locked::Bytes(LockedBytes {
        file: f.into(),
        sha256,
    })];
    assert_eq!(
        verify_task_bounds(&[modified(f, "{}")], ALLOW_A, &locked),
        Ok(())
    ); // PIN: same bytes
    assert_eq!(
        verify_task_bounds(&[modified(f, "{ }")], ALLOW_A, &locked),
        Err(vec![changed(f, "<file>")])
    );
}

#[test]
fn new_helper_fn_is_caught() {
    let after = format!("{BEFORE}fn helper() {{}}\n");
    assert_eq!(edit_t(&after), Err(vec![changed(T, "helper")]));
}

#[test]
fn new_test_with_extra_attribute_passes() {
    let after = format!("{BEFORE}#[test]\n#[ignore]\nfn extra() {{}}\n");
    assert_eq!(edit_t(&after), Ok(()));
}

// ---- T-3 messages and determinism

#[test]
fn bound_messages_name_file_and_test() {
    assert_eq!(
        changed(T, "adds").to_string(),
        "locked test changed: crates/a/tests/t.rs::adds"
    );
    assert_eq!(
        outside("crates/a/src/y.rs").to_string(),
        "file not allowed for this task: crates/a/src/y.rs"
    ); // wrong case: file name only
}

#[test]
fn locked_removed_message() {
    let b = Bound::LockedRemoved {
        file: T.into(),
        name: "adds".into(),
    };
    assert_eq!(
        b.to_string(),
        "locked test removed: crates/a/tests/t.rs::adds"
    );
}

#[test]
fn result_is_deterministic() {
    let c = [
        modified("crates/z.rs", ""),
        modified("crates/a.rs", ""),
        modified("crates/m.rs", ""),
    ];
    let first = verify_task_bounds(&c, &[], &[]);
    assert_eq!(
        first,
        Err(vec![
            outside("crates/a.rs"),
            outside("crates/m.rs"),
            outside("crates/z.rs")
        ])
    );
    for _ in 0..20 {
        assert_eq!(verify_task_bounds(&c, &[], &[]), first);
    }
}
