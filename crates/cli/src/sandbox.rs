//! `anvil sandbox init` and the marker check (ST-167, `.ctdd/stories/ST-167`).

use std::io::Write;
use std::path::{Path, PathBuf};

const USAGE: &str = "usage: anvil sandbox init --store DIR [--copy-from STORE_FILE]";
const MARKER: &str = "sandbox";
const CONTENT: &str = "anvil-sandbox v1\n";

/// Runs on `args` (what follows `sandbox`); the exit code.
pub fn run(args: &[&str]) -> u8 {
    match go(args) {
        Ok(()) => 0,
        Err((code, msg)) => {
            eprintln!("error: {msg}");
            let _ = std::io::stderr().flush();
            code
        }
    }
}

type Failed = (u8, String);

fn go(args: &[&str]) -> Result<(), Failed> {
    let usage = || (2, USAGE.to_string());
    let ["init", rest @ ..] = args else {
        return Err(usage());
    };
    let (mut dir, mut from) = (None, None);
    let mut it = rest.iter();
    while let Some(a) = it.next() {
        match *a {
            "--store" => dir = Some(PathBuf::from(it.next().ok_or_else(usage)?)),
            "--copy-from" => from = Some(PathBuf::from(it.next().ok_or_else(usage)?)),
            _ => return Err(usage()),
        }
    }
    init(&dir.ok_or_else(usage)?, from.as_deref())
}

fn init(dir: &Path, from: Option<&Path>) -> Result<(), Failed> {
    let io = |e: std::io::Error| (1, format!("{e}"));
    if dir.exists() && (!dir.is_dir() || std::fs::read_dir(dir).map_err(io)?.next().is_some()) {
        return Err((
            1,
            format!("store_not_empty: {} is not empty", dir.display()),
        ));
    }
    std::fs::create_dir_all(dir).map_err(io)?;
    let db = dir.join("anvil.db");
    match from {
        Some(src) => {
            std::fs::copy(src, &db).map_err(io)?;
            let mut wal = src.as_os_str().to_owned();
            wal.push("-wal");
            if Path::new(&wal).is_file() {
                let mut to = db.as_os_str().to_owned();
                to.push("-wal");
                std::fs::copy(&wal, to).map_err(io)?;
            }
        }
        None => {
            crate::store::open(&db).map_err(|e| (1, e.message().to_string()))?;
        }
    }
    std::fs::write(dir.join(MARKER), CONTENT).map_err(io)
}

/// True when the canonical store file has a regular `sandbox` marker beside it with the exact content.
pub fn is_sandbox(store_file: &Path) -> bool {
    // ponytail: a marker forged before the server starts is the ceiling (a local writer can edit the db too).
    check(store_file).unwrap_or(false)
}

fn check(store_file: &Path) -> std::io::Result<bool> {
    let file = store_file.canonicalize()?;
    let marker = file.with_file_name(MARKER);
    let regular = |p: &Path| std::fs::symlink_metadata(p).map(|m| m.file_type().is_file());
    // the platform's default store is never a sandbox (`.ctdd/stories/ST-243/step-0.md` R-6)
    let default = crate::store::default_location().and_then(|d| d.canonicalize().ok());
    if default.as_ref() == Some(&file) || !regular(&file)? || !regular(&marker)? {
        return Ok(false);
    }
    Ok(std::fs::read_to_string(marker)?.trim() == "anvil-sandbox v1")
}
