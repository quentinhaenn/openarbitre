//! The pre-push hook that stores the decision summary, and its install (ST-64 RG-ST64-10).

use std::fs;
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};

/// Line 2 of the script: the hook is ours iff the file holds it.
pub const MARKER: &str = "# anvil-diff-summarize v1";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum State {
    Installed,
    Unchanged,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Installed {
    pub path: PathBuf,
    pub state: State,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HookError {
    /// A `pre-push` without our marker exists; it is left untouched.
    Foreign(PathBuf),
    Io(String),
}

/// The hook running `binary` by absolute path (ST-187); always exits 0 (INV-ST64-3).
pub fn script(binary: &Path) -> String {
    let bin = format!("'{}'", binary.display().to_string().replace('\'', "'\\''"));
    format!(
        r#"#!/bin/sh
# anvil-diff-summarize v1
while read -r lref lsha rref rsha; do
  case "$lsha" in *[!0]*) ;; *) continue ;; esac
  case "$lref" in refs/heads/*) ;; *) continue ;; esac
  if [ -x {bin} ]; then
    {bin} diff summarize --head "$lsha" >/dev/null </dev/null ||
      echo "anvil: decision summary failed for $(printf %.7s "$lsha") (the push goes on)" >&2
  else
    echo "anvil: not found, decision summary skipped" >&2
  fi
done
exit 0
"#
    )
}

/// The file `install` writes for the hooks directory `dir`, links followed. An error when a link
/// leads nowhere.
pub fn target(dir: &Path) -> io::Result<PathBuf> {
    real(&dir.join("pre-push"))
}

/// `path` without links; the part that does not exist yet is kept as it is.
fn real(path: &Path) -> io::Result<PathBuf> {
    match (path.symlink_metadata(), path.parent(), path.file_name()) {
        (Err(e), Some(dir), Some(name)) if e.kind() == ErrorKind::NotFound => {
            Ok(real(dir)?.join(name))
        }
        _ => path.canonicalize(),
    }
}

/// Writes the `target` file (mode 0755) unless a foreign file is there. The file is replaced, never
/// written through: a link put there since `target` was read is not followed.
pub fn install(target: &Path, binary: &Path) -> Result<Installed, HookError> {
    let text = script(binary);
    let io = |e: io::Error| HookError::Io(e.to_string());
    let done = |state| Installed {
        path: target.into(),
        state,
    };
    match fs::read(target) {
        Ok(old) if old == text.as_bytes() => return Ok(done(State::Unchanged)),
        Ok(old) if !String::from_utf8_lossy(&old).contains(MARKER) => {
            return Err(HookError::Foreign(target.into()));
        }
        Ok(_) => {}
        Err(e) if e.kind() == ErrorKind::NotFound => {}
        Err(e) => return Err(io(e)),
    }
    if let Some(dir) = target.parent() {
        fs::create_dir_all(dir).map_err(io)?;
    }
    let new = target.with_extension(format!("{}.new", std::process::id()));
    let mut file = fs::File::create_new(&new).map_err(io)?;
    let mut replace = || {
        if new.canonicalize()? != new {
            return Err(io::Error::other("the hooks directory changed meanwhile"));
        }
        file.write_all(text.as_bytes())?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            file.set_permissions(fs::Permissions::from_mode(0o755))?;
        }
        fs::rename(&new, target)
    };
    replace().map_err(|e| {
        let _ = fs::remove_file(&new);
        io(e)
    })?;
    Ok(done(State::Installed))
}
