#![cfg(feature = "cache")]
use arbitre_codegraph::{Cache, Kind, Stats, Vis, blob_sha, extract_rust, index_tree};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

fn dir(name: &str) -> PathBuf {
    let d = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("st112-tree-{name}"));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// Three distinct files in `root`.
fn three(root: &Path) -> [&'static str; 3] {
    std::fs::write(root.join("a.rs"), "fn a() {}\n").unwrap();
    std::fs::write(root.join("b.rs"), "fn b() {}\n").unwrap();
    std::fs::write(root.join("c.rs"), "fn c() {}\n").unwrap();
    ["a.rs", "b.rs", "c.rs"]
}

fn s(parsed: usize, hits: usize) -> Stats {
    Stats { parsed, hits }
}

fn git(root: &Path, args: &[&str]) {
    let st = Command::new("git")
        .current_dir(root)
        .args(args)
        .status()
        .unwrap();
    assert!(st.success(), "git {args:?}");
}

fn git_init_commit(root: &Path) {
    git(root, &["init", "-q"]);
    git(root, &["add", "."]);
    git(
        root,
        &[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "commit",
            "-q",
            "-m",
            "x",
        ],
    );
}

#[test]
fn blob_sha_equals_git_hash_object() {
    // Output of `git hash-object` on a file holding exactly these bytes (run once, 2026-12-09).
    assert_eq!(
        blob_sha(b"fn a() {}\n"),
        "ca05282d78fc4edbdc73e5ec2ce1fe1e16725e42"
    );
    assert_eq!(blob_sha(b""), "e69de29bb2d1d6434b8b29ae775ad8c2e48c5391");
}

#[test]
fn first_index_parses_every_file() {
    let root = dir("first");
    let files = three(&root);
    let (out, st) = index_tree(&root, &files, &root.join("db.sqlite"), 1);
    assert_eq!(st, s(3, 0));
    assert_eq!(
        out.iter().map(|(p, _)| p.as_str()).collect::<Vec<_>>(),
        files
    );
}

#[test]
fn second_index_hits_everything() {
    let root = dir("second");
    let files = three(&root);
    let db = root.join("db.sqlite");
    let (first, _) = index_tree(&root, &files, &db, 1);
    let (again, st) = index_tree(&root, &files, &db, 1);
    assert_eq!(st, s(0, 3));
    assert_eq!(again, first);
}

#[test]
fn one_changed_file_reparses_only_it() {
    let root = dir("changed");
    let files = three(&root);
    let db = root.join("db.sqlite");
    index_tree(&root, &files, &db, 1);
    std::fs::write(root.join("b.rs"), "fn b2() {}\n").unwrap();
    assert_eq!(index_tree(&root, &files, &db, 1).1, s(1, 2));
}

#[test]
fn identical_content_in_two_paths_is_one_parse() {
    let root = dir("twopaths");
    std::fs::write(root.join("x.rs"), "fn same() {}\n").unwrap();
    std::fs::write(root.join("y.rs"), "fn same() {}\n").unwrap();
    let (_, st) = index_tree(&root, &["x.rs", "y.rs"], &root.join("db.sqlite"), 1);
    assert_eq!(st, s(1, 1));
}

#[test]
fn linked_worktree_shares_hits() {
    let root = dir("wt-main");
    let files = three(&root);
    git_init_commit(&root);
    let db = dir("wt-db").join("code-index.sqlite");
    assert_eq!(index_tree(&root, &files, &db, 1).1, s(3, 0));
    let wt = dir("wt-linked").join("wt");
    git(
        &root,
        &["worktree", "add", "-q", "--detach", wt.to_str().unwrap()],
    );
    assert_eq!(index_tree(&wt, &files, &db, 1).1, s(0, 3));
}

#[test]
fn untracked_file_is_indexed() {
    let root = dir("untracked");
    std::fs::write(root.join("a.rs"), "fn a() {}\n").unwrap();
    git_init_commit(&root);
    let db = root.join("db.sqlite");
    assert_eq!(index_tree(&root, &["a.rs"], &db, 1).1, s(1, 0));
    std::fs::write(root.join("n.rs"), "fn n() {}\n").unwrap();
    let (out, st) = index_tree(&root, &["a.rs", "n.rs"], &db, 1);
    assert_eq!(st, s(1, 1));
    assert_eq!(out[1].0, "n.rs");
    let syms = &out[1].1.symbols;
    assert_eq!(syms.len(), 1);
    assert_eq!(
        (syms[0].kind, syms[0].symbol_id.as_str(), syms[0].vis),
        (Kind::Fn, "n", Vis::Priv)
    );
}

