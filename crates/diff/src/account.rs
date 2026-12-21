//! `account` and the deterministic profile (ST-206 RG-ST206-40, 41): pure over a comparison.

use std::collections::BTreeMap;

use crate::model::{Attributions, Comparison, Decision, Residuals};
use crate::zones::Zones;

/// What `account` returns.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Account {
    pub attributions: Attributions,
    pub block_states: BTreeMap<String, String>,
    pub residuals: Residuals,
    pub unaddressed: Vec<String>,
}

pub fn account(c: &Comparison, decisions: &[Decision]) -> Account {
    let _ = (c, decisions);
    todo!("T-14")
}

/// One decision per `structural` observation (RG-41); `high` iff a fragment's file is in a `Full` zone of `zones`.
pub fn deterministic(c: &Comparison, zones: &Zones) -> Vec<Decision> {
    let _ = (c, zones);
    todo!("T-14")
}
