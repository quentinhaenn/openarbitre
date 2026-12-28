//! Mounted by the `tests/all.rs` of a crate: every test file has exactly one program (docs/decisions/test-programs.md).

use std::fs::{read_dir, read_to_string};
use std::path::Path;

/// Safe only in a program of its own: starting this program again by test name, changing the process.
const ALONE: [&str; 8] = [
    "current_exe(",
    "set_var(",
    "remove_var(",
    "set_current_dir(",
    "set_hook(",
    "record_to(",
    "laws_from(",
    "full_vfs",
];

#[test]
fn every_test_file_has_exactly_one_program() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let all = read_to_string(dir.join("tests/all.rs")).unwrap();
    let manifest = read_to_string(dir.join("Cargo.toml")).unwrap();
    let mut faults = Vec::new();
    for entry in read_dir(dir.join("tests")).unwrap() {
        let name = entry.unwrap().file_name().into_string().unwrap();
        if dir.join("tests").join(&name).join("main.rs").exists() {
            faults.push(format!(
                "{name}/main.rs is in no program: use tests/{name}.rs"
            ));
        }
        let Some(stem) = name.strip_suffix(".rs").filter(|s| *s != "all") else {
            continue;
        };
        let text = read_to_string(dir.join("tests").join(&name)).unwrap();
        let grouped = all.contains(&format!("#[path = \"{name}\"]\nmod {stem};"));
        let own = manifest.contains(&format!("[[test]]\nname = \"{stem}\"\n"));
        match (grouped, own) {
            (false, false) => faults.push(format!(
                "{name} is in no program: add it to tests/all.rs, or as [[test]] in Cargo.toml"
            )),
            (true, true) => faults.push(format!("{name} is in two programs")),
            // The seal of a red test runs `cargo test --test <file>` (`run_sealed`, agents_chantier.rs).
            (true, false)
                if ALONE.iter().any(|w| text.contains(w))
                    || text.lines().any(|l| l.trim_start().starts_with("// CTDD:")) =>
            {
                faults.push(format!("{name} needs a program of its own"));
            }
            _ => {}
        }
        if ["main", "lib"].contains(&stem) {
            faults.push(format!("{name} hides the recorded proptest seeds"));
        }
    }
    assert_eq!(faults, Vec::<String>::new());
}
