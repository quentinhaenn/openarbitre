//! `anvil status-line [--store PATH]`: the status line command of a launched session (ST-43,
//! RG-ST43-1.5). Reads the tool's JSON on stdin, hands it to `agents.usage.ingest`, prints one
//! empty line and always exits 0: a failing status line must not disturb the session.

use std::io::Read;

use anvil_core::{Author, Value};

use crate::{call, modules, store};

/// Longest stdin read, bytes (`anvil_agents::limit::MAX_REPORT_BYTES`).
const MAX_STDIN: u64 = anvil_agents::limit::MAX_REPORT_BYTES as u64;

/// `'…'` with each `'` as `'\''`: one shell word.
fn shell_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', r"'\''"))
}

/// The `statusLine.command` of a session's settings.
pub(crate) fn command(exe: &str, store: &str) -> String {
    format!(
        "{} status-line --store {}",
        shell_quote(exe),
        shell_quote(store)
    )
}

fn ingest(store_flag: Option<&str>, report: String) -> Result<(), String> {
    let path = store::location(
        store_flag.map(std::ffi::OsStr::new),
        |k| std::env::var_os(k),
        std::env::consts::OS,
        false,
    )
    .map_err(|e| e.message().to_string())?;
    let store = store::open(&path).map_err(|e| e.message().to_string())?;
    let modules = modules::all();
    let catalog = modules::catalog(&modules, |_| true).map_err(|e| e.message)?;
    let action = catalog
        .actions()
        .iter()
        .find(|a| a.name == "agents.usage.ingest")
        .ok_or("agents.usage.ingest missing")?;
    let input = Value::Object([("report".to_string(), Value::Str(report))].into());
    call::call(action, input, Author::CliUser, &modules, &store)
        .map(drop)
        .map_err(|e| e.message().to_string())
}

/// Runs on `args` (what follows `status-line`); the exit code, always 0.
pub fn run(args: &[&str]) -> u8 {
    let store = match args {
        ["--store", p] if !p.is_empty() => Some(*p),
        _ => None,
    };
    let mut report = String::new();
    let read = std::io::stdin()
        .take(MAX_STDIN + 1)
        .read_to_string(&mut report);
    let done = read
        .map_err(|e| format!("cannot read stdin: {e}"))
        .and_then(|_| ingest(store, report));
    if let Err(why) = done {
        eprintln!("status-line: {why}");
    }
    println!();
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What a shell makes of `command`: one argument per line.
    fn words(cmd: &str) -> Vec<String> {
        let script = format!("printf '%s\\n' {cmd}");
        let out = std::process::Command::new("sh")
            .args(["-c", &script])
            .output()
            .unwrap();
        String::from_utf8(out.stdout)
            .unwrap()
            .lines()
            .map(String::from)
            .collect()
    }

    #[test]
    fn the_command_parses_back_to_the_exe_and_the_store_row_19() {
        let (exe, store) = ("/a b/it's/anvil", "/data $HOME/\"s\".db");
        assert_eq!(
            words(&command(exe, store)),
            [exe, "status-line", "--store", store]
        );
        assert_eq!(
            words(&command("/x", "/y")),
            ["/x", "status-line", "--store", "/y"]
        );
    }
}
