//! `.law` front end: lexer, parser, tree, canonical hashes (ST-130), verdicts (ST-133). Pure, no I/O; `rt` (feature, std) writes the hit lines.
#![cfg_attr(not(feature = "rt"), no_std)]
extern crate alloc;

pub mod ast;
pub mod canon;
pub mod check;
pub mod contract;
pub mod diag;
pub mod examples;
pub mod facts;
pub mod lex;
pub mod lock;
pub mod model;
pub mod parse;
pub mod resolve;
pub mod revision;
#[cfg(feature = "rt")]
pub mod rt;
pub mod run;
pub mod sort;
pub mod spec;
pub mod symbols;
pub mod trace;
pub mod verdict;

pub use diag::Diagnostic;
