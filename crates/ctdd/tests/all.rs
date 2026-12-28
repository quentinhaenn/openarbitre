//! One program for the test files that share a process safely: docs/decisions/test-programs.md.

#![allow(clippy::duplicate_mod)]

#[path = "../../core/tests/support/grouped_tests.rs"]
mod grouped_tests;

#[path = "canon.rs"]
mod canon;
#[path = "check.rs"]
mod check;
#[path = "contract.rs"]
mod contract;
#[path = "diag.rs"]
mod diag;
#[path = "facts.rs"]
mod facts;
#[path = "lex.rs"]
mod lex;
#[path = "lock.rs"]
mod lock;
#[path = "model.rs"]
mod model;
#[path = "parse.rs"]
mod parse;
#[path = "resolve.rs"]
mod resolve;
#[path = "revision.rs"]
mod revision;
#[path = "sort.rs"]
mod sort;
#[path = "spans.rs"]
mod spans;
#[path = "spec.rs"]
mod spec;
#[path = "trace.rs"]
mod trace;
#[path = "verdict.rs"]
mod verdict;
