//! ST-225 PR 2: a comparison reads each tree and each file once, answers as the single reads did, and no git
//! process of it may download.

mod eval_support;

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use anvil_diff::blobs::Blobs;
use anvil_diff::checkout::{entry_at, read_at};
use anvil_diff::comparison::{Analyzer, Context, Outcome, Output, build};
use anvil_diff::model::{Evidence, Observation, Range, Ref, Side};

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .current_dir(dir)
        .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
        .args(args)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .output()
        .unwrap();
    assert!(out.status.success(), "git {args:?}: {out:?}");
    String::from_utf8_lossy(&out.stdout).trim_end().to_string()
}

fn commit(d: &Path, files: &[(&str, &[u8])]) -> String {
    for (p, b) in files {
        if let Some(par) = d.join(p).parent() {
            fs::create_dir_all(par).unwrap();
        }
        fs::write(d.join(p), b).unwrap();
    }
    git(d, &["add", "-A"]);
    git(d, &["commit", "-q", "--allow-empty", "-m", "c"]);
    git(d, &["rev-parse", "HEAD"])
}

fn repo(tag: &str) -> PathBuf {
    let d = eval_support::tmp(tag);
    git(&d, &["init", "-q", "-b", "main"]);
    d
}

/// Adds `name` (raw bytes allowed, which a macOS disk refuses) to the index as a file holding `body`.
fn stage(d: &Path, mode: &str, name: &[u8], body: &[u8]) {
    use std::io::Write;
    use std::process::Stdio;
    let feed = |args: &[&str], input: &[u8]| -> String {
        let mut c = Command::new("git")
            .current_dir(d)
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        c.stdin.take().unwrap().write_all(input).unwrap();
        let out = c.wait_with_output().unwrap();
        assert!(out.status.success(), "{args:?}");
        String::from_utf8(out.stdout).unwrap().trim().into()
    };
    let oid = feed(&["hash-object", "-w", "--stdin"], body);
    let mut line = format!("{mode} {oid}\t").into_bytes();
    line.extend(name);
    line.push(0);
    feed(&["update-index", "-z", "--index-info"], &line);
}

#[test]
fn every_path_reads_as_the_single_reads_did() {
    let d = repo("blobs-same");
    let max = 1_048_576;
    commit(
        &d,
        &[
            ("a.txt", b"one\ntwo\n"),
            ("empty.txt", b""),
            ("dir/in.txt", b"in\n"),
            ("latin1.txt", b"caf\xe9\n"),
            ("max.txt", &vec![b'x'; max]),
            ("over.txt", &vec![b'x'; max + 1]),
        ],
    );
    stage(&d, "100755", b"run.sh", b"#!/bin/sh\n");
    stage(&d, "120000", b"link", b"a.txt");
    stage(&d, "100644", b"bad\xff.txt", b"raw name\n");
    stage(&d, "100644", "real\u{FFFD}.txt".as_bytes(), b"real name\n");
    git(&d, &["commit", "-qm", "odd"]);
    let head = git(&d, &["rev-parse", "HEAD"]);

    let blobs = Blobs::new(&d);
    let mut read = 0;
    for p in [
        "a.txt",
        "empty.txt",
        "dir/in.txt",
        "dir",
        "latin1.txt",
        "max.txt",
        "over.txt",
        "run.sh",
        "link",
        "absent.txt",
        "bad\u{FFFD}.txt",
        "real\u{FFFD}.txt",
        ":/a.txt",
        "A.TXT",
        "",
        "a\0b",
    ] {
        let entry = entry_at(&d, &head, p);
        let old = entry
            .as_ref()
            .ok()
            .and_then(|b| read_at(&d, b).ok())
            .and_then(|b| String::from_utf8(b).ok());
        assert_eq!(blobs.regular(&head, p), entry.is_ok(), "{p:?} is regular");
        for turn in ["first", "again"] {
            assert_eq!(
                blobs.text(&head, p).as_deref(),
                old.as_deref(),
                "{p:?} {turn}"
            );
        }
        read += usize::from(old.is_some());
    }
    assert_eq!(read, 6, "a, empty, in, max, run.sh, real");
    assert_eq!(blobs.text(&"0".repeat(40), "a.txt"), None);
    assert_eq!(blobs.commit("refs/heads/main"), Some(head));
    assert_eq!(
        blobs.commit("main"),
        None,
        "only what resolve_commit accepts"
    );
}

#[test]
fn two_commits_never_share_an_answer() {
    let d = repo("blobs-two");
    let base = commit(&d, &[("a.txt", b"old\n")]);
    let head = commit(&d, &[("a.txt", b"new\n"), ("b.txt", b"b\n")]);
    let blobs = Blobs::new(&d);
    assert_eq!(blobs.text(&base, "a.txt").as_deref(), Some("old\n"));
    assert_eq!(blobs.text(&head, "a.txt").as_deref(), Some("new\n"));
    assert_eq!(blobs.text(&base, "b.txt"), None);
    assert_eq!(blobs.text(&head, "b.txt").as_deref(), Some("b\n"));
}

