# ST-116: the diff reader on codegraph

Light cycle, zone Std, epic E2-B, size S. Depends on ST-110.

## Need

Two defects of the Rust reader: a `macro_rules!` body is skipped, so a forbidden call written in a macro escapes `never_calls`; `#[cfg(test)]` is detected by substring.

## Verdict table

| Finding | Verdict | Evidence |
|---|---|---|
| `macro_rules!` bodies skipped | confirmed | `crates/diff/src/rust/parse.rs:231` `"macro_definition" | "visibility_modifier" => Action::Skip` |
| `#[cfg(test)]` read exactly | confirmed gap | `crates/diff/src/rust/structure.rs:174` `.contains("cfg(test)")`: `#[doc = "cfg(test)"] pub fn f()` hides `f`; `#[cfg(all(test, unix))]` is not recognized as test-only |
| invariants file `bypass` for odd macros | by design | `.arbitre/invariants.toml` documents bypass for "nested macro" the reader misreads; this story may let entries be dropped, left to the pilot |

## Acceptance criteria
- AC-1: the public-API walk (`structure`) skips an item exactly when codegraph marks `is_test`.
- AC-2: a call or path written in a `macro_rules!` body is a fact like any other (`never_calls` sees it); `$metavar` is not.
- AC-2b (pilot spec, chantier 2: "Calls incluant l'inspection des corps de macro_rules!"): the same call also yields a `Calls` edge in `arbitre_codegraph::extract_rust` (the parse change lives in the shared `codegraph/src/rust/parse.rs` since ST-110 T-1). Red test `macro_rules_body_call_is_a_codegraph_edge`: `macro_rules! m { () => { helper() } } fn helper() {}` gives one `Calls` edge to `helper` from the macro, literal symbol ids.
- AC-4: a leading `::path` inside a token tree is read in full (`::std::process::exit(...)` is a fact; `scan_tokens` no longer drops the word after `::`).
- AC-5: the `macro_definition` parse change lives here only (ST-110 T-3 does not make it); known limits are one `ponytail:` line in `parse.rs`: a macro is checked at its definition, not its use; `#[path]` modules; FFI; cross-file re-exports.
- AC-3: `diff check` on this repository gives the same report as before, modulo new violations found in macro bodies (listed in the PR).

## Tasks
T-1 is_test; T-2 macro bodies.
