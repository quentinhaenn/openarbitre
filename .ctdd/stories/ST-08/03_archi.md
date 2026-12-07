# Architecture: ST-08

Supporting zone. One new module `crates/plan/src/duration.rs`: `pub struct Correction { kind, title, minutes }`, `pub fn similar(..)`, `pub fn propose(kind, title, history: &[Correction]) -> u32`. Pure, `no_std` + alloc like the crate. Wiring: `Pile::proposal(kind, title)` in `lib.rs` builds the history from `items` and `records` (origin `fixed`), called by `add`. No dependency, no action, no stored field, no frozen type touched.

Effective duration of an item (for day placement): the stored one, `Pile::ext(item).duration`. A proposal is stored at creation, so it is stable (AMB-9).

Ladder: history scanned linearly (`ponytail:` ceiling in code), no stemming, no stopwords.
