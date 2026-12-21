//! ST-206 T-8: `CANON_ARGS` parity, the 13 hostile rows of RG-47, ordering, bytes, anchors, caps
//! (RG-ST206-15 to 24, 47, 48, 50). Red until `blocks.rs` lands.
//! Real git 2.45.0: `ANVIL_TEST_GIT_245=<git>` re-runs the suites in a child with that git first on `PATH`.

mod eval_support;
mod f476_support;

use std::ffi::OsString;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use anvil_core::{Anchor, Carried, LineMap, Value, decode};
use anvil_diff::blocks::{CANON_ARGS, SegError, canon_diff, carry, section_count, segment};
use anvil_diff::model::{Block, Range, Side};
use sha2::{Digest, Sha256};

// ---- helpers ----------------------------------------------------------------------------------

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
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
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

fn put(dir: &Path, rel: &str, bytes: &[u8]) {
    let p = dir.join(rel);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, bytes).unwrap();
}

/// Commits the index as it is (a gitlink has no working-tree entry, `add -A` would drop it).
fn commit_index(dir: &Path) -> String {
    git(dir, &["add", "a.txt"]);
    if dir.join(".gitmodules").exists() {
        git(dir, &["add", ".gitmodules"]);
    }
    git(dir, &["commit", "-q", "--allow-empty", "-m", "c"]);
    git(dir, &["rev-parse", "HEAD"])
}

fn commit_all(dir: &Path) -> String {
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-q", "--allow-empty", "-m", "c"]);
    git(dir, &["rev-parse", "HEAD"])
}

fn init(tag: &str) -> PathBuf {
    let d = eval_support::tmp(tag);
    git(&d, &["init", "-q", "-b", "main"]);
    d
}

/// `(repo, base, head)`: `base` holds `before`, `head` holds `after` (a file absent from `after` is deleted).
fn pair(tag: &str, before: &[(&str, &[u8])], after: &[(&str, &[u8])]) -> (PathBuf, String, String) {
    let d = init(tag);
    for (p, b) in before {
        put(&d, p, b);
    }
    let base = commit_all(&d);
    for (p, _) in before {
        let _ = fs::remove_file(d.join(p));
    }
    for (p, b) in after {
        put(&d, p, b);
    }
    let head = commit_all(&d);
    (d, base, head)
}

fn diff(d: &Path, base: &str, head: &str) -> Vec<u8> {
    canon_diff(d, base, head).expect("canon_diff")
}

fn text(b: &[u8]) -> String {
    String::from_utf8_lossy(b).into_owned()
}

fn ids(blocks: &[Block]) -> Vec<String> {
    blocks.iter().map(|b| b.occurrence.clone()).collect()
}

fn is_child(name: &str) -> bool {
    std::env::args().any(|a| a == name) && std::env::var_os("ST206_CHILD").is_some()
}

/// Runs the test `name` of this binary with extra environment, or with `git_dir` first on `PATH`.
fn in_child(name: &str, envs: &[(&str, &str)], git_dir: Option<&Path>) -> String {
    let mut c = Command::new(std::env::current_exe().unwrap());
    c.args([name, "--exact", "--nocapture", "--test-threads=1"])
        .env("ST206_CHILD", "1");
    for (k, v) in envs {
        c.env(k, v);
    }
    if let Some(d) = git_dir {
        let path = std::env::var_os("PATH").unwrap_or_default();
        let joined = std::env::join_paths(
            std::iter::once(d.to_path_buf()).chain(std::env::split_paths(&path)),
        );
        c.env("PATH", joined.unwrap());
    }
    let out = c.output().unwrap();
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

// ---- (1) parity -------------------------------------------------------------------------------

#[test]
fn st206_canon_args_match_the_fenced_command_of_st199_token_for_token() {
    let doc = fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/contract/ST-199.md"),
    )
    .unwrap();
    let cmd = doc
        .split("```text\n")
        .filter_map(|b| b.split("\n```").next())
        .find(|b| b.starts_with("GIT_CONFIG_GLOBAL=") && b.contains("--ignore-submodules=none"))
        .expect("the canon-2 fenced command");
    let tok: Vec<&str> = cmd.split_whitespace().collect();
    let git = tok.iter().position(|t| *t == "git").unwrap();
    assert_eq!(
        &tok[..git],
        [
            "GIT_CONFIG_GLOBAL=/dev/null",
            "GIT_CONFIG_NOSYSTEM=1",
            "GIT_ATTR_NOSYSTEM=1"
        ]
    );
    assert_eq!(&tok[tok.len() - 3..], ["<old>", "<new>", "--"]);
    assert_eq!(
        &tok[git + 1..tok.len() - 3],
        CANON_ARGS,
        "CANON_ARGS and docs/contract/ST-199.md drifted"
    );
}

// ---- (2) the 13 hostile rows: same bytes as the clean run -----------------------------------------

/// A scenario with one text edit; `clean` bytes, then `mutate`, then the same call must give the same bytes.
fn stable(tag: &str, mutate: impl Fn(&Path, &str, &str)) -> (String, PathBuf) {
    let (d, b, h) = pair(
        tag,
        &[("t.txt", b"one\ntwo\nthree\n"), ("u.txt", b"x\n")],
        &[("t.txt", b"one\n2\nthree\n"), ("u.txt", b"y\n")],
    );
    let clean = diff(&d, &b, &h);
    assert!(text(&clean).contains("@@ -2 +2 @@") && !text(&clean).contains("Binary files"));
    mutate(&d, &b, &h);
    assert_eq!(
        diff(&d, &b, &h),
        clean,
        "{tag}: bytes differ from the clean run"
    );
    (text(&clean), d)
}

