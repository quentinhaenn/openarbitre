//! One program for the test files that share a process safely: docs/decisions/test-programs.md.

#![allow(clippy::duplicate_mod)]

#[path = "../../core/tests/support/grouped_tests.rs"]
mod grouped_tests;

#[cfg(feature = "sim")]
#[path = "agenda.rs"]
mod agenda;
#[cfg(feature = "sim")]
#[path = "arbitrate.rs"]
mod arbitrate;
#[cfg(feature = "sim")]
#[path = "blocks.rs"]
mod blocks;
#[cfg(feature = "sim")]
#[path = "calendarsync.rs"]
mod calendarsync;
#[cfg(feature = "sim")]
#[path = "calsnap.rs"]
mod calsnap;
#[path = "current.rs"]
mod current;
#[cfg(feature = "sim")]
#[path = "draw.rs"]
mod draw;
#[path = "durations.rs"]
mod durations;
#[cfg(feature = "sim")]
#[path = "plan.rs"]
mod plan;
#[cfg(feature = "sim")]
#[path = "props.rs"]
mod props;
#[cfg(feature = "sim")]
#[path = "recompute.rs"]
mod recompute;
#[cfg(feature = "sim")]
#[path = "reconcile.rs"]
mod reconcile;
#[path = "score.rs"]
mod score;
#[path = "stack.rs"]
mod stack;
#[cfg(feature = "sim")]
#[path = "week.rs"]
mod week;
