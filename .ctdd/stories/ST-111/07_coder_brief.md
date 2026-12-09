# ST-111: coder brief (make the red tests green)

Goal: make `crates/codegraph/tests/ts_dispatch.rs`, `ts_symbols.rs`, `ts_edges.rs`, `ts_tree.rs`, `ts_project.rs` green. Read `06_red.md`, the stubs and those tests only.

## Exact changes

1. `lib.rs`: `lang_of` (see `06_red.md`) and `extract` (`rust` -> `extract_rust`, `ts`/`tsx` -> `ts::extract_ts(path, text, tsx)`, else `None`).
2. `ts/mod.rs`: `extract_ts` parses with `tree_sitter_typescript::LANGUAGE_TYPESCRIPT` or `LANGUAGE_TSX`; `FileIndex.error` = first error (byte offset, detail) as `rust::parse` does; test file = path contains `.test.`.
3. `ts/symbols.rs`, `ts/edges.rs`: follow the shape of `rust/symbols.rs`, `rust/edges.rs` (owner by innermost span, `ponytail:` dedup). `body_hash` = SHA-256 of the body's token stream, comments and whitespace out (same helper as Rust if reusable).
4. `tree.rs`: `index_tree` takes every file with `lang_of(path)` = Some, calls `extract(path, text)`, cache key = that lang. `cache.rs` is already generic on lang.
5. `project.rs`: in `Project::build`, TS files go to their own placement (ids `ts:<path>::<id>`, no crate prefix) before the crate matching; resolve `./`/`../` module paths as in `06_red.md` ("Through the chain"); Rust paths untouched. A method edge `.name/arity` from a TS file stays `ext:.name` (Heuristic) and must not match Rust methods. `query/**` should need no change.
6. Root `Cargo.toml`: `[profile.dev.package.tree-sitter-typescript] opt-level = 3` next to the Rust one. `docs/decisions/ST-01-dependencies.md`: one line, the `tree-sitter-typescript` amendment (granted by the pilot, ST-111).

## Allowed files

`crates/codegraph/src/lib.rs`, `crates/codegraph/src/ts/**`, `crates/codegraph/src/{cache,tree,project}.rs`, `crates/codegraph/src/query/**`, `Cargo.toml`, `docs/decisions/ST-01-dependencies.md`, `.ctdd/stories/ST-111/state.json` (tasks). Nothing else; `model.rs` and `cli/wiring/code.rs` are already done.

## Rules

- **Never edit a test** (`tests/**`, fixtures included). Adding a `#[test]` fn next to a locked one is the only change tolerated.
- A test that blocks: (a) a real regression is yours to fix; (b) "it pins the old contract" must cite the spec rule; (c) "it forces a design compromise" is the pilot's call: STOP and list it, change nothing.
- Pilot warning, "no rustc bis": structure, signatures, explicit types, imports with aliases and qualified calls are exact; method calls are heuristic (name plus arity); no type inference.
- ponytail: `export default` and classes are out of scope (the known ceiling): a default import resolves to `::default` and finds no symbol (`ext:`); upgrade path is a default/class pass in `ts/symbols.rs`.
- Comments: one line, what; the why goes in `06_red.md`. A deliberate shortcut carries `ponytail:` (ceiling, upgrade path).
- Never restore a file with its old mtime (cp -p, git stash): cargo would keep a stale build.
- Quiet outputs: `-q`, tail of failures only.

## Checks (all green before returning)

```
cargo fmt --check
cargo clippy -p arbitre-codegraph --all-targets --all-features -- -D warnings
cargo clippy -p arbitre-codegraph --all-targets -- -D warnings
cargo test -p arbitre-codegraph --all-features -q
cargo test -p arbitre-codegraph -q
cargo test -p arbitre-diff -q
cargo test -p arbitre -q
```

The dispatcher records the start commit and runs `git diff --name-only <start>..HEAD` on return: a changed test file sends the work back.
