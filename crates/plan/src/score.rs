//! Weights, factors, breakdown, proposed order (ST-06 RG-ST06-2).

use alloc::collections::BTreeMap;
use alloc::string::{String, ToString};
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
        Self {
            fits: 10,
            priority: 30,
            short: 10,
            unblocks: 20,
            urgency: 30,
        }
    }
}

impl Weights {
    fn slot(&mut self, factor: &str) -> Option<&mut u32> {
        match factor {
            "fits" => Some(&mut self.fits),
            "priority" => Some(&mut self.priority),
            "short" => Some(&mut self.short),
            "unblocks" => Some(&mut self.unblocks),
            "urgency" => Some(&mut self.urgency),
            _ => None,
        }
    }

    /// Weight of `factor`; 0 for an unknown name.
    pub fn get(&self, factor: &str) -> u32 {
        let mut w = *self;
        w.slot(factor).map_or(0, |x| *x)
    }

    pub fn set(&mut self, factor: &str, v: u32) {
        if let Some(x) = self.slot(factor) {
            *x = v;
        }
    }

    /// Weights of the settings record; one `(factor, stored text)` per undecodable field.
    pub fn decode(st: Option<&RecordState>) -> (Self, Vec<(&'static str, String)>) {
        let (mut w, mut bad) = (Self::default(), Vec::new());
        for f in FACTORS {
            let Some(text) = st.and_then(|s| s.text(&format!("w_{f}"))) else {
                continue;
            };
            match text.parse::<u32>() {
                Ok(v @ 0..=100) => w.set(f, v),
                _ => bad.push((f, text)),
            }
        }
        (w, bad)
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
pub fn breakdown(i: &Inputs, w: &Weights, max_unblocks: usize) -> Breakdown {
    let n = |x: usize| u64::try_from(x).unwrap_or(u64::MAX);
    let thousand = |x: u64| u32::try_from(x.min(1000)).unwrap_or(1000);
    let values: [Option<u32>; 5] = [
        i.capacity.map(|c| if i.duration <= c { 1000 } else { 0 }),
        Some(match i.priority {
            Priority::High => 1000,
            Priority::Normal => 500,
            Priority::Low => 0,
        }),
        Some(1000 - thousand(1000 * u64::from(i.duration) / 450)),
        Some(thousand(1000 * n(i.unblocks) / n(max_unblocks).max(1))),
        Some(if i.urgent { 1000 } else { 0 }),
    ];
    let factors = core::array::from_fn(|k| {
        let weight = w.get(FACTORS[k]);
        Factor {
            value: values[k],
            weight,
            contribution: weight * values[k].unwrap_or(0) / 1000,
        }
    });
    Breakdown {
        factors,
        score: factors.iter().map(|f| f.contribution).sum(),
        score_max: factors.iter().map(|f| f.weight).sum(),
    }
}

/// `(score desc, id asc)` (RG-ST06-2.4). T-3, INV-ST06-7.
pub fn proposed_order(scores: &[(String, u32)]) -> Vec<String> {
    let mut v: Vec<&(String, u32)> = scores.iter().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    v.into_iter().map(|(id, _)| id.clone()).collect()
}

/// Thousandths as a decimal text: `500` is `0.5`. T-3.
pub fn thousandths(v: u32) -> String {
    let frac = format!("{:03}", v % 1000);
    match frac.trim_end_matches('0') {
        "" => (v / 1000).to_string(),
        f => format!("{}.{f}", v / 1000),
    }
}

/// `breakdown.<factor>.{value, weight, contribution}` (RG-ST06-2.3). T-3, INV-ST06-6.
pub fn breakdown_value(b: &Breakdown) -> Value {
    let int = |x: u32| Value::Int(i64::from(x));
    Value::Object(
        FACTORS
            .iter()
            .zip(&b.factors)
            .map(|(name, f)| {
                let value = f.value.map_or("capacity unknown".to_string(), thousandths);
                let trio = BTreeMap::from([
                    ("value".to_string(), Value::Str(value)),
                    ("weight".to_string(), int(f.weight)),
                    ("contribution".to_string(), int(f.contribution)),
                ]);
                (name.to_string(), Value::Object(trio))
            })
            .collect(),
    )
}
