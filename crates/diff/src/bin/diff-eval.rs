//! `diff-eval`: dev tool of the extractor eval set (ST-25). Owns files, git and the network; the library does the rest.
//! Exit codes: 0 done, 1 a gate failed, 2 usage or refused files, 3 tool error.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use arbitre_diff::eval::case::{self, Case, NewCase, Problem, Split};
use arbitre_diff::eval::run::{self as eval_run, Extractor};
use arbitre_diff::eval::{prelabel, score};
use arbitre_diff::{Reader, repo};

const USAGE: &str = "usage: diff-eval status [--set DIR]
       diff-eval score --predictions FILE [--split dev|test|all] [--min-recall P] [--min-precision P] [--set DIR]
       diff-eval add --repo URL --commit SHA [--pr N] [--title T] [--set DIR]
       diff-eval prelabel [--set DIR]
       diff-eval run --out FILE [--extractor structural|baseline] [--split dev|test|all] [--set DIR]";

const DEFAULT_SET: &str = "eval/extractor";

/// Exit code and the message printed on stderr.
struct Exit(u8, String);

fn usage(msg: impl Into<String>) -> Exit {
    Exit(2, format!("{}\n{USAGE}", msg.into()))
}

fn refused(problems: &[Problem]) -> Exit {
    let lines: Vec<String> = problems.iter().map(ToString::to_string).collect();
    Exit(2, lines.join("\n"))
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(code) => ExitCode::from(code),
        Err(Exit(code, msg)) => {
            eprintln!("{msg}");
            ExitCode::from(code)
        }
    }
}

/// `--flag value` pairs; the value is whatever follows, even a dash.
fn flags(args: &[String], allowed: &[&str]) -> Result<BTreeMap<String, String>, Exit> {
    let mut out = BTreeMap::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let name = a.strip_prefix("--").filter(|n| allowed.contains(n));
        let Some(name) = name else {
            return Err(usage(format!("unknown argument \"{a}\"")));
        };
        let Some(v) = it.next() else {
            return Err(usage(format!("--{name} needs a value")));
        };
        if out.insert(name.to_string(), v.clone()).is_some() {
            return Err(usage(format!("--{name} given twice")));
        }
    }
    Ok(out)
}

fn percent(f: &BTreeMap<String, String>, name: &str) -> Result<Option<u32>, Exit> {
    f.get(name)
        .map(|v| {
            v.parse::<u32>()
                .ok()
                .filter(|p| *p <= 100 && v.bytes().all(|b| b.is_ascii_digit()))
                .ok_or_else(|| usage(format!("--{name} must be an integer from 0 to 100")))
        })
        .transpose()
}

fn run(args: &[String]) -> Result<u8, Exit> {
    let Some((cmd, rest)) = args.split_first() else {
        return Err(usage("a command is required"));
    };
    match cmd.as_str() {
        "status" => status(flags(rest, &["set"])?),
        "score" => score_cmd(flags(
            rest,
            &["set", "predictions", "split", "min-recall", "min-precision"],
        )?),
        "add" => add(flags(rest, &["set", "repo", "commit", "pr", "title"])?),
        "prelabel" => prelabel_cmd(flags(rest, &["set"])?),
        "run" => run_cmd(flags(rest, &["set", "out", "extractor", "split"])?),
        other => Err(usage(format!("unknown command \"{other}\""))),
    }
}

fn set_dir(f: &BTreeMap<String, String>) -> PathBuf {
    PathBuf::from(f.get("set").map_or(DEFAULT_SET, String::as_str))
}

fn load(set: &Path) -> Result<Vec<Case>, Exit> {
    case::load_set(set).map_err(|p| refused(&p))
}

fn status(f: BTreeMap<String, String>) -> Result<u8, Exit> {
    let set = set_dir(&f);
    let cases = load(&set)?;
    print!("{}", case::status(&set.display().to_string(), &cases));
    Ok(0)
}

