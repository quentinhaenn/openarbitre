//! The pure rules of the sealed run (ST-255): the outcome of a run read from cargo's output,
//! the program that runs a test file, the arguments of the command. Plain data only: this
//! module knows neither cargo's JSON, nor a process, nor a file.

use alloc::string::String;
use alloc::vec::Vec;

use crate::lock::Ran;

/// A cargo target as plain data, its paths already resolved by the wiring (RG-255-3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    pub name: String,
    pub kinds: Vec<String>,
    pub src_path: String,
}

/// The program that runs a test file (RG-252-7, RG-255-3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Program {
    Lib,
    Bins,
    Test(String),
}

/// The outcome of a sealed run, read from the lines of the tests whose path ends with the
/// sealed symbol (RG-252-7, RG-255-2): `None` when no test ran. A same-named neighbour does
/// not decide; one failure among the matching lines is `Failed`, `ignored` is not run.
pub fn outcome_of(stdout: &str, ok: bool, name: &str) -> Option<Ran> {
    let mut ran = false;
    let mut ignored = false;
    for line in stdout.lines() {
        let Some(rest) = line.strip_prefix("test ") else {
            continue;
        };
        let Some((path, result)) = rest.split_once(" ... ") else {
            continue;
        };
        // a `should panic` test prints `test a::t - should panic ... ok`
        let path = path.split(" - ").next().unwrap_or(path);
        // the line names the sealed test: its path is `name` or ends with `::name`
        if path != name && !path.ends_with(&alloc::format!("::{name}")) {
            continue;
        }
        match result.trim() {
            "ok" => ran = true,
            "ignored" => ignored = true,
            _ => return Some(Ran::Failed),
        }
    }
    // RG-252-7: an ignored sealed test did not run; no same-named neighbour answers for it
    if ignored {
        return None;
    }
    if ran {
        return Some(Ran::Passed);
    }
    // a compile error prevents any test line; a run that started without the sealed test's
    // line leaves it unrun
    if !ok && !stdout.contains("running ") {
        return Some(Ran::NotCompiled);
    }
    None
}

/// The program that runs `file` of the package, over plain data (RG-255-3): the first target
/// whose resolved `src_path` is the resolved file decides — kind `test` answers `Test(name)`,
/// else `lib` answers `Lib`, else `Bins`. When no target holds the file: a relative path
/// starting with `tests/` or containing `/tests/` answers `Test("all")`; otherwise a lib
/// target existing answers `Lib`; otherwise `Bins`.
pub fn program_of(targets: &[Target], file: &str, resolved: &str) -> Program {
    if let Some(t) = targets.iter().find(|t| t.src_path == resolved) {
        if t.kinds.iter().any(|k| k == "test") {
            return Program::Test(t.name.clone());
        }
        return if t.kinds.iter().any(|k| k == "lib") {
            Program::Lib
        } else {
            Program::Bins
        };
    }
    // the file is a module of another target, or the metadata cannot be read
    if file.starts_with("tests/") || file.contains("/tests/") {
        return Program::Test("all".into());
    }
    if targets.iter().any(|t| t.kinds.iter().any(|k| k == "lib")) {
        Program::Lib
    } else {
        Program::Bins
    }
}

/// The arguments after `cargo` that run the sealed test `name` (RG-252-7, RG-255-4):
/// `test --all-features --target-dir target --manifest-path <manifest> <selector> -- <name>`,
/// the selector being `--lib`, `--bins` or `--test <target name>`.
pub fn sealed_args(manifest: &str, program: &Program, name: &str) -> Vec<String> {
    // Without `-q` the sealed test's own line is in the output (RG-252-7).
    let mut args: Vec<String> = [
        "test",
        "--all-features",
        "--target-dir",
        "target",
        "--manifest-path",
    ]
    .into_iter()
    .map(String::from)
    .collect();
    args.push(manifest.into());
    match program {
        Program::Lib => args.push("--lib".into()),
        Program::Bins => args.push("--bins".into()),
        Program::Test(t) => {
            args.push("--test".into());
            args.push(t.clone());
        }
    }
    args.push("--".into());
    args.push(name.into());
    args
}
