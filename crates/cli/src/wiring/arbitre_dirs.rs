//! Foundation `arbitre.dirs.list` (ST-80): subdirectories of a typed absolute path under `$HOME`,
//! for the repository picker of the interface. Read-only; symlinks and dotdirs are left out.

use std::path::{Path, PathBuf};

use arbitre_core::{ActionDescriptor, ActionError, Value};

use super::memory::pilot;
use super::{Env, action, list, object, prop, string, text};

pub const NAME: &str = "arbitre.dirs.list";
const CAP: usize = 30;

pub fn descriptors() -> Vec<ActionDescriptor> {
    // Interface only (path picker); `pilot` implies `mutating`, it writes nothing.
    vec![pilot(action(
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
    ))]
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

pub fn execute(input: &Value, _env: &Env<'_>) -> Result<Value, ActionError> {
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