fn score_cmd(f: BTreeMap<String, String>) -> Result<u8, Exit> {
    let set = set_dir(&f);
    let Some(file) = f.get("predictions") else {
        return Err(usage("--predictions is required"));
    };
    let split = match f.get("split").map_or("all", String::as_str) {
        "dev" => Some(Split::Dev),
        "test" => Some(Split::Test),
        "all" => None,
        other => {
            return Err(usage(format!(
                "--split must be dev, test or all, not \"{other}\""
            )));
        }
    };
    let (min_recall, min_precision) = (percent(&f, "min-recall")?, percent(&f, "min-precision")?);
    let cases = load(&set)?;
    let text = fs::read_to_string(file)
        .map_err(|e| Exit(2, format!("{file}: cannot read the predictions ({e})")))?;
    let known: BTreeSet<&str> = cases.iter().map(|c| c.id.as_str()).collect();
    let in_scope: BTreeSet<&str> = cases
        .iter()
        .filter(|c| c.labelled && split.is_none_or(|s| c.split == s))
        .map(|c| c.id.as_str())
        .collect();
    let predictions =
        case::parse_predictions(file, &text, &known, &in_scope).map_err(|p| refused(&p))?;
    let scores = score::score(&cases, &predictions, split);
    print!("{}", scores.render());
    let failures = scores.failures(min_recall, min_precision);
    for line in &failures {
        println!("gate: {line}");
    }
    Ok(u8::from(!failures.is_empty()))
}

fn tool(code: &str, msg: impl std::fmt::Display) -> Exit {
    Exit(3, format!("{code}: {msg}"))
}

/// `git -C dir args`; `Err` is git's first stderr line.
fn git(dir: &Path, args: &[&str]) -> Result<Vec<u8>, Exit> {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .output()
        .map_err(|e| tool("git_failed", format!("cannot run git ({e})")))?;
    if out.status.success() {
        return Ok(out.stdout);
    }
    let err = String::from_utf8_lossy(&out.stderr);
    Err(tool(
        "git_failed",
        err.lines().next().unwrap_or("git failed"),
    ))
}

fn git_text(dir: &Path, args: &[&str]) -> Result<String, Exit> {
    Ok(String::from_utf8_lossy(&git(dir, args)?).trim().to_string())
}

fn slug(s: &str) -> String {
    let s: String = s
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    s.trim_matches('-').to_string()
}

/// `(owner, name)` slugs of a repository URL or path.
fn repo_key(repo: &str) -> (String, String) {
    let normal = repo.replace(':', "/");
    let mut parts = normal
        .trim_end_matches('/')
        .rsplit('/')
        .filter(|p| !p.is_empty());
    let name = parts.next().unwrap_or("repo");
    let owner = parts.next().unwrap_or("local");
    (slug(owner), slug(name.trim_end_matches(".git")))
}

fn cache_root() -> Result<PathBuf, Exit> {
    std::env::current_dir()
        .map(|d| d.join("target/eval-cache"))
        .map_err(|e| tool("git_failed", e))
}

/// The blobless clone of `repo` in the cache, created on first use.
fn clone_of(repo: &str) -> Result<PathBuf, Exit> {
    let (owner, name) = repo_key(repo);
    let root = cache_root()?;
    let dir = root.join(format!("{owner}-{name}"));
    if !dir.exists() {
        fs::create_dir_all(&root).map_err(|e| tool("git_failed", e))?;
        git(
            &root,
            &[
                "clone",
                "--no-checkout",
                "--filter=blob:none",
                "--",
                repo,
                &dir.display().to_string(),
            ],
        )?;
    }
    Ok(dir)
}

/// The full hash of `sha`, fetched when missing; `commit_unreachable` when no remote has it.
fn resolve(dir: &Path, repo: &str, sha: &str) -> Result<String, Exit> {
    let spec = format!("{sha}^{{commit}}");
    let try_it = || git_text(dir, &["rev-parse", "--verify", "--end-of-options", &spec]);
    match try_it() {
        Ok(h) => return Ok(h),
        Err(e) if e.1.starts_with("git_failed: cannot run") => return Err(e),
        Err(_) => {}
    }
    if sha.len() == 40 {
        let _ = git(dir, &["fetch", "origin", sha]);
    }
    try_it().map_err(|_| tool("commit_unreachable", format!("{sha} is not in {repo}")))
}

