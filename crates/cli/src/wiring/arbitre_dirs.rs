//! Foundation `arbitre.dirs.list` (ST-80): subdirectories of a typed absolute path under `$HOME`,
//! for the repository picker of the interface. Read-only; symlinks and dotdirs are left out.

use std::collections::{BTreeSet, VecDeque};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use arbitre_core::{ActionDescriptor, ActionError, Value};

use super::memory::pilot;
use super::{Env, action, list, object, prop, string, text};

pub const NAME: &str = "arbitre.dirs.list";
pub const SUGGEST: &str = "arbitre.repos.suggest";
const CAP: usize = 30;
const REPO_CAP: usize = 200;
const SCAN_BUDGET: Duration = Duration::from_millis(1500);
const SKIP: [&str; 4] = ["Library", "node_modules", "target", ".Trash"];

pub fn descriptors() -> Vec<ActionDescriptor> {
    // Interface only (path picker); `pilot` implies `mutating`, it writes nothing.
    vec![
        pilot(action(
            NAME,
            "Subdirectories under the home directory whose path starts with the typed absolute path.",
            vec![prop(
                "path",
                "Absolute path, possibly partial.",
                true,
                string(None),
            )],
            vec![prop(
                "dirs",
                "Absolute paths, at most 30.",
                true,
                list(string(None)),
            )],
        )),
        pilot(action(
            SUGGEST,
            "Git repositories found under the home directory (bounded scan, linked worktrees left out).",
            vec![],
            vec![
                prop(
                    "repos",
                    "Absolute paths, sorted, at most 200.",
                    true,
                    list(string(None)),
                ),
                prop("home", "The home directory.", true, string(None)),
            ],
        )),
    ]
}

/// Git repositories under `roots` (`(dir, levels to look below it)`); stops at `budget` or `REPO_CAP`.
/// A `.git` file is a linked worktree: skipped. Hidden dirs and `SKIP` are not entered; nor is a repo.
fn repos(roots: &[(PathBuf, usize)], budget: Duration) -> Vec<String> {
    let start = Instant::now();
    let mut found = BTreeSet::new();
    let mut queue: VecDeque<(PathBuf, usize)> = roots.iter().cloned().collect();
    while let Some((dir, left)) = queue.pop_front() {
        if found.len() >= REPO_CAP || start.elapsed() > budget {
            break;
        }
        for e in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
            let Ok(name) = e.file_name().into_string() else {
                continue;
            };
            if name.starts_with('.') || SKIP.contains(&name.as_str()) {
                continue;
            }
            if !e.file_type().is_ok_and(|t| t.is_dir()) {
                continue;
            }
            let path = e.path();
            match std::fs::symlink_metadata(path.join(".git")) {
                Ok(m) if m.is_dir() => {
                    found.insert(path.to_string_lossy().into_owned());
                }
                Ok(_) => {}
                Err(_) if left > 1 => queue.push_back((path, left - 1)),
                Err(_) => {}
            }
        }
    }
    found.into_iter().take(REPO_CAP).collect()
}

fn suggest() -> Result<Value, ActionError> {
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .ok_or_else(|| ActionError::refusal("path_invalid", "no home directory"))?;
    let mut roots = vec![(home.clone(), 1)];
    roots.extend(["Documents", "Perso", "Code", "src"].map(|d| (home.join(d), 3)));
    let found = repos(&roots, SCAN_BUDGET).into_iter().map(Value::Str);
    Ok(object([
        ("repos", Value::List(found.collect())),
        ("home", Value::Str(home.to_string_lossy().into_owned())),
    ]))
}

/// Directories of `typed`'s parent whose name starts with its last segment; a trailing `/` lists the children.
fn dirs(home: &Path, typed: &str) -> Result<Vec<String>, ActionError> {
    let refuse = |m| ActionError::refusal("path_invalid", m);
    let Some((parent, prefix)) = typed.strip_prefix('/').and_then(|_| typed.rsplit_once('/'))
    else {
        return Err(refuse("the path is absolute"));
    };
    let parent = PathBuf::from(if parent.is_empty() { "/" } else { parent });
    let home = home
        .canonicalize()
        .map_err(|_| refuse("no home directory"))?;
    let Ok(parent) = parent.canonicalize() else {
        return Ok(Vec::new());
    };
    if !parent.starts_with(&home) {
        return Err(refuse("only directories under the home directory"));
    }
    let dotted = prefix.starts_with('.');
    let mut found: Vec<String> = std::fs::read_dir(&parent)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|n| n.starts_with(prefix) && (dotted || !n.starts_with('.')))
        .map(|n| parent.join(n).to_string_lossy().into_owned())
        .collect();
    found.sort();
    found.truncate(CAP);
    Ok(found)
}

