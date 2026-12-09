# ST-120: architecture

`arbitre-memory` stays `no_std` and gains one dependency edge it already has: `arbitre_core::Principal` (ST-106). The wiring (`crates/cli/src/wiring/arbitre_memory.rs`) builds the `Principal` from the surface (ST-106 does it), calls `reach::allowed`, and passes `(author, verified)` into `Attest` and `Trace`. `fresh.rs` stays pure. No new crate edge.
