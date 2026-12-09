# Local check loops per area. Decision: docs/decisions/engine-first-refonte.md (chantier 0).

_check flags:
    cargo fmt --check
    cargo clippy {{flags}} --all-targets --all-features -q -- -D warnings
    cargo test -q {{flags}} --all-features

core:
    just _check "-p arbitre-core -p arbitre-sqlite"

diff:
    just _check "-p arbitre-diff"

mem:
    just _check "-p arbitre-memory"

agents:
    just _check "-p arbitre-agents"

plan:
    just _check "-p arbitre-plan -p arbitre-calendar"

cli:
    just _check "-p arbitre"

[working-directory: 'crates/web/ui']
ui:
    npm test

crate name:
    just _check "-p {{name}}"

all:
    just _check "-p arbitre-core -p arbitre-sqlite -p arbitre-diff -p arbitre-memory -p arbitre-agents -p arbitre-plan -p arbitre-calendar -p arbitre-inbox -p arbitre-prs -p arbitre-sources -p arbitre"
    just ui