fn cfg(d: &Path, k: &str, v: &str) {
    git(d, &["config", k, v]);
}

/// A repository whose head bumps a gitlink `sm`; `.gitmodules` optionally says `ignore = all`.
fn submodule_pair(tag: &str, gitmodules_ignore: bool) -> (PathBuf, String, String) {
    let d = init(tag);
    if gitmodules_ignore {
        put(
            &d,
            ".gitmodules",
            b"[submodule \"sm\"]\n\tpath = sm\n\turl = ./sm\n\tignore = all\n",
        );
    }
    put(&d, "a.txt", b"a\n");
    let (o1, o2) = ("1".repeat(40), "2".repeat(40));
    git(
        &d,
        &[
            "update-index",
            "--add",
            "--cacheinfo",
            &format!("160000,{o1},sm"),
        ],
    );
    let base = commit_index(&d);
    git(
        &d,
        &[
            "update-index",
            "--add",
            "--cacheinfo",
            &format!("160000,{o2},sm"),
        ],
    );
    let head = commit_index(&d);
    (d, base, head)
}

fn assert_submodule_section(d: &Path, b: &str, h: &str) -> Vec<u8> {
    let out = diff(d, b, h);
    let t = text(&out);
    assert!(
        t.contains("diff --git a/sm b/sm") && t.contains("Subproject commit"),
        "{t}"
    );
    out
}

#[test]
fn hostile_submodule_ignore_gitmodules() {
    let (d, b, h) = submodule_pair("h-sm-gm", true);
    assert_submodule_section(&d, &b, &h);
}

#[test]
fn hostile_submodule_ignore_config() {
    for (k, v) in [
        ("diff.ignoreSubmodules", "all"),
        ("submodule.sm.ignore", "all"),
    ] {
        let (d, b, h) = submodule_pair("h-sm-cfg", false);
        let clean = assert_submodule_section(&d, &b, &h);
        cfg(&d, k, v);
        assert_eq!(diff(&d, &b, &h), clean, "{k}");
    }
}

#[test]
fn hostile_submodule_format_log_and_diff() {
    for v in ["log", "diff"] {
        let (d, b, h) = submodule_pair("h-sm-fmt", false);
        let clean = assert_submodule_section(&d, &b, &h);
        cfg(&d, "diff.submodule", v);
        assert_eq!(diff(&d, &b, &h), clean, "diff.submodule={v}");
    }
}

#[test]
fn hostile_big_file_threshold() {
    let (t, _) = stable("h-big", |d, _, _| cfg(d, "core.bigFileThreshold", "1"));
    assert!(!t.contains("Binary files"));
}

#[test]
fn hostile_checkout_gitattributes() {
    stable("h-ga-untracked", |d, _, _| {
        put(d, ".gitattributes", b"* -diff\n")
    });
    let (d, b, h) = pair(
        "h-ga-committed",
        &[("t.txt", b"a\nb\n")],
        &[("t.txt", b"a\nc\n")],
    );
    let clean = diff(&d, &b, &h);
    put(&d, ".gitattributes", b"* binary\n*.txt diff=drv\n");
    git(&d, &["config", "diff.drv.binary", "true"]);
    commit_all(&d);
    assert_eq!(diff(&d, &b, &h), clean);
}

#[test]
fn hostile_attributes_file() {
    stable("h-attrfile", |d, _, _| {
        let f = d.join("attrs");
        fs::write(&f, "* -diff\n").unwrap();
        cfg(d, "core.attributesFile", f.to_str().unwrap());
    });
}

fn xdg_child() {
    let home = PathBuf::from(std::env::var("ST206_HOME").unwrap());
    stable("h-xdg", |_, _, _| {
        fs::create_dir_all(home.join("xdg/git")).unwrap();
        fs::write(home.join("xdg/git/attributes"), "* -diff\n").unwrap();
        fs::create_dir_all(home.join(".config/git")).unwrap();
        fs::write(home.join(".config/git/attributes"), "* -diff\n").unwrap();
    });
}

#[test]
fn child_xdg() {
    if is_child("child_xdg") {
        xdg_child();
    }
}

#[test]
fn hostile_xdg_attributes() {
    let home = eval_support::tmp("xdg-home");
    for xdg in [home.join("xdg"), PathBuf::new()] {
        let mut envs = vec![
            ("HOME", home.to_str().unwrap()),
            ("ST206_HOME", home.to_str().unwrap()),
        ];
        if !xdg.as_os_str().is_empty() {
            envs.push(("XDG_CONFIG_HOME", xdg.to_str().unwrap()));
        }
        let out = in_child("child_xdg", &envs, None);
        assert!(out.contains("test child_xdg ... ok"), "{out}");
    }
}

/// Raw git on `CANON_ARGS` with the three `GIT_*`, bypassing the engine's guard.
fn raw_canon(d: &Path, b: &str, h: &str) -> String {
    let out = Command::new("git")
        .current_dir(d)
        .args(CANON_ARGS)
        .args([b, h, "--"])
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_ATTR_NOSYSTEM", "1")
        .output()
        .unwrap();
    assert!(out.status.success());
    text(&out.stdout)
}

