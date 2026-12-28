//! One program for the test files that share a process safely: docs/decisions/test-programs.md.

#![allow(clippy::duplicate_mod)]

#[path = "../../core/tests/support/grouped_tests.rs"]
mod grouped_tests;

#[path = "backup.rs"]
mod backup;
#[path = "edge.rs"]
mod edge;
#[path = "kg_text.rs"]
mod kg_text;
#[path = "noop.rs"]
mod noop;
#[path = "prepared.rs"]
mod prepared;
#[path = "settings.rs"]
mod settings;