/// `n` evidence items on every changed file.
struct Cites(usize);

impl Analyzer for Cites {
    fn name(&self) -> &'static str {
        "cites"
    }
    fn version(&self) -> &'static str {
        "1"
    }
    fn run(&self, ctx: &Context) -> Result<Output, String> {
        let one = |path: &str| Evidence {
            kind: "changed".into(),
            reference: Ref {
                ty: "git_blob".into(),
                id: path.into(),
                revision: ctx.head.into(),
            },
            path: Some(path.into()),
            side: Some(Side::New),
            range: Some(Range { start: 1, end: 1 }),
            symbol: None,
            role: "supports".into(),
            claim: "c".into(),
            support: vec![],
        };
        let evidence = ctx.blocks.iter().flat_map(|b| vec![one(&b.path); self.0]);
        Ok(Output {
            observations: vec![Observation {
                id: "o-cites".into(),
                analyzer: "cites".into(),
                kind: "k".into(),
                fragments: vec![],
                text: "t".into(),
                evidence: evidence.collect(),
            }],
            limits: vec![],
        })
    }
}

/// Child half of the count: one build of every shipped analyzer and `Cites`, on what the parent prepared.
#[test]
fn counted_build_child() {
    let var = |k: &str| std::env::var(k).ok();
    let Some(root) = var("ST225_ROOT") else {
        return;
    };
    let cites = Cites(var("ST225_CITES").unwrap().parse().unwrap());
    let shipped = anvil_diff::analyzers::all();
    let mut all: Vec<&dyn Analyzer> = shipped.iter().map(|a| a.as_ref()).collect();
    all.push(&cites);
    let (base, head) = (var("ST225_BASE").unwrap(), var("ST225_HEAD").unwrap());
    let Outcome::Built(c) = build(Path::new(&root), &base, &head, &all).unwrap() else {
        panic!("unavailable");
    };
    let kept = c.observations.iter().find(|o| o.id == "o-cites").unwrap();
    assert_eq!(
        kept.evidence.len(),
        cites.0 * c.blocks.len(),
        "all verified"
    );
}

/// The git processes of one build of `files` changed files with `cites` evidence items each: `<GIT_NO_LAZY_FETCH> <args>`.
fn processes(tag: &str, files: usize, cites: usize) -> Vec<String> {
    let d = repo(tag);
    let named = |v: u8| -> Vec<(String, Vec<u8>)> {
        (0..files)
            .map(|i| {
                (
                    format!("src/f{i}.rs"),
                    format!("pub fn f{i}() -> u8 {{\n    {v}\n}}\n").into_bytes(),
                )
            })
            .collect()
    };
    let write = |v| {
        let f = named(v);
        let f: Vec<(&str, &[u8])> = f.iter().map(|(p, b)| (p.as_str(), b.as_slice())).collect();
        commit(&d, &f)
    };
    let (base, head) = (write(1), write(2));
    let bin = eval_support::tmp(&format!("{tag}-bin"));
    let log = bin.join("log");
    let real = Command::new("sh")
        .args(["-c", "command -v git"])
        .output()
        .unwrap();
    let script = format!(
        "#!/bin/sh\necho \"${{GIT_NO_LAZY_FETCH-unset}} $*\" >> '{}'\nexec '{}' \"$@\"\n",
        log.display(),
        String::from_utf8(real.stdout).unwrap().trim()
    );
    fs::write(bin.join("git"), script).unwrap();
    fs::set_permissions(bin.join("git"), fs::Permissions::from_mode(0o755)).unwrap();
    let path = format!("{}:{}", bin.display(), std::env::var("PATH").unwrap());
    let out = Command::new(std::env::current_exe().unwrap())
        .args(["counted_build_child", "--exact"])
        .env("PATH", path)
        .env("ST225_ROOT", &d)
        .env("ST225_CITES", cites.to_string())
        .env("ST225_BASE", base)
        .env("ST225_HEAD", head)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
    fs::read_to_string(log)
        .unwrap()
        .lines()
        .map(String::from)
        .collect()
}

#[test]
fn the_git_processes_of_a_build_do_not_grow_with_files_or_evidence() {
    let small = processes("blobs-count-s", 2, 1);
    let large = processes("blobs-count-l", 12, 20);
    assert_eq!(small.len(), large.len(), "{large:#?}");
    assert!(small.len() <= 25, "{}: {small:#?}", small.len());
}

#[test]
fn no_git_process_of_a_build_may_download() {
    let all = processes("blobs-lazy", 2, 1);
    let open: Vec<&String> = all
        .iter()
        .filter(|l| !l.starts_with("1 ") && !l.ends_with(" version") && !l.ends_with(" --version"))
        .collect();
    assert!(open.is_empty(), "{open:#?}");
    assert!(
        all.iter().any(|l| l.contains("cat-file --batch")),
        "the long-lived reader is covered"
    );
}
