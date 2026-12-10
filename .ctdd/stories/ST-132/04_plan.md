# ST-132: plan

Zone Full for `crates/ctdd`; `crates/codegraph` keeps its zone; CLI wiring Gen. Owner writes skeleton and red tests of every task in one commit; one fresh coder. Order T-1 to T-5.

### T-1 codegraph members and law tags (AC-1)
- Files: `crates/codegraph/src/model.rs` (`members: Vec<String>` on `SymbolNode`), `src/rust/symbols.rs` (fields, variants; tag filter at l.155), `src/ts/symbols.rs` (tag filter at l.169), `src/cache.rs` (field stored), `src/lib.rs` (`EXTRACTOR_VERSION` + 1), `crates/codegraph/tests/` (new cases in the existing symbols test files).
- RED:
  - `struct_members_are_its_fields`: `pub struct Quote { pub final_price: u64, cost_price: u64 }` gives `members == ["final_price", "cost_price"]`.
  - `enum_members_are_its_variants`: `enum State { Closed, InProgress(u8), ToValidate { x: u8 } }` gives `["Closed", "InProgress", "ToValidate"]`.
  - `law_tags_are_read`: `// CTDD: REF-04, RG-9-1, INV-01, TMP-2` above a test gives `["REF-04", "RG-9-1", "INV-01", "TMP-2"]`; `// CTDD: FOO-1` gives `[]`; the same cases in TypeScript.
  - `members_survive_the_cache`: a round trip through the cache keeps `members`.

### T-2 Port and resolution (AC-2, AC-3)
- Files: `crates/ctdd/src/symbols.rs` (trait, `Sym { id, kind, members }`), `tests/common/fake.rs` (`FakeSymbols`), `src/resolve.rs`, `tests/resolve.rs`.
- Reuse: ST-131 `Sorts`.
- RED (`tests/resolve.rs`, `FakeSymbols` holding `Quote{final_price, cost_price}`, `Profile{Employee, Management}`, `fn price`, `const AUTHORIZATION_REQUIRED`, and for ambiguity two `fn total` in two modules):
  - `pricing_resolves_exactly`: `quote` to `rust:pricing::Quote`, `quote.final_price` to its field, `authorization_required` to the const, `Employee` to `rust:pricing::Profile::Employee`; all `exact`.
  - `two_candidates_are_ambiguous_and_listed`: `total` gives `ambiguous` with both ids, sorted.
  - `a_missing_name_is_an_error_or_a_warning`: `stock_service` absent gives `missing` as error, and as warning when `code_written == false`.
  - `no_alias_no_fuzz`: `work_item` does not find `WorkItems` nor `Chantier`.
  - `builtins_are_not_looked_up`: `length(note)` asks the port nothing for `length` (the fake counts lookups).
  - `enum_mismatch_both_ways`: law members `{Closed, Open}` against variants `{Closed, InProgress}` give `enum_mismatch` naming `Open` (law only) and `InProgress` (code only).
  - `sort_against_code`: a `bool` path on a `u64` field gives `sort_mismatch`.

### T-3 Traceability and drift (AC-4, AC-5)
- Files: `crates/ctdd/src/trace.rs`, `tests/trace.rs`; `crates/agents/src/sheet.rs` (law ids beside `RG-` in `- Rules:`), `crates/agents/tests/` (sheet case). `crates/agents` gains no dependency.
- RED (`tests/trace.rs`):
  - `a_rule_without_a_test_is_no_check`: pricing with tags for all but `PROP-01` gives `no_check` on `PROP-01` (error with `phase_skeleton_done`, warning without).
  - `a_tag_for_no_rule_is_unknown`: tag `INV-09` gives `unknown_rule_tag` naming the test.
  - `new_and_changed_rules_must_be_planned`: base `.spec` with `REF-01` at 50%, law at 51% and a new `REF-02`; tasks citing only `REF-02` give `rule_not_planned` for `REF-01`.
  - `an_id_is_unique_in_the_project`: `pricing.law` and `chantier.law` both defining `INV-01` give `duplicate_id` naming both files and lines (L-25). One pass over every law: an insert into a map `id -> (file, line)` returns the earlier location when the id is taken (`BTreeMap::insert`; `no_std` has no `HashMap` without a new dependency).
  - `a_task_citing_no_such_rule`: `- Rules: REF-99` gives `unknown_rule` at the task's line.
  - `drift_is_named_per_rule`: committed `.spec` hash for `REF-01` differs from the law: `spec_drift` on `REF-01` only.
  - `sheet_reads_law_ids` (agents): `- Rules: REF-04, RG-9-1` gives `rules == Some(["REF-04", "RG-9-1"])`; the existing sheet and precheck tests pass unchanged.

