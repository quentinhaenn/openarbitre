//! ST-206 PR 1, T-2 and T-3: exact-entry git reads without network, and the pure read helpers
//! (RG-ST206-1 to 7, 9, 10, 14, 49, 50). Red until the coder lands `checkout` reads and `reads.rs`.

use std::ffi::OsString;
use std::fs;
use std::io::Write;
use std::os::unix::ffi::OsStringExt;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};

use anvil_diff::checkout::{MAX_LIST, MAX_READ, entry_at, list_files, read_at, rev_safe};
use anvil_diff::reads::{
    self, Content, ExcerptLine, ReadError, base64, classify, excerpt, list_under, read_file,
    valid_path,
};

// ---- fixtures ------------------------------------------------------------------------------

fn tmp(tag: &str) -> PathBuf {
    static N: AtomicU32 = AtomicU32::new(0);
    let p = std::env::temp_dir().join(format!(
        "anvil-st206-reads-{}-{}-{tag}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = fs::remove_dir_all(&p);
    fs::create_dir_all(&p).unwrap();
    p.canonicalize().unwrap()
}

fn git_in(dir: &Path, args: &[OsString], stdin: &[u8]) -> Vec<u8> {
    let mut c = Command::new("git")
        .current_dir(dir)
        .args([
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "-c",
            "commit.gpgsign=false",
        ])
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    c.stdin.take().unwrap().write_all(stdin).unwrap();
    let out = c.wait_with_output().unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    out.stdout
}

fn git(dir: &Path, args: &[&str]) -> String {
    let a: Vec<OsString> = args.iter().map(OsString::from).collect();
    String::from_utf8_lossy(&git_in(dir, &a, b""))
        .trim_end()
        .to_string()
}

fn init(tag: &str) -> PathBuf {
    let d = tmp(tag);
    git(&d, &["init", "-q", "-b", "main"]);
    d
}

fn put(dir: &Path, rel: &str, bytes: &[u8]) {
    let p = dir.join(rel);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, bytes).unwrap();
}

fn commit(dir: &Path) -> String {
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-q", "--allow-empty", "-m", "c"]);
    git(dir, &["rev-parse", "HEAD"])
}

/// A repository with one commit holding `files`; `(root, commit)`.
fn repo(tag: &str, files: &[(&str, &[u8])]) -> (PathBuf, String) {
    // Index entries, not working-tree files: names that differ by case must not collide on a case-insensitive disk.
    let d = init(tag);
    for (p, b) in files {
        let oid = blob(&d, b);
        add_entry(&d, "100644", &oid, p.as_bytes());
    }
    git(&d, &["commit", "-q", "--allow-empty", "-m", "c"]);
    let sha = git(&d, &["rev-parse", "HEAD"]);
    (d, sha)
}

/// Adds an index entry of any mode and raw path bytes (no working-tree file), then commits.
fn add_entry(dir: &Path, mode: &str, oid: &str, path: &[u8]) {
    let spec = OsString::from(format!("{mode},{oid},"));
    let mut arg = spec.into_vec();
    arg.extend_from_slice(path);
    let args = [
        OsString::from("update-index"),
        OsString::from("--add"),
        OsString::from("--cacheinfo"),
        OsString::from_vec(arg),
    ];
    git_in(dir, &args, b"");
}

fn blob(dir: &Path, bytes: &[u8]) -> String {
    let args = ["hash-object", "-w", "--stdin"].map(OsString::from);
    String::from_utf8(git_in(dir, &args, bytes))
        .unwrap()
        .trim()
        .to_string()
}

/// The scratch tree of RG-9's example: `a.txt`, `dir/b.rs`, `dir/sub/c.rs`, `dir2/d.rs`, symlink `link`, submodule `sm`.
fn listing_repo() -> (PathBuf, String) {
    let d = init("listing");
    for p in ["a.txt", "dir/b.rs", "dir/sub/c.rs", "dir2/d.rs"] {
        put(&d, p, b"x\n");
    }
    std::os::unix::fs::symlink("a.txt", d.join("link")).unwrap();
    let c = commit(&d);
    add_entry(&d, "160000", &c, b"sm");
    git(&d, &["commit", "-q", "-m", "sm"]);
    let sha = git(&d, &["rev-parse", "HEAD"]);
    (d, sha)
}

/// A commit whose tree holds `n` files `f00000..` (one blob), built without a working tree.
fn many(tag: &str, n: usize) -> (PathBuf, String) {
    let d = init(tag);
    let b = blob(&d, b"x");
    let lines: String = (0..n).map(|i| format!("100644 {b} 0\tf{i:05}\n")).collect();
    let args = ["update-index", "--add", "--index-info"].map(OsString::from);
    git_in(&d, &args, lines.as_bytes());
    let tree = git(&d, &["write-tree"]);
    let sha = git(&d, &["commit-tree", &tree, "-m", "many"]);
    (d, sha)
}

fn stdout_of(c: &mut Command) -> String {
    let o = c.output().unwrap();
    assert!(
        o.status.success(),
        "{c:?}: {}",
        String::from_utf8_lossy(&o.stderr)
    );
    String::from_utf8_lossy(&o.stdout).into_owned()
}

/// Runs the test named `name` of this binary in a child with `PATH` prefixed by `dir`, scenario id in `ST206_CHILD`.
fn in_child(name: &str, path_first: &Path) -> String {
    let path = format!(
        "{}:{}",
        path_first.display(),
        std::env::var("PATH").unwrap()
    );
    stdout_of(
        Command::new(std::env::current_exe().unwrap())
            .args(["--exact", name, "--nocapture", "--test-threads=1"])
            .env("ST206_CHILD", name)
            .env("PATH", path),
    )
}

fn is_child(name: &str) -> bool {
    std::env::var("ST206_CHILD").is_ok_and(|v| v == name)
}

// ---- T-2: rev_safe (RG-1) ------------------------------------------------------------------

#[test]
fn st206_rev_safe_refuses_everything_but_full_hex_and_full_refs() {
    let long = |n: usize| format!("refs/heads/{}", "a".repeat(n - "refs/heads/".len()));
    let bad = [
        "".to_string(),
        "-x".into(),
        "0".repeat(40),
        "HEAD".into(),
        "FETCH_HEAD".into(),
        "stash".into(),
        "refs/stash".into(),
        "main".into(),
        "HEAD:AGENTS.md".into(),
        "main@{1}".into(),
        "a b".into(),
        "x^".into(),
        "refs/heads/x~1".into(),
        "refs/heads/x:y".into(),
        "refs/heads/a..b".into(),
        "refs/heads/a//b".into(),
        "refs/heads/".into(),
        "refs/notes/x".into(),
        "A".repeat(40),
        "a".repeat(39),
        "a".repeat(41),
        long(201),
        format!("{}\n", "a".repeat(40)),
    ];
    for r in &bad {
        assert_eq!(rev_safe(r), Err(ReadError::InvalidRev), "{r:?}");
    }
    let good = [
        "0123456789abcdef0123456789abcdef01234567".to_string(),
        "refs/heads/main".into(),
        "refs/tags/v1.0".into(),
        "refs/remotes/origin/feature-x_1".into(),
        long(200),
    ];
    for r in &good {
        assert_eq!(rev_safe(r), Ok(()), "{r:?}");
    }
}

// ---- T-2 + T-3: read_file, resolution and entries -----------------------------------------

#[test]
fn st206_read_file_resolves_a_full_ref_and_echoes_the_commit_never_the_input() {
    let (d, sha) = repo("resolve", &[("AGENTS.md", b"hello\n")]);
    let r = read_file(&d, "refs/heads/main", "AGENTS.md").unwrap();
    assert_eq!(r.rev, sha);
    assert_eq!(r.rev.len(), 40);
    assert_eq!(r.path, "AGENTS.md");
    assert_eq!(r.size, 6);
    assert_eq!(r.content, Content::Text("hello\n".into()));
    assert_eq!(read_file(&d, &sha, "AGENTS.md").unwrap().rev, sha);
}

#[test]
fn st206_read_file_refuses_unresolvable_revs_with_invalid_rev() {
    let (d, sha) = repo("badrev", &[("a.txt", b"a")]);
    let blob_oid = git(&d, &["rev-parse", "HEAD:a.txt"]);
    let tree_oid = git(&d, &["rev-parse", "HEAD^{tree}"]);
    for rev in [
        "-x",
        &"0".repeat(40),
        "HEAD",
        "main",
        "stash",
        "refs/stash",
        &blob_oid,
        &tree_oid,
        &"f".repeat(40),
        "refs/heads/absent",
    ] {
        assert_eq!(
            read_file(&d, rev, "a.txt"),
            Err(ReadError::InvalidRev),
            "{rev}"
        );
    }
    assert!(read_file(&d, &sha, "a.txt").is_ok());
}

#[test]
fn st206_entry_at_finds_only_regular_files_by_literal_path() {
    let d = init("entries");
    put(&d, "AGENTS.md", b"a");
    put(&d, "crates/x.rs", b"x");
    let first = commit(&d);
    std::os::unix::fs::symlink("AGENTS.md", d.join("link")).unwrap();
    fs::set_permissions(d.join("AGENTS.md"), fs::Permissions::from_mode(0o755)).unwrap();
    git(&d, &["add", "-A"]);
    add_entry(&d, "160000", &first, b"sm");
    git(&d, &["commit", "-q", "-m", "more"]);
    let sha = git(&d, &["rev-parse", "HEAD"]);

    let b = entry_at(&d, &sha, "AGENTS.md").unwrap();
    assert_eq!(b.oid, git(&d, &["rev-parse", "HEAD:AGENTS.md"]));
    assert!(b.executable);
    assert!(!entry_at(&d, &sha, "crates/x.rs").unwrap().executable);
    for p in [
        "crates",      // a tree
        "crates/",     // a tree, trailing slash
        "link",        // a symlink, never followed
        "sm",          // a submodule
        "sm/x",        // below a submodule
        ":/AGENTS.md", // pathspec magic: blob_at resolves it today, entry_at must not
        ":(top)AGENTS.md",
        "*.md", // glob: literal pathspecs only
        "AGENTS.m?",
        "agents.md", // byte-equal, case sensitive
        "nope",
    ] {
        assert_eq!(entry_at(&d, &sha, p), Err(ReadError::PathAbsent), "{p}");
    }
}

#[test]
fn st206_read_file_refuses_bad_shapes_and_working_tree_only_files() {
    let (d, sha) = repo("shape", &[("AGENTS.md", b"committed\n"), ("dir/b", b"b")]);
    put(&d, "only-on-disk.txt", b"x");
    put(&d, "AGENTS.md", b"edited on disk\n");
    git(&d, &["add", "only-on-disk.txt"]);
    for p in [
        "../x",
        "/etc/passwd",
        "crates/",
        "dir/",
        "a//b",
        "./AGENTS.md",
        "dir/../AGENTS.md",
        "",
        ":/AGENTS.md",
        "only-on-disk.txt",
        "dir",
    ] {
        assert_eq!(read_file(&d, &sha, p), Err(ReadError::PathAbsent), "{p:?}");
    }
    let nul = read_file(&d, &sha, "a\0b");
    assert_eq!(nul, Err(ReadError::PathAbsent));
    // The commit's bytes win over the working tree and the index.
    assert_eq!(
        read_file(&d, &sha, "AGENTS.md").unwrap().content,
        Content::Text("committed\n".into())
    );
}

#[test]
fn st206_a_non_utf8_path_is_not_listed_and_never_mangled() {
    let d = init("nonutf8");
    let b = blob(&d, b"x");
    add_entry(&d, "100644", &b, b"\xFF.txt");
    add_entry(&d, "100644", &b, b"ok.txt");
    let tree = git(&d, &["write-tree"]);
    let sha = git(&d, &["commit-tree", &tree, "-m", "n"]);
    assert_eq!(list_files(&d, &sha).unwrap(), ["ok.txt"]);
    assert_eq!(list_under(&d, &sha, "").unwrap().files, ["ok.txt"]);
    // The lossy form of the path names nothing either.
    assert_eq!(
        entry_at(&d, &sha, "\u{FFFD}.txt"),
        Err(ReadError::PathAbsent)
    );
}

// ---- T-2: size cap (RG-5) ------------------------------------------------------------------

#[test]
fn st206_the_cap_is_inclusive_and_checked_before_the_text_test() {
    assert_eq!(MAX_READ, 1_048_576);
    let at_cap = vec![b'a'; 1_048_576];
    let over = vec![b'a'; 1_048_577];
    let bad_utf8_over = vec![0xFF; 1_048_577];
    let (d, sha) = repo(
        "cap",
        &[
            ("big.txt", &at_cap),
            ("over.txt", &over),
            ("over.png", &over),
            ("over-bad.txt", &bad_utf8_over),
        ],
    );
    let ok = read_file(&d, &sha, "big.txt").unwrap();
    assert_eq!(ok.size, 1_048_576);
    assert!(matches!(&ok.content, Content::Text(t) if t.len() == 1_048_576));
    for p in ["over.txt", "over.png", "over-bad.txt"] {
        assert_eq!(read_file(&d, &sha, p), Err(ReadError::TooLarge), "{p}");
    }
    let b = entry_at(&d, &sha, "over.txt").unwrap();
    assert_eq!(read_at(&d, &b), Err(ReadError::TooLarge));
    let b = entry_at(&d, &sha, "big.txt").unwrap();
    assert_eq!(read_at(&d, &b).unwrap().len(), 1_048_576);
}

// ---- T-2: listing (RG-9, RG-50) ------------------------------------------------------------

#[test]
fn st206_the_listing_keeps_regular_files_only_byte_sorted_under_a_whole_component() {
    let (d, sha) = listing_repo();
    assert_eq!(
        list_files(&d, &sha).unwrap(),
        ["a.txt", "dir/b.rs", "dir/sub/c.rs", "dir2/d.rs"]
    );
    let all = list_under(&d, &sha, "").unwrap();
    assert_eq!(all.rev, sha);
    assert_eq!(
        all.files,
        ["a.txt", "dir/b.rs", "dir/sub/c.rs", "dir2/d.rs"]
    );
    assert_eq!(
        list_under(&d, &sha, "dir").unwrap().files,
        ["dir/b.rs", "dir/sub/c.rs"]
    );
    assert_eq!(
        list_under(&d, &sha, "dir/sub").unwrap().files,
        ["dir/sub/c.rs"]
    );
    for under in [
        "dir/", "a.txt", "nope", "..", "link", "sm", "dir//sub", "/dir",
    ] {
        assert_eq!(
            list_under(&d, &sha, under),
            Err(ReadError::PathAbsent),
            "{under:?}"
        );
    }
}

#[test]
fn st206_the_listing_is_byte_sorted_not_locale_sorted() {
    let (d, sha) = repo(
        "sort",
        &[
            ("b.txt", b"x"),
            ("B.txt", b"x"),
            ("a.txt", b"x"),
            ("Z/y", b"x"),
        ],
    );
    assert_eq!(
        list_files(&d, &sha).unwrap(),
        ["B.txt", "Z/y", "a.txt", "b.txt"]
    );
}

#[test]
fn st206_twenty_thousand_files_are_listed_and_one_more_is_refused() {
    assert_eq!(MAX_LIST, 20_000);
    let (d, sha) = many("list-at", 20_000);
    let files = list_files(&d, &sha).unwrap();
    assert_eq!(files.len(), 20_000);
    assert_eq!(files[0], "f00000");
    assert_eq!(files[19_999], "f19999");
    assert_eq!(list_under(&d, &sha, "").unwrap().files.len(), 20_000);
    let (d, sha) = many("list-over", 20_001);
    assert_eq!(list_files(&d, &sha), Err(ReadError::ListTooLarge));
    assert_eq!(list_under(&d, &sha, ""), Err(ReadError::ListTooLarge));
}

// ---- T-2: hostile repository (RG-14) --------------------------------------------------------

#[test]
fn st206_a_hostile_config_and_attributes_run_nothing_and_change_no_byte() {
    let marker = tmp("marker").join("ran");
    let touch = format!("touch {}", marker.display());
    let (d, sha) = repo(
        "hostile",
        &[
            ("a.txt", b"a\nb\n"),
            (".gitattributes", b"* filter=x diff=y text eol=crlf\n"),
        ],
    );
    let hooks = tmp("hooks");
    let attrs = tmp("attrs").join("attributes");
    fs::write(&attrs, "* filter=x diff=y text eol=crlf\n").unwrap();
    for (k, v) in [
        ("core.autocrlf", "true".to_string()),
        ("core.fsmonitor", touch.clone()),
        ("diff.external", touch.clone()),
        ("core.hooksPath", hooks.display().to_string()),
        ("core.attributesFile", attrs.display().to_string()),
        ("filter.x.smudge", format!("{touch}; cat")),
        ("filter.x.clean", format!("{touch}; cat")),
        ("filter.x.process", touch.clone()),
        ("diff.y.textconv", format!("{touch}; cat")),
    ] {
        git(&d, &["config", k, &v]);
    }
    let r = read_file(&d, &sha, "a.txt").unwrap();
    assert_eq!(r.content, Content::Text("a\nb\n".into()));
    assert_eq!(
        list_under(&d, &sha, "").unwrap().files,
        [".gitattributes", "a.txt"]
    );
    let b = entry_at(&d, &sha, "a.txt").unwrap();
    assert_eq!(read_at(&d, &b).unwrap(), b"a\nb\n");
    assert!(!marker.exists(), "a configured program ran");
}

// ---- T-2: no network (RG-49) ----------------------------------------------------------------

fn counts(dir: &Path) -> String {
    let out = git(dir, &["count-objects", "-v"]);
    out.lines()
        .filter(|l| l.starts_with("count:") || l.starts_with("in-pack:"))
        .collect::<Vec<_>>()
        .join(" ")
}

/// The scenario of RG-49 on whatever `git` is first on `PATH`.
fn partial_clone_refuses_without_fetching() {
    let origin = init("pc-origin");
    git(&origin, &["config", "uploadpack.allowFilter", "true"]);
    git(
        &origin,
        &["config", "uploadpack.allowAnySHA1InWant", "true"],
    );
    put(&origin, "big.txt", b"only on the remote\n");
    put(&origin, "small.txt", b"s\n");
    let sha = commit(&origin);
    let clone = tmp("pc-clone");
    let url = format!("file://{}", origin.display());
    git(
        &clone,
        &[
            "clone",
            "-q",
            "--no-checkout",
            "--filter=blob:none",
            &url,
            ".",
        ],
    );
    let (origin_before, clone_before) = (counts(&origin), counts(&clone));

    let b = entry_at(&clone, &sha, "big.txt").expect("trees are local");
    assert_eq!(read_at(&clone, &b), Err(ReadError::ObjectNotLocal));
    for path in ["big.txt", "small.txt"] {
        assert_eq!(
            read_file(&clone, &sha, path),
            Err(ReadError::PartialCloneUnsupported),
            "row 10: refused before the read"
        );
    }
    assert_eq!(
        list_under(&clone, &sha, ""),
        Err(ReadError::PartialCloneUnsupported)
    );

    assert_eq!(
        counts(&origin),
        origin_before,
        "the remote's object count moved"
    );
    assert_eq!(
        counts(&clone),
        clone_before,
        "a lazy fetch ran in the clone"
    );
}

#[test]
fn st206_a_partial_clone_refuses_a_missing_blob_and_fetches_nothing() {
    partial_clone_refuses_without_fetching();
}

#[test]
fn st206_a_partial_clone_with_every_needed_blob_local_is_still_refused() {
    let origin = init("pc2-origin");
    git(&origin, &["config", "uploadpack.allowFilter", "true"]);
    put(&origin, "big.txt", b"here\n");
    let sha = commit(&origin);
    let clone = tmp("pc2-clone");
    let url = format!("file://{}", origin.display());
    // The default checkout fetches the blobs of HEAD: they are local afterwards.
    git(&clone, &["clone", "-q", "--filter=blob:none", &url, "."]);
    assert_eq!(
        read_file(&clone, &sha, "big.txt"),
        Err(ReadError::PartialCloneUnsupported)
    );
}

#[test]
fn child_partial_clone_real_git_245() {
    if is_child("child_partial_clone_real_git_245") {
        partial_clone_refuses_without_fetching();
    }
}

#[test]
fn st206_the_partial_clone_refusal_holds_on_a_real_git_245() {
    let Some(bin) = std::env::var_os("ANVIL_TEST_GIT_245") else {
        eprintln!("skipped: ANVIL_TEST_GIT_245 (path of a git 2.45.0 binary) is unset");
        return;
    };
    let dir = Path::new(&bin)
        .parent()
        .expect("a binary path")
        .to_path_buf();
    let out = in_child("child_partial_clone_real_git_245", &dir);
    assert!(
        out.contains("test child_partial_clone_real_git_245 ... ok"),
        "{out}"
    );
}

// ---- T-3: path shape (RG-2) -----------------------------------------------------------------

#[test]
fn st206_valid_path_table() {
    for ok in [
        "AGENTS.md",
        "a/b/c.rs",
        ":/AGENTS.md",
        ":x",
        "a b",
        "é/ü.txt",
        &"a".repeat(4096),
    ] {
        assert!(valid_path(ok), "{ok:?}");
    }
    let too_long = "a".repeat(4097);
    for bad in [
        "", "/a", "a/", "a//b", "./a", "a/./b", "a/..", "..", "../x", "a/../b", ".", "a\0b",
        &too_long,
    ] {
        assert!(!valid_path(bad), "{bad:?}");
    }
}

// ---- T-3: classification (RG-6) --------------------------------------------------------------

#[test]
fn st206_classify_by_extension_then_content() {
    let png = vec![0x89, 0x50, 0x4E, 0x47];
    let img = |mime, bytes: &[u8]| {
        Ok(Content::Image {
            mime,
            bytes: bytes.to_vec(),
        })
    };
    assert_eq!(classify("pic.png", png.clone()), img("image/png", &png));
    assert_eq!(classify("pic.PNG", png.clone()), img("image/png", &png));
    assert_eq!(classify("a/b.jpg", vec![1]), img("image/jpeg", &[1]));
    assert_eq!(classify("a/b.JPEG", vec![1]), img("image/jpeg", &[1]));
    assert_eq!(
        classify("a.svg", b"<svg/>".to_vec()),
        img("image/svg+xml", b"<svg/>")
    );
    assert_eq!(classify("e.png", vec![]), img("image/png", &[]));
    // No gif, no webp, no sniffing: binary is not_text, a PNG body under .txt is not_text.
    assert_eq!(
        classify("pic.gif", b"GIF89a\x00\x01".to_vec()),
        Err(ReadError::NotText)
    );
    assert_eq!(
        classify("pic.webp", b"RIFF\x00".to_vec()),
        Err(ReadError::NotText)
    );
    assert_eq!(classify("x.txt", png.clone()), Err(ReadError::NotText));
    assert_eq!(
        classify("a.txt", b"x\ny\n".to_vec()),
        Ok(Content::Text("x\ny\n".into()))
    );
    assert_eq!(
        classify("bad.txt", vec![0xFF, 0xFE, 0x41]),
        Err(ReadError::NotText)
    );
    assert_eq!(
        classify("nul.txt", b"a\0b".to_vec()),
        Err(ReadError::NotText)
    );
    assert_eq!(classify("empty", vec![]), Ok(Content::Text(String::new())));
    assert_eq!(
        classify("bom.txt", b"\xEF\xBB\xBFa".to_vec()),
        Ok(Content::Text("\u{FEFF}a".into()))
    );
    assert_eq!(
        classify("noext", b"plain".to_vec()),
        Ok(Content::Text("plain".into()))
    );
}

#[test]
fn st206_read_file_returns_images_as_bytes_and_refuses_binary_text() {
    let (d, sha) = repo(
        "classify",
        &[
            ("pic.png", &[0x89, 0x50, 0x4E, 0x47]),
            ("PIC.PNG", &[0x89, 0x50, 0x4E, 0x47]),
            ("e.png", b""),
            ("a.svg", b"<svg xmlns=\"x\"/>"),
            ("pic.gif", b"GIF89a\x00\x01"),
            ("empty.txt", b""),
            ("bom.txt", b"\xEF\xBB\xBFa\n"),
            ("nul.txt", b"a\0b"),
        ],
    );
    let f = |p: &str| read_file(&d, &sha, p);
    assert_eq!(
        f("pic.png").unwrap().content,
        Content::Image {
            mime: "image/png",
            bytes: vec![0x89, 0x50, 0x4E, 0x47]
        }
    );
    assert_eq!(f("PIC.PNG").unwrap().content, f("pic.png").unwrap().content);
    assert_eq!(f("e.png").unwrap().size, 0);
    assert_eq!(
        f("a.svg").unwrap().content,
        Content::Image {
            mime: "image/svg+xml",
            bytes: b"<svg xmlns=\"x\"/>".to_vec()
        }
    );
    assert_eq!(f("pic.gif"), Err(ReadError::NotText));
    assert_eq!(
        f("empty.txt").unwrap().content,
        Content::Text(String::new())
    );
    assert_eq!(
        f("bom.txt").unwrap().content,
        Content::Text("\u{FEFF}a\n".into())
    );
    assert_eq!(f("nul.txt"), Err(ReadError::NotText));
}

#[test]
fn st206_the_attribute_eol_crlf_changes_no_byte_of_a_read() {
    let (d, sha) = repo(
        "eol",
        &[
            ("a.txt", b"a\nb\n"),
            (".gitattributes", b"* text eol=crlf\n"),
        ],
    );
    git(&d, &["config", "core.autocrlf", "true"]);
    assert_eq!(
        read_file(&d, &sha, "a.txt").unwrap().content,
        Content::Text("a\nb\n".into())
    );
}

// ---- T-3: base64 (RG-7) ------------------------------------------------------------------------

#[test]
fn st206_base64_matches_the_rfc_4648_vectors_and_every_tail_length() {
    for (raw, want) in [
        ("", ""),
        ("f", "Zg=="),
        ("fo", "Zm8="),
        ("foo", "Zm9v"),
        ("foob", "Zm9vYg=="),
        ("fooba", "Zm9vYmE="),
        ("foobar", "Zm9vYmFy"),
    ] {
        assert_eq!(base64(raw.as_bytes()), want, "{raw:?}");
    }
    assert_eq!(base64(&[0x89, 0x50, 0x4E, 0x47]), "iVBORw==");
    assert_eq!(base64(&[0xFF]), "/w==");
    assert_eq!(base64(&[0xFF, 0xFF]), "//8=");
    assert_eq!(base64(&[0xFB, 0xEF, 0xBE]), "++++");
    assert_eq!(base64(&[0xFF, 0xFF, 0xFF]), "////");
}

// ---- T-3: excerpt (RG-10) ----------------------------------------------------------------------

fn numbered(n: usize) -> String {
    (1..=n).map(|i| format!("line {i}\n")).collect()
}

fn lines_of(e: &reads::Excerpt) -> Vec<(u64, bool)> {
    e.lines
        .iter()
        .map(|l: &ExcerptLine| (l.line, l.in_range))
        .collect()
}

#[test]
fn st206_excerpt_literals_of_ac_10() {
    let t = numbered(100);
    let e = excerpt(&t, 68, 72, 0).unwrap();
    assert_eq!(e.window, (68, 72));
    assert_eq!(e.lines.len(), 5);
    assert_eq!(
        e.lines[0],
        ExcerptLine {
            line: 68,
            text: "line 68".into(),
            in_range: true
        }
    );
    let e = excerpt(&t, 1, 1, 5).unwrap();
    assert_eq!(e.window, (1, 6));
    assert_eq!(
        lines_of(&e),
        [
            (1, true),
            (2, false),
            (3, false),
            (4, false),
            (5, false),
            (6, false)
        ]
    );
    let t10 = numbered(10);
    let e = excerpt(&t10, 5, 5, 1).unwrap();
    assert_eq!(e.window, (4, 6));
    assert_eq!(lines_of(&e), [(4, false), (5, true), (6, false)]);
    let e = excerpt(&t10, 9, 10, 5).unwrap();
    assert_eq!(e.window, (4, 10), "the window ends at the last line");
}

#[test]
fn st206_excerpt_range_boundaries() {
    let t = numbered(10);
    assert!(excerpt(&t, 10, 10, 0).is_ok(), "start = end = count");
    assert!(excerpt(&t, 1, 10, 0).is_ok());
    for (s, e) in [
        (11, 11),
        (10, 11),
        (0, 1),
        (0, 0),
        (5, 4),
        (1, 11),
        (11, 10),
    ] {
        assert_eq!(
            excerpt(&t, s, e, 0),
            Err(ReadError::RangeInvalid),
            "{s}-{e}"
        );
    }
    assert_eq!(
        excerpt("", 1, 1, 0),
        Err(ReadError::RangeInvalid),
        "an empty file has no line"
    );
}

#[test]
fn st206_excerpt_splits_on_newline_only() {
    let e = excerpt("a\r\nb", 1, 2, 0).unwrap();
    assert_eq!(e.lines[0].text, "a\r");
    assert_eq!(e.lines[1].text, "b");
    // A final newline does not start a line: two lines, not three.
    assert!(excerpt("a\nb\n", 2, 2, 0).is_ok());
    assert_eq!(excerpt("a\nb\n", 3, 3, 0), Err(ReadError::RangeInvalid));
    // A lone empty line is a line.
    assert_eq!(excerpt("\n", 1, 1, 0).unwrap().lines[0].text, "");
}

#[test]
fn st206_excerpt_window_cap_is_2000_lines() {
    assert_eq!(reads::MAX_WINDOW, 2000);
    let t = numbered(3000);
    assert_eq!(excerpt(&t, 1, 2000, 0).unwrap().lines.len(), 2000);
    assert_eq!(excerpt(&t, 1, 2001, 0), Err(ReadError::RangeInvalid));
    assert_eq!(excerpt(&t, 2, 1999, 1).unwrap().window, (1, 2000));
    assert_eq!(
        excerpt(&t, 2, 2000, 1),
        Err(ReadError::RangeInvalid),
        "window 1-2001"
    );
    assert_eq!(excerpt(&t, 500, 2500, 0), Err(ReadError::RangeInvalid));
}

// ---- review fixes (F-1, F-2, F-6) ------------------------------------------------------------

fn real_git_path() -> String {
    let out = Command::new("sh")
        .args(["-c", "command -v git"])
        .output()
        .unwrap();
    String::from_utf8(out.stdout).unwrap().trim().to_string()
}

#[test]
fn child_probed_binary_is_the_one_that_runs() {
    if !is_child("child_probed_binary_is_the_one_that_runs") {
        return;
    }
    let stub = PathBuf::from(std::env::var("ST206_STUB").unwrap());
    let root = PathBuf::from(std::env::var("ST206_ROOT").unwrap());
    let sha = std::env::var("ST206_SHA").unwrap();
    assert_eq!(anvil_diff::checkout::git_binary().unwrap().path, stub);
    assert_eq!(
        read_file(&root, &sha, "a.txt").unwrap().content,
        Content::Text("a\n".into())
    );
}

#[test]
fn st206_the_binary_probed_is_the_binary_run() {
    let (root, sha) = repo("probed", &[("a.txt", b"a\n")]);
    let first = tmp("probed-first");
    fs::write(first.join("git"), "not executable\n").unwrap();
    fs::set_permissions(first.join("git"), fs::Permissions::from_mode(0o644)).unwrap();
    let second = tmp("probed-second");
    let ran = second.join("ran");
    let stub = second.join("git");
    fs::write(
        &stub,
        format!(
            "#!/bin/sh\nif [ \"$1\" = \"--version\" ]; then echo 'git version 2.45.0'; exit 0; fi\necho called >> '{}'\nexec '{}' \"$@\"\n",
            ran.display(),
            real_git_path()
        ),
    )
    .unwrap();
    fs::set_permissions(&stub, fs::Permissions::from_mode(0o755)).unwrap();
    // `.` is relative: the probe resolves it against the process cwd, a spawn from the repo would not.
    let path = format!("{}:.:{}", first.display(), std::env::var("PATH").unwrap());
    let name = "child_probed_binary_is_the_one_that_runs";
    let out = stdout_of(
        Command::new(std::env::current_exe().unwrap())
            .args(["--exact", name, "--nocapture", "--test-threads=1"])
            .current_dir(&second)
            .env("ST206_CHILD", name)
            .env("ST206_STUB", &stub)
            .env("ST206_ROOT", &root)
            .env("ST206_SHA", &sha)
            .env("PATH", path),
    );
    assert!(out.contains(&format!("test {name} ... ok")), "{out}");
    assert!(
        fs::read_to_string(&ran).unwrap().contains("called"),
        "the reads did not go through the probed binary"
    );
}

/// `n_big` files under `big/` and the three named in `small/`, built without a working tree.
fn big_and_small(tag: &str, n_big: usize) -> (PathBuf, String) {
    let d = init(tag);
    let b = blob(&d, b"x");
    let mut lines: String = (0..n_big)
        .map(|i| format!("100644 {b} 0\tbig/f{i:05}\n"))
        .collect();
    for n in ["a", "b", "c"] {
        lines.push_str(&format!("100644 {b} 0\tsmall/{n}\n"));
    }
    let args = ["update-index", "--add", "--index-info"].map(OsString::from);
    git_in(&d, &args, lines.as_bytes());
    let tree = git(&d, &["write-tree"]);
    let sha = git(&d, &["commit-tree", &tree, "-m", "many"]);
    (d, sha)
}

#[test]
fn st206_the_list_cap_counts_the_files_listed_not_the_whole_tree() {
    let (d, sha) = big_and_small("cap-under", 20_001 - 3);
    assert_eq!(
        list_under(&d, &sha, "small").unwrap().files,
        ["small/a", "small/b", "small/c"]
    );
    assert_eq!(list_under(&d, &sha, ""), Err(ReadError::ListTooLarge));
    // 20 000 listed under big/ is accepted, though the whole tree holds 20 003.
    let (d, sha) = big_and_small("cap-big-ok", 20_000);
    assert_eq!(list_under(&d, &sha, "big").unwrap().files.len(), 20_000);
    assert_eq!(list_under(&d, &sha, ""), Err(ReadError::ListTooLarge));
}

#[test]
fn st206_a_name_that_looks_like_pathspec_magic_is_found_literally() {
    let (d, sha) = repo(
        "literal",
        &[(":x", b"colon\n"), ("*.md", b"star\n"), ("a.md", b"a\n")],
    );
    for (name, body) in [(":x", &b"colon\n"[..]), ("*.md", b"star\n")] {
        let hit = entry_at(&d, &sha, name).unwrap();
        assert_eq!(read_at(&d, &hit).unwrap(), body, "{name}");
    }
}