#[test]
fn limit_info_attributes_pinned() {
    let (d, b, h) = pair("h-info", &[("t.txt", b"a\n")], &[("t.txt", b"b\n")]);
    assert!(!raw_canon(&d, &b, &h).contains("Binary files"));
    fs::write(d.join(".git/info/attributes"), "* -diff\n").unwrap();
    assert!(
        raw_canon(&d, &b, &h).contains("Binary files"),
        "git no longer turns the file binary: a pin may exist now"
    );
}

#[test]
fn hostile_order_file_and_sorted() {
    let (d, b, h) = pair(
        "h-order",
        &[("a.txt", b"1\n"), ("b.txt", b"1\n"), ("c.txt", b"1\n")],
        &[("a.txt", b"2\n"), ("b.txt", b"2\n"), ("c.txt", b"2\n")],
    );
    let clean = diff(&d, &b, &h);
    let of = d.join("order");
    fs::write(&of, "c.txt\nb.txt\na.txt\n").unwrap();
    cfg(&d, "diff.orderFile", of.to_str().unwrap());
    assert_eq!(diff(&d, &b, &h), clean);
    assert_eq!(
        ids(&segment(&clean).unwrap()),
        ["a.txt#1", "b.txt#1", "c.txt#1"]
    );
}

#[test]
fn hostile_rename_limit_inexact() {
    let body = |n: usize| {
        (0..10)
            .map(|i| format!("line {n} {i}\n"))
            .collect::<String>()
    };
    let before: Vec<(String, Vec<u8>)> = (0..3)
        .map(|n| (format!("old{n}.txt"), body(n).into_bytes()))
        .collect();
    let after: Vec<(String, Vec<u8>)> = (0..3)
        .map(|n| (format!("new{n}.txt"), (body(n) + "added\n").into_bytes()))
        .collect();
    let b: Vec<(&str, &[u8])> = before
        .iter()
        .map(|(p, c)| (p.as_str(), c.as_slice()))
        .collect();
    let a: Vec<(&str, &[u8])> = after
        .iter()
        .map(|(p, c)| (p.as_str(), c.as_slice()))
        .collect();
    let (d, base, head) = pair("h-renames", &b, &a);
    let clean = diff(&d, &base, &head);
    assert_eq!(text(&clean).matches("rename from").count(), 3);
    cfg(&d, "diff.renameLimit", "1");
    assert_eq!(diff(&d, &base, &head), clean);
}

fn partial_clone_scenario() {
    let origin = init("pc-origin");
    cfg(&origin, "uploadpack.allowFilter", "true");
    cfg(&origin, "uploadpack.allowAnySHA1InWant", "true");
    put(&origin, "t.txt", b"one\n");
    let base = commit_all(&origin);
    put(&origin, "t.txt", b"two\n");
    let head = commit_all(&origin);
    let clone = eval_support::tmp("pc-clone");
    let url = format!("file://{}", origin.display());
    git(
        &clone,
        &[
            "-c",
            "protocol.file.allow=always",
            "clone",
            "-q",
            "--no-checkout",
            "--filter=blob:none",
            &url,
            ".",
        ],
    );
    let counts = |d: &Path| git(d, &["count-objects", "-v"]);
    let (o_before, c_before) = (counts(&origin), counts(&clone));
    assert_eq!(
        canon_diff(&clone, &base, &head),
        Err(SegError::PartialCloneUnsupported),
        "row 10: a partial clone is refused before any diff"
    );
    assert_eq!(
        (counts(&origin), counts(&clone)),
        (o_before, c_before),
        "a fetch ran"
    );
}

#[test]
fn child_partial_clone() {
    if is_child("child_partial_clone") {
        partial_clone_scenario();
    }
}

#[test]
fn hostile_partial_clone_no_fetch() {
    partial_clone_scenario();
}

#[test]
fn partial_clone_with_objects_local_is_still_refused() {
    let origin = init("pc2-origin");
    cfg(&origin, "uploadpack.allowFilter", "true");
    put(&origin, "t.txt", b"one\n");
    let base = commit_all(&origin);
    put(&origin, "t.txt", b"two\n");
    let head = commit_all(&origin);
    let clone = eval_support::tmp("pc2-clone");
    let url = format!("file://{}", origin.display());
    git(
        &clone,
        &[
            "-c",
            "protocol.file.allow=always",
            "clone",
            "-q",
            "--no-checkout",
            "--filter=blob:none",
            &url,
            ".",
        ],
    );
    // fetch the two blobs explicitly, outside CANON
    git(
        &origin,
        &["config", "uploadpack.allowAnySHA1InWant", "true"],
    );
    for c in [&base, &head] {
        let oid = git(&origin, &["rev-parse", &format!("{c}:t.txt")]);
        git(
            &clone,
            &[
                "-c",
                "protocol.file.allow=always",
                "fetch",
                "-q",
                "origin",
                &oid,
            ],
        );
    }
    assert_eq!(
        canon_diff(&clone, &base, &head),
        Err(SegError::PartialCloneUnsupported),
        "row 10: every blob local, still a partial clone"
    );
}

#[test]
fn hostile_replace_refs() {
    let (d, b, h) = pair("h-replace", &[("t.txt", b"a\n")], &[("t.txt", b"b\n")]);
    let clean = diff(&d, &b, &h);
    git(&d, &["replace", &h, &b]);
    assert_eq!(diff(&d, &b, &h), clean);
    assert!(!clean.is_empty());
}