### T-4 `.spec` printer and boundary examples (AC-6)
- Files: `src/spec.rs` (print and `parse`), `src/examples.rs`, `tests/spec.rs`, golden `tests/laws/pricing.spec`.
- RED:
  - `pricing_spec_is_the_golden`: printing pricing against `FakeSymbols` equals `tests/laws/pricing.spec` byte for byte (owner writes the golden by hand from lang 8).
  - `examples_per_sort`: `length(note) > 500` gives `in 501`, `out 500`; `discount > 50%` gives `in 51%`, `out 50%`; `price >= 1.50` gives `in 1.50`, `out 1.49`; `age > 15min` gives `in 900001ms`, `out 900000ms`; `x = 3` gives `in 3`, `out 2`, `out 4`.
  - `spec_round_trips`: `print(parse(golden)) == golden`; `parse` of a line with an unknown keyword gives `spec_malformed` with its line.
  - `obligation_per_primitive`: the seven rules of pricing carry `holds`, `refuse_and_unchanged`, `matrix`, `allowed_succeed_others_refused`, `probes_around_deadline`, `holds_on_pairs`, `fallback_holds`.
  - `deadline_probes`: `\expires_in 2h` gives examples `7199999ms`, `7200000ms`, `7200001ms`.
  - `spec_is_stable`: printing twice gives equal bytes; reordering rules in the law gives the same `.spec` (sorted by id).

### T-5 `arbitre law compile` and the agents precheck (AC-7)
- Files: `crates/cli/src/wiring/law.rs`, `law_tests.rs`, `crates/cli/src/wiring/mod.rs` (registration), `crates/cli/src/wiring/agents_chantier.rs` (sheet precheck: cited ids to `ctdd::trace`), `crates/cli/Cargo.toml` (`arbitre-ctdd`), `scripts/lib/graph.py` (`arbitre` may use `arbitre-ctdd`).
- Sheet precheck: the committed `.spec` is read at the work item's stored base commit (`git show <base>:laws/<d>.spec`, `checkout::blob_at`); laws are read at the copy's head. Red test: `agents_chantier_tests.rs` `a_sheet_leaving_a_new_law_rule_unplanned_is_refused_rule_not_planned`.
- Reuse: `arbitre_codegraph::{index_tree, Project}` with the `CACHE` file of `code.rs` (not its `run`, which dispatches `code.*` actions); the action and refusal patterns of `foundation`.
- RED (`law_tests.rs`, temp repository with `laws/pricing.law` and a small crate):
  - `compile_writes_the_spec`: exit 0, `laws/pricing.spec` written, equal to a second run's bytes.
  - `check_fails_on_drift_and_writes_nothing`: law edited after a compile: `--check` exits non-zero, names `spec_drift`, file unchanged.
  - `errors_are_printed_with_line_and_column`: a law with `\foo` prints `laws/pricing.law:3:1 unknown_keyword`.

Checks before push: `cargo fmt --check`, `make crate C=arbitre-ctdd`, `make crate C=arbitre-codegraph`, `make agents`, `make cli`, `make graph`. Wrong case: let `resolve` try a plural; `no_alias_no_fuzz` must fail.

Coder: Sonnet. Receives the red commit, this plan, `lang.md` 7, 8, 9.1.
