//! Core of arbitre: stamps, hybrid clock, writes, merge, action catalogue.
//! Design: `.ctdd/stories/ST-01/03_archi.md` and amendments A-1 to A-11 in `04_plan.md` (French history).
//! `no_std` + `alloc`: the compiler forbids system time and I/O (A-6).

#![no_std]
// `vec!` for cargo-mutants "empty function" mutants (07_review R-1).
#[allow(unused_imports)]
#[macro_use]
extern crate alloc;

mod ai;
mod catalog;
mod clock;
mod error;
mod graph;
mod hlc;
mod item;
mod merge;
mod module;
mod ports;
mod presence;
mod record_index;
mod signal;
#[cfg(feature = "sim")]
mod sim_ports;
#[cfg(feature = "sim")]
mod sim_store;
mod source;
mod store;
mod text_index;
mod value;
mod write;

pub use ai::*;
pub use catalog::*;
pub use clock::*;
pub use error::*;
pub use graph::*;
pub use hlc::*;
pub use item::*;
pub use merge::*;
pub use module::*;
pub use ports::*;
pub use presence::*;
pub use record_index::*;
pub use signal::*;
#[cfg(feature = "sim")]
pub use sim_ports::*;
#[cfg(feature = "sim")]
pub use sim_store::*;
pub use source::*;
pub use store::*;
pub use text_index::*;
pub use value::*;
pub use write::*;

// probe: judge must go red (ST-22 PROP-ST22-3); never merged
#[allow(unused_imports)]
use std::time::SystemTime as _ProbeJudge;
