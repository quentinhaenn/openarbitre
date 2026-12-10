# Local check loops per area: `make core`, `make crate C=arbitre-diff`. Decision: docs/decisions/engine-first-refonte.md (chantier 0).
CHECK = cargo fmt --check && cargo clippy $(1) --all-targets --all-features -q -- -D warnings && cargo test -q $(1) --all-features
ALL = arbitre-core arbitre-sqlite arbitre-codegraph arbitre-ctdd arbitre-diff arbitre-memory arbitre-agents arbitre-plan arbitre-calendar arbitre-inbox arbitre-prs arbitre-sources arbitre

.PHONY: core diff ctdd mem agents plan cli ui crate graph all
core: ; $(call CHECK,-p arbitre-core -p arbitre-sqlite)
diff: ; $(call CHECK,-p arbitre-diff)
ctdd: ; $(call CHECK,-p arbitre-ctdd)
mem: ; $(call CHECK,-p arbitre-memory)
agents: ; $(call CHECK,-p arbitre-agents)
plan: ; $(call CHECK,-p arbitre-plan -p arbitre-calendar)
cli: ; $(call CHECK,-p arbitre)
ui: ; cd crates/web/ui && npm test
crate: ; $(call CHECK,-p $(C))
# Crate dependency rules (CI step 30 while the workflows are off): run after any Cargo.toml change.
graph: ; python3 scripts/lib/graph.py && python3 scripts/lib/graph.py module-edges
all: ; $(MAKE) graph && $(call CHECK,$(addprefix -p ,$(ALL))) && $(MAKE) ui
