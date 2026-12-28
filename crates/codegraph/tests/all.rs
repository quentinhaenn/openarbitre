//! One program for the test files that share a process safely: docs/decisions/test-programs.md.

#![allow(clippy::duplicate_mod)]

#[path = "../../core/tests/support/grouped_tests.rs"]
mod grouped_tests;

#[path = "cache.rs"]
mod cache;
#[path = "cache_st119.rs"]
mod cache_st119;
#[path = "facts_st119.rs"]
mod facts_st119;
#[path = "impact.rs"]
mod impact;
#[path = "locate.rs"]
mod locate;
#[path = "map.rs"]
mod map;
#[path = "project.rs"]
mod project;
#[path = "rust_edges.rs"]
mod rust_edges;
#[path = "rust_items.rs"]
mod rust_items;
#[path = "rust_methods.rs"]
mod rust_methods;
#[path = "rust_symbols.rs"]
mod rust_symbols;
#[path = "slice.rs"]
mod slice;
#[path = "tree.rs"]
mod tree;
#[path = "ts_dispatch.rs"]
mod ts_dispatch;
#[path = "ts_edges.rs"]
mod ts_edges;
#[path = "ts_project.rs"]
mod ts_project;
#[path = "ts_symbols.rs"]
mod ts_symbols;
#[path = "ts_tree.rs"]
mod ts_tree;
