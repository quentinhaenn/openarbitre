# Requirements: ST-23, domain-type and forbidden-call rules

Sources: `.ctdd/cadre/history/04_plan_v3.md` § ST-23 (US-14 AC-14.2 and 14.4, US-15 AC-15.4 and 15.5, RG-14.6, INV-63, AMB-14); `.ctdd/cadre/04_plan.md` v4.3 epic 3 (order 2, ≈ 2.5 h, full cycle) and § Voie D (Python extractor placement cut here); `.ctdd/cadre/02_specs.md` RG-14.6, RG-15.3, AMB-14; `.ctdd/stories/ST-22/` (predecessor: fact model, invariants file, check, report).

Names follow the `CONTRIBUTING.md` glossary. New terms: **forbidden call** (`never_calls`), **domain value** (a named binding whose name carries a notion word, `values_named`), **domain type rule** (`never_typed_as`).

## Context

ST-22 gave one rule family: `never_imports`. ST-23 adds the two other families of RG-14.6 to the same file, the same check and the same report: "this code never calls X" and "a value of this notion is never of this primitive type". Zone Core / Full (verdict). Size M. Rust only, as in ST-22; the Python reader is a named follow-up (arbitration A-1).

## User Stories

### US-1: Forbid a call in part of my code
**As** a maintainer, **I want** to declare that a module never calls a function or macro ("the check library never calls `std::process::exit`", "no leftover `dbg!`"), **so that** a PR that adds such a call is reported with the exact file and line, without AI and network.
- [ ] AC-1.1: `never_calls = ["rust:std::process::exit"]` in an `[[invariant]]` with `from`; a call to that function inside `from` is a violation at the first character of the called path, with the invariant's name and description.
- [ ] AC-1.2: The call is seen written fully (`std::process::exit(1)`), through a `use` (`use std::process::exit; exit(1)`, `use std::process; process::exit(1)`, `use … as e; e(1)`), and as a macro (`dbg!(x)`, `std::dbg!(x)`), including in a macro argument.
- [ ] AC-1.3: A call elsewhere, a different function, or a name only imported but never called is not a violation of this rule.
- [ ] AC-1.4: An entry names a path from a crate (at least two segments); `rust:unwrap` (a method name) is refused with a reason, never silently inert.

### US-2: Keep domain values out of primitive types
**As** a maintainer, **I want** to declare that values of a notion ("amount", "price") are never `f32` or `f64` in a module, **so that** money is never a float again, and the violation shows where.
- [ ] AC-2.1: `values_named = ["amount"]` with `never_typed_as = ["rust:f64"]`; a struct field, function parameter, annotated `let`, `const`/`static`, or function return named with the word `amount` (`amount`, `total_amount`, `Amount`) and typed `f64` is a violation at the type's first character. Words are split on `_` and case is ignored (arbitration A-4).
- [ ] AC-2.2: A forbidden type nested in a written type counts (`Option<f64>`, `&f64`, `Vec<f64>`); `Money`, `u64` or a name without the word do not.
- [ ] AC-2.3 (AMB-14): The detection criterion is the *declared* type and the binding's *name*: no inference. A value with no written type (`let amount = 1.5;`) is not seen; this is documented, not hidden. Python (unannotated) is settled in the follow-up.

### US-3: One file, one report, same exactness as ST-22
**As** a maintainer who already uses `never_imports`, **I want** the new rules in the same file and the same report, **so that** nothing I learned changes.
- [ ] AC-3.1: An invariant carries exactly one rule: `never_imports`, `never_calls`, or `never_typed_as` with `values_named`. Two rules, none, a half pair, an empty list, a wrong language, or a bad word refuse the **whole file** with line and column, as in ST-22 (AC-14.3).
- [ ] AC-3.2: Every violation of every rule carries invariant, description, file, line, column (AC-15.4/15.5); the report says which rule and what was found.
- [ ] AC-3.3: Suspect, unreadable-in-scope (with bypass), not-checked, determinism by permutation, exit codes and `from` scoping behave exactly as for imports.
- [ ] AC-3.4 (completion criterion): the new families are added without reshaping the ST-22 facts: `Reference`, `QName`, `Location`, `Scope`, `Snapshot` and the `Reader` trait are unchanged; the new facts are additive fields of `Extraction`. Every ST-22 test passes unchanged except the three that name the old rule list (plan T-2, T-6).
- [ ] AC-3.5: OpenArbitre checks itself with one new `never_calls` rule (dogfooding), exit 0.

## Global business rules
- No AI, no network, no execution of the repository (RG-15.1).
- A false alarm is allowed when documented and visible; a rule that can never fire is not (AC-1.4).
- The file format stays `format = 1`; new keys are add-only. An older arbitre refuses them by name ("unknown field").

## Out of scope
- Python and every language other than Rust (follow-up, A-1). A positive form "must be `Money`" (`must_be`), method calls (`x.unwrap()`), glob imports (`use std::process::*`), local shadowing, type aliases (`type Price = f64`), transitive calls: all named limits in `docs/diff-check.md`, each a possible follow-up.
- Base-versus-head comparison and CI (ST-24).

## Hypotheses
- H-1: Quentin's arbitration of 2026-11-03 holds (Rust first); the plan v4.3 has no Python story, so A-1 proposes one.
- H-2: Money-as-float is the motivating case; `values_named` by word is enough for it.

## Arbitrations
See `arbitrations.md` (A-1 to A-6). Defaults taken, pending Quentin.
