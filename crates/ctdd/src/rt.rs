//! Runtime of tagged tests: `when` counts activations, `examples` hands out the `.spec` boundaries (lang 7.2, L-24).
use std::path::Path;

/// Whether the guard of the example holds (`in`) or not (`out`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    In,
    Out,
}

/// One `\example` of a rule; `get` records that the test read it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Example {
    pub index: usize,
    pub kind: Side,
    /// `("discount", "51%")`
    pub values: Vec<(String, String)>,
    #[allow(dead_code)]
    id: String,
}

impl Example {
    /// Value of `path`; records an `example` line (`example<TAB>id<TAB>index`).
    pub fn get(&self, _path: &str) -> &str {
        todo!("ST-133 T-1")
    }
}

/// Where the hit lines go (`hits.tsv` in `dir`); the first call wins, else `LAW_HITS_DIR`, else nothing is written.
pub fn record_to(_dir: &Path) {
    todo!("ST-133 T-1")
}

/// Where the `*.spec` files are read (else `LAW_SPEC_DIR`, else `laws`); the first call wins.
pub fn laws_from(_dir: &Path) {
    todo!("ST-133 T-1")
}

/// Returns `guard`; records a `call` line and, when it holds, a `hit` line.
pub fn when(_id: &str, guard: bool) -> bool {
    !guard
}

/// The `\example` lines of rule `id`, in `.spec` order; empty when the id is unknown.
pub fn examples(_id: &str) -> Vec<Example> {
    todo!("ST-133 T-1")
}
