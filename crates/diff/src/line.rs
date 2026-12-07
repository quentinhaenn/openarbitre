//! The line of heads summarized for one branch or PR, oldest first (ST-28 RG-ST28-6).

use arbitre_core::{Value, decode, encode};

/// Heads kept per line; the oldest drop.
pub const LINE_MAX: usize = 50;

/// Record id of the line of branch `name`.
pub fn branch_key(name: &str) -> String {
    format!("branch:{name}")
}

/// Record id of the line of the PR `locator` (`owner/repo#n`).
pub fn pr_key(locator: &str) -> String {
    format!("pr:{locator}")
}

fn is_head(h: &str) -> bool {
    h.len() == 40 && h.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// Distinct 40-hex heads, oldest first, at most `LINE_MAX`.
// ponytail: one bounded list in one field, read-modify-write; one record per head if 50 is outgrown.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Line(Vec<String>);

impl Line {
    pub fn heads(&self) -> &[String] {
        &self.0
    }

    /// Makes `head` the last entry (moved if already present), dropping the oldest past `LINE_MAX`;
    /// `false` when it already was the last one.
    pub fn append(&mut self, head: &str) -> bool {
        if self.0.last().is_some_and(|l| l == head) {
            return false;
        }
        self.0.retain(|h| h != head);
        self.0.push(head.into());
        if self.0.len() > LINE_MAX {
            self.0.remove(0);
        }
        true
    }

    /// The canonical JSON list stored in the field `heads`.
    pub fn to_body(&self) -> Vec<u8> {
        let heads = self.0.iter().map(|h| Value::Str(h.clone())).collect();
        encode(&Value::List(heads)).into_bytes()
    }

    /// `None` unless `body` is a JSON list of distinct 40-hex strings (a damaged line is absent).
    pub fn from_body(body: &[u8]) -> Option<Self> {
        let Value::List(items) = decode(std::str::from_utf8(body).ok()?)? else {
            return None;
        };
        let heads = items
            .into_iter()
            .map(|v| match v {
                Value::Str(h) if is_head(&h) => Some(h),
                _ => None,
            })
            .collect::<Option<Vec<_>>>()?;
        let distinct = heads
            .iter()
            .collect::<std::collections::BTreeSet<_>>()
            .len();
        (distinct == heads.len() && heads.len() <= LINE_MAX).then_some(Self(heads))
    }
}