#[test]
fn key_is_the_content_hash() {
    let root = dir("nogit");
    std::fs::create_dir_all(root.join("sub")).unwrap();
    std::fs::write(root.join("p.rs"), "fn k() {}\n").unwrap();
    std::fs::write(root.join("sub/q.rs"), "fn k() {}\n").unwrap();
    let (_, st) = index_tree(&root, &["p.rs", "sub/q.rs"], &root.join("db.sqlite"), 1);
    assert_eq!(st, s(1, 1));
}

#[test]
fn version_bump_invalidates() {
    let root = dir("bump");
    let files = three(&root);
    let db = root.join("db.sqlite");
    assert_eq!(index_tree(&root, &files, &db, 1).1, s(3, 0));
    assert_eq!(index_tree(&root, &files, &db, 1).1, s(0, 3));
    assert_eq!(index_tree(&root, &files, &db, 2).1, s(3, 0));
}

#[test]
fn deleted_db_is_rebuilt() {
    let root = dir("deleted");
    let files = three(&root);
    let db = root.join("db.sqlite");
    let (first, _) = index_tree(&root, &files, &db, 1);
    std::fs::remove_file(&db).unwrap();
    let (again, st) = index_tree(&root, &files, &db, 1);
    assert_eq!(st, s(3, 0));
    assert_eq!(again, first);
}

#[test]
fn garbage_row_is_reparsed() {
    let root = dir("garbage");
    let files = three(&root);
    let db = root.join("db.sqlite");
    index_tree(&root, &files, &db, 1);
    let conn = rusqlite::Connection::open(&db).unwrap();
    let sql = "UPDATE entries SET body = x'7878' WHERE rowid = (SELECT min(rowid) FROM entries)";
    assert_eq!(conn.execute(sql, []).unwrap(), 1);
    drop(conn);
    let (out, st) = index_tree(&root, &files, &db, 1);
    assert_eq!(st, s(1, 2));
    assert_eq!(out[0].1, extract_rust("fn a() {}\n"));
}

#[test]
fn unwritable_db_still_answers() {
    use std::os::unix::fs::PermissionsExt;
    let root = dir("ro-src");
    let files = three(&root);
    let ro = dir("ro-dir");
    std::fs::set_permissions(&ro, std::fs::Permissions::from_mode(0o555)).unwrap();
    let (out, st) = index_tree(&root, &files, &ro.join("db.sqlite"), 1);
    std::fs::set_permissions(&ro, std::fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(out.len(), 3);
    assert_eq!(st, s(3, 0));
}

#[test]
fn busy_write_is_swallowed() {
    let root = dir("busy");
    let files = three(&root);
    let db = root.join("db.sqlite");
    Cache::open(&db, 1).unwrap();
    let holder = rusqlite::Connection::open(&db).unwrap();
    holder.execute_batch("BEGIN EXCLUSIVE").unwrap();
    let t = Instant::now();
    let (out, st) = index_tree(&root, &files, &db, 1);
    assert!(t.elapsed() < Duration::from_secs(5));
    assert_eq!(out.len(), 3);
    assert_eq!(st, s(3, 0));
}

#[test]
fn two_handles_write_concurrently() {
    let root = dir("concurrent");
    let files = three(&root);
    let db = root.join("db.sqlite");
    let run = || index_tree(&root, &files, &db, 1);
    let (a, b) = std::thread::scope(|sc| {
        let ha = sc.spawn(run);
        let hb = sc.spawn(run);
        (ha.join().unwrap(), hb.join().unwrap())
    });
    assert_eq!(a.0, b.0);
    assert_eq!(a.0.len(), 3);
    assert_eq!(a.1.parsed + a.1.hits, 3);
    assert_eq!(b.1.parsed + b.1.hits, 3);
}
