//! ST-197 T-14, RG-197-14: names, dates, pruning and the two entry points, on real files.

use std::path::{Path, PathBuf};

use jiff::civil::date;

use super::*;

/// 2026-12-13T12:00:00Z and the next day.
const D13: u64 = 1_797_163_200_000;
const D14: u64 = 1_797_249_600_000;

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(ToString::to_string).collect()
}

fn dir(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("anvil-backup-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn store_in(d: &Path) -> SqliteStore {
    crate::store::open(&d.join("anvil.db")).expect("store")
}

fn day_names(first: i8, count: i8) -> Vec<String> {
    (0..count)
        .map(|i| format!("anvil.db.2026-11-{:02}.bak", first + i))
        .collect()
}

#[test]
fn the_name_is_store_dot_date_dot_bak_beside_the_store() {
    let p = backup_path(Path::new("/d/anvil.db"), date(2026, 12, 3));
    assert_eq!(p, PathBuf::from("/d/anvil.db.2026-12-03.bak"));
}

#[test]
fn only_dated_backups_of_this_store_are_read() {
    let got = dates_of(
        Path::new("/d/anvil.db"),
        &names(&[
            "anvil.db.2026-12-13.bak",
            "anvil.db.2026-12-12.bak",
            "anvil.db",
            "anvil.db-wal",
            "other.db.2026-12-13.bak",
            "anvil.db.2026-13-45.bak",
            "anvil.db.2026-12-13.bak.tmp",
            "anvil.db.26-12-13.bak",
        ]),
    );
    assert_eq!(got, vec![date(2026, 12, 13), date(2026, 12, 12)]);
}

#[test]
fn a_copy_is_due_when_none_exists_or_the_newest_is_before_today() {
    let today = date(2026, 12, 13);
    assert!(due(None, today));
    assert!(due(Some(date(2026, 12, 12)), today), "yesterday");
    assert!(!due(Some(today), today), "today");
    assert!(!due(Some(date(2026, 12, 14)), today), "a clock set back");
}

#[test]
fn the_day_is_the_utc_day_of_the_time() {
    assert_eq!(day_of(D13), date(2026, 12, 13));
    assert_eq!(day_of(D14), date(2026, 12, 14));
    assert_eq!(
        day_of(1_797_206_399_999),
        date(2026, 12, 13),
        "23:59:59.999Z"
    );
    assert_eq!(day_of(1_797_206_400_000), date(2026, 12, 14), "midnight");
}

#[test]
fn the_seven_newest_by_the_date_in_the_name_are_kept() {
    let store = Path::new("/d/anvil.db");
    assert_eq!(expired(store, &day_names(1, 7)), Vec::<String>::new());
    assert_eq!(
        expired(store, &day_names(1, 8)),
        names(&["anvil.db.2026-11-01.bak"])
    );
    let mut shuffled = day_names(1, 9);
    shuffled.reverse();
    shuffled.swap(0, 7);
    let mut gone = expired(store, &shuffled);
    gone.sort();
    assert_eq!(
        gone,
        names(&["anvil.db.2026-11-01.bak", "anvil.db.2026-11-02.bak"])
    );
}

#[test]
fn files_that_are_not_backups_are_never_listed_for_deletion() {
    let mut all = day_names(1, 8);
    all.extend(names(&["anvil.db", "notes.txt", "other.db.2026-01-01.bak"]));
    assert_eq!(
        expired(Path::new("/d/anvil.db"), &all),
        names(&["anvil.db.2026-11-01.bak"])
    );
}

#[test]
fn backup_writes_the_dated_copy_and_a_second_one_the_same_day_is_refused() {
    let d = dir("write");
    let s = store_in(&d);
    let path = backup(&s, date(2026, 12, 13)).expect("copy");
    assert_eq!(path, d.join("anvil.db.2026-12-13.bak"));
    assert!(path.exists());
    let again = backup(&s, date(2026, 12, 13)).expect_err("same name");
    assert_eq!(again.id(), "backup_exists");
    assert_eq!(backup(&s, date(2026, 12, 14)).map(|p| p.exists()), Ok(true));
}

#[test]
fn a_copy_that_cannot_be_written_is_backup_failed() {
    use std::os::unix::fs::PermissionsExt;
    let d = dir("failed");
    let s = store_in(&d);
    std::fs::set_permissions(&d, std::fs::Permissions::from_mode(0o555)).unwrap();
    let r = backup(&s, date(2026, 12, 13));
    std::fs::set_permissions(&d, std::fs::Permissions::from_mode(0o755)).unwrap();
    let e = r.expect_err("read-only directory");
    assert_eq!(e.id(), "backup_failed");
}

#[test]
fn at_start_copies_once_per_day_and_stays_silent_the_second_time() {
    let d = dir("start");
    let s = store_in(&d);
    let first = at_start(&s, D13).expect("ok");
    assert_eq!(first, Some(d.join("anvil.db.2026-12-13.bak")));
    assert_eq!(at_start(&s, D13), Ok(None), "newest is today: not due");
    let next = at_start(&s, D14).expect("ok");
    assert_eq!(next, Some(d.join("anvil.db.2026-12-14.bak")));
}

#[test]
fn at_start_does_nothing_when_a_later_copy_exists() {
    let d = dir("later");
    let s = store_in(&d);
    std::fs::write(d.join("anvil.db.2026-12-14.bak"), b"x").unwrap();
    assert_eq!(at_start(&s, D13), Ok(None));
    assert!(!d.join("anvil.db.2026-12-13.bak").exists());
}

#[test]
fn at_start_prunes_to_the_seven_newest_by_name() {
    let d = dir("prune");
    let s = store_in(&d);
    for n in day_names(1, 7) {
        std::fs::write(d.join(&n), b"x").unwrap();
    }
    std::fs::write(d.join("anvil.db.2026-12-13.bak.keep"), b"x").unwrap();
    let made = at_start(&s, D13).expect("ok");
    assert_eq!(made, Some(d.join("anvil.db.2026-12-13.bak")));
    let mut left: Vec<String> = std::fs::read_dir(&d)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|n| n.ends_with(".bak"))
        .collect();
    left.sort();
    assert_eq!(left.len(), 7, "{left:?}");
    assert_eq!(
        left.first().map(String::as_str),
        Some("anvil.db.2026-11-02.bak")
    );
    assert_eq!(
        left.last().map(String::as_str),
        Some("anvil.db.2026-12-13.bak")
    );
    assert!(
        d.join("anvil.db.2026-12-13.bak.keep").exists(),
        "not a backup name"
    );
}