fn add(f: BTreeMap<String, String>) -> Result<u8, Exit> {
    let set = set_dir(&f);
    let (Some(repo), Some(commit)) = (f.get("repo"), f.get("commit")) else {
        return Err(usage("--repo and --commit are required"));
    };
    if !(4..=40).contains(&commit.len()) || !commit.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(usage(format!(
            "--commit must be a hash (4 to 40 hex digits), not \"{commit}\""
        )));
    }
    let pr = f
        .get("pr")
        .map(|v| v.parse::<u32>().ok().filter(|n| *n > 0))
        .map(|n| n.ok_or_else(|| usage("--pr must be a positive integer")))
        .transpose()?;
    let dir = clone_of(repo)?;
    let head = resolve(&dir, repo, &commit.to_lowercase())?;
    let base = git_text(
        &dir,
        &[
            "rev-parse",
            "--verify",
            "--end-of-options",
            &format!("{head}^1"),
        ],
    )
    .map_err(|_| {
        Exit(
            2,
            format!("{repo} {head}: refused, a root commit has no base"),
        )
    })?;
    let out = git(
        &dir,
        &["diff", "--name-only", "--no-renames", "-z", &base, &head],
    )?;
    let changed: BTreeSet<String> = out
        .split(|b| *b == 0)
        .filter(|p| !p.is_empty())
        .map(|p| String::from_utf8_lossy(p).into_owned())
        .collect();
    if changed.is_empty() {
        return Err(Exit(2, format!("{repo} {head}: refused, no file changed")));
    }
    let (_, name) = repo_key(repo);
    let id = format!(
        "{name}-{}",
        pr.map_or(head[..7].to_string(), |n| n.to_string())
    );
    let changed: Vec<String> = changed.into_iter().collect();
    let text = case::skeleton(&NewCase {
        id: &id,
        repo,
        pr,
        title: f.get("title").map(String::as_str),
        base: &base,
        head: &head,
        changed: &changed,
    });
    let path = set.join("cases").join(format!("{id}.toml"));
    fs::create_dir_all(set.join("cases"))
        .map_err(|e| Exit(3, format!("{}: {e}", path.display())))?;
    let created = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path);
    match created {
        Ok(mut file) => std::io::Write::write_all(&mut file, text.as_bytes())
            .map_err(|e| Exit(3, format!("{}: {e}", path.display())))?,
        Err(e) if e.kind() == ErrorKind::AlreadyExists => {
            return Err(Exit(
                2,
                format!("{}: refused, the case exists", path.display()),
            ));
        }
        Err(e) => return Err(Exit(3, format!("{}: {e}", path.display()))),
    }
    println!("{}", path.display());
    Ok(0)
}

/// A worktree of `rev` (`side` is `head` or `base`) for the case, reused when present.
fn worktree(clone: &Path, id: &str, side: &str, rev: &str) -> Result<PathBuf, Exit> {
    let wt = clone
        .parent()
        .unwrap_or(clone)
        .join("wt")
        .join(format!("{id}-{side}"));
    if wt.exists() {
        git(&wt, &["checkout", "-q", "--detach", rev])?;
    } else {
        fs::create_dir_all(wt.parent().unwrap_or(&wt)).map_err(|e| tool("git_failed", e))?;
        git(
            clone,
            &[
                "worktree",
                "add",
                "--detach",
                &wt.display().to_string(),
                rev,
            ],
        )?;
    }
    Ok(wt)
}

