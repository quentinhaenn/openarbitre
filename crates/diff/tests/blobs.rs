//! ST-225 PR 2: a comparison reads each tree and each file once, answers as the single reads did, and no git
//! process of it may download.

mod eval_support;

use std::collections::BTreeSet;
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
    // a decomposed name, as a Linux commit can hold: git on macOS does not find it by path
    stage(&d, "100644", "e\u{301}te\u{301}.txt".as_bytes(), b"nfd\n");
    stage(&d, "100644", "\u{e9}t\u{e9}.md".as_bytes(), b"nfc\n");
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
        "e\u{301}te\u{301}.txt",
        "\u{e9}t\u{e9}.md",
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
    let nfd = usize::from(!cfg!(target_os = "macos"));
    assert_eq!(read, 7 + nfd, "a, empty, in, max, run.sh, real, nfc");
    assert_eq!(blobs.text(&"0".repeat(40), "a.txt"), None);
    assert_eq!(blobs.commit("refs/heads/main"), Some(head));
    assert_eq!(
        blobs.commit("main"),
        None,
        "only what resolve_commit accepts"
    );
}

/// A tree git itself calls broken: a file's mode on a commit. Its bytes are no file's text.
#[test]
fn a_file_entry_naming_a_commit_has_no_text() {
    use std::io::Write;
    use std::process::Stdio;
    let d = repo("blobs-odd-tree");
    let first = commit(&d, &[("a.txt", b"a\n")]);
    let mut tree = b"100644 odd.txt\0".to_vec();
    tree.extend((0..20).map(|i| u8::from_str_radix(&first[2 * i..2 * i + 2], 16).unwrap()));
    let mut c = Command::new("git")
        .current_dir(&d)
        .args(["hash-object", "-t", "tree", "-w", "--literally", "--stdin"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    c.stdin.take().unwrap().write_all(&tree).unwrap();
    let out = c.wait_with_output().unwrap();
    let tree = String::from_utf8(out.stdout).unwrap();
    let head = git(&d, &["commit-tree", tree.trim(), "-m", "odd"]);
    let blobs = Blobs::new(&d);
    let listed = blobs.tree(&head).unwrap();
    assert_eq!(listed.paths, ["odd.txt"]);
    assert_eq!(blobs.text(&head, "odd.txt"), None);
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

/// A listing of the whole tree fails when any subtree is missing; a file asked by its path does not need it.
#[test]
fn a_missing_subtree_hides_no_other_file() {
    let d = repo("blobs-hole");
    let head = commit(&d, &[("a.txt", b"a\n"), ("old/b.txt", b"b\n")]);
    let sub = git(&d, &["rev-parse", "HEAD:old"]);
    let object = d.join(".git/objects").join(&sub[..2]).join(&sub[2..]);
    fs::remove_file(object).unwrap();
    let blobs = Blobs::new(&d);
    assert!(blobs.tree(&head).is_err());
    assert_eq!(blobs.text(&head, "a.txt").as_deref(), Some("a\n"));
    assert!(blobs.regular(&head, "a.txt"));
    assert_eq!(blobs.text(&head, "old/b.txt"), None);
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

/// Child half of the count: one build of every shipped analyzer and `Cites`, then its declared sources, on what the
/// parent prepared.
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
    let sources = anvil_diff::declared::collect(Path::new(&root), &c);
    let of = |source: &str| sources.items.iter().filter(|i| i.source == source).count();
    let files: BTreeSet<&str> = c.blocks.iter().map(|b| b.path.as_str()).collect();
    let sheets = files.iter().filter(|f| f.starts_with(".ctdd/")).count();
    assert_eq!(of("comment"), files.len() - sheets, "one comment per file");
    assert_eq!((of("cycle_doc"), sheets * 2), (sheets, files.len()));
}

/// The git processes of one build of `files` changed files and as many story sheets, with `cites` evidence items each: `<GIT_NO_LAZY_FETCH> <args>`.
fn processes(tag: &str, files: usize, cites: usize) -> Vec<String> {
    processes_with(tag, files, cites, "")
}

/// `processes`, the shim running `extra` (shell) before git.
fn processes_with(tag: &str, files: usize, cites: usize, extra: &str) -> Vec<String> {
    let d = repo(tag);
    let named = |v: u8| -> Vec<(String, Vec<u8>)> {
        (0..files)
            .flat_map(|i| {
                let code = format!("// v{v}\npub fn f{i}() -> u8 {{\n    {v}\n}}\n");
                let sheet = format!("## Why\n\nv{v}\n");
                [
                    (format!("src/f{i}.rs"), code.into_bytes()),
                    (
                        format!(".ctdd/stories/ST-{i}/01_story.md"),
                        sheet.into_bytes(),
                    ),
                ]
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
        "#!/bin/sh\necho \"${{GIT_NO_LAZY_FETCH-unset}} $*\" >> '{}'\n{extra}\nexec '{}' \"$@\"\n",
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
    let of = |what: &str| large.iter().filter(|l| l.contains(what)).count();
    // the declared sources read the head through a reader of their own
    assert_eq!(of(" ls-tree -r "), 3, "one listing per commit: {large:#?}");
    assert_eq!(
        of("cat-file --batch"),
        3,
        "one reader per commit: {large:#?}"
    );
    assert_eq!(of("cat-file blob"), 0, "{large:#?}");
    let resolved = of("rev-parse --verify --end-of-options");
    assert_eq!(resolved, 0, "both ids are known from the start: {large:#?}");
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

/// The child checks that every evidence item still verifies: a dead reader must not drop any.
#[test]
fn a_reader_that_dies_drops_no_evidence() {
    let dead = "case \"$*\" in *'cat-file --batch'*) exit 1;; esac";
    let all = processes_with("blobs-dead", 2, 3, dead);
    assert!(
        all.iter().any(|l| l.contains("cat-file blob")),
        "read one by one: {all:#?}"
    );
}

/// Fails when told to.
struct Broken;

impl Analyzer for Broken {
    fn name(&self) -> &'static str {
        "broken"
    }
    fn version(&self) -> &'static str {
        "1"
    }
    fn run(&self, _: &Context) -> Result<Output, String> {
        Err("no".into())
    }
}

#[test]
fn a_build_says_whether_every_read_of_it_worked() {
    use anvil_diff::analyzers;
    use anvil_diff::comparison::build_checked;
    let d = repo("sound");
    let lib = b"pub mod a;\npub mod big;\n";
    let big = vec![b'/'; 1_100_000];
    let base = commit(
        &d,
        &[
            (
                "Cargo.toml",
                b"[package]\nname = \"x\"\nversion = \"0.1.0\"\n",
            ),
            ("src/lib.rs", lib),
            ("src/big.rs", &big),
            ("src/a.rs", b"pub fn one() {}\n"),
        ],
    );
    let head = commit(&d, &[("src/a.rs", b"pub fn one() {}\npub fn two() {}\n")]);
    let shipped = analyzers::all();
    let build = |extra: Option<&dyn Analyzer>| {
        let mut all: Vec<&dyn Analyzer> = shipped.iter().map(|a| a.as_ref()).collect();
        all.extend(extra);
        let (out, sound) =
            build_checked(&d, &base, &head, &all, &anvil_codegraph::extract_rust).unwrap();
        assert!(matches!(out, Outcome::Built(_)));
        sound
    };
    assert!(build(None), "a file over the size limit is not a failure");
    assert!(!build(Some(&Broken)));
    // an unchanged file that only the analyzers read, gone from the object store
    let oid = git(&d, &["rev-parse", "HEAD:src/lib.rs"]);
    let at = d.join(".git/objects").join(&oid[..2]).join(&oid[2..]);
    let away = d.join("away");
    fs::rename(&at, &away).unwrap();
    assert!(!build(None));
    fs::rename(&away, &at).unwrap();
    assert!(build(None));
}