#[test]
fn hostile_core_abbrev() {
    let (t, _) = stable("h-abbrev", |d, _, _| cfg(d, "core.abbrev", "12"));
    let idx = t.lines().find(|l| l.starts_with("index ")).unwrap();
    assert_eq!(idx.split("..").next().unwrap().len(), "index ".len() + 40);
}

fn diff_opts_child() {
    stable("h-diffopts", |_, _, _| {});
}

#[test]
fn child_diff_opts() {
    if is_child("child_diff_opts") {
        diff_opts_child();
    }
}

#[test]
fn hostile_git_diff_opts() {
    let out = in_child("child_diff_opts", &[("GIT_DIFF_OPTS", "-u5")], None);
    assert!(out.contains("test child_diff_opts ... ok"), "{out}");
}

#[test]
fn st206_hostile_config_ac2_same_blocks_fragments_bytes() {
    let f = f476_support::build("ac2");
    let head = &f.heads[0];
    let clean = diff(&f.dir, &f.base, head);
    f476_support::make_hostile(&f);
    cfg(&f.dir, "diff.interHunkContext", "4");
    let hostile = diff(&f.dir, &f.base, head);
    assert_eq!(hostile, clean);
    let blocks = segment(&hostile).unwrap();
    assert_eq!(
        (
            blocks.len(),
            blocks.iter().map(|b| b.fragments.len()).sum::<usize>()
        ),
        (8, 39)
    );
}

#[test]
fn st206_real_git_245_runs_the_hostile_suite() {
    let Some(bin) = std::env::var_os("ANVIL_TEST_GIT_245") else {
        eprintln!("skipped: ANVIL_TEST_GIT_245 (path of a git 2.45.0 binary) is unset");
        return;
    };
    let dir = Path::new(&bin).parent().unwrap().to_path_buf();
    let home = eval_support::tmp("xdg-home-245");
    let home = home.to_str().unwrap();
    for name in ["child_partial_clone", "child_xdg", "child_diff_opts"] {
        let envs: &[(&str, &str)] = if name == "child_xdg" {
            &[("HOME", home), ("ST206_HOME", home)]
        } else {
            &[]
        };
        let out = in_child(name, envs, Some(&dir));
        assert!(out.contains(&format!("test {name} ... ok")), "{out}");
    }
}

// ---- (3) order, (4) AC-1 literals --------------------------------------------------------------

#[test]
fn st206_blocks_sort_by_path_when_a_rename_crosses_another_file() {
    let body: String = (0..10).map(|i| format!("keep {i}\n")).collect();
    let (d, b, h) = pair(
        "order-rename",
        &[("m.txt", b"1\n"), ("z.txt", body.as_bytes())],
        &[
            ("m.txt", b"2\n"),
            ("a.txt", format!("{body}more\n").as_bytes()),
        ],
    );
    let of = d.join("order");
    fs::write(&of, "z.txt\nm.txt\na.txt\n").unwrap();
    cfg(&d, "diff.orderFile", of.to_str().unwrap());
    let blocks = segment(&diff(&d, &b, &h)).unwrap();
    assert_eq!(ids(&blocks), ["a.txt#1", "m.txt#1"]);
    assert_eq!(blocks[0].old_path.as_deref(), Some("z.txt"));
}

#[test]
fn st206_f476_blocks_fragments_and_ids() {
    let f = f476_support::build("ac1");
    let blocks = segment(&diff(&f.dir, &f.base, &f.heads[0])).unwrap();
    assert_eq!(
        ids(&blocks),
        [
            ".config/nextest.toml#1",
            "AGENTS.md#1",
            "AGENTS.md#2",
            "Makefile#1",
            "Makefile#2",
            "crates/cli/tests/conformance.rs#1",
            "crates/cli/tests/support/conformance.rs#1",
            "crates/cli/tests/support/conformance.rs#2",
        ]
    );
    let counts: Vec<usize> = blocks.iter().map(|b| b.fragments.len()).collect();
    assert_eq!(counts, [6, 2, 2, 2, 2, 12, 4, 9]);
    let last = &blocks[7];
    assert_eq!(last.old, Some(Range { start: 71, end: 78 }));
    assert_eq!(last.new, Some(Range { start: 71, end: 71 }));
    assert_eq!(
        last.fragments[0].id,
        "crates/cli/tests/support/conformance.rs#2:old:71"
    );
    assert_eq!(
        last.fragments[8].id,
        "crates/cli/tests/support/conformance.rs#2:new:71"
    );
    assert_eq!(
        last.fragments
            .iter()
            .filter(|x| x.side == Side::Old)
            .count(),
        8
    );
    let first = &blocks[0];
    assert!(first.old.is_none() && first.fragments.iter().all(|x| x.side == Side::New));
    assert_eq!(first.anchor(), Anchor::After { line: 0 });
    assert_eq!(first.occurrence, ".config/nextest.toml#1");
}

// ---- (5) bytes, (6) odd sections: hand-written diffs fed to `segment` -------------------------------

