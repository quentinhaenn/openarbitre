# Devil's Advocate review: ST-23 plan, iteration 1

Adversarial pass on plan v1 against the code (`crates/diff/src/**`, `rust/parse.rs` walker) and the tree-sitter-rust 0.24.2 grammar (`node-types.json`: field names of `call_expression`, `generic_function`, `macro_invocation`, `field_declaration`, `parameter`, `let_declaration`, `function_item`, `use_as_clause`).

## Verdict: PASSES WITH RESERVATIONS
No finding touches the core design; every major one is folded into plan v2 (marked `[DA F-n]`). No iteration 2.

## Findings

### [MAJOR] F-1 : A call inside a macro argument through a `use` is a silent false pass
**Axis**: correctness, the exact-or-say-so promise. A `token_tree` is not parsed as expressions, so `println!("{}", exit(1))` with `use std::process::exit;` yields no `call_expression`; the token-run form (spec RG-ST23-3.3) only catches `a::b(`, not a bare `exit(`.
**Fix (folded, T-3, T-4)**: `scan_tokens` also emits a single-identifier call candidate when an identifier is followed by `(` and preceded by neither `.` nor `fn` (methods and definitions); resolution keeps it only if a `use` name of the module matches, so local functions are dropped. New case rows 28 and 29 (bare call in a macro argument kept with a `use`, dropped without).

### [MAJOR] F-2 : The turbofish call and trait method signatures are missed
**Axis**: correctness. In the grammar, `call_expression.function` may be a `generic_function` (`parse::<T>()`, `a::b::<T>(…)`), which `segments` does not unwrap; and a trait method `fn amount(&self) -> f64;` is a `function_signature_item`, not `function_item`, so the return-type rule would miss declarations in traits.
**Fix (folded, T-3)**: unwrap `generic_function.function`; read `function_signature_item` like `function_item`. Cases 30 and 31.

### [MAJOR] F-3 : Test breakage is wider than "three tests"
**Axis**: regressions. `invariants.rs` unit tests use `never_calls` as the example of an *unknown* key (L515), assert the exact old message lists (L515, L516), and read `.never_imports` (L465); `crates/cli/tests/diff.rs` asserts `counts.invariants: 2` on the dogfood run; `docs.rs` may pin the docs text. Story AC-3.4 said "three".
**Fix (folded, T-2, T-6)**: T-2 lists each edit; the unknown-key example becomes `never_exports`; T-6 greps `crates/**/tests` for the old strings and counts before touching and records the list in the PR. AC-3.4 is read as "no ST-22 test changes meaning; only these literal strings change".

### [MAJOR] F-4 : The budget is tight, and the cut line is not written
**Axis**: scope (size M ≈ 2.5 h). `parse.rs` carries three new walks (calls, uses, typed) and is the densest file.
**Fix (folded, plan "Cut line")**: if T-3 passes 50 min, cut in this order, each to a named follow-up: (1) `let`/`const`/`static` and function-return bindings (keep fields and parameters), (2) single-identifier calls in macro arguments (F-1), (3) prelude macros. Never cut: path calls, `use` names with alias, fields, parameters, exclusivity, `rule`/`found`.

### [MINOR] F-5 : Alias table is per module, not per scope
`use` inside a function body counts for the whole module; the same name imported twice differently in one module (two functions, each with `use x as e`) is ambiguous. **Fix**: on a conflict, the first by byte offset wins and the file is not made unreadable; ceiling noted with `ponytail:` and in the docs. Case 32 (two different `use … as e`): deterministic, first wins.

### [MINOR] F-6 : Output schema conformance
Making `imports` optional and adding two required fields must pass the core's schema check on the real output of each family, not only on a hand-made value. **Fix (T-5)**: a test builds a report with one violation of each rule and validates it against `output_schema()` through the core's schema check (the same call conformance uses).

### [MINOR] F-7 : `#[cfg(test)]` noise for the type rule
`mod tests { let amount: f64 = … }` under `from` is flagged: a visible false alarm with no per-file escape (bypass is for unreadable files only). Accepted: the rule's `from` can name a narrower module, and the limit goes in `docs/diff-check.md`. Not a story.

### [MINOR] F-8 : Facts order and determinism
Resolution after the whole file (use after call, case 5) must not depend on walk order. **Fix (T-4)**: `uses` collected fully before any call is resolved (two passes in `read_crate`); T-6 reuses the permutation property test with new facts in the generated snapshots.

### [MINOR] F-9 : A violation on both `never_calls` entries
`never_calls = ["rust:std::process", "rust:std::process::exit"]` both cover one call; the key excludes the matching entry, so one violation. **Fix**: unit test (case 33).

## Axes with no finding
Security (reads text only, no execution; no network); concurrency (none); frozen contract (no core change, no schema type changed in `arbitre-core`); zones (`rust/**` Std unchanged from ST-22, the rest Full by default); dependencies (none added).

## Recommendation
Proceed to phase 6 with plan v2. Quentin's arbitrations A-1 to A-6 are defaulted and reversible; A-2 (additive facts) and A-3 (report shape) are the two to read before the PR is merged.
