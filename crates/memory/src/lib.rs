#![no_std]
//! Shared memory rules (ST-41): vocabulary, validation, key ids, paging, record formats and the
//! store operations. No I/O of its own; the foundation wiring supplies git, clock and index.
//! Decisions: `docs/decisions/ST-41-memory.md`.

extern crate alloc;

pub mod key;
pub mod ops;
pub mod page;
pub mod record;
pub mod validate;
pub mod vocab;
