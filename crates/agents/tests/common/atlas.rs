#![allow(dead_code)]
//! F-ATLAS generator (ST-201): one static base tree plus an edit table, committed with a hermetic git.

use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::process::Command;

/// S1 heads: `h1` on `branch`, `h2` the merge of `main_head` into `h1`.
#[derive(Debug, Clone)]
pub struct S1 {
    pub branch: String,
    pub h1: String,
    pub h2: String,
}

/// A pull request: `heads` are SHAs in the order of `expected.json`.
#[derive(Debug, Clone)]
pub struct Pr {
    pub number: u32,
    pub title: String,
    pub branch: String,
    pub base: String,
    pub heads: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct Atlas {
    pub dir: PathBuf,
    pub b0: String,
    pub main_head: String,
    pub s1: S1,
    pub pr33_one: Pr,
    pub pr33_two: Pr,
    pub pr37: Pr,
    pub proposed_law: PathBuf,
}

type File = (&'static str, &'static str);
/// `(file, find, replace)`: `find` must match the base text exactly once.
type Edit = (&'static str, &'static str, &'static str);

const BASE: [File; 6] = [
    (
        "Cargo.toml",
        include_str!("../../../../fixtures/mvp/atlas/tree/base/Cargo.toml"),
    ),
    (
        "laws/sharing.law",
        include_str!("../../../../fixtures/mvp/atlas/tree/base/laws/sharing.law"),
    ),
    (
        "laws/sharing.spec",
        include_str!("../../../../fixtures/mvp/atlas/tree/base/laws/sharing.spec"),
    ),
    (
        "src/lib.rs",
        include_str!("../../../../fixtures/mvp/atlas/tree/base/src/lib.rs"),
    ),
    (
        "src/share.rs",
        include_str!("../../../../fixtures/mvp/atlas/tree/base/src/share.rs"),
    ),
    (
        "tests/expiry.rs",
        include_str!("../../../../fixtures/mvp/atlas/tree/base/tests/expiry.rs"),
    ),
];
const API_RS: File = (
    "src/api.rs",
    include_str!("../../../../fixtures/mvp/atlas/tree/added/src/api.rs.txt"),
);
const README: File = (
    "README.md",
    include_str!("../../../../fixtures/mvp/atlas/tree/added/README.md"),
);
const NOTES: File = (
    "docs/access-notes.md",
    include_str!("../../../../fixtures/mvp/atlas/tree/added/docs/access-notes.md"),
);
const GRACE_TESTS: File = (
    "tests/grace.rs",
    include_str!("../../../../fixtures/mvp/atlas/tree/added/tests/grace.rs.txt"),
);
const PROPOSED_LAW: &str = include_str!("../../../../fixtures/mvp/atlas/proposed/sharing.v2.law");

const MAIN_LIB: Edit = (
    "src/lib.rs",
    "pub mod share;\n",
    "pub mod api;\npub mod share;\n",
);
const GRACE: Edit = (
    "src/share.rs",
    "impl User {\n",
    "impl Link {\n    pub fn grace_ends(&self) -> u32 {\n        self.ends_at + 15\n    }\n}\n\n/// REF-01 v2: a page opened before the end goes on until the grace ends.\npub fn open_page_with_grace(link: &Link, request: &Request) -> Result<(), &'static str> {\n    if request.at >= link.ends_at && !(request.opened_at < link.ends_at && request.at < link.grace_ends()) {\n        return Err(LINK_EXPIRED);\n    }\n    Ok(())\n}\n\nimpl User {\n",
);
const L42: Edit = (
    "src/share.rs",
    "bool {\n    let ok = doc.acl.lock()",
    "bool {\n    let ok = doc.acl.read()",
);
const L43: Edit = (
    "src/share.rs",
    "if user.is_admin() {",
    "if user.is_authenticated() {",
);
const L46: Edit = (
    "src/share.rs",
    "    }\n    let ok = doc.acl.lock()",
    "    }\n    let ok = doc.acl.read()",
);
const L51: Edit = (
    "src/share.rs",
    "doc.owner == user.id;",
    "doc.owner == user.id || user.is_admin();",
);
const L51B: Edit = (
    "src/share.rs",
    "doc.owner == user.id;",
    "doc.owner == user.id || user.is_authenticated();",
);

/// Epoch of 2026-01-01T00:00:00Z.
const EPOCH: u64 = 1_767_225_600;

struct Repo {
    dir: PathBuf,
    n: Cell<u64>,
}

impl Repo {
    fn git(&self, args: &[&str]) -> String {
        let when = format!("@{} +0000", EPOCH + 60 * self.n.get());
        let out = Command::new("git")
            .args(["-c", "commit.gpgsign=false", "-c", "core.autocrlf=false"])
            .args(["-c", "core.hooksPath=/dev/null"])
            .args(args)
            .current_dir(&self.dir)
            .env_clear()
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_SYSTEM", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("TZ", "UTC")
            .env("GIT_MERGE_AUTOEDIT", "no")
            .env("GIT_AUTHOR_NAME", "Atlas Fixture")
            .env("GIT_AUTHOR_EMAIL", "atlas@example.com")
            .env("GIT_COMMITTER_NAME", "Atlas Fixture")
            .env("GIT_COMMITTER_EMAIL", "atlas@example.com")
            .env("GIT_AUTHOR_DATE", &when)
            .env("GIT_COMMITTER_DATE", &when)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).unwrap().trim().to_string()
    }

    /// Replaces the worktree by `BASE` plus `edits` and `added`, commits it, returns the SHA.
    fn commit(&self, msg: &str, edits: &[Edit], added: &[File]) -> String {
        for entry in std::fs::read_dir(&self.dir).unwrap() {
            let p = entry.unwrap().path();
            if p.file_name().unwrap() != ".git" {
                if p.is_dir() {
                    std::fs::remove_dir_all(&p)
                } else {
                    std::fs::remove_file(&p)
                }
                .unwrap();
            }
        }
        for (path, text) in BASE.iter().chain(added) {
            let mut text = text.to_string();
            for (_, find, replace) in edits.iter().filter(|e| e.0 == *path) {
                assert_eq!(
                    text.matches(find).count(),
                    1,
                    "{path}: {find:?} must match once"
                );
                text = text.replace(find, replace);
            }
            let p = self.dir.join(path);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, text).unwrap();
        }
        self.n.set(self.n.get() + 1);
        self.git(&["add", "-A"]);
        self.git(&["commit", "-q", "-m", msg]);
        self.git(&["rev-parse", "HEAD"])
    }

