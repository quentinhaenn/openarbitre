# Review, ST-23 (T-1 to T-6)

Reviewer pass and ponytail-review on the diff against `main`, 2026-12-07.

## Fixed in the PR
- The planned "drop `rule` from the dedup key" wrong case cannot happen (the invariant name is already in the key); replaced by "ignore `from` scope" and "set `imports` for every rule", both seen failing.
- Ponytail: no finding worth cutting (one small `hits` helper shared by two families, one `strings` helper shared by three list keys). Lean already.

## Open
- R-0 (major, deliberate cut): the dogfood rule (AC-3.5, `diff-never-exits` in `.arbitre/invariants.toml`) is NOT in this PR. The judge workflow runs main's binary on the head's invariants file, so a `never_calls` key in the same PR as the parser is refused ("unknown field"). Follow-up PR right after the merge: add the rule, `counts.invariants` 2 to 3 in `crates/diff/tests/dogfood.rs` and `crates/cli/tests/diff.rs`, and a probe test appending `std::process::exit` to `crates/diff/src/lib.rs`.
- R-1 (minor): `use` names are per module, not per block; a function-local `use` counts for the whole module (documented in `docs/diff-check.md`, `ponytail:` comment in `rust/mod.rs`).
- R-2 (minor): `#[cfg(test)]` code under `from` is read like any other; a type rule can flag test fixtures (DA F-7, documented).
- R-3 (info): token-run calls of a bare name need a `use` of that name; a macro call written bare inside a macro argument is limited to the fixed prelude list.
- R-4 (info): mutation testing not run (suspended, sprint v4.1); catch-up files `crates/diff/src/{facts,invariants,check,report}.rs` and `crates/diff/src/rust/{parse,mod}.rs`.
- R-5 (info): A-2 (additive fact fields) still pending Quentin's explanation; the other arbitrations are accepted (`arbitrations.md`).
- R-6 (info): the Python reader is the named follow-up (A-1), as are `must_be`, glob-import calls and method rules.