fn sha(parts: &[&[u8]]) -> String {
    let mut h = Sha256::new();
    for p in parts {
        h.update((p.len() as u64).to_be_bytes());
        h.update(p);
    }
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

fn one(diff: &[u8]) -> Vec<Block> {
    segment(diff).unwrap()
}

#[test]
fn st206_content_hash_is_over_raw_bytes_including_latin1() {
    let d = b"diff --git a/f.txt b/f.txt\n--- a/f.txt\n+++ b/f.txt\n@@ -1 +1 @@\n-caf\xe9\n+cafe\n\
diff --git a/g.rs b/g.rs\n--- a/g.rs\n+++ b/g.rs\n@@ -1 +1 @@\n-x\n+y\n";
    let blocks = one(d);
    assert_eq!(
        blocks[0].content,
        sha(&[b"f.txt", b"f.txt", b"caf\xe9\n", b"cafe\n"])
    );
    assert_eq!(blocks[1].content, sha(&[b"g.rs", b"g.rs", b"x\n", b"y\n"]));
    assert_eq!(blocks[0].fragments.len(), 2);
}

#[test]
fn st206_no_newline_marker_adds_no_fragment_and_no_trailing_newline_in_the_hash() {
    let d = b"diff --git a/f b/f\n--- a/f\n+++ b/f\n@@ -1 +1 @@\n-a\n\\ No newline at end of file\n+b\n";
    let b = &one(d)[0];
    assert_eq!(b.fragments.len(), 2);
    assert_eq!(b.content, sha(&[b"f", b"f", b"a", b"b\n"]));
}

#[test]
fn st206_created_and_deleted_files_hash_an_empty_path() {
    let c =
        b"diff --git a/n b/n\nnew file mode 100644\n--- /dev/null\n+++ b/n\n@@ -0,0 +1 @@\n+x\n";
    assert_eq!(one(c)[0].content, sha(&[b"", b"n", b"", b"x\n"]));
    let x = b"diff --git a/n b/n\ndeleted file mode 100644\n--- a/n\n+++ /dev/null\n@@ -1 +0,0 @@\n-x\n";
    let blk = &one(x)[0];
    assert_eq!((blk.path.as_str(), blk.new), ("n", None));
    assert_eq!(blk.content, sha(&[b"n", b"", b"x\n", b""]));
}

#[test]
fn st206_non_utf8_path_degrades_only_its_block() {
    let mut d = b"diff --git \"a/\\377.txt\" \"b/\\377.txt\"\n--- \"a/\\377.txt\"\n+++ \"b/\\377.txt\"\n@@ -1 +1 @@\n-a\n+b\n".to_vec();
    d.extend_from_slice(
        b"diff --git a/ok.txt b/ok.txt\n--- a/ok.txt\n+++ b/ok.txt\n@@ -1 +1 @@\n-a\n+b\n",
    );
    let raw =
        b"diff --git a/\xff.txt b/\xff.txt\n--- a/\xff.txt\n+++ b/\xff.txt\n@@ -1 +1 @@\n-a\n+b\n";
    let mut d2 = raw.to_vec();
    d2.extend_from_slice(
        b"diff --git a/ok.txt b/ok.txt\n--- a/ok.txt\n+++ b/ok.txt\n@@ -1 +1 @@\n-a\n+b\n",
    );
    for d in [d, d2] {
        let blocks = one(&d);
        let bad = blocks
            .iter()
            .find(|b| b.unreadable.is_some())
            .expect("a not_utf8 block");
        assert_eq!(bad.unreadable, Some(anvil_diff::model::Unreadable::NotUtf8));
        assert!(
            blocks
                .iter()
                .any(|b| b.path == "ok.txt" && b.unreadable.is_none() && b.fragments.len() == 2)
        );
    }
}

#[test]
fn st206_distinct_non_utf8_paths_sort_on_raw_bytes_and_never_collide() {
    // Both paths read "\u{FFFD}.txt" lossily; the raw order is \xfe before \xff, input order is the reverse.
    let mut d = Vec::new();
    for (path, old, new) in [(&b"\xff.txt"[..], "a", "b"), (&b"\xfe.txt"[..], "c", "d")] {
        d.extend_from_slice(b"diff --git a/");
        d.extend_from_slice(path);
        d.extend_from_slice(b" b/");
        d.extend_from_slice(path);
        d.extend_from_slice(b"\n--- a/");
        d.extend_from_slice(path);
        d.extend_from_slice(b"\n+++ b/");
        d.extend_from_slice(path);
        d.extend_from_slice(format!("\n@@ -1 +1 @@\n-{old}\n+{new}\n").as_bytes());
    }
    let blocks = one(&d);
    assert_eq!(blocks.len(), 2);
    assert_eq!(
        blocks[0].content,
        sha(&[b"\xfe.txt", b"\xfe.txt", b"c\n", b"d\n"])
    );
    assert_eq!(
        blocks[1].content,
        sha(&[b"\xff.txt", b"\xff.txt", b"a\n", b"b\n"])
    );
    assert_ne!(blocks[0].occurrence, blocks[1].occurrence);
    assert_ne!(blocks[0].fragments[0].id, blocks[1].fragments[0].id);
}

#[test]
fn st206_quoted_paths_tab_and_rename_with_spaces() {
    let d = b"diff --git \"a/q\\\"x.rs\" \"b/q\\\"x.rs\"\n--- \"a/q\\\"x.rs\"\n+++ \"b/q\\\"x.rs\"\n@@ -1 +1 @@\n-a\n+b\n\
diff --git a/my old.rs b/my new.rs\nsimilarity index 90%\nrename from my old.rs\nrename to my new.rs\n--- a/my old.rs\t\n+++ b/my new.rs\t\n@@ -3 +3 @@\n-c\n+d\n";
    let blocks = one(d);
    assert_eq!(ids(&blocks), ["my new.rs#1", "q\"x.rs#1"]);
    assert_eq!(blocks[0].old_path.as_deref(), Some("my old.rs"));
    assert_eq!(blocks[0].anchor(), Anchor::Range { start: 3, end: 3 });
}

#[test]
fn st206_malformed_hunk_header_is_an_error_not_a_panic() {
    for bad in [
        &b"diff --git a/f b/f\n--- a/f\n+++ b/f\n@@ -x +1 @@\n-a\n+b\n"[..],
        b"diff --git a/f b/f\n--- a/f\n+++ b/f\n@@ -1,2 +1 @@\n-a\n",
        b"diff --git a/f b/f\n--- a/f\n+++ b/f\n@@ -1 +1\n-a\n+b\n",
    ] {
        assert!(
            matches!(segment(bad), Err(SegError::Malformed(_))),
            "{}",
            text(bad)
        );
    }
}

#[test]
fn st206_odd_sections_binary_symlink_submodule_mode_empty() {
    let d = b"diff --git a/logo.png b/logo.png\nindex 1..2 100644\nBinary files a/logo.png and b/logo.png differ\n\
diff --git a/mode.sh b/mode.sh\nold mode 100644\nnew mode 100755\n\
diff --git a/empty b/empty\nnew file mode 100644\nindex 0000000..e69de29\n\
diff --git a/ln b/ln\nindex 1..2 120000\n--- a/ln\n+++ b/ln\n@@ -1 +1 @@\n-a\n\\ No newline at end of file\n+b\n\\ No newline at end of file\n";
    let blocks = one(d);
    assert_eq!(ids(&blocks), ["empty#1", "ln#1", "logo.png#1", "mode.sh#1"]);
    let by = |n: &str| blocks.iter().find(|b| b.path == n).unwrap();
    let png = by("logo.png");
    assert!((png.old, png.new, png.fragments.len()) == (None, None, 0));
    assert_eq!(png.unreadable, Some(anvil_diff::model::Unreadable::Binary));
    for n in ["mode.sh", "empty"] {
        assert!(
            by(n).fragments.is_empty() && by(n).unreadable.is_none(),
            "{n}"
        );
    }
    assert_eq!(by("ln").fragments.len(), 2);
}

// ---- (7) anchors, (8) parity with LineMap ---------------------------------------------------------

fn ab04(name: &str) -> Vec<u8> {
    fs::read(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../core/tests/fixtures/ab04")
            .join(name),
    )
    .unwrap()
}

#[test]
fn st206_ab04_two_occurrences_one_content_hash_anchors_carried() {
    let mut d = ab04("h1.patch");
    d.extend(ab04("h2.patch"));
    let blocks = one(&d);
    let p = "crates/cli/src/wiring/agents_setup_tests.rs";
    assert_eq!(ids(&blocks), [format!("{p}#1"), format!("{p}#2")]);
    assert_eq!(blocks[0].content, blocks[1].content);
    assert_eq!(
        blocks[0].anchor(),
        Anchor::Range {
            start: 794,
            end: 794
        }
    );
    assert_eq!(
        blocks[1].anchor(),
        Anchor::Range {
            start: 804,
            end: 804
        }
    );
    let shift = LineMap::parse(&text(&ab04("main_shift.patch"))).unwrap();
    assert_eq!(
        carry(&shift, &blocks[0]).unwrap(),
        Carried::Mapped(Anchor::Range {
            start: 797,
            end: 797
        })
    );
    assert_eq!(
        carry(&shift, &blocks[1]).unwrap(),
        Carried::Mapped(Anchor::Range {
            start: 807,
            end: 807
        })
    );
}

#[test]
fn st206_parser_matches_linemap_on_renames_patch() {
    // The `renames` rows of expected.json give the anchor paths LineMap sees; the parser must find the same paths.
    let patch = ab04("renames.patch");
    let blocks = one(&patch);
    let map = LineMap::parse(&text(&patch)).unwrap();
    let exp = decode(&String::from_utf8(ab04("expected.json")).unwrap()).unwrap();
    let Value::Object(o) = exp else { panic!() };
    let Some(Value::List(rows)) = o.get("renames") else {
        panic!()
    };
    let mut want: Vec<String> = rows
        .iter()
        .map(|r| match r {
            Value::Object(r) => match &r["path"] {
                Value::Str(p) => p.clone(),
                _ => panic!(),
            },
            _ => panic!(),
        })
        .collect();
    want.sort();
    want.dedup();
    let mut got: Vec<String> = blocks
        .iter()
        .map(|b| b.old_path.clone().unwrap_or_else(|| b.path.clone()))
        .collect();
    got.sort();
    got.dedup();
    for g in &got {
        assert!(want.contains(g), "{g} is not a path LineMap probes");
    }
    assert_eq!(got.len(), 10);
    // Block anchors of renames.patch, worked out by hand from its hunk headers (no hunk: After{0}).
    let r = |start, end| Anchor::Range { start, end };
    let none = Anchor::After { line: 0 };
    let literal: Vec<(&str, Option<&str>, Anchor)> = vec![
        ("\"q\".rs", None, none),
        ("a2.rs", Some("a.rs"), r(5, 5)),
        ("b2.rs", Some("b.rs"), r(3, 3)),
        ("b2.rs", Some("b.rs"), r(12, 12)),
        ("bin.rs", None, none),
        ("dup.rs", None, none),
        ("g.rs", Some("f.rs"), none),
        ("mode.rs", None, none),
        ("my new.rs", Some("my file.rs"), r(5, 5)),
        ("quo\"te2.rs", Some("quo\"te.rs"), none),
        ("sub/s.rs", None, r(2, 2)),
    ];
    let actual: Vec<_> = blocks
        .iter()
        .map(|b| (b.path.as_str(), b.old_path.as_deref(), b.anchor()))
        .collect();
    assert_eq!(actual, literal);
    for b in blocks.iter().filter(|b| b.old_path.is_some()) {
        assert_eq!(
            carry(&map, b).unwrap(),
            Carried::Unmapped,
            "a rename invalidates: {}",
            b.path
        );
    }
}

// ---- (9) caps ------------------------------------------------------------------------------------

#[test]
fn st206_fragments_are_counted_from_headers_before_any_are_built() {
    let hdr = |n: u32| format!("diff --git a/f b/f\n--- a/f\n+++ b/f\n@@ -1,{n} +0,0 @@\n");
    assert!(matches!(
        segment(hdr(20_001).as_bytes()),
        Err(SegError::TooManyFragments)
    ));
    assert!(matches!(
        segment(hdr(4_000_000_000).as_bytes()),
        Err(SegError::TooManyFragments)
    ));
    // exactly the cap passes the count; the missing body is then a truncated section
    assert!(matches!(
        segment(hdr(20_000).as_bytes()),
        Err(SegError::Malformed(_))
    ));
    let two = format!("{}{}", hdr(10_000), hdr(10_001));
    assert!(
        matches!(segment(two.as_bytes()), Err(SegError::TooManyFragments)),
        "cap is over the whole diff"
    );
}

#[test]
fn st206_section_count_counts_files_not_hunks() {
    for n in [300usize, 301] {
        let before: Vec<(String, Vec<u8>)> = (0..n)
            .map(|i| (format!("f{i:03}.txt"), b"a\n".to_vec()))
            .collect();
        let after: Vec<(String, Vec<u8>)> = (0..n)
            .map(|i| (format!("f{i:03}.txt"), b"b\nc\n".to_vec()))
            .collect();
        let b: Vec<(&str, &[u8])> = before
            .iter()
            .map(|(p, c)| (p.as_str(), c.as_slice()))
            .collect();
        let a: Vec<(&str, &[u8])> = after
            .iter()
            .map(|(p, c)| (p.as_str(), c.as_slice()))
            .collect();
        let (d, base, head) = pair("sections", &b, &a);
        assert_eq!(section_count(&d, &base, &head).unwrap(), n);
    }
}

#[test]
fn st206_canon_diff_runs_from_the_root_with_only_the_three_git_variables() {
    let (d, b, h) = pair("env", &[("t.txt", b"a\n")], &[("t.txt", b"b\n")]);
    assert_eq!(text(&diff(&d, &b, &h)), raw_canon(&d, &b, &h));
}

// ---- PR 2 review fixes: byte caps before allocation (F-2, F-3) ------------------------------------

/// One section of `path` whose single hunk replaces `n` lines.
fn replace_n(path: &str, n: usize) -> Vec<u8> {
    let mut d =
        format!("diff --git a/{path} b/{path}\n--- a/{path}\n+++ b/{path}\n@@ -1,{n} +1,{n} @@\n");
    for i in 0..n {
        d.push_str(&format!("-a{i}\n"));
    }
    for i in 0..n {
        d.push_str(&format!("+b{i}\n"));
    }
    d.into_bytes()
}

#[test]
fn st206_long_paths_times_many_fragments_are_refused_before_the_ids_are_built() {
    // 8 000 fragments x 1 100-byte path is over 8 MiB: refused by `segment` itself, so no id was built
    // (a built-then-checked `segment` would return Ok here).
    let long = format!("{}{}", "d".repeat(99) + "/", "x".repeat(1100));
    let err = segment(&replace_n(&long, 4000)).unwrap_err();
    assert_eq!(err, SegError::TooLarge);
    assert_eq!(err.id(), "comparison_too_large");
}

#[test]
fn st206_the_same_fragments_on_a_short_path_are_segmented() {
    let blocks = segment(&replace_n("f.rs", 4000)).unwrap();
    assert_eq!(blocks[0].fragments.len(), 8000);
}

#[test]
fn st206_git_output_is_read_with_a_byte_cap() {
    let (d, b, h) = pair("cap", &[("a.txt", b"a\n")], &[("a.txt", b"b\n")]);
    let n = canon_diff(&d, &b, &h).unwrap().len() as u64;
    assert_eq!(
        anvil_diff::blocks::canon_diff_capped(&d, &b, &h, n)
            .unwrap()
            .len() as u64,
        n,
        "exactly at the cap is accepted"
    );
    let err = anvil_diff::blocks::canon_diff_capped(&d, &b, &h, n - 1).unwrap_err();
    assert_eq!(err, SegError::TooLarge);
    assert_eq!(err.id(), "comparison_too_large");
}

// ---- path encoding in occurrence and fragment ids (High 1; proposed, signature pending) -----------------

/// One-line change of `path` (raw bytes, as `git diff` prints them with `core.quotepath=off`).
fn one_line(path: &[u8]) -> Vec<u8> {
    let mut d = Vec::new();
    for (pre, rest) in [
        (&b"diff --git a/"[..], &b" b/"[..]),
        (&b"\n--- a/"[..], &b"\n+++ b/"[..]),
    ] {
        d.extend_from_slice(pre);
        d.extend_from_slice(path);
        d.extend_from_slice(rest);
        d.extend_from_slice(path);
    }
    d.extend_from_slice(b"\n@@ -3 +3 @@\n-a\n+b\n");
    d
}

fn cat(parts: &[Vec<u8>]) -> Vec<u8> {
    parts.concat()
}

#[test]
fn st206_ordinary_paths_keep_their_ids_literally() {
    let b = segment(&cat(&[one_line(b"my file.rs"), one_line(b"d/\xc3\xa9.rs")])).unwrap();
    assert_eq!(ids(&b), ["d/é.rs#1", "my file.rs#1"]);
    assert_eq!(b[1].fragments[0].id, "my file.rs#1:old:3");
    assert_eq!(b[1].fragments[1].id, "my file.rs#1:new:3");
}

#[test]
fn st206_a_non_utf8_byte_is_written_percent_hex_uppercase_in_the_id_only() {
    let b = segment(&one_line(b"a\xffz\xe2\x82.txt")).unwrap();
    assert_eq!(b[0].occurrence, "a%FFz%E2%82.txt#1");
    assert_eq!(b[0].fragments[0].id, "a%FFz%E2%82.txt#1:old:3");
    assert_eq!(
        b[0].path, "a\u{FFFD}z\u{FFFD}.txt",
        "path stays a readable string"
    );
}

#[test]
fn st206_a_percent_is_escaped_so_the_encoding_is_injective() {
    let b = segment(&cat(&[
        one_line(b"%FF.txt"),
        one_line(b"\xff.txt"),
        one_line(b"50%.txt"),
    ]))
    .unwrap();
    assert_eq!(ids(&b), ["%25FF.txt#1", "50%25.txt#1", "%FF.txt#1"]);
}

#[test]
fn st206_a_real_replacement_char_stays_and_never_shares_a_counter_with_a_bad_byte() {
    let real = "\u{FFFD}.txt".as_bytes().to_vec();
    let b = segment(&cat(&[
        one_line(&real),
        one_line(b"\xfe.txt"),
        one_line(b"\xff.txt"),
    ]))
    .unwrap();
    assert_eq!(ids(&b), ["\u{FFFD}.txt#1", "%FE.txt#1", "%FF.txt#1"]);
}

#[test]
fn st206_occurrences_of_one_raw_path_are_still_numbered_together() {
    let mut d = one_line(b"\xff.txt");
    d.extend_from_slice(b"@@ -9 +9 @@\n-c\n+d\n");
    let b = segment(&d).unwrap();
    assert_eq!(ids(&b), ["%FF.txt#1", "%FF.txt#2"]);
}

#[test]
fn st206_encoded_fragment_ids_round_trip_through_parse_fragment_id() {
    let b = segment(&one_line(b"a:b#c%\xff.txt")).unwrap();
    for f in &b[0].fragments {
        let (occ, side, line) = anvil_diff::model::parse_fragment_id(&f.id).unwrap();
        assert_eq!(
            (occ, side, line),
            (b[0].occurrence.as_str(), f.side, f.line)
        );
    }
    assert_eq!(b[0].occurrence, "a:b#c%25%FF.txt#1");
}

#[test]
fn st206_an_invalid_byte_a_literal_percent_sequence_and_a_real_fffd_never_share_an_id() {
    let real = "a\u{FFFD}.rs".as_bytes().to_vec();
    let b = segment(&cat(&[
        one_line(b"a\xff.rs"),
        one_line(b"a%FF.rs"),
        one_line(b"a%41.rs"),
        one_line(&real),
    ]))
    .unwrap();
    assert_eq!(
        ids(&b),
        ["a%2541.rs#1", "a%25FF.rs#1", "a\u{FFFD}.rs#1", "a%FF.rs#1"]
    );
}

#[test]
fn st206_section_count_steps_over_both_paths_of_a_rename() {
    let body: String = (0..10).map(|i| format!("keep {i}\n")).collect();
    let moved = format!("{body}more\n");
    let mut before: Vec<(String, Vec<u8>)> = vec![("a0.txt".into(), body.clone().into_bytes())];
    let mut after: Vec<(String, Vec<u8>)> = vec![("a0r.txt".into(), moved.into_bytes())];
    for i in 0..300 {
        before.push((format!("f{i:03}.txt"), b"a\n".to_vec()));
        after.push((format!("f{i:03}.txt"), b"b\n".to_vec()));
    }
    let b: Vec<(&str, &[u8])> = before
        .iter()
        .map(|(p, c)| (p.as_str(), c.as_slice()))
        .collect();
    let a: Vec<(&str, &[u8])> = after
        .iter()
        .map(|(p, c)| (p.as_str(), c.as_slice()))
        .collect();
    let (d, base, head) = pair("sections-rename", &b, &a);
    assert_eq!(section_count(&d, &base, &head).unwrap(), 301);
}
