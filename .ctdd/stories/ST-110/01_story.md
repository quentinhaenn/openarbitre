# ST-110: codegraph crate, Rust symbols and edges

Full cycle (new crate, new boundary, moves the engine's parser), epic E2-A, size L. Zone Std for the new crate. Contract thawed: no frozen type is changed here (nothing is exposed yet).

## Need

Audit 2.2: the tree-sitter facts of `crates/diff/src/rust/` are recomputed at each `diff` and thrown away; nothing carries a symbol with a signature, a span, a body fingerprint or typed edges. This story creates `crates/codegraph`, moves the Rust walk into it, and adds the per-file model (`FileIndex`: `SymbolNode`s and raw `CodeEdge`s). Cache (ST-112), TypeScript (ST-111), queries (ST-113), actions (ST-114) come after.

## Verdict table

| Finding | Verdict | Evidence |
|---|---|---|
| 2.2.1 index recomputed per diff then dropped | confirmed | `crates/diff/src/rust/mod.rs:98` `read_crate` builds facts into `Extraction`, nothing persists |
| Design B: tree-sitter already embedded | confirmed | `crates/diff/Cargo.toml` `tree-sitter 0.27.1`, `tree-sitter-rust 0.24.2` |
| `Calls` must inspect `macro_rules!` bodies | confirmed (gap), moved | `crates/diff/src/rust/parse.rs:231` `"macro_definition" ... => Action::Skip`; only item-position invocations are re-parsed (`:232`). The parse change is made in ONE place, ST-116 T-2, not here (devil's advocate) |
| gate files are Full by omission | false | `crates/diff/src/rust/**` is Std today; the gate files are made Full by ST-115 (`scripts/full-paths.toml`), which lands first |
| `cfg(test)` read exactly | confirmed (gap) | `crates/diff/src/rust/structure.rs:174` `.contains("cfg(test)")` substring on the attribute text (fixed in ST-116 on top of the flag produced here) |
| `use ... as` aliases resolved | by design, partly done | `parse.rs:30` `RawUse.name` is already the alias; the new part is the typed `Imports` edge |
| 0.3 ms per file / 80 ms for 50k lines | unverified target | no measurement in the repo; ST-112 T-4 measures it and records the number, it is not an acceptance threshold here |
| `TestedBy` with `// CTDD: RG-...` tags | missing | no code reads these tags; added here as `tags` on the test node |

## Acceptance criteria

- AC-1: `arbitre-codegraph` exists, depends on tree-sitter, tree-sitter-rust and sha2 only (no `arbitre_*` crate); `.arbitre/invariants.toml` declares `codegraph-stays-alone` (never imports any `rust:arbitre*`). The cache of ST-112 (`rusqlite`) sits behind a cargo feature `cache`, off by default: `arbitre-diff` (the pre-push hook binary) depends on codegraph without it and does not pull in `rusqlite` (`05_devil.md`).
- AC-2: `extract_rust(text) -> FileIndex` returns every `module/struct/enum/trait/impl/fn/const/type/macro` with local path, kind, `vis` (`pub`, `pub(crate)`, `priv`), span, `skeleton` (doc comment and attributes kept, body dropped), `body_hash` (SHA-256 hex of the body's token stream, comments and whitespace excluded) and `is_test`. `is_test` is exact: the item carries `#[test]` or `#[*::test]`, or sits inside a module whose `cfg` predicate is test-only. Test-only = the predicate evaluated with `test = false` and every other atom unknown, in three-valued logic (`all` = Kleene and, `any` = Kleene or, `not` flips, unknown stays unknown), gives *false*: `test` and `all(test, x)` are test-only; `any(test, x)` and `not(test)` are not; `#[doc = "cfg(test)"]` is not a cfg at all.
- AC-3: edges `Imports` (alias resolved), `Calls` (macro invocations included; the bodies of `macro_rules!` are ST-116 T-2, the single place of that parse change), `UsesType`, `Implements`, `TestedBy` (+ `tags` from `// CTDD: RG-n` comments directly above a test).
- AC-4: a file that does not parse fully still yields what parsed, plus `error: Some((byte, detail))`.
- AC-6: `EXTRACTOR_VERSION` is bound to the output: a golden test pairs the SHA-256 of the serialized `FileIndex` of a fixed fixture with the version literal; changing the extractor's output without bumping the version fails it (the ST-112 cache key relies on that).
- AC-5: every existing `arbitre-diff` test passes unchanged after the move (`cargo test -p arbitre-diff`); the diff reader is a thin adapter over codegraph's facts.

## Tasks

T-1 crate and move; T-2 symbols; T-3 edges. Briefs and red tests in `04_plan.md`.
