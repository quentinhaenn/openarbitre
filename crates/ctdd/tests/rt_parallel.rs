//! Several test programs, each with several threads, record in one file: every line arrives, whole.
use anvil_ctdd::rt::{case, when};
use std::collections::BTreeMap;
use std::path::Path;
use std::process::{Command, Stdio};

const PROGRAMS: usize = 4;
const THREADS: usize = 4;
const CASES: usize = 500;

/// Run by the other test, in programs of their own; does nothing in a plain run.
#[test]
fn writer() {
    let Ok(me) = std::env::var("RT_PARALLEL_WRITER") else {
        return;
    };
    std::thread::scope(|s| {
        for t in 0..THREADS {
            let me = &me;
            s.spawn(move || {
                for n in 0..CASES {
                    when("REF-01", case(&(me, t, n)), true);
                }
            });
        }
    });
}

#[test]
fn programs_writing_at_once_lose_and_cut_no_line() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("rt-parallel");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let programs: Vec<_> = (0..PROGRAMS)
        .map(|p| {
            Command::new(std::env::current_exe().unwrap())
                .args(["--exact", "writer"])
                .env("LAW_HITS_DIR", &dir)
                .env("RT_PARALLEL_WRITER", p.to_string())
                .stdout(Stdio::null())
                .spawn()
                .unwrap()
        })
        .collect();
    for mut p in programs {
        assert!(p.wait().unwrap().success());
    }
    let text = std::fs::read_to_string(dir.join("hits.tsv")).unwrap();
    let mut seen: BTreeMap<&str, usize> = BTreeMap::new();
    for line in text.lines() {
        *seen.entry(line).or_default() += 1;
    }
    assert_eq!(seen.remove("call\tREF-01"), Some(8000));
    assert_eq!(seen.len(), 8000, "one line per case");
    let whole = |l: &str| {
        l.strip_prefix("hit\tREF-01\t")
            .is_some_and(|k| k.len() == 16)
    };
    assert!(seen.iter().all(|(l, n)| whole(l) && *n == 1), "{seen:?}");
}
