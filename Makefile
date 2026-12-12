# Local check loops per area: `make core`, `make crate C=anvil-diff`. Decision: docs/decisions/engine-first-refonte.md (chantier 0).
CHECK = cargo fmt --check && cargo clippy $(1) --all-targets --all-features -q -- -D warnings && cargo test -q $(1) --all-features
ALL = anvil-core anvil-sqlite anvil-codegraph anvil-ctdd anvil-diff anvil-memory anvil-agents anvil-plan anvil-calendar anvil-inbox anvil-prs anvil-sources anvil

.PHONY: core diff ctdd mem agents plan cli ui crate graph all
core: ; $(call CHECK,-p anvil-core -p anvil-sqlite)
diff: ; $(call CHECK,-p anvil-diff)
ctdd: ; $(call CHECK,-p anvil-ctdd)
mem: ; $(call CHECK,-p anvil-memory)
agents: ; $(call CHECK,-p anvil-agents)
plan: ; $(call CHECK,-p anvil-plan -p anvil-calendar)
cli: ; $(call CHECK,-p anvil)
ui: ; cd crates/web/ui && npm test
crate: ; $(call CHECK,-p $(C))
# Crate dependency rules (CI step 30 while the workflows are off): run after any Cargo.toml change.
graph: ; python3 scripts/lib/graph.py && python3 scripts/lib/graph.py module-edges
all: ; $(MAKE) graph && $(call CHECK,$(addprefix -p ,$(ALL))) && $(MAKE) ui
