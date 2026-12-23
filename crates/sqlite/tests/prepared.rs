//! The prepared texts file (`docs/decisions/review-precompute.md`, step B).

use std::path::PathBuf;

use anvil_sqlite::prepared::{Prepared, Row};

fn file(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("anvil-prepared-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir.join("c.sqlite")
}

fn row(pr: &str, head: &str, body: &str) -> Row {
    Row {
        pr: pr.into(),
        versions: "v1".into(),
        merge_base: "m1".into(),
        head: head.into(),
        sum: "s".into(),
        body: body.into(),
    }
}

fn all(_: &str, _: &str) -> bool {
    true
}

#[test]
fn a_row_comes_back_for_exactly_what_it_was_made_from() {
    let at = file("exact");
    let db = Prepared::open(&at, "store-1").expect("created");
    let r = row("o/r#7", "h1", "text \u{e9}");
    assert!(db.put(&r, 100, &all));
    drop(db);
    let db = Prepared::open(&at, "store-1").expect("opened again");
    assert_eq!(db.get("o/r#7", "v1", "m1", "h1"), Some(r));
    assert_eq!(db.get("o/r#8", "v1", "m1", "h1"), None);
    assert_eq!(db.get("o/r#7", "v2", "m1", "h1"), None);
    assert_eq!(db.get("o/r#7", "v1", "m2", "h1"), None);
    assert_eq!(db.get("o/r#7", "v1", "m1", "h2"), None);
    db.remove("o/r#7");
    assert_eq!(db.get("o/r#7", "v1", "m1", "h1"), None);
}

#[test]
fn a_pull_request_has_one_row_and_a_write_drops_what_is_no_longer_wanted() {
    let db = Prepared::open(&file("one"), "s").unwrap();
    assert!(db.put(&row("a", "h1", "1"), 100, &all));
    assert!(db.put(&row("b", "h1", "1"), 100, &all));
    assert!(db.put(&row("c", "h1", "1"), 100, &all));
    // the new head of `a` replaces it; `b` is refused by the caller
    assert!(db.put(&row("a", "h2", "2"), 100, &|pr, head| {
        assert_eq!(head, if pr == "a" { "h2" } else { "h1" });
        pr != "b"
    }));
    assert_eq!(db.get("a", "v1", "m1", "h1"), None);
    assert_eq!(db.get("a", "v1", "m1", "h2").unwrap().body, "2");
    assert_eq!(db.get("b", "v1", "m1", "h1"), None);
    assert!(db.get("c", "v1", "m1", "h1").is_some());
    // another version leaves nothing of the old one
    let next = Row {
        versions: "v2".into(),
        ..row("a", "h2", "3")
    };
    assert!(db.put(&next, 100, &all));
    assert_eq!(db.get("a", "v1", "m1", "h2"), None);
    assert_eq!(db.get("c", "v1", "m1", "h1"), None);
    assert_eq!(db.get("a", "v2", "m1", "h2").unwrap().body, "3");
}

#[test]
fn at_the_ceiling_nothing_more_is_kept_and_nothing_kept_is_dropped() {
    let db = Prepared::open(&file("full"), "s").unwrap();
    assert!(db.put(&row("a", "h1", "12345"), 10, &all));
    assert!(db.put(&row("b", "h1", "12345"), 10, &all), "exactly full");
    for _ in 0..3 {
        assert!(!db.put(&row("c", "h1", "1"), 10, &all));
    }
    assert_eq!(db.get("c", "v1", "m1", "h1"), None);
    assert!(db.get("a", "v1", "m1", "h1").is_some() && db.get("b", "v1", "m1", "h1").is_some());
    // its own row does not count against the one that replaces it, in bytes and not in characters
    assert!(db.put(&row("a", "h2", "abcde"), 10, &all));
    assert!(!db.put(&row("a", "h3", "\u{e9}\u{e9}\u{e9}"), 10, &all));
    assert_eq!(
        db.get("a", "v1", "m1", "h2"),
        None,
        "a replaced head goes all the same"
    );
    assert!(db.get("b", "v1", "m1", "h1").is_some());
}

#[test]
fn a_file_of_another_store_is_left_alone() {
    let at = file("owner");
    let db = Prepared::open(&at, "store-1").unwrap();
    assert!(db.put(&row("a", "h1", "1"), 100, &all));
    drop(db);
    assert!(Prepared::open(&at, "store-2").is_none());
    let db = Prepared::open(&at, "store-1").unwrap();
    assert!(db.get("a", "v1", "m1", "h1").is_some());
}

#[test]
fn a_damaged_file_is_made_again() {
    let at = file("damaged");
    for damage in [
        &b"not a database at all, whatever its length"[..],
        &[0xff; 9000],
    ] {
        std::fs::write(&at, damage).unwrap();
        let db = Prepared::open(&at, "s").expect("made again");
        assert_eq!(db.get("a", "v1", "m1", "h1"), None);
        assert!(db.put(&row("a", "h1", "1"), 100, &all));
    }
    assert!(Prepared::open(&at.join("no/such/dir"), "s").is_none());
}

#[test]
fn a_healthy_database_that_is_not_ours_is_never_deleted() {
    let at = file("foreign");
    let theirs = rusqlite::Connection::open(&at).unwrap();
    theirs
        .execute_batch("CREATE TABLE verdicts (id TEXT); INSERT INTO verdicts VALUES ('d1');")
        .unwrap();
    assert!(Prepared::open(&at, "s").is_none());
    drop(theirs);
    let theirs = rusqlite::Connection::open(&at).unwrap();
    let left: String = theirs
        .query_row("SELECT id FROM verdicts", [], |r| r.get(0))
        .unwrap();
    assert_eq!(left, "d1");
}
