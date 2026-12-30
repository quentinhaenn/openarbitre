#![cfg(unix)]

use super::*;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

struct Repo {
    root: PathBuf,
    head: String,
}

impl Repo {
    fn new() -> Self {
        let root = std::env::temp_dir()
            .canonicalize()
            .unwrap()
            .join(session_id().unwrap());
        fs::create_dir(&root).unwrap();
        let git = |args: &[&str]| {
            let result = command(Path::new("git"), &root)
                .env("GIT_CONFIG_GLOBAL", "/dev/null")
                .args([
                    "-c",
                    "user.name=Test",
                    "-c",
                    "user.email=test@example.invalid",
                ])
                .args(args)
                .output()
                .unwrap();
            assert!(result.status.success(), "{args:?}: {result:?}");
            String::from_utf8(result.stdout).unwrap().trim().to_owned()
        };
        git(&["init", "--separate-git-dir=metadata", "main"]);
        git(&["-C", "main", "commit", "--allow-empty", "-qm", "base"]);
        git(&["-C", "main", "worktree", "add", "-qb", "role", "../copy"]);
        let head = git(&["-C", "main", "rev-parse", "HEAD"]);
        Self { root, head }
    }
}

impl Drop for Repo {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.root).unwrap();
    }
}

#[test]
fn rejects_main_checkout_with_a_separate_git_dir() {
    let repo = Repo::new();
    let main = repo.root.join("main");
    assert!(main.join(".git").is_file());
    check(&main, &repo.head).unwrap_err();
}

#[test]
fn rejects_a_copy_whose_backlink_still_points_to_the_original() {
    let repo = Repo::new();
    let original = repo.root.join("copy");
    assert_eq!(check(&original, &repo.head).unwrap(), "refs/heads/role");
    let duplicate = repo.root.join("duplicate");
    fs::create_dir(&duplicate).unwrap();
    fs::copy(original.join(".git"), duplicate.join(".git")).unwrap();
    check(&duplicate, &repo.head).unwrap_err();
}

#[test]
fn provider_failure_leaves_a_private_receipt() {
    let repo = Repo::new();
    let provider = repo.root.join("provider");
    fs::write(&provider, "#!/bin/sh\nexit 42\n").unwrap();
    fs::set_permissions(&provider, fs::Permissions::from_mode(0o700)).unwrap();
    fs::write(repo.root.join("brief"), "Review the rule").unwrap();
    let path = |name| repo.root.join(name).display().to_string();
    let args = [
        "--run".into(),
        "review".into(),
        path("copy"),
        repo.head.clone(),
        path("brief"),
        path("out"),
    ];
    let reason = execute(&args, &provider, false).unwrap_err();
    assert!(reason.contains("42"), "{reason}");
    let file = repo.root.join("out/receipt.json");
    let receipt: Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
    assert_eq!(file.metadata().unwrap().permissions().mode() & 0o777, 0o600);
    assert_eq!(receipt["status"], "failed");
    assert_eq!(receipt["phase"], "review");
    assert_eq!(receipt["model"], "mistral-5-0-flash");
    assert_eq!(receipt["head"], repo.head);
    assert_eq!(
        receipt["session_id"],
        fs::read_to_string(repo.root.join("out/session-id")).unwrap()
    );
    assert!(receipt["elapsed_ms"].is_u64());
    assert_eq!(receipt["reason"], reason);
}
