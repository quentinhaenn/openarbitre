//! Whole-file item locking (ST-117 T-2): one hashed entry per top-level item.

/// A top-level item: `key` names it, `hash` is the SHA-256 (hex) of its token stream, attributes included.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub key: String,
    pub hash: String,
}

/// Every top-level item of `text`: fns, macros, consts, `use` (key = bound name), inner attributes (key = their text).
/// Source order; comments and whitespace do not change a hash.
pub fn top_level_items(_text: &str) -> Vec<Item> {
    Vec::new()
}
