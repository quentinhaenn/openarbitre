# ST-110: codegraph crate, Rust symbols and edges

Full cycle (new crate, new boundary, moves the engine's parser), epic E2-A, size L. Zone Std for the new crate. Contract thawed: no frozen type is changed here (nothing is exposed yet).

## Need

Audit 2.2: the tree-sitter facts of `crates/diff/src/rust/` are recomputed at each `diff` and thrown away; nothing carries a symbol with a signature, a span, a body fingerprint or typed edges. This story creates `crates/codegraph`, moves the Rust walk into it, and adds the per-file model (`FileIndex`: `SymbolNode`s and raw `CodeEdge`s). Cache (ST-112), TypeScript (ST-111), queries (ST-113), actions (ST-114) come after.

## Verdict table

| Finding | Verdict | Evidence |
|---|---|---|
| 2.2.1 index recomputed per diff then dropped | confirmed | `crates/diff/src/rust/mod.rs:98` `read_crate` builds facts into `Extraction`, nothing persists |
| Design B: tree-sitter already embedded | confirmed | `crates/diff/Cargo.toml` `tree-sitter 0.27.1`, `tree-sitter-rust 0.24.2` |
| `Calls` must inspect `macro_rules!` bodies | confirmed (gap) | `crates/diff/src/rust/parse.rs:231` `"macro_definition" ... => Action::Skip`; only item-position invocations are re-parsed (`:232`) |
| `cfg(test)` read exactly | confirmed (gap) | `crates/diff/src/rust/structure.rs:174` `.contains("cfg(test)")` substring on the attribute text (fixed in ST-116 on top of the flag produced here) |
| `use ... as` aliases resolved | by design, partly done | `parse.rs:30` `RawUse.name` is already the alias; the new part is the typed `Imports` edge |
| 0.3 ms per file / 80 ms for 50k lines | unverified target | no measurement in the repo; ST-112 T-4 measures it and records the number, it is not an acceptance threshold here |
| `TestedBy` with `// CTDD: RG-...` tags | missing | no code reads these tags; added here as `tags` on the test node |

## Acceptance criteria

- AC-1: `arbitre-codegraph` exists, depends on tree-sitter, tree-sitter-rust and sha2 only (no `arbitre_*` crate); `.arbitre/invariants.toml` declares `codegraph-stays-alone` (never imports any `rust:arbitre*`).
- AC-2: `extract_rust(text) -> FileIndex` returns every `module/struct/enum/trait/impl/fn/const/type/macro` with local path, kind, `vis` (`pub`, `pub(crate)`, `priv`), span, `skeleton` (doc comment and attributes kept, body dropped), `body_hash` (SHA-256 hex of the body's token stream, comments and whitespace excluded) and `is_test`.
- AC-3: edges `Imports` (alias resolved), `Calls` (macro_rules bodies and macro invocations included), `UsesType`, `Implements`, `TestedBy` (+ `tags` from `// CTDD: RG-n` comments directly above a test).
- AC-4: a file that does not parse fully still yields what parsed, plus `error: Some((byte, detail))`.
- AC-5: every existing `arbitre-diff` test passes unchanged after the move (`cargo test -p arbitre-diff`); the diff reader is a thin adapter over codegraph's facts.

## Tasks

T-1 crate and move; T-2 symbols; T-3 edges. Briefs and red tests in `04_plan.md`.
