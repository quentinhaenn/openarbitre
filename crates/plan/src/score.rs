//! Weights, factors, breakdown, proposed order (ST-06 RG-ST06-2).

use alloc::string::String;
use alloc::vec::Vec;

use arbitre_core::{RecordState, Value};

use crate::item::Priority;

/// Factor names, alphabetical (the order of every surface).
pub const FACTORS: [&str; 5] = ["fits", "priority", "short", "unblocks", "urgency"];

/// Whole weights 0..=100 (RG-ST06-2.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Weights {
    pub fits: u32,
    pub priority: u32,
    pub short: u32,
    pub unblocks: u32,
    pub urgency: u32,
}

impl Default for Weights {
    fn default() -> Self {
        unimplemented!("T-3: default weights (Q1 (a))")
    }
}

impl Weights {
    pub fn get(&self, _factor: &str) -> u32 {
        unimplemented!("T-3")
    }

    pub fn set(&mut self, _factor: &str, _v: u32) {
        unimplemented!("T-3")
    }

    /// Weights of the settings record; one `(factor, stored text)` per undecodable field.
    pub fn decode(_st: Option<&RecordState>) -> (Self, Vec<(&'static str, String)>) {
        unimplemented!("T-3: decode")
    }
}

/// What a score needs about one item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Inputs {
    pub priority: Priority,
    pub urgent: bool,
    pub duration: u32,
    pub unblocks: usize,
    /// Available minutes of the day; `None` = capacity unknown.
    pub capacity: Option<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Factor {
    /// Thousandths; `None` = capacity unknown.
    pub value: Option<u32>,
    pub weight: u32,
    pub contribution: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Breakdown {
    /// In `FACTORS` order.
    pub factors: [Factor; 5],
    pub score: u32,
    pub score_max: u32,
}

/// The score of one item (RG-ST06-2.1). T-3, INV-ST06-4, 14.
pub fn breakdown(_i: &Inputs, _w: &Weights, _max_unblocks: usize) -> Breakdown {
    unimplemented!("T-3: breakdown")
}

/// `(score desc, id asc)` (RG-ST06-2.4). T-3, INV-ST06-7.
pub fn proposed_order(_scores: &[(String, u32)]) -> Vec<String> {
    unimplemented!("T-3: proposed_order")
}

/// Thousandths as a decimal text: `500` is `0.5`. T-3.
pub fn thousandths(_v: u32) -> String {
    unimplemented!("T-3: thousandths")
}

/// `breakdown.<factor>.{value, weight, contribution}` (RG-ST06-2.3). T-3, INV-ST06-6.
pub fn breakdown_value(_b: &Breakdown) -> Value {
    unimplemented!("T-3: breakdown_value")
}
