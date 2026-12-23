//! Runtime of tagged tests: `when` counts activations, `examples` hands out the `.spec` boundaries (lang 7.2, L-24).
use crate::spec::parse;
use std::fs::File;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// Whether the guard of the example holds (`in`), not (`out`), or is probed at a deadline (`probe`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    In,
    Out,
    Probe,
}

/// One `\example` of a rule; `get` records that the test read it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Example {
    pub index: usize,
    pub kind: Side,
    /// `("discount", "51%")`
    pub values: Vec<(String, String)>,
    id: String,
}

impl Example {
    /// Value of `path` (empty when absent); records an `example` line (`example<TAB>id<TAB>index`).
    pub fn get(&self, path: &str) -> &str {
        write_line(&format!("example\t{}\t{}", self.id, self.index));
        self.values
            .iter()
            .find(|(k, _)| k == path)
            .map_or("", |(_, v)| v.as_str())
    }
}

static HITS: OnceLock<Option<PathBuf>> = OnceLock::new();
static LAWS: OnceLock<PathBuf> = OnceLock::new();

/// Where the hit lines go (`hits.tsv` in `dir`); the first call wins, else `LAW_HITS_DIR`, else nothing is written.
pub fn record_to(dir: &Path) {
    let _ = HITS.set(Some(dir.to_path_buf()));
}

/// Where the `*.spec` files are read (else `LAW_SPEC_DIR`, else every `laws` above `CARGO_MANIFEST_DIR`); the first call wins.
pub fn laws_from(dir: &Path) {
    let _ = LAWS.set(dir.to_path_buf());
}

/// `hits.tsv`, kept once it could be opened.
static FILE: OnceLock<File> = OnceLock::new();

fn open_hits() -> Option<File> {
    let dir = HITS.get_or_init(|| std::env::var_os("LAW_HITS_DIR").map(PathBuf::from));
    let mut how = File::options();
    how.create(true).append(true);
    how.open(dir.as_ref()?.join("hits.tsv")).ok()
}

/// Appends one line; a write failure never fails a test.
// One unbuffered write per line: several test programs append to the same file, and a buffer would cut lines or lose the last ones.
fn write_line(line: &str) {
    if FILE.get().is_none()
        && let Some(f) = open_hits()
    {
        let _ = FILE.set(f);
    }
    if let Some(mut f) = FILE.get() {
        let _ = f.write_all(format!("{line}\n").as_bytes());
    }
}

/// The identity of one input given to production code (RG-209-1): built only by `case`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Case(String);

impl Case {
    /// 16 lowercase hex characters.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Key of `input`: first 16 hex characters of `sha256(format!("{input:?}"))`.
// ponytail: a test can forge keys and an unstable `Debug` gives unstable keys; review checks the key is the production input (OPEN-209-9). Hits of a test that carries no tag of the rule count too.
pub fn case<T: std::fmt::Debug + ?Sized>(input: &T) -> Case {
    Case(crate::canon::sha_hex(format!("{input:?}").as_bytes())[..16].to_string())
}

/// Returns `guard`; records a `call` line and, when it holds, a `hit` line with the case key.
///
/// A free string is not a case:
///
/// ```compile_fail
/// anvil_ctdd::rt::when("REF-01", "c1", true);
/// ```
pub fn when(id: &str, case: Case, guard: bool) -> bool {
    write_line(&format!("call\t{id}"));
    if guard {
        write_line(&format!("hit\t{id}\t{}", case.as_str()));
    }
    guard
}

fn spec_dirs() -> Vec<PathBuf> {
    if let Some(d) = LAWS.get() {
        return vec![d.clone()];
    }
    if let Some(d) = std::env::var_os("LAW_SPEC_DIR") {
        return vec![PathBuf::from(d)];
    }
    let start = std::env::var_os("CARGO_MANIFEST_DIR")
        .map(PathBuf::from)
        .or_else(|| std::env::current_dir().ok())
        .unwrap_or_default();
    start.ancestors().map(|a| a.join("laws")).collect()
}

/// The `\example` lines of rule `id`, in `.spec` order; empty when the id is unknown.
pub fn examples(id: &str) -> Vec<Example> {
    for dir in spec_dirs() {
        let Ok(rd) = std::fs::read_dir(&dir) else {
            continue;
        };
        let mut files: Vec<PathBuf> = rd
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|x| x == "spec"))
            .collect();
        files.sort();
        for f in files {
            let Some(spec) = std::fs::read_to_string(&f)
                .ok()
                .and_then(|t| parse(&t).ok())
            else {
                continue;
            };
            if let Some(rule) = spec.rules.iter().find(|r| r.id == id) {
                return rule
                    .examples
                    .iter()
                    .enumerate()
                    .map(|(index, line)| example(id, index, line))
                    .collect();
            }
        }
    }
    Vec::new()
}

/// `out discount = 50%`
fn example(id: &str, index: usize, line: &str) -> Example {
    let (kind, rest) = line.split_once(' ').unwrap_or((line, ""));
    let (path, value) = rest.split_once(" = ").unwrap_or((rest, ""));
    Example {
        index,
        kind: match kind {
            "in" => Side::In,
            "out" => Side::Out,
            _ => Side::Probe,
        },
        values: vec![(path.to_string(), value.to_string())],
        id: id.to_string(),
    }
}
