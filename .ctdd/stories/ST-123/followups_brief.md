# Chantier 3 follow-ups: coder brief

Closed brief for the fresh coder. Source of the decisions: `.ctdd/cadre/refonte-3-epics.md`, section "Pilot decisions on the end list (2026-12-11)". The red tests are written and locked; make them green without touching a test.

## Rules

- Never edit a test file (`tests/*.rs`, `kg_tests.rs`, `#[cfg(test)]` blocks). A test you find wrong: stop and report it.
- Never restore a file with an old mtime (`git checkout`, `git restore`, `git stash`): write the change.
- Comments: one line saying what, per `AGENTS.md`. Remove the `todo(coder)` markers and the `let _ = (...)` / `todo!()` bodies.
- One commit, no `Co-Authored-By` trailer, no push. Stop and report on anything outside this brief (another file, a new dependency, a changed port other than `Row`).
- Checks: `cargo fmt --check`; `cargo clippy --workspace --all-targets --all-features -- -D warnings`; `make graph`; `cargo test -p arbitre-core -p arbitre-sqlite -p arbitre-memory -p arbitre --all-features`. Use `export PATH=$HOME/.cargo/bin:$PATH`, `rtk proxy cargo ...`, quiet outputs; disk is tight: no `cargo clean`.

## Allowed files

`crates/core/src/edge_index.rs`, `crates/core/src/sim_store.rs` (only if needed), `crates/sqlite/src/{edge,index,lib}.rs`, `crates/memory/src/{record,ops}.rs`, `crates/memory/src/kg/{context,reach}.rs`, `crates/cli/src/wiring/{kg,arbitre_memory,agents_session}.rs`, `docs/glossary.md` and `docs/decisions/ST-41-memory.md` (table name only). Nothing under `crates/web/ui`.

## 1. Repository names (red: `crates/memory/tests/registry.rs` 3 tests; `kg_tests.rs` `anchors_are_named_by_the_registry_name_never_the_path`, `context_for_the_worked_example_...`)

- `record.rs`: `Project.names` parallel to `repos`, stored in the record field `names` (list of strings). `decode_project`: a record with no `names` gets the folder name of each path (`Path::file_name`, trailing slash ignored). Implement `Project::name_of(path)` and `Project::path_of(name)`.
- `Out::project` writes `names`.
- `ops::set_project_named(store, ctx, name, environment, repos, names)`: `names[i]` empty means the folder name, stored once at declaration; `names.len() != repos.len()` is `memory_invalid` (unless `names` is empty: then every name is the default); a name that is empty after defaulting or holds `:` is `memory_invalid`; two repositories of the project with the same final name is `memory_repo_name_taken`, nothing written. The same name in two projects is allowed. `set_project` becomes a call to `set_project_named` with no names. Keep every existing refusal (`memory_repo_taken`, ...).
- `arbitre_memory.rs`: `project_set` reads `names` (`strings(input, "names")`) and calls `set_project_named`. `project_list` already prints `names`.
- `kg.rs`: `sym:` / `file:` ids use the registry name. `CodeAnchors` holds `(name, path)` pairs of the readable projects (use `Project::path_of`); `current_hash` resolves the anchor's `<repo>` by name to its path, then reads as today. An id built on a path no longer resolves (`None`, so `unresolved`). Nothing else changes in `Ref`.

## 2. My agent (red: `kg_tests.rs` `my_agent_reads_every_scope_of_every_environment_and_writes_none`)

- `session(env)` returns `Proven` with `reads_all` (`agents_session.rs`, already derived from `orchestrates == MY_AGENT && !released`). In `kg.rs` `Ctx::new`: when the caller is a proven session with `reads_all`, `readable` is the environment scope and every project scope of every environment in `ENVIRONMENTS`, and `bound` is `None`.
- Writes: any write by `reads_all` is refused `kg_scope_forbidden` (extend `reach::may_write` / `Ctx::by` / `write_scope` as little as needed; `Ctx::by` already refuses an unnamed writer with that id, so a `reads_all` session must hit it; a plain bound agent keeps today's behaviour). The `withdraw` call must be refused too, not answered `kg_not_found`.
- If `reach::readable` / `may_write` take a new input, extend their signatures and the callers; keep their own unit tests green.

## 3. `supersedes` during a merged violation (red: `crates/sqlite/tests/edge.rs` `supersedes_is_accepted_on_a_chain_in_a_merged_violation`, boundary `a_supersedes_that_creates_a_violation_is_still_refused`; both stores)

A local write is refused only for a violation that is new: `lib.rs` (~695) keeps the violations of `fresh` that are not in `before`, compared whole (rel, kind, triple ids). `edge::before` (`sqlite/src/edge.rs` ~803) lists the violations involving the triples the write may move: its own triples and those of the nodes it writes or withdraws. A new `supersedes` triple re-keys the chains of both its ends, so `before` must also include the triples of every node of those two chains (each chain walked through the `supersedes` triples, as `heads` does at ~477-517). Do the same in `sim_store.rs` (its `before` is `self.derived(&[], ..).violations` at ~190: compare there so an already-listed violation, whose key moved, is not new). The red test has `d1`/`d2` answering `q`, then `q2 supersedes q`: the violation stays listed, the write is accepted. A `supersedes` that merges two chains each holding one `answers` stays refused.

## 4. Freshness on an older version (red: `crates/memory/tests/kg_search.rs` `freshness_reads_the_revision_of_a_triple_written_on_an_older_version`; `crates/sqlite/tests/edge.rs` `a_triple_is_found_from_both_ends` for `Row.record`)

- `Row.record` and `AdjRow.record` (already declared): fill them. `derive`: `t.id.clone()`; `next_row`: the row's record; SQLite `next`: select the text of `a.triple` (join `index_edge_key_v2`) as the record; check `edge.rs` stores the triple's record id under that key (the `triple` column), else fix where the adj rows are written.
- `kg/context.rs` `freshness`: for each `concerns` row under the head, read the triple at `row.record` (`record(TRIPLE, &row.record)`) and its `revision[row.other]`, no longer `triple_id(node, ..)`. Drop the `ponytail:` comment and the `triple_id` import if unused. Unchanged rules: `Unresolved` if an anchor is gone, else `ToRecheck` if one changed, else `Fresh`.

## 5. Inert v1 data (red: `crates/sqlite/tests/kg_text_engine.rs` `v1_index_data_is_dropped_and_only_kg_nodes_are_searchable`; `noop.rs` and `kg_text_engine.rs` version tests that now drop `index_knowledge_v2`)

- `index.rs`: `TABLE` and `CREATE` become `index_knowledge_v2`; `ensure` already drops every older `index_knowledge_v*` virtual table (v1 included) and the rebuild reads `kg-node` only.
- On open, drop every table named `index_facet_v%` (`LIKE 'index\_facet\_v%' ESCAPE '\'`): put it in `index::ensure` or the open path in `lib.rs`, in a transaction, whether or not the text table was rebuilt.
- Docs: update the table name in `docs/glossary.md` (text index row) and `docs/decisions/ST-41-memory.md`.