#[test]
fn nothing_is_pruned_when_nothing_is_due() {
    let d = dir("keep");
    let s = store_in(&d);
    for n in day_names(1, 9) {
        std::fs::write(d.join(&n), b"x").unwrap();
    }
    std::fs::write(d.join("anvil.db.2026-12-13.bak"), b"x").unwrap();
    assert_eq!(at_start(&s, D13), Ok(None));
    let count = std::fs::read_dir(&d)
        .unwrap()
        .filter(|e| {
            e.as_ref()
                .unwrap()
                .file_name()
                .to_string_lossy()
                .ends_with(".bak")
        })
        .count();
    assert_eq!(count, 10);
}

/// Set in the child process that runs with a capped file size.
const CAPPED: &str = "ANVIL_TEST_CAPPED_COPY";

/// Caps the size of any file this process writes; a write past it fails instead of killing.
fn cap_file_size(bytes: libc::rlim_t) -> libc::rlim_t {
    let mut lim = libc::rlimit {
        rlim_cur: 0,
        rlim_max: 0,
    };
    // SAFETY: plain libc calls on a local struct, in a process that runs this test only.
    unsafe {
        libc::signal(libc::SIGXFSZ, libc::SIG_IGN);
        assert_eq!(libc::getrlimit(libc::RLIMIT_FSIZE, &mut lim), 0);
        let before = lim.rlim_cur;
        lim.rlim_cur = bytes;
        assert_eq!(libc::setrlimit(libc::RLIMIT_FSIZE, &lim), 0);
        before
    }
}

// RG-246-3 (`st-246` da D-1): a copy cut midway is not the day's copy.
#[test]
fn a_copy_that_fails_midway_leaves_no_backup_and_is_made_again() {
    // the cap is process-wide: the body runs in a child of its own
    if std::env::var_os(CAPPED).is_none() {
        let name = "backup::tests::a_copy_that_fails_midway_leaves_no_backup_and_is_made_again";
        let out = std::process::Command::new(std::env::current_exe().unwrap())
            .args([name, "--exact", "--nocapture"])
            .env(CAPPED, "1")
            .output()
            .unwrap();
        let said = String::from_utf8_lossy(&out.stdout);
        let why = String::from_utf8_lossy(&out.stderr);
        assert!(out.status.success(), "{said}\n{why}");
        assert!(said.contains("1 passed"), "the child ran no test: {said}");
        return;
    }
    let d = dir("midway");
    let st = store_in(&d);
    let beside = || {
        let mut names: Vec<String> = std::fs::read_dir(&d)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    };
    let before = beside();
    let uncapped = cap_file_size(4096);
    let cut = at_start(&st, D13);
    cap_file_size(uncapped);
    assert_eq!(cut.expect_err("capped copy").id(), "backup_failed");
    assert_eq!(beside(), before, "nothing is left behind");
    let copy = d.join("anvil.db.2026-12-13.bak");
    assert_eq!(at_start(&st, D13).expect("retried"), Some(copy.clone()));
    assert!(std::fs::metadata(&copy).unwrap().len() > 4096);
}
