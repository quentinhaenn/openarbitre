# ST-126: architecture

Two pure modules in `arbitre-memory` (`graph_read.rs`, `context.rs`) over the existing `Pile` loaded edges; the wiring does the I/O and the freshness (`freshness()`). Consumers (codegraph `code.slice`, `crates/agents` prompt pack) depend on the action's output schema only, not on a crate edge: no `memory -> codegraph` link (CADRAGE: modules depend on the foundation only).
