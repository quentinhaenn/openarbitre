# ST-116: devil's advocate (2026-12-09, all decided)

- **Leading `::` escapes the reader.** `scan_tokens` drops the word after `::` (`crates/diff/src/rust/parse.rs:476`, today; moved by ST-110), so `dbg!(::std::process::exit(1))` hides a forbidden call. Red test added (AC-4), in a token tree and in a macro body.
- **One place for the macro parse change.** ST-110 T-3 and ST-116 T-2 both claimed it. Decision: ST-116 T-2 only; removed from ST-110 T-3 (its two macro-body tests moved here as `macro_body_edges_in_codegraph`).
- **Known limits are written once.** A `ponytail:` line in `parse.rs`: a macro is checked at its definition, not its use; `#[path]` modules; FFI; cross-file re-exports.
- ST-116 T-1 now relies on the exact `is_test` algorithm of ST-110 (test=false, other atoms unknown, three-valued).
- Coder B3 Haiku. Ordering: needs ST-110 (the codegraph crate); lands after A1/A2.
