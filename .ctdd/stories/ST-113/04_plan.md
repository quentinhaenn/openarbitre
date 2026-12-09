# ST-113: plan

Fixture project for all tests, written in the test file as `FileIndex` built through `extract`: `a.rs` in crate `fx`: `pub struct Block { pub id: u32 }
pub fn reconcile(b: &Block) -> u32 { helper(b) }
fn helper(b: &Block) -> u32 { b.id }`; `b.rs`: `use crate::a::reconcile;
pub fn run() { reconcile(&todo) }
#[test]
fn runs() { run(); }`.

## T-1 Resolve
Brief: AC-1. File: `src/project.rs`. Reuse: moved `cargo.rs` for crate and module path; ST-110 edges.
RED TESTS (`tests/project.rs`): `ids_are_crate_qualified`: ids contain `rust:fx::a::Block`, `rust:fx::a::reconcile`, `rust:fx::b::run`. `calls_resolve_through_use`: edge `rust:fx::b::run -> rust:fx::a::reconcile` Calls. `edge_resolution_kinds_are_literal`: fixture `fx` with `b::run` containing one qualified call `a::reconcile(x)` and one method call `x.len()` (single candidate): the two `Calls` edges carry `resolution == "exact"` and `"heuristic"` respectively (literal strings). `no_type_inference`: `let v = make(); v.len()` where `len` exists on two imported types stays `ambiguous`, never resolved by the type of `make()`. `unresolved_target_is_kept_external`: a call to `todo!` is stored as `ext:todo`, not dropped. `ambiguous_method_is_flagged`: two types with `fn len` and a call `x.len()` gives edge `ambiguous` listing both ids.

## T-2 map and symbol
Brief: AC-2. File: `src/query/map.rs`. RED TESTS (`tests/map.rs`): `map_lists_only_pub_skeletons`: `map("")` equals `"a.rs
  pub struct Block { pub id: u32 }
  pub fn reconcile(b: &Block) -> u32
b.rs
  pub fn run()
"` (helper and runs absent). `map_prefix_filters`: `map("b")` has no `a.rs`. `symbol_ranks_exact_first`: `symbol("run")` returns `[rust:fx::b::run, rust:fx::b::runs]` in that order. `symbol_is_case_insensitive`: `symbol("BLOCK")` finds `rust:fx::a::Block`. `symbol_caps_at_20`: 30 fns named `f1..f30`, `symbol("f")` returns 20. `map_is_smaller_than_source`: bytes of `map("")` < 60% of the fixture source bytes.

## T-3 slice
Brief: AC-3. File: `src/query/slice.rs`; the `read` closure gives file text by path. RED TESTS (`tests/slice.rs`): `slice_of_reconcile`: body is the exact 1-line text of `reconcile`; `skeletons` is `["pub struct Block { pub id: u32 }","fn helper(b: &Block) -> u32"]`; `callers` is `["rust:fx::b::run"]`; `tests` is `["rust:fx::b::runs"]`; `notes` and `rules` are `[]`. `slice_depth_0_has_no_skeletons`: depth 0 gives `skeletons == []`. `slice_unknown_symbol_is_an_error`: returns `Err(Unknown("rust:fx::a::nope"))`. `slice_cap_truncates`: `max_bytes = 20` gives `truncated == true` and body length <= 20.

## T-4 impact
Brief: AC-4. File: `src/query/impact.rs`. RED TESTS (`tests/impact.rs`): `changing_a_type_reaches_callers_and_tests`: `impact(["rust:fx::a::Block"])` symbols `[rust:fx::a::helper, rust:fx::a::reconcile, rust:fx::b::run, rust:fx::b::runs]`, files `["a.rs","b.rs"]`, tests `["rust:fx::b::runs"]`. `leaf_has_empty_impact`: `impact(["rust:fx::b::runs"])` symbols `[]`. `cycles_terminate`: `fn a(){b()} fn b(){a()}`: impact of `rust:fx::a` is exactly `[rust:fx::b]`. `unknown_symbol_is_listed`: result `unknown == ["rust:fx::zz"]`.
Wrong case: follow only Calls in impact; `changing_a_type_reaches_callers_and_tests` fails.

The coder receives: this plan, the stubs, the four test files (they share the fixture helper in `tests/common/mod.rs`).
