# Arbitrations for Quentin: ST-23

Answers (Quentin, 2026-12-07): A-1, A-3, A-4, A-5, A-6 accepted as recommended (A-6: "it makes fixes easier"); A-2 open, he asked for an explanation, default kept.

Defaults below are taken (recorded in `state.json` as "default (pending Quentin)") and the work continues; a different answer is cheap to apply unless noted.

## A-1 : Where does the Python reader go? (AMB-14, "place of the Python extractor after S4")
- **Question**: ST-22 was Rust only; the plan asked this cycle to cut the Python extractor's place. Plan v4.3 has no Python story.
- **Options**: (a) ST-23 stays Rust only; a named follow-up "Python reader" (imports, path calls, annotated types) is added to epic 3 after "Decisions shown on the PR" (ST-29), optional, ≈ 3 h; (b) fold Python into ST-23 (size L, breaks the M budget); (c) drop Python.
- **Recommendation**: (a). The epic milestone does not need Python; the interview demo on Rust repositories already works. AMB-14 for Python is pre-settled for that story: only **annotated** values are judged; an unannotated one is never flagged and is counted in the report, not hidden.

## A-2 : What does "extension without touching the fact model" allow?
- **Question**: the completion criterion. Calls and typed values are facts the ST-22 model does not carry.
- **Options**: (a) the existing types and the `Reader` trait stay byte-identical; two **additive** fields on `Extraction` (`calls` reuses `Reference`, `typed` is one new struct), `Default` empty so a reader that sees neither (the test fake) changes nothing; (b) encode a call or a type as an import `Reference` (no new field, but every `never_imports` rule would then report calls and type names as imports: wrong).
- **Recommendation**: (a).

**Answer (Quentin, 2026-12-07):** default kept.

## A-3 : Shape of a violation in the report
- **Question**: `Violation` has `imports`, meaningless for a call or a type.
- **Options**: (a) add `rule` and `found`, keep `imports` for `never_imports` only (optional in the schema), add-only; (b) rename `imports` to `found` (reshapes ST-22 output); (c) one field per family.
- **Recommendation**: (a). No consumer reads the output yet (ST-24 will), so (b) is cheap now but contradicts the criterion; revisit with ST-24 if `imports` bothers.

## A-4 : Form of the domain-type rule
- **Question**: RG-14.6 says "of type T, never a primitive". How is a value "of a notion" recognised in a typed language?
- **Options**: (a) by the binding's **name**: a word of the name equals a `values_named` word (`total_amount` yes, `amounts` no); the type is a **forbidden list** (`never_typed_as`); (b) add a positive `must_be = "rust:Money"` (flags every other type, `u64` cents included); (c) a regex on names.
- **Recommendation**: (a). Exact, explainable, no inference. (b) is a follow-up if wanted ("must be" is stricter than the spec's real intent). (c) is an open DSL, deferred (BL-3).

## A-5 : Known limits that can miss a call
- **Question**: method calls (`x.unwrap()`), glob imports (`use std::process::*; exit(1)`), a local `let exit = …` shadow, and type aliases (`type Price = f64`) are not resolved: a method or glob call is a false pass, a shadow a false alarm.
- **Options**: (a) document each in `docs/diff-check.md` and ship; (b) flag a glob import of a module that contains a forbidden target ("possible call"), more alarms; (c) add method-name rules now.
- **Recommendation**: (a), each limit a named follow-up (globs first: the likeliest). A tool that says exactly what it does not see is consistent with ST-22 ("no false pass" was about unreadable files, which stay strict).

## A-6 : A rule key that can never fire
- **Question**: `never_calls = ["rust:unwrap"]` parses but could not match any path call.
- **Recommendation**: refuse entries of fewer than two segments (UX § Refusals), reversible by loosening one check.
