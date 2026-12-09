//! ST-109: outside `dispatch.rs`, production code neither conforms nor checks a principal itself.

use std::path::Path;

fn sources(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() {
            sources(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            let n = p.file_name().unwrap().to_string_lossy().into_owned();
            if !(n.ends_with("_tests.rs") || n.starts_with("tests_") || n == "dispatch.rs") {
                out.push(p);
            }
        }
    }
}

/// The file's production part: up to its first `#[cfg(test)]` / `#[cfg(all(test` module.
fn production(text: &str) -> &str {
    let cut = ["#[cfg(test)]", "#[cfg(all(test"]
        .iter()
        .filter_map(|m| text.find(m))
        .min();
    &text[..cut.unwrap_or(text.len())]
}

#[test]
fn conformance_and_principal_checks_live_in_dispatch_rs() {
    let mut files = Vec::new();
    sources(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
        &mut files,
    );
    let mut found = Vec::new();
    for f in files {
        let text = std::fs::read_to_string(&f).unwrap();
        let name = f.file_name().unwrap().to_string_lossy().into_owned();
        for (i, line) in production(&text).lines().enumerate() {
            let code = line.split("//").next().unwrap();
            let conforms = code.contains("conforms(") && name != "call.rs"; // call.rs: the output check
            if conforms || code.contains("check_principal") || code.contains("check_pilot") {
                found.push(format!("{}:{}: {}", f.display(), i + 1, line.trim()));
            }
        }
    }
    assert!(
        found.is_empty(),
        "outside dispatch.rs:\n{}",
        found.join("\n")
    );
}
