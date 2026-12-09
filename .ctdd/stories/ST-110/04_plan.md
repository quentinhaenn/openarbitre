# ST-110: plan

One PR. The owner session writes the red tests per task (skeleton = stubs returning `todo!()`-free empty defaults so tests compile and fail), then ONE fresh coder makes the epic green. Wrong case per task is listed.

## T-1 Crate, move, boundary
Brief: rules AC-1, AC-5. Files: `Cargo.toml` (workspace member via `crates/*`, no edit), `crates/codegraph/{Cargo.toml,src/lib.rs}`, `git mv crates/diff/src/rust/{parse.rs,cargo.rs,structure.rs}` into `crates/codegraph/src/rust/`, `crates/diff/src/rust/mod.rs` (adapter), `crates/diff/Cargo.toml` (drop tree-sitter deps, add `arbitre-codegraph`), `.arbitre/invariants.toml`. Reuse: the existing `FileFacts`/`RawCall`/`RawUse` types as they are; do not rewrite the walk. Cargo.lock: regenerate per CONTRIBUTING.
RED TESTS: none new, by design (pure move). The guard is the existing `crates/diff/tests/rust_reader.rs`, `extract_facts.rs`, `dogfood.rs` (dogfood runs `diff check` on the repo and fails if `arbitre_codegraph` imports an `arbitre_*` crate). Wrong case: add `use arbitre_core::Value;` in codegraph, dogfood must go red.

## T-2 Symbols
Brief: AC-2, AC-4. File: `crates/codegraph/src/{model.rs,rust/symbols.rs}`, tests `crates/codegraph/tests/rust_symbols.rs`. Reuse: the tree-sitter walk and `is_pub` of the moved `structure.rs`; `sha2` from the workspace.
RED TESTS (`rust_symbols.rs`):
- `symbols_of_a_small_file`: `pub struct Block { pub id: u32 }
pub fn reconcile(a: &Block) -> u32 { a.id }
fn helper() {}` gives `[(Struct,"Block",Pub,lines 1-1), (Fn,"reconcile",Pub,2-2), (Fn,"helper",Priv,3-3)]`.
- `skeleton_drops_body_keeps_doc`: `/// Adds.
pub fn add(a: i32) -> i32 { a + 1 }` skeleton is exactly `/// Adds.
pub fn add(a: i32) -> i32`.
- `struct_skeleton_keeps_fields`: `pub struct P { pub x: u8 }` skeleton is `pub struct P { pub x: u8 }`.
- `attributes_are_in_the_skeleton`: `#[ignore]
#[test]
fn t() {}` skeleton starts `#[ignore]
#[test]
fn t()` (ST-117 relies on it).
- `body_hash_ignores_comments_and_spaces`: `fn f() { 1+2 }` equals `fn  f() {
 // c
 1 + 2 }`; differs from `fn f() { 1+3 }`.
- `body_hash_is_64_lowercase_hex`: length 64, chars in `[0-9a-f]`.
- `impl_methods_have_type_scoped_paths`: `struct Z; impl Z { pub fn union(&self) {} }` has a Fn with local path `["Z","union"]`.
- `pub_crate_is_not_pub`: `pub(crate) fn g() {}` vis is `PubCrate`.
- `cfg_test_flag_is_exact`: `#[cfg(test)] mod t { fn a() {} }` a.is_test true; `#[cfg(all(test, unix))] mod u { fn b() {} }` b true; `#[cfg(any(test, unix))] mod w { fn d() {} }` d false; `#[cfg(not(test))] mod v { fn c() {} }` c false; `#[doc = "cfg(test)"] fn e() {}` e false.
- `broken_file_keeps_what_parsed`: `fn ok() {}
fn broken( {` returns `ok` and `error` is `Some((_, _))` with offset >= 10.
Wrong case: make `is_test` a substring match; `cfg_test_flag_is_exact` must fail on `doc`.

## T-3 Edges
Brief: AC-3. Files: `crates/codegraph/src/rust/edges.rs`, tests `crates/codegraph/tests/rust_edges.rs`. Reuse: `RawCall`/`RawUse`/`RawTyped` from the moved parse; handle `macro_definition` by `scan_tokens` on its body (replace the `Skip` at the old `parse.rs:231`, ignore `$name` metavariables).
RED TESTS (`rust_edges.rs`), edges written `(from, to, kind)`:
- `alias_import_is_resolved`: `use a::b::C as D;
fn f(x: D) {}` has `("", "a::b::C", Imports)` and `("f", "a::b::C", UsesType)`.
- `macro_rules_body_calls_are_edges`: `macro_rules! m { () => { helper() } }
fn f() { m!() }` has `("m","helper",Calls)` and `("f","m",Calls)`.
- `metavariable_is_not_a_call`: `macro_rules! m { ($x:expr) => { $x() } }` has no Calls edge from `m`.
- `trait_impl_edge`: `impl Display for P {}` has `("impl Display for P","Display",Implements)` and `("impl Display for P","P",UsesType)`.
- `tested_by_and_tags`: `fn add() {}
// CTDD: RG-12
#[test]
fn adds() { add(); }` has `("add","adds",TestedBy)` and node `adds` tags `["RG-12"]`.
- `non_test_caller_is_not_tested_by`: `fn add() {}
fn run() { add(); }` has no TestedBy.
Wrong case: keep `Skip` for `macro_definition`; `macro_rules_body_calls_are_edges` must fail.

The coder receives: `04_plan.md`, the stubs, the three red test files and the moved diff tests; the instruction "make these green without touching a test; moved diff tests stay green; stop and report a wrong test".
