# Local check loops per area: `make core`, `make crate C=anvil-diff`. Decision: docs/decisions/engine-first-refonte.md (chantier 0).
CHECK = cargo fmt --check && cargo clippy $(1) --all-targets --all-features -q -- -D warnings && cargo nextest run $(1) --all-features --no-fail-fast --status-level fail --final-status-level fail
ALL = anvil-core anvil-sqlite anvil-codegraph anvil-ctdd anvil-diff anvil-memory anvil-agents anvil-plan anvil-calendar anvil-inbox anvil-prs anvil-sources anvil

.PHONY: core diff ctdd mem agents plan cli ui ui-render crate graph all
core: ; $(call CHECK,-p anvil-core -p anvil-sqlite) && cargo test -q --doc -p anvil-core --all-features
diff: ; $(call CHECK,-p anvil-diff)
ctdd: ; $(call CHECK,-p anvil-ctdd)
mem: ; $(call CHECK,-p anvil-memory)
agents: ; $(call CHECK,-p anvil-agents)
plan: ; $(call CHECK,-p anvil-plan -p anvil-calendar)
cli: ; $(call CHECK,-p anvil)
ui: ; cd crates/web/ui && npm test
ui-render: ; cd crates/web/ui && npm run build && npm run render
crate: ; $(call CHECK,-p $(C))
# Crate dependency rules (CI step 30 while the workflows are off): run after any Cargo.toml change.
graph: ; python3 scripts/lib/graph.py && python3 scripts/lib/graph.py module-edges
all: ; $(MAKE) graph && $(call CHECK,$(addprefix -p ,$(ALL))) && $(MAKE) ui
