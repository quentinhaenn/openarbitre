//! The pre-push hook that stores the decision summary, and its install (ST-64 RG-ST64-10).

use std::fs;
use std::path::{Path, PathBuf};

/// Line 2 of the script: the hook is ours iff the file holds it.
pub const MARKER: &str = "# anvil-diff-summarize v1";

/// Always exits 0 (INV-ST64-3); stdin of `anvil` is closed so it cannot eat the ref lines.
pub const HOOK: &str = r#"#!/bin/sh
# anvil-diff-summarize v1
while read -r lref lsha rref rsha; do
  case "$lsha" in *[!0]*) ;; *) continue ;; esac
  case "$lref" in refs/heads/*) ;; *) continue ;; esac
  if command -v anvil >/dev/null 2>&1; then
    anvil diff summarize --head "$lsha" >/dev/null </dev/null ||
      echo "anvil: decision summary failed for $(printf %.7s "$lsha") (the push goes on)" >&2
  else
    echo "anvil: not found, decision summary skipped" >&2
  fi
done
exit 0
"#;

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

/// The script, pinned to `binary` (ST-187).
pub fn script(binary: &Path) -> String {
    todo!("ST-187 T-1: {}", binary.display())
}

/// Writes `<dir>/pre-push` (mode 0755) unless a foreign file is there.
pub fn install(dir: &Path) -> Result<Installed, HookError> {
    let io = |e: std::io::Error| HookError::Io(e.to_string());
    let path = dir.join("pre-push");
    match fs::read(&path) {
        Ok(old) if old == HOOK.as_bytes() => {
            return Ok(Installed {
                path,
                state: State::Unchanged,
            });
        }
        Ok(old) if !String::from_utf8_lossy(&old).contains(MARKER) => {
            return Err(HookError::Foreign(path));
        }
        Ok(_) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(io(e)),
    }
    fs::create_dir_all(dir).map_err(io)?;
    fs::write(&path, HOOK).map_err(io)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).map_err(io)?;
    }
    Ok(Installed {
        path,
        state: State::Installed,
    })
}
