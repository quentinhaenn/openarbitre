#![no_std]
//! Shared memory rules (ST-41): vocabulary, validation, key ids, paging, record formats and the
//! store operations. No I/O of its own; the foundation wiring supplies git, clock and index.
//! Decisions: `docs/decisions/ST-41-memory.md`.

extern crate alloc;

pub mod answer;
pub mod contradict;
pub mod fresh;
pub mod key;
pub mod kg;
pub mod membership;
pub mod ops;
pub mod page;
pub mod part;
pub mod promote;
pub mod reach;
pub mod reconcile;
pub mod record;
pub mod tbox;
pub mod validate;
pub mod vocab;
