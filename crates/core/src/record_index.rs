//! `RecordIndex` port: records of `arbitre` found by the value of one field, without reading the
//! whole category (ST-62; foundation amendment, `.ctdd/stories/ST-62/arbitrations.md` A-1).

use alloc::string::String;
use alloc::vec::Vec;

use crate::merge::{RecordState, Status};
use crate::store::StoreError;
use crate::value::{Value, decode};
use crate::write::RecordId;

/// A looked-up field of a category of the module `arbitre`; `normal` keys are compared in
/// `normal_form`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Facet {
    pub category: &'static str,
    pub field: &'static str,
    pub normal: bool,
}

const fn facet(category: &'static str, field: &'static str, normal: bool) -> Facet {
    Facet {
        category,
        field,
        normal,
    }
}

/// Every facet an adapter keeps: edges by end and by name, attestations by knowledge, knowledge by kind.
pub const FACETS: [Facet; 6] = [
    facet("knowledge-edge", "from", false),
    facet("knowledge-edge", "to", false),
    facet("knowledge-edge", "to", true),
    facet("knowledge-edge", "name", true),
    facet("attestation", "knowledge_id", false),
    facet("knowledge", "kinds", true),
];

/// Trim, lowercase, inner whitespace collapsed to one space.
pub fn normal_form(name: &str) -> String {
    let mut out = String::new();
    for w in name.split_whitespace() {
        if !out.is_empty() {
            out.push(' ');
        }
        out.extend(w.chars().flat_map(char::to_lowercase));
    }
    out
}

/// Keys of a present record under `f`: the string, or each string of a list; none when absent.
pub fn facet_keys(f: &Facet, st: &RecordState) -> Vec<String> {
    if st.status != Status::Present {
        return Vec::new();
    }
    let raw = match st.text(f.field).as_deref().and_then(decode) {
        Some(Value::Str(s)) => alloc::vec![s],
        Some(Value::List(l)) => l
            .into_iter()
            .filter_map(|v| if let Value::Str(s) = v { Some(s) } else { None })
            .collect(),
        _ => Vec::new(),
    };
    raw.into_iter()
        .map(|k| if f.normal { normal_form(&k) } else { k })
        .filter(|k| !k.is_empty())
        .collect()
}

/// Derived, rebuildable from the store (as `TextIndex`).
#[allow(async_fn_in_trait)]
pub trait RecordIndex {
    /// Present records of `arbitre/<facet.category>` whose field has `key` (already in normal
    /// form when `facet.normal`), by record id. `facet` must be one of `FACETS`.
    async fn lookup(
        &self,
        facet: &Facet,
        key: &str,
    ) -> Result<Vec<(RecordId, RecordState)>, StoreError>;
}
