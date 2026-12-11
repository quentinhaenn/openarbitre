//! Formatter of the code pack a `codeur` gets with its launch (ST-139 RG-139-1, -2, -4); pure.

/// Cap in characters of a block by title; `Sealed tests` 5000, `Spec rules` 2000, `Code` 4000, `Memory` 1000.
// ponytail: caps sum to 12000, so no total cap; a raised cap needs the cut order memory, spec, code, tests.
pub const CAPS: [(&str, usize); 4] = [
    ("Sealed tests", 5000),
    ("Spec rules", 2000),
    ("Code", 4000),
    ("Memory", 1000),
];

/// Blocks in order as `(title, body)`, and the sources that failed (`tests`, `spec`, `code`, `memory`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Pack {
    pub blocks: Vec<(&'static str, String)>,
    pub unavailable: Vec<&'static str>,
}

/// The pack as prompt text; `""` for an empty pack.
pub fn render(_pack: &Pack) -> String {
    todo!("ST-139 T-1")
}

#[cfg(test)]
#[path = "pack_tests.rs"]
mod tests;
