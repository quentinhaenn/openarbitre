//! `.law` front end: lexer, parser, tree, canonical hashes (ST-130). Pure, no I/O.
#![no_std]
extern crate alloc;

pub mod ast;
pub mod canon;
pub mod check;
pub mod diag;
pub mod examples;
pub mod lex;
pub mod model;
pub mod parse;
pub mod resolve;
pub mod sort;
pub mod spec;
pub mod symbols;
pub mod trace;

pub use diag::Diagnostic;
