//! Assembler of the code pack from plain inputs, and its real sources (ST-139 T-2, T-3).
#![allow(dead_code)]

use arbitre_agents::pack::Pack;
use arbitre_ctdd::lock::Lock;

/// Memory lines for a list of files, or the source's error.
pub(super) type Notes<'a> = &'a dyn Fn(&[String]) -> Result<Vec<String>, String>;

/// What the assembler reads; every read is injected (`read`: blob at the launch base).
pub(super) struct Inputs<'a> {
    pub sheet: &'a str,
    pub num: &'a str,
    pub lock: Option<&'a Lock>,
    pub specs: &'a [String],
    pub read: &'a dyn Fn(&str) -> Option<String>,
    /// Files the skeleton added (whole text in `Code`).
    pub created: &'a [String],
    /// Memory lines `node (reason, freshness): statement` for the sorted, deduplicated files.
    pub notes: Notes<'a>,
}

pub(super) fn assemble(_i: &Inputs) -> Pack {
    todo!("ST-139 T-2")
}

#[cfg(test)]
#[path = "agents_pack_tests.rs"]
mod tests;
