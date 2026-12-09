# ST-123: plan

Epic 3B (this story alone). Blocked on chantier 2 only for T-3's last test.

### T-1 Locator variants and parsing (Full)
- Rules: RG-123-1, AC-1, AC-2, AC-5, INV-123-1/2. Files: `crates/memory/src/key.rs` (`Locator`, `parse`, `text`, `kind`, `has_path`), `ops.rs` (`set_project` refuses repo names `symbol` and `spec`). Reuse: `GESTURE` prefix pattern.
- RED (`key.rs` tests and `memory/tests/ops.rs`; repos `["r1"]`):
  - `symbol_locator_roundtrips`: `parse("symbol:r1:rust:arbitre_diff::zones::Zones::union")` -> `Symbol{repo:"r1", symbol_id:"rust:arbitre_diff::zones::Zones::union"}`, `.text()` equals the input, `.kind() == "symbol"`.
  - `symbol_locator_refusals`: `symbol:r9:rust:a::b` -> `memory_repo_outside_project`; `symbol:r1:` -> `memory_locator_invalid`; `symbol:r1:-x` -> `memory_locator_invalid`; `symbol:r1:rust:a\u{7}b` -> `memory_locator_invalid`.
  - `spec_locator`: project `P`: `spec:P:ST-120:RG-120-1` parses to `Spec{project:"P", story:"ST-120", rule_id:"RG-120-1"}`; `spec:Q:ST-120:RG-120-1` -> `memory_invalid` (other project); `.kind() == "spec"`.
  - `old_keys_keep_their_ids`: `key_id("[\"P\",\"employer\"]", &File{repo:"r1", path:"src/a"})` equals the literal recorded from `main` before the change (the owner pastes the hex).
  - `symbol_and_spec_are_not_paths`: `Locator::has_path("symbol:r1:rust:a")` and `("spec:P:S:R")` are `false`; `("r1:src/a")` `true`.
  - `no_repository_named_symbol_or_spec`: `set_project(.., ["symbol"])` -> `memory_invalid`.

### T-2 Pure freshness over anchors (Full)
- Rules: RG-123-2, AC-3, AC-4. Files: `crates/memory/src/fresh.rs` (`Anchor`, `anchor`, `to_recheck` unchanged in logic: keys in `paths` may now be symbol keys), `ops.rs` (`Summary.paths` = file and symbol keys, not specs).
- RED (`fresh.rs` tests, `Fingerprints` keyed by key text):
  - `symbol_key_is_compared_like_a_path`: key `symbol:r1:rust:c::Bar`, attested `Some("h1")`: reader `Print("h1")` -> `UpToDate`; `Print("h2")` -> `ToRecheck(Different)`; `Absent` -> `ToRecheck(Gone)`.
  - `spec_key_has_no_path`: paths filtered by `anchor` leave none -> `NoPath`.
  - `anchor_parses_the_three_kinds`: `anchor("r1:src/a") == File{"r1","src/a"}`; `anchor("symbol:r1:rust:a::b") == Symbol{"r1","rust:a::b"}`; `anchor("spec:P:S:R") == Spec`; `anchor("session:s1")` and `anchor("gesture:g")` -> `None`.
  - `a_note_on_a_symbol_survives_an_edit_elsewhere_in_the_file` (the AC-4 pair): note A concerns `r1:src/lib.rs`, note B concerns `symbol:r1:rust:c::Bar`; reader prints: file changed, symbol same -> A `ToRecheck(Different)`, B `UpToDate`.

### T-3 Wiring: evidence and reader for symbols (Std)
- Rules: RG-123-3, AC-3. Files: `crates/cli/src/wiring/arbitre_memory.rs` (`evidence` `:485`, `freshness` `:563`, `locator`, `search_action` concerns parsing `:706-740`), `crates/cli/Cargo.toml` (edge to codegraph). Reuse: ST-121's per-repository place resolution; codegraph `symbol_hash` (name fixed by chantier 2).
- RED (fake `SymbolPrints` injected through one `fn` parameter in `evidence_with`/`freshness_with`, real git for files):
  - `confirm_attests_the_symbol_hash`: fake returns `{"rust:c::Bar": Some("b1")}`; assert on `r1:src/lib.rs` + `symbol:r1:rust:c::Bar`, confirm -> attestation fingerprints hold exactly `{"r1:src/lib.rs": Some(<git id>), "symbol:r1:rust:c::Bar": Some("b1")}`.
  - `search_reports_gone_for_a_vanished_symbol`: fake returns `None` for the id -> row `freshness == "to_recheck"`, `reason == "gone"`.
  - `unreadable_language_is_repo_unreadable`: fake returns `Err` -> `reason == "repo_unreadable"`.
  - `concerns_filter_matches_the_exact_symbol`: notes on `symbol:r1:rust:c::Bar` and `symbol:r1:rust:c::Baz`; `search concerns:"symbol:r1:rust:c::Bar"` -> only the first.
  - `real_codegraph_end_to_end` (after chantier 2): temp git repo, `fn foo` and `struct Bar`; note on `Bar`; edit only `foo`, commit -> `up_to_date`; edit `Bar`'s field -> `to_recheck`, reason `different`.

Epic 3B coder receives: ST-123 alone: the red-test commit, skeletons (`Locator` variants, `Anchor`, `SymbolPrints` fn type with docstrings), this plan, the codegraph public API doc from chantier 2. Reads only the skeletons and tests.
