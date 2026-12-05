//! Current gesture, pinned question, announcement (ST-06 RG-ST06-4, 5).

use alloc::collections::BTreeSet;
use alloc::string::String;

use crate::stack::Ranked;

/// First item of the stack that is eligible (playable, not an open question). T-7, INV-ST06-11.
pub fn current<'a>(_order: &'a [Ranked], _eligible: &BTreeSet<String>) -> Option<&'a str> {
    unimplemented!("T-7: current")
}

/// First open question in stack order (Q2 (b)). T-7, INV-ST06-13.
pub fn pinned_question<'a>(_order: &'a [Ranked], _questions: &BTreeSet<String>) -> Option<&'a str> {
    unimplemented!("T-7: pinned_question")
}

/// First urgent open question other than the pinned one. T-7, RG-ST06-5.2.
pub fn urgent_question<'a>(
    _order: &'a [Ranked],
    _questions: &BTreeSet<String>,
    _urgent: &BTreeSet<String>,
    _pinned: Option<&str>,
) -> Option<&'a str> {
    unimplemented!("T-7: urgent_question")
}

/// What became of the gesture last shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Closed,
    LeftStack,
    NotPlayable,
    Active,
}

#[derive(Debug, Clone, Copy)]
pub struct Before<'a> {
    pub id: &'a str,
    pub title: &'a str,
    pub urgent: bool,
    pub state: State,
}

#[derive(Debug, Clone, Copy)]
pub struct Now<'a> {
    pub id: &'a str,
    pub title: &'a str,
    pub urgent: bool,
}

/// The announcement sentence, or `None` (RG-ST06-5.3). T-7, PROP-ST06-3.
pub fn announce(_before: Option<Before<'_>>, _now: Option<Now<'_>>) -> Option<String> {
    unimplemented!("T-7: announce")
}
