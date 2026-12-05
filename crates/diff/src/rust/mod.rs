//! The Rust reader (RG-ST22-4.x): the only language-aware code.

mod cargo;
mod parse;

use crate::facts::{Extraction, Reader, Snapshot};

pub struct Rust;

impl Reader for Rust {
    fn language(&self) -> &'static str {
        "rust"
    }

    fn separator(&self) -> &'static str {
        "::"
    }

    /// An identifier that is not `crate`, `self`, `super` or `$crate`.
    fn segment_ok(&self, segment: &str) -> bool {
        let mut c = segment.chars();
        c.next().is_some_and(|f| f == '_' || f.is_alphabetic())
            && c.all(|c| c == '_' || c.is_alphanumeric())
            && !["crate", "self", "super"].contains(&segment)
    }

    fn example(&self) -> &'static str {
        "crate::module"
    }

    fn handles(&self, path: &str) -> bool {
        let _ = path;
        todo!("T-5: Rust::handles")
    }

    fn read(&self, snapshot: &Snapshot) -> Extraction {
        let _ = snapshot;
        todo!("T-5, T-6, T-7: Rust::read, RG-ST22-4.1 to 4.3")
    }
}
