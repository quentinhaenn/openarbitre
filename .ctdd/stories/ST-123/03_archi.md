# ST-123: architecture

`arbitre-memory` (no_std, pure) gains the two locator variants and a pure freshness comparison over `Seen` values keyed by key text. It does not depend on `arbitre-codegraph`: the CLI wiring (`crates/cli/src/wiring/arbitre_memory.rs`, `freshness()` and `evidence()`) calls codegraph and feeds `Seen`/`Fingerprints`, as it does for git today. Edge added: `arbitre-cli -> arbitre-codegraph` (chantier 2 creates the crate). The test that needs the real index waits for chantier 2 to merge (no `#[ignore]`, AGENTS.md); a fake `SymbolPrints` reader covers the rest.