pub fn execute(name: &str, input: &Value, _env: &Env<'_>) -> Result<Value, ActionError> {
    if name == SUGGEST {
        return suggest();
    }
    let home = std::env::var_os("HOME")
        .ok_or_else(|| ActionError::refusal("path_invalid", "no home directory"))?;
    let found = dirs(Path::new(&home), text(input, "path").unwrap_or_default())?;
    Ok(object([(
        "dirs",
        Value::List(found.into_iter().map(Value::Str).collect()),
    )]))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn home(tag: &str) -> PathBuf {
        let h = std::env::temp_dir().join(format!("arbitre-dirs-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&h);
        for d in ["work/api", "work/web", "work/.git", "docs"] {
            std::fs::create_dir_all(h.join(d)).expect("dir");
        }
        std::fs::write(h.join("work/file.txt"), "x").expect("file");
        h.canonicalize().expect("canonical")
    }

    /// The listed paths relative to `h`.
    fn names(h: &Path, typed: &str) -> Vec<String> {
        let p = h.to_string_lossy().into_owned();
        dirs(h, typed)
            .expect("listed")
            .iter()
            .map(|d| d.trim_start_matches(&p).to_string())
            .collect()
    }

    #[test]
    fn lists_children_prefix_and_dotdirs_only_when_typed() {
        let h = home("list");
        let t = h.to_string_lossy().into_owned();
        assert_eq!(names(&h, &format!("{t}/work/")), ["/work/api", "/work/web"]);
        assert_eq!(names(&h, &format!("{t}/w")), ["/work"]);
        assert_eq!(names(&h, &format!("{t}/work/a")), ["/work/api"]);
        assert_eq!(names(&h, &format!("{t}/work/.")), ["/work/.git"]);
        assert!(names(&h, &format!("{t}/nothing/")).is_empty());
    }

    #[test]
    fn refuses_relative_outside_and_symlink_escape() {
        let h = home("refuse");
        let t = h.to_string_lossy().into_owned();
        assert_eq!(dirs(&h, "work/").unwrap_err().id(), "path_invalid");
        assert_eq!(dirs(&h, "/").unwrap_err().id(), "path_invalid");
        assert_eq!(
            dirs(&h, &format!("{t}/../")).unwrap_err().id(),
            "path_invalid"
        );
        std::os::unix::fs::symlink("/tmp", h.join("work/out")).expect("symlink");
        assert_eq!(
            dirs(&h, &format!("{t}/work/out/")).unwrap_err().id(),
            "path_invalid"
        );
        assert!(!names(&h, &format!("{t}/work/")).contains(&"/work/out".to_string()));
    }

    #[test]
    fn the_action_is_offered_to_the_interface_only() {
        use arbitre_core::{Author, check_pilot};
        let a = &descriptors()[0];
        assert!(a.pilot_only);
        assert!(check_pilot(a, Author::UiUser).is_ok());
        for who in [Author::CliUser, Author::Assistant, Author::System] {
            assert_eq!(check_pilot(a, who).unwrap_err().id(), "pilot_only");
        }
    }

    fn tree(tag: &str) -> PathBuf {
        let h = std::env::temp_dir().join(format!("arbitre-repos-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&h);
        for d in [
            "a/.git",
            "w/b/.git",
            "w/x/y/c/.git",
            "w/x/y/z/d/.git",
            "w/.hid/e/.git",
            "w/node_modules/f/.git",
            "w/wt",
            "Library/g/.git",
        ] {
            std::fs::create_dir_all(h.join(d)).expect("dir");
        }
        std::fs::write(h.join("w/wt/.git"), "gitdir: x").expect("file");
        h
    }

    #[test]
    fn finds_repos_not_worktrees_hidden_skipped_or_too_deep() {
        let h = tree("scan");
        let t = h.to_string_lossy().into_owned();
        let roots = [(h.clone(), 2), (h.join("w"), 3)];
        let got = repos(&roots, Duration::from_secs(5));
        let rel: Vec<_> = got.iter().map(|p| p.trim_start_matches(&t)).collect();
        assert_eq!(rel, ["/a", "/w/b", "/w/x/y/c"]);
    }

    #[test]
    fn the_scan_stops_at_its_budget() {
        let h = tree("budget");
        assert!(repos(&[(h.clone(), 1), (h.join("w"), 3)], Duration::ZERO).is_empty());
    }

    #[test]
    fn suggest_is_offered_to_the_interface_only() {
        use arbitre_core::{Author, check_pilot};
        let a = &descriptors()[1];
        assert_eq!(a.name, SUGGEST);
        assert!(a.pilot_only);
        assert!(check_pilot(a, Author::UiUser).is_ok());
        assert_eq!(
            check_pilot(a, Author::Assistant).unwrap_err().id(),
            "pilot_only"
        );
    }

    #[test]
    fn caps_the_list() {
        let h = home("cap");
        for i in 0..40 {
            std::fs::create_dir_all(h.join(format!("many/d{i:02}"))).expect("dir");
        }
        let n = dirs(&h, &format!("{}/many/", h.to_string_lossy())).expect("listed");
        assert_eq!((n.len(), n[0].ends_with("d00")), (30, true));
    }
}
