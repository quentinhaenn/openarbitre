//! Hand-run Vibe proposal, with preview by default (ST-250).
use std::path::Path;

use serde_json::Value;

fn main() {
    todo!()
}

// args excludes argv[0]. The provider path is injected only by tests.
fn execute(args: &[String], provider: &Path, agent: bool) -> Result<Value, String> {
    todo!()
}

#[cfg(all(test, unix))]
mod tests {
    use std::fs;
    use std::os::unix::fs::PermissionsExt;
    use std::path::PathBuf;
    use std::process::Command;

    use super::*;

    // Process boundary only. The adapter must never invoke a shell to build a command.
    const FAKE: &str = r#"#!/bin/sh
set -eu
[ -z "${ANVIL_SESSION-}${ANVIL_SESSION_TOKEN-}${GH_TOKEN-}${GITHUB_TOKEN-}" ]
tools=
while [ "$#" -gt 0 ]; do
  case "$1" in
    --enabled-tools) tools="$tools $2";;
    --workdir) copy="$2";;
    --approval-policy) policy="$2";;
    --model) model="$2";;
    --session-id) id="$2";;
    --output-dir) out="$2";;
    --prompt-file) mandate="$2";;
    --max-price) price="$2";;
    --max-tokens) tokens="$2";;
    --time-limit) seconds="$2";;
    --output) [ "$2" = text ];;
    --max-turns) :;;
    *) exit 99;;
  esac
  shift 2
done
[ "$policy" = ask ] && [ "$tools" = " read_file" ] || exit 98
[ "$price" = 0 ] && [ "$tokens" -gt 0 ] && [ "$seconds" -gt 0 ] || exit 97
[ "$model" = mistral-5-0-nano ] && [ "$copy" = "$PWD" ] || exit 96
[ -s "$mandate" ] && grep -q 'Extract the rule' "$mandate" || exit 95
printf '{"schema_version":1,"session_id":"%s","config":{"active_model":"%s"},"outcome":"finished","error":null,"exit_code":0}\n' "$id" "$model" > "$out/export.json"
echo 'Proposed change'
"#;

    struct Fixture {
        root: PathBuf,
        args: Vec<String>,
    }

    fn git(dir: &Path, args: &[&str]) -> String {
        let result = Command::new("git")
            .current_dir(dir)
            .args(args)
            .output()
            .unwrap();
        assert!(result.status.success(), "{args:?}: {:?}", result.stderr);
        String::from_utf8(result.stdout).unwrap().trim().into()
    }

    impl Fixture {
        fn new() -> Self {
            let mut salt = [0; 8];
            getrandom::fill(&mut salt).unwrap();
            let root = std::env::temp_dir().join(format!("handoff {}", u64::from_ne_bytes(salt)));
            fs::create_dir(&root).unwrap();
            let root = root.canonicalize().unwrap();
            git(&root, &["init", "-q", "repo"]);
            let repo = root.join("repo");
            git(
                &repo,
                &[
                    "-c",
                    "user.name=Test",
                    "-c",
                    "user.email=test@example.invalid",
                    "commit",
                    "--allow-empty",
                    "--no-gpg-sign",
                    "-qm",
                    "initial",
                ],
            );
            git(&repo, &["worktree", "add", "-qb", "role", "../copy"]);
            let path = |name| root.join(name).display().to_string();
            fs::write(root.join("brief"), "Extract the rule").unwrap();
            let args = vec![
                "--run".into(),
                "code".into(),
                path("copy"),
                git(&repo, &["rev-parse", "HEAD"]),
                path("brief"),
                path("out"),
            ];
            Self { root, args }
        }

        fn fake(&self, suffix: &str) -> PathBuf {
            let bin = self.root.join("fake vibe");
            fs::write(&bin, format!("{FAKE}{suffix}\n")).unwrap();
            fs::set_permissions(&bin, fs::Permissions::from_mode(0o700)).unwrap();
            bin
        }

        fn out(&self) -> PathBuf {
            self.root.join("out")
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.root).unwrap();
        }
    }

    #[test]
    fn preview_without_io_then_private_proposals_with_distinct_sessions() {
        let mut f = Fixture::new();
        let preview = execute(&f.args[1..], Path::new("/no/such/provider"), false).unwrap();
        assert_eq!(preview["status"], "preview");
        assert!(!f.out().exists());
        let provider = f.fake("");
        let receipt = execute(&f.args, &provider, false).unwrap();
        assert_eq!(receipt["status"], "proposal");
        assert_eq!(receipt["head"], f.args[3]);
        assert_eq!(receipt["model"], "mistral-5-0-nano");
        assert_eq!(receipt["phase"], "code");
        assert_eq!(receipt["session_id"].as_str().unwrap().len(), 36);
        assert!(receipt["elapsed_ms"].is_u64());
        assert_eq!(
            fs::metadata(f.out()).unwrap().permissions().mode() & 0o777,
            0o700
        );
        let proposal = f.out().join("proposal.txt");
        assert_eq!(
            fs::read_to_string(&proposal).unwrap().trim(),
            "Proposed change"
        );
        assert_eq!(
            fs::metadata(proposal).unwrap().permissions().mode() & 0o077,
            0
        );
        assert!(execute(&f.args, &provider, false).is_err());
        f.args[5] = f.root.join("next").display().to_string();
        let next = execute(&f.args, &provider, false).unwrap();
        assert_ne!(receipt["session_id"], next["session_id"]);
    }

    #[test]
    fn refuse_unauthorized_stale_and_dirty_requests_before_launch() {
        let mut f = Fixture::new();
        let provider = f.fake("");
        assert!(execute(&f.args, &provider, true).is_err());
        let mut wrong = f.args.clone();
        wrong[3] = "0".repeat(40);
        assert!(execute(&wrong, &provider, false).is_err());
        wrong = f.args.clone();
        wrong[2] = f.root.join("repo").display().to_string();
        assert!(execute(&wrong, &provider, false).is_err());
        wrong = f.args.clone();
        wrong[5] = f.root.join("copy/traces").display().to_string();
        assert!(execute(&wrong, &provider, false).is_err());
        assert!(!f.root.join("copy/traces").exists());
        fs::write(f.root.join("copy/untracked"), "work").unwrap();
        assert!(execute(&f.args, &provider, false).is_err());
        assert!(!f.out().exists());
        fs::remove_file(f.root.join("copy/untracked")).unwrap();
        git(&f.root.join("copy"), &["switch", "--detach"]);
        f.args[5] = f.root.join("detached").display().to_string();
        assert!(execute(&f.args, &provider, false).is_err());
        assert!(!f.root.join("detached").exists());
    }

    #[test]
    fn reject_process_failure_missing_export_invalid_json_empty_result_or_drift() {
        for suffix in [
            "exit 3",
            "rm \"$out/export.json\"",
            "echo broken > \"$out/export.json\"",
            "echo drift > changed",
            "git switch -qc switched",
            ":",
        ] {
            let f = Fixture::new();
            let bin = f.fake(suffix);
            if suffix == ":" {
                fs::write(&bin, FAKE.replace("echo 'Proposed change'", "echo '  '")).unwrap();
            }
            assert!(execute(&f.args, &bin, false).is_err(), "{suffix}");
        }
    }
}
