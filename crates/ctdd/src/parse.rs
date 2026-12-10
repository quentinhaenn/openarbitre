use crate::{ast::Law, diag::Diagnostic};
use alloc::vec::Vec;

/// The rules that parsed and every diagnostic, sorted by `(line, col)`; an error skips to the next primitive.
pub fn parse(_src: &str) -> (Law, Vec<Diagnostic>) {
    todo!()
}
