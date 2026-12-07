# Implementation plan: ST-23, domain-type and forbidden-call rules (v2)

v2 folds the devil's advocate review (`05_da_review.md`, F-1 to F-9), marked `[DA F-n]`. Phases 1 to 5 applied by an agent; defaults pending Quentin in `arbitrations.md`.

## Traceability
- Inputs: `01_story.md`, `01b_ux.md`, `02_specs.md` (RG-ST23-1 to 6, cases 1 to 33), `03_archi.md`; frame `.ctdd/cadre/04_plan.md` v4.3 epic 3, order 2 (full cycle, M, ≈ 2.5 h); `AGENTS.md`, `CONTRIBUTING.md`.
- Zones: `.ctdd/stories/ST-23/zones.toml` (`rust/**` Std; the rest of `crates/diff/src` Full by default).
- **Mutation testing is suspended** (sprint v4.1): no task runs it. Catch-up file list: `crates/diff/src/{facts,invariants,check,report}.rs` (Full), `crates/diff/src/rust/{parse,mod}.rs` (Std). Each test group below still names one wrong case tried once (invert, wrong value) and seen failing, reported in the PR ("wrong case tried").
- Delivery: **one code PR**, draft then ready, commits per task, `scripts/ci.sh` green before push. No `ci-change`, no foundation amendment, no new dependency.
- Task status goes in `state.json` `tasks` as the work proceeds.

## Tasks

| Task | Content | Files | Zone | Depends | Size (min) |
|---|---|---|---|---|---|
| T-1 | Additive facts: `Typed`, `Extraction.calls`, `Extraction.typed`; `check::run` merges the two streams | `facts.rs`, `check.rs` | Full | none | S (10) |
| T-2 | `Rule` enum, keys `never_calls`, `never_typed_as`, `values_named`; exclusivity; refusal texts; fix the ST-22 tests that name the old strings `[DA F-3]` | `invariants.rs` | Full | T-1 | M (30) |
| T-3 | Reader walk: path calls (incl. `generic_function`), macro calls, token-run and single-identifier calls, `use` names with aliases, typed leaves for fields, parameters, returns (`function_item` and `function_signature_item`), `let`, `const`, `static` `[DA F-1, F-2]` | `rust/parse.rs` | Std | T-1 | M (45) |
| T-4 | `read_crate`: two passes, `uses` before calls `[DA F-8]`; alias splice then resolve; prelude macros; conflict rule first-wins `[DA F-5]`; build `Typed` | `rust/mod.rs` | Std | T-3 | S (20) |
| T-5 | `violations` per `Rule`, dedup key with `rule` and `found`; `Violation.rule/found`, `imports` optional; schema add-only; schema check on a real report of each family `[DA F-6]` | `check.rs`, `report.rs` | Full | T-1, T-2 | M (25) |
| T-6 | Acceptance and doc: library tests on the case matrix, permutation property with new facts, CLI test, dogfood rule, `docs/diff-check.md` (keys, what is a call, limits), update literal strings `[DA F-3]` | `crates/diff/tests/rules.rs`, `rust_reader.rs`, `determinism.rs`, `crates/cli/tests/diff.rs`, `.arbitre/invariants.toml`, `docs/diff-check.md` | tests, doc | T-2 to T-5 | M (25) |

Total ≈ 155 min. T-2 and T-3 can run in parallel after T-1 (different files); T-4, T-5 follow; T-6 last.

### T-1: Additive facts
- **Réf**: RG-ST23-2, 3, 4, D-6; AC-3.4.
- **Description**: `facts.rs`: `pub struct Typed { at: Location, from: QName, name: String, ty: QName }` (derives as `Reference`); `Extraction` gains `calls: Vec<Reference>` and `typed: Vec<Typed>`. `check::run` extends its merge loop with the two vectors. No other type or the trait is touched.
- **Completion**: `cargo check --workspace` green; every ST-22 test unchanged and green (the fake reader builds `Extraction` with `..default()` or literal: if a literal, it gains `..Extraction::default()`, the only edit allowed in ST-22 tests here).
- **Test (can fail)**: none of its own (structure); covered by T-5. 

### T-2: Rules in the invariants file
- **Réf**: RG-ST23-1; UX § Refusals; cases 21, 22; A-6; INV-ST23-3.
- **Description**: `Rule { Imports(Vec<QName>), Calls(Vec<QName>), Typed { words, types } }`; `Invariant.rule`. Parser: count rule keys present (`never_imports`, `never_calls`, `never_typed_as`; `values_named` counts toward `never_typed_as`); 0 → "no rule (expected one of: …)", > 1 → "more than one rule (a, b)", half pair → needs-message. `never_calls` entries: `module_name` then ≥ 2 segments and `entry_ok`; `never_typed_as` entries: `module_name` + `entry_ok`; words: ASCII alphanumeric, non-empty. Known-keys list and messages updated. Edits to existing tests, listed: the unknown-key example `never_calls` → `never_exports` (L515); the two exact messages (L515, L516); `.never_imports` accessors (L465).
- **Completion**: one test per refusal text with exact `line:column`; a valid file with the three families parses; ST-22 tests otherwise untouched.
- **Wrong case tried**: accept two rules (drop the exclusivity check) and see the "more than one rule" test fail; accept `rust:unwrap` and see D-1's test fail.