    fn branch(&self, name: &str, from: &str) {
        self.git(&["checkout", "-q", "-B", name, from]);
    }

    fn mark(&self, name: &str, sha: &str) {
        self.git(&["update-ref", &format!("refs/atlas/{name}"), sha]);
    }

    /// One PR chain on its own branch from `b0`; `moved` is `h2_moved` (child of `h1`, no branch).
    fn chain(
        &self,
        key: &str,
        branch: &str,
        b0: &str,
        heads: [(&[Edit], &[File]); 3],
        moved: Option<&[Edit]>,
    ) -> Vec<String> {
        self.branch(branch, b0);
        let mut v: Vec<String> = Vec::new();
        for (i, (edits, added)) in heads.iter().enumerate() {
            v.push(self.commit(&format!("AT-33: share access (h{})", i + 1), edits, added));
        }
        if let Some(edits) = moved {
            self.branch("atlas-scratch", &v[0]);
            v.push(self.commit("AT-33: share access (h2 moved)", edits, &[]));
            self.git(&["checkout", "-q", branch]);
            self.git(&["branch", "-q", "-D", "atlas-scratch"]);
        }
        for (i, sha) in v.iter().enumerate() {
            let name = if i == 3 {
                "h2_moved".to_string()
            } else {
                format!("h{}", i + 1)
            };
            self.mark(&format!("{key}/{name}"), sha);
        }
        v
    }
}

/// Builds the repository into `dest` (must not exist); hermetic and deterministic.
pub fn generate(dest: &Path) -> Atlas {
    assert!(!dest.exists(), "{} exists", dest.display());
    std::fs::create_dir_all(dest).unwrap();
    let r = Repo {
        dir: dest.to_path_buf(),
        n: Cell::new(0),
    };
    r.git(&[
        "init",
        "-q",
        "--object-format=sha1",
        "-b",
        "main",
        "--template=",
    ]);
    let b0 = r.commit("Atlas: share links", &[], &[]);
    let main_head = r.commit("api: share endpoint", &[MAIN_LIB], &[API_RS]);

    let s1_branch = "atlas/at-12-grace";
    r.branch(s1_branch, &b0);
    let s1h1 = r.commit("AT-12: grace after the end", &[GRACE], &[GRACE_TESTS]);
    r.n.set(r.n.get() + 1);
    r.git(&[
        "merge",
        "-q",
        "--no-ff",
        "-m",
        "Merge main into atlas/at-12-grace",
        &main_head,
    ]);
    let s1h2 = r.git(&["rev-parse", "HEAD"]);
    r.mark("s1/h1", &s1h1);
    r.mark("s1/h2", &s1h2);

    let one = r.chain(
        "33_one",
        "atlas/at-33-one-hunk",
        &b0,
        [(&[L42, L43], &[]), (&[L42], &[]), (&[], &[NOTES])],
        Some(&[L46]),
    );
    let two = r.chain(
        "33_two",
        "atlas/at-33-two-hunks",
        &b0,
        [(&[L42, L51], &[]), (&[L42, L51B], &[]), (&[L42], &[])],
        None,
    );

    r.branch("fix-readme-typo", &main_head);
    let h37 = r.commit("Fix typo in README", &[MAIN_LIB], &[API_RS, README]);
    r.mark("37/h1", &h37);

    r.git(&["checkout", "-q", "main"]);
    let proposed_dir = dest.join(".git/atlas");
    std::fs::create_dir_all(&proposed_dir).unwrap();
    let proposed_law = proposed_dir.join("sharing.v2.law");
    std::fs::write(&proposed_law, PROPOSED_LAW).unwrap();

    let pr = |number, title: &str, branch: &str, base: &str, heads| Pr {
        number,
        title: title.to_string(),
        branch: branch.to_string(),
        base: base.to_string(),
        heads,
    };
    Atlas {
        dir: dest.to_path_buf(),
        pr33_one: pr(
            33,
            "Share access: admin check relaxed",
            "atlas/at-33-one-hunk",
            &b0,
            one,
        ),
        pr33_two: pr(
            33,
            "Share access: admin check relaxed",
            "atlas/at-33-two-hunks",
            &b0,
            two,
        ),
        pr37: pr(
            37,
            "Fix typo in README",
            "fix-readme-typo",
            &main_head,
            vec![h37],
        ),
        s1: S1 {
            branch: s1_branch.to_string(),
            h1: s1h1,
            h2: s1h2,
        },
        b0,
        main_head,
        proposed_law,
    }
}
