//! `.law` front end: lexer, parser, tree, canonical hashes (ST-130). Pure, no I/O.
#![no_std]
extern crate alloc;

pub mod ast;
pub mod canon;
pub mod check;
pub mod diag;
pub mod lex;
pub mod model;
pub mod parse;
pub mod sort;

pub use diag::Diagnostic;
