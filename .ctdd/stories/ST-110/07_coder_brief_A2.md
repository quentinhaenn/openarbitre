# ST-110 coder brief A2 (Sonnet): T-2 symbols, T-3 edges

Self-contained. Repo: openarbitre, branch `refonte/st-110-codegraph`, after A1 (the walk `crates/codegraph/src/rust/parse.rs` exists there, `RawCall`/`RawUse`/`RawTyped`/`FileFacts`). Read `AGENTS.md` and `docs/decisions/tests-first-coder.md`, then only what follows.

## Goal

Make the red tests green, without touching a test:

- `crates/codegraph/tests/rust_symbols.rs` (12 tests, T-2)
- `crates/codegraph/tests/rust_edges.rs` (5 tests, T-3)

Public API is fixed by the skeleton (`crates/codegraph/src/model.rs`, `lib.rs`, `rust/mod.rs`): `extract_rust(text) -> FileIndex`, `SymbolNode`, `CodeEdge`, `EXTRACTOR_VERSION`. Do not rename or reorder a model field: `Debug` output is the serialization pinned by the golden digest test.

## Contract the tests pin (decided by the owner, where the plan was silent)

- Parse with tree-sitter (`tree_sitter_rust::LANGUAGE`). `error` = first error as `FileIndex.error`, exactly what `parse::parse_file(text).error` returns (byte 11 on `fn ok() {}\nfn broken( {`); items that parsed are still indexed.
- Symbols, in source order, kinds: `module`, `struct`, `enum`, `trait`, `impl`, `fn`, `const`, `type`, `macro` (`macro_definition`, kind `Macro`). A fn in `impl X` or `impl T for X` has path `[X, name]`; the impl block itself has path `["impl Display for P"]` (text `impl [Trait for] Type` from the header, single spaces). Nested items: path prefixed by the enclosing module names. `symbol_id` = path joined by `::`.
- `vis`: `pub` is `Pub`, `pub(crate)` is `PubCrate`, otherwise (including `pub(super)`, `pub(in ..)`) `Priv`. Reuse `is_pub` logic from `crates/diff/src/rust/structure.rs` as a model, do not import diff.
- `span`: the item node itself (doc comments and attributes excluded); end byte exclusive; lines 1-based.
- `signature_skeleton`: the text from the first leading attribute or doc comment (contiguous previous siblings that are `attribute_item` or doc comments `///`, `/**`; a plain `//` comment stops it) up to the start of the item's `body` field, trailing whitespace trimmed. Struct and enum keep their field list in the skeleton (so the body is not cut for them); for them the skeleton is the full item text with its leading attributes and docs.
- `body_hash`: lowercase SHA-256 hex of the leaf tokens of the item's `body` field (else its `value` field, else nothing), comments excluded, each token's text joined by one space. `fn f() { 1+2 }` hashes `{ 1 + 2 }`; no body hashes the empty string.
- `is_test`: the item has `#[test]` or an attribute whose path ends in `::test` (`#[tokio::test]`), or sits inside a module whose `#[cfg(..)]` is test-only. Test-only: evaluate the cfg predicate with atom `test` = false and every other atom unknown, in three-valued logic (`all` = Kleene and, `any` = Kleene or, `not` flips, unknown stays unknown); test-only iff the result is false. A `#[doc = "cfg(test)"]` is not a cfg. Never match by substring.
- `tags`: `RG-n` ids of `// CTDD: RG-n` plain line comments directly above the item (attributes may sit between), only meaningful on tests; empty otherwise.
- Edges (`from`, `to`, kind); `from` is the `symbol_id` of the innermost symbol whose span holds the byte (`""` at file level or module level of the file):
  - `Imports`: each `use` leaf, `to` = the full path of the leaf with the alias resolved (`use a::b::C as D;` gives `a::b::C`), from the enclosing module.
  - `Calls`: each `RawCall` (macro invocations included), `to` = the path as written joined by `::` (`m!()` gives `m`).
  - `UsesType`: each type leaf in signatures and fields, `to` = the path with a `use` alias of the file resolved (`x: D` gives `a::b::C`); an `impl` block's self type is a `UsesType` of the impl symbol (`impl Display for P` gives `("impl Display for P","P")`). Reuse `RawTyped`; if it does not yet carry a leaf you need (parameter types, impl self type), add the fact in `parse.rs` additively, without changing any value that `crates/diff` already reads.
  - `Implements`: `impl Trait for T`, from the impl symbol to the trait path as written (`Display`).
  - `TestedBy`: for a test symbol that calls a symbol defined in the same file, one edge `(callee, test, TestedBy)`. A non-test caller yields none.
- `macro_definition` stays `Skip` in `parse.rs`: the scan of `macro_rules!` bodies is ST-116 T-2, not here. Do not touch that arm.
- `EXTRACTOR_VERSION` stays 1. The digest test pins the output for `/// Adds.\npub fn add() { 1 + 2 }\nfn helper() {}`: two symbols, no edge, `error: None`, spans 10..32 line 2 and 33..47 line 3. Do not bump the version to make it pass; a mismatch means the output is wrong.

## Allowed files

`crates/codegraph/src/rust/symbols.rs`, `crates/codegraph/src/rust/edges.rs`, `crates/codegraph/src/rust/mod.rs` (wiring only), and additively `crates/codegraph/src/rust/parse.rs`. A new file under `crates/codegraph/src/rust/` is allowed if one function gets too long. Not allowed: `model.rs` field changes (stop and report if one is needed), anything in `crates/diff`, any test file, `Cargo.toml` (no new dependency: tree-sitter, tree-sitter-rust, sha2 only).

## Never edit a test

Never touch a file under `crates/codegraph/tests/`, nor `crates/diff/tests/`. The owner's guard (`verify_task_bounds` / `git diff --name-only <start>..HEAD`) rejects the run if one changed. A test that looks wrong (a pinned literal included): stop and report the test name and the reason; the owner fixes it in its own commit. You may add a new `#[test]` only inside `src/` unit-test modules.

## Checks (touched crates only, no workspace run)

With `~/.cargo/bin/cargo`: `cargo fmt --check`; `cargo clippy -p arbitre-codegraph -p arbitre-diff --all-targets --all-features -- -D warnings`; `cargo test -q -p arbitre-codegraph --all-features` (17 red tests green plus the moved unit tests); `cargo test -q -p arbitre-diff --all-features` (unchanged, green: `parse.rs` additions must not change diff's output).

Comments: one line saying what, no history (`AGENTS.md`). A deliberate shortcut carries a `ponytail:` comment.

Report: `git diff --name-only <start>..HEAD`, check results, anything you stopped on. Commit "ST-110 T-2, T-3: symbols and edges" (no Co-Authored-By). No push, no PR.
