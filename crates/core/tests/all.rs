//! One program for the test files that share a process safely: docs/decisions/test-programs.md.

#![allow(clippy::duplicate_mod)]

#[path = "../../../scripts/lib/grouped_tests.rs"]
mod grouped_tests;

mod support;

#[path = "catalog.rs"]
mod catalog;
#[cfg(feature = "sim")]
#[path = "convergence.rs"]
mod convergence;
#[path = "graph.rs"]
mod graph;
#[cfg(feature = "sim")]
#[path = "hlc.rs"]
mod hlc;
#[path = "item.rs"]
mod item;
#[cfg(feature = "sim")]
#[path = "item_apply.rs"]
mod item_apply;
#[path = "line_map.rs"]
mod line_map;
#[path = "merge.rs"]
mod merge;
#[cfg(feature = "sim")]
#[path = "module.rs"]
mod module;
#[cfg(feature = "sim")]
#[path = "ports.rs"]
mod ports;
#[path = "presence_sign_count.rs"]
mod presence_sign_count;
#[cfg(feature = "sim")]
#[path = "signal.rs"]
mod signal;
#[cfg(feature = "sim")]
#[path = "source.rs"]
mod source;
#[cfg(feature = "sim")]
#[path = "store.rs"]
mod store;
#[cfg(feature = "sim")]
#[path = "timezone.rs"]
mod timezone;
#[path = "value.rs"]
mod value;
#[path = "write.rs"]
mod write;