### T-3: Reader walk (Std)
- **Réf**: RG-ST23-3, 4; cases 1 to 20, 28 to 31 `[DA F-1, F-2]`.
- **Description**: new methods on `Walker`, not flags in `visit`: `call(n)` for `call_expression` (function: identifier, scoped_identifier, or `generic_function.function`) and `macro_invocation` (`macro` path); `scan_tokens` also emits `a::b(` runs and single-identifier candidates not preceded by `.` or `fn`; `use_leaves` records `(module, name, segs)` with the `as` alias; `typed(n)` for `field_declaration`, `parameter` (plain identifier pattern), `function_item` / `function_signature_item` return type, `let_declaration` with `type`, `const_item`, `static_item`: one `RawTyped` per leaf (`type_identifier`, `primitive_type`, scoped type paths). `FileFacts` gains `calls`, `uses`, `typed`.
- **Completion**: unit tests in `parse.rs` on literal `FileFacts` for each form (full path, turbofish, macro, token run, bare token candidate, alias, glob skipped, each binding kind, nested `Option<f64>` giving two leaves); exact byte offsets.
- **Wrong case tried**: drop the `.`-preceded exclusion (a method call becomes a call candidate) and see the method test fail.
- **Cut line** `[DA F-4]`: past 50 min, cut in this order into named follow-ups: (1) `let`/`const`/`static`/return bindings, (2) bare token candidates, (3) prelude macros. Never cut: path calls, alias, fields, parameters.

### T-4: Resolution and facts (Std)
- **Réf**: RG-ST23-3, 4; cases 2 to 5, 7, 13, 28, 29, 32 `[DA F-5, F-8]`.
- **Description**: `read_crate`: first pass collects every file's facts (`uses` per module); second pass resolves each raw call: first segment ∈ module's `uses` → splice leaf path, `resolve(code=false)`; else `resolve(code=true)`; bare prelude macro → `["std", name]` unless a `use` binds that name; unresolved dropped. Conflicting `use` names in one module: first by offset wins. Builds `Reference` into `calls` and `Typed` into `typed` (`from` = `full(module)`, `ty` as written).
- **Completion**: through the public `Reader::read` (as `rust_reader.rs`): `use` after call (case 5), alias (4), local function (13), bare token call kept with a `use` and dropped without (28, 29), conflicting aliases first-wins (32); `refs` output identical to ST-22 on the ST-22 fixtures (INV-ST23-2).
- **Wrong case tried**: resolve calls in one pass (use-after-call case) and see case 5 fail.

### T-5: Match and report
- **Réf**: RG-ST23-2, 4, 5; cases 1, 10, 14 to 17, 20, 23, 33; INV-ST23-2, 4.
- **Description**: `violations` matches `Rule::Imports` on `references` (unchanged behaviour), `Rule::Calls` on `calls`, `Rule::Typed` on `typed` (word of `name` split on `_`, lowercase, vs `words`; `types` covers `ty`); key `(at, invariant, rule, found, from, description)`. `Violation { rule, found, imports: Option<String>, … }`; `to_value` writes `imports` only for imports; schema: `rule`, `found` required, `imports` optional.
- **Completion**: library tests on in-memory snapshots with literal `file:line:column`, `rule`, `found` for each family; an ST-22 file gives the ST-22 violations plus `rule: never_imports` (case 23); both-entries-cover gives one violation (33); report validates against `output_schema()` through the core's schema check for one violation of each family `[DA F-6]`.
- **Wrong case tried**: match `Typed` words by substring (`amounts` flagged) and see case 15's negative fail; drop `rule` from the dedup key and see two families on one location collapse.

### T-6: Acceptance, dogfood, docs
- **Réf**: cases 21 to 27; AC-3.3 to 3.5.
- **Description**: `crates/diff/tests/rules.rs` runs the matrix end to end through `check_snapshot` (violation, respect, and refusal for each family); permutation property in `determinism.rs` extended with call and typed fixtures; suspect, unreadable + bypass for a `never_calls` invariant (cases 24, 25). `crates/cli/tests/diff.rs`: temp git repository with one violation of each family, exit 1 and the fields; dogfood: `.arbitre/invariants.toml` gains `no-process-exit` (`from = rust:arbitre_diff`, `never_calls = [rust:std::process::exit, rust:std::dbg]`; verified clean by grep: no `dbg!` nor `process::exit` in `crates/diff/src`), assertion `counts.invariants: 3`, `suspect: 0`. Before editing, grep `crates/**/tests` and `docs.rs` for the old message strings and `counts.invariants` and record the list `[DA F-3]`. `docs/diff-check.md`: the new keys with the UX example, what counts as a call, the limits (methods, globs, shadowing, aliases of types, per-module `use`, `cfg(test)` code, no inference of untyped values), AMB-14 stated.
- **Completion**: `scripts/ci.sh` green; the dogfood run prints exit 0 (pasted in the PR body); the PR body lists the wrong cases tried, the A-1 to A-6 defaults, and the mutation catch-up file list.

## Execution order
T-1 → (T-2 ∥ T-3) → T-4 → T-5 → T-6. One PR.

## Follow-ups named (not in this story)
1. Python reader (A-1), after ST-29, optional. 2. `must_be` positive type form (A-4). 3. Glob-import calls (A-5). 4. Method-name rules. 5. Items cut by the cut line, if any.

## Risks
- `parse.rs` density (F-4): mitigated by new methods and the cut line.
- Tests naming old strings (F-3): listed and edited, nothing else.
- Output consumers: none yet; ST-24 reads the new shape (A-3).
