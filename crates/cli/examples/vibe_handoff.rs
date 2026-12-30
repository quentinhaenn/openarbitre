//! Hand-run Vibe proposal, with preview by default (ST-250).
use std::fs;
use std::io::{Read, Write};
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Instant;

use anvil_agents::handoff::Plan;
use serde_json::{Value, json};

#[cfg(test)]
#[path = "vibe_handoff/regressions.rs"]
mod regressions;

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let agent = ["ANVIL_SESSION", "ANVIL_SESSION_TOKEN"]
        .iter()
        .any(|k| std::env::var_os(k).is_some());
    match execute(&args, Path::new("vibe"), agent) {
        Ok(receipt) => println!("{receipt}"),
        Err(reason) => {
            eprintln!("{}", json!({"status":"failed", "reason":reason}));
            std::process::exit(1);
        }
    }
}

fn command(program: &Path, copy: &Path) -> Command {
    let mut cmd = Command::new(program);
    cmd.current_dir(copy).env_clear().stdin(Stdio::null());
    for name in ["HOME", "PATH"] {
        if let Some(value) = std::env::var_os(name) {
            cmd.env(name, value);
        }
    }
    cmd
}

fn check(copy: &Path, head: &str) -> Result<String, String> {
    let git = |args: &[&str]| {
        let out = command(Path::new("git"), copy)
            .args(["--no-optional-locks", "-c", "core.fsmonitor=false"])
            .args(args)
            .output()
            .map_err(message)?;
        if !out.status.success() {
            return Err("cannot verify worktree".to_string());
        }
        String::from_utf8(out.stdout)
            .map(|s| s.trim_end().to_owned())
            .map_err(message)
    };
    let metadata = fs::canonicalize(git(&["rev-parse", "--absolute-git-dir"])?).map_err(message)?;
    let common = fs::canonicalize(git(&[
        "rev-parse",
        "--path-format=absolute",
        "--git-common-dir",
    ])?)
    .map_err(message)?;
    if metadata.parent() != Some(common.join("worktrees").as_path()) {
        return Err("expected a registered linked worktree".into());
    }
    // A copy of a worktree still points at the original registration.
    let link = fs::read_to_string(metadata.join("gitdir")).map_err(message)?;
    if metadata
        .join(link.trim_end_matches(['\r', '\n']))
        .canonicalize()
        .map_err(message)?
        != copy.join(".git")
    {
        return Err("worktree registration belongs to another copy".into());
    }
    if !copy
        .join(".git")
        .symlink_metadata()
        .map_err(message)?
        .is_file()
        || Path::new(&git(&["rev-parse", "--show-toplevel"])?) != copy
        || git(&["rev-parse", "HEAD"])? != head
        || !git(&[
            "status",
            "--porcelain",
            "--untracked-files=normal",
            "--ignore-submodules=none",
        ])?
        .is_empty()
    {
        return Err("expected a clean linked worktree at the given commit".into());
    }
    git(&["symbolic-ref", "HEAD"])
}

fn message(err: impl std::fmt::Display) -> String {
    err.to_string()
}

fn private_file(path: &Path, contents: &[u8]) -> Result<(), String> {
    let mut opts = fs::OpenOptions::new();
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut opts, 0o600);
    opts.create_new(true)
        .write(true)
        .open(path)
        .and_then(|mut file| file.write_all(contents))
        .map_err(message)
}

fn session_id() -> Result<String, String> {
    let mut b = [0u8; 16];
    getrandom::fill(&mut b).map_err(message)?;
    b[6] = (b[6] & 15) | 64;
    b[8] = (b[8] & 63) | 128;
    let s = format!("{:032x}", u128::from_be_bytes(b));
    Ok(format!(
        "{}-{}-{}-{}-{}",
        &s[..8],
        &s[8..12],
        &s[12..16],
        &s[16..20],
        &s[20..]
    ))
}

// args excludes argv[0]. The provider path is injected only by tests.
fn execute(args: &[String], provider: &Path, agent: bool) -> Result<Value, String> {
    if agent {
        return Err("a session cannot launch another handoff".into());
    }
    let run = args.first().is_some_and(|s| s == "--run");
    let [phase, dir, head, brief, output] = &args[usize::from(run)..] else {
        return Err("usage: vibe_handoff [--run] PHASE COPY FULL_HEAD MANDATE OUTPUT".into());
    };
    let mut text = String::new();
    fs::File::open(brief)
        .map_err(message)?
        .take(65537)
        .read_to_string(&mut text)
        .map_err(message)?;
    let plan = Plan::new(phase, head, &text)?;
    let copy = fs::canonicalize(dir).map_err(message)?;
    let branch = check(&copy, head)?;
    let output = std::env::current_dir().map_err(message)?.join(output);
    let out = output
        .parent()
        .ok_or("missing output parent")?
        .canonicalize()
        .map_err(message)?
        .join(output.file_name().ok_or("missing output name")?);
    if out.starts_with(&copy) || out.try_exists().map_err(message)? {
        return Err("use a new private output directory outside this worktree".into());
    }
    let mut receipt = json!({"status":"preview","phase":phase,"model":plan.model,"head":head});
    if !run {
        return Ok(receipt);
    }
    if !cfg!(unix) {
        return Err("private outputs require Unix permissions".into());
    }
    let mut builder = fs::DirBuilder::new();
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    builder.create(&out).map_err(message)?;
    let id = session_id()?;
    let prompt = out.join("mandate.txt");
    private_file(
        &prompt,
        format!(
            "Propose only. Phase {} at {}. No edits or delegation.\n{}",
            plan.phase, plan.head, plan.mandate
        )
        .as_bytes(),
    )?;
    private_file(&out.join("session-id"), id.as_bytes())?;
    let start = Instant::now();
    let dispatch = || -> Result<Value, String> {
        let response = command(provider, &copy)
            .args(["--session-id", &id, "--model", plan.model, "--workdir"])
            .arg(&copy)
            .args([
                "--approval-policy",
                "ask",
                "--enabled-tools",
                "read_file",
                "--max-price",
                "0",
                "--time-limit",
                "420",
                "--max-tokens",
                "120000",
                "--max-turns",
                "12",
                "--prompt-file",
            ])
            .arg(prompt)
            .arg("--output-dir")
            .arg(&out)
            .output()
            .map_err(message)?;
        if check(&copy, head)? != branch {
            return Err("branch changed during handoff".into());
        }
        if !response.status.success() {
            return Err(format!("provider exited with {}", response.status));
        }
        let export: Value =
            serde_json::from_slice(&fs::read(out.join("export.json")).map_err(message)?)
                .map_err(message)?;
        if !plan.accepts(&id, &export)
            || std::str::from_utf8(&response.stdout)
                .map_err(message)?
                .trim()
                .is_empty()
        {
            return Err("invalid export or empty proposal".into());
        }
        private_file(&out.join("proposal.txt"), &response.stdout)?;
        Ok(export)
    };
    let result = dispatch();
    receipt["session_id"] = json!(id);
    receipt["elapsed_ms"] = json!(start.elapsed().as_millis());
    match &result {
        Ok(export) => {
            receipt["status"] = json!("proposal");
            receipt["usage"] = export["usage"].clone();
            receipt["cost_usd"] = export["cost_usd"].clone();
        }
        Err(reason) => {
            receipt["status"] = json!("failed");
            receipt["reason"] = json!(reason);
        }
    }
    private_file(&out.join("receipt.json"), receipt.to_string().as_bytes())?;
    result.map(|_| receipt)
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