fn prelabel_cmd(f: BTreeMap<String, String>) -> Result<u8, Exit> {
    let set = set_dir(&f);
    let cases = load(&set)?;
    let mut writes: Vec<(&Case, String)> = Vec::new();
    let mut without: BTreeSet<String> = BTreeSet::new();
    for c in &cases {
        if c.labelled {
            println!("skipped (labelled): {}", c.path);
            continue;
        }
        let (owner, name) = repo_key(&c.repo);
        let key = format!("{owner}-{name}");
        let inv_path = set.join("invariants").join(format!("{key}.toml"));
        let Ok(inv) = fs::read_to_string(&inv_path) else {
            if without.insert(key.clone()) {
                println!(
                    "no invariants file {}: no violation recorded for {key}",
                    inv_path.display()
                );
            }
            continue;
        };
        let clone = clone_of(&c.repo)?;
        resolve(&clone, &c.repo, &c.head)?;
        let wt = worktree(&clone, &c.id, "head", &c.head)?;
        let mut found = prelabel::violations_of(&wt, &inv)
            .map_err(|e| Exit(3, format!("{}: {e}", inv_path.display())))?;
        found.retain(|v| c.changed.contains(&v.file));
        let text = fs::read_to_string(&c.path).map_err(|e| Exit(3, format!("{}: {e}", c.path)))?;
        let new = prelabel::with_violations(&text, &found)
            .map_err(|e| Exit(3, format!("{}: {e}", c.path)))?;
        if new != text {
            writes.push((c, new));
        }
    }
    for (c, text) in &writes {
        fs::write(&c.path, text).map_err(|e| Exit(3, format!("{}: {e}", c.path)))?;
    }
    println!("prelabel: {} cases rewritten", writes.len());
    Ok(0)
}

const HELD_OUT: &str = "held-out test split: run once, at the end of the story";

fn run_cmd(f: BTreeMap<String, String>) -> Result<u8, Exit> {
    let set = set_dir(&f);
    let Some(out) = f.get("out") else {
        return Err(usage("--out is required"));
    };
    let extractor = match f.get("extractor").map_or("structural", String::as_str) {
        "structural" => Extractor::Structural,
        "baseline" => Extractor::Baseline,
        other => {
            return Err(usage(format!(
                "--extractor must be structural or baseline, not \"{other}\""
            )));
        }
    };
    let split = match f.get("split").map_or("dev", String::as_str) {
        "dev" => Some(Split::Dev),
        "test" => Some(Split::Test),
        "all" => None,
        other => {
            return Err(usage(format!(
                "--split must be dev, test or all, not \"{other}\""
            )));
        }
    };
    let cases = load(&set)?;
    if split != Some(Split::Dev) {
        println!("{HELD_OUT}");
    }
    let owned = arbitre_diff::readers();
    let readers: Vec<&dyn Reader> = owned.iter().map(|r| r.as_ref()).collect();
    let mut predictions = BTreeMap::new();
    for c in cases.iter().filter(|c| split.is_none_or(|s| c.split == s)) {
        let clone = clone_of(&c.repo)?;
        let side = |name: &str, rev: &str| -> Result<(PathBuf, Vec<String>), Exit> {
            resolve(&clone, &c.repo, rev)?;
            let wt = worktree(&clone, &c.id, name, rev)?;
            let paths =
                repo::list(&wt).map_err(|e| tool("git_failed", format!("{}: {e:?}", c.id)))?;
            Ok((wt, paths))
        };
        let ((bw, bp), (hw, hp)) = (side("base", &c.base)?, side("head", &c.head)?);
        let (base, head) = (repo::snapshot(&bw, bp), repo::snapshot(&hw, hp));
        let decisions = eval_run::predict(extractor, &base, &head, &c.changed, &readers)
            .map_err(|e| tool("change_too_large", format!("{}: {e}", c.id)))?;
        println!("{}: {} decisions", c.id, decisions.len());
        predictions.insert(c.id.clone(), decisions);
    }
    fs::write(out, eval_run::render(&predictions)).map_err(|e| Exit(3, format!("{out}: {e}")))?;
    Ok(0)
}
