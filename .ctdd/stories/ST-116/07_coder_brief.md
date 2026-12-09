# ST-116: coder brief (B3, Haiku)

Make the red tests green. You read this brief, the tests named below and the files of each site; nothing else. Rules: `AGENTS.md` (comments one line, what not why), `docs/decisions/tests-first-coder.md`.

**Never edit a test.** If a test looks wrong, stop and report the test and the reason. The owner fixes it in its own commit. Record `git rev-parse HEAD` first; at the end `git diff --name-only <start>..HEAD` must show no file under `tests/`.

## Tests (details in `06_red.md`)

- `crates/codegraph/tests/rust_edges.rs`: `macro_rules_body_call_is_a_codegraph_edge`, `leading_colons_in_a_macro_body_is_an_edge`, pin `macro_metavariable_call_is_no_edge`.
- `crates/diff/tests/rules.rs`: `forbidden_call_in_a_macro_body_is_a_violation`, `unused_macro_still_counts`, `leading_colons_in_a_token_tree_is_a_violation`, pin `metavariable_call_is_no_violation`.
- `crates/diff/tests/extract_facts.rs`: `cfg_all_test_module_is_hidden_from_public_api`, `doc_text_is_not_a_cfg`, pins `cfg_not_test_module_is_kept`, `cfg_any_test_is_kept`.

## Change per site

1. `crates/codegraph/src/rust/parse.rs`, `visit`, the arm `"macro_definition" | "visibility_modifier" => Action::Skip`: only `visibility_modifier` stays `Skip`. A `macro_definition` is walked: each `token_tree` under it (the matcher and the transcriber) goes through `scan_tokens`, so calls and paths in a body become facts. Check how the existing `"token_tree"` arm only scans trees whose parent is `macro_invocation` or `attribute`; extend it to a parent `macro_rule` (or `macro_definition`, per the grammar: look at the tree). The module is the module enclosing the definition.
2. Same file, `scan_tokens`: skip a word when the previous token is `$` (a metavariable). A leading `::` (previous `::` with no word before it, i.e. `i == 0` or the token before the `::` is not a word) must not drop the word after it: today `after_sep` is true for the `std` of `::std::process::exit`. The path then resolves like `use ::std::fmt` does (`rust:std::...`).
3. Add above the macro handling, once: `// ponytail: known limits: a macro is checked at its definition, not its use; #[path] modules; FFI; cross-file re-exports.`
4. `crates/codegraph/src/rust/symbols.rs`: make `requires_test` reachable and re-export it from `crates/codegraph/src/lib.rs` as a public function (`pub fn cfg_requires_test(predicate: &str) -> bool`, short doc line; it already evaluates `test`, `all`, `any`, anything else false). Do not change its logic.
5. `crates/diff/src/rust/structure.rs`, `Walk::items` (line ~174): replace `.contains("cfg(test)")` by: take the attribute text, strip `#[` and `]`, trim, require the prefix `cfg(` and suffix `)`, and call `arbitre_codegraph::cfg_requires_test` on the inside. `#[doc = "cfg(test)"]` has no `cfg(` prefix, so it is not test. `arbitre-codegraph` is already a dependency of `arbitre-diff`.

Allowed files: `crates/codegraph/src/rust/parse.rs`, `crates/codegraph/src/rust/symbols.rs`, `crates/codegraph/src/lib.rs`, `crates/diff/src/rust/structure.rs`. Nothing else, no new dependency, no cache code (ST-112 works in parallel in codegraph).

## Checks (these crates only, no workspace run)

`~/.cargo/bin/cargo fmt --check`, `cargo clippy -p arbitre-codegraph -p arbitre-diff --all-targets --all-features -- -D warnings`, `cargo test -q -p arbitre-codegraph --all-features`, `cargo test -q -p arbitre-diff --all-features`. Then `cargo run -p arbitre-cli -- diff check` and list any new violation (found in macro bodies) for the PR body.

Known pin on columns: the diff tests assert the line only (1), not the column.
