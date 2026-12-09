# ST-120: plan

New module `crates/memory/src/kg/` (`no_std`, no I/O: the crate's contract) next to the v1 code, which ST-123 removes. Zone Full. Reuse: `arbitre_core::{Principal, Store, LocalChange, normal_form}`; `record::Project` (registry, kept). Do not reuse `record::Scope` (it carries the v1 `GLOBAL` sentinel): `kg::Scope { environment, project: Option<String> }`.

### T-1 TBox and ids (AC-1, AC-3)
- Files: `kg/mod.rs`, `kg/tbox.rs` (`Class`, `Polarity`, `Rel`, `fn signature(Rel) -> Signature {domain, range, symmetric, functional, inverse_functional, acyclic, same_class, one_active_in}`), `kg/refs.rs` (`Ref` parse/print).
- RED (`crates/memory/tests/kg_tbox.rs`): every row of `kg-model.md` 3.3 as a literal table compared with `signature`; `contradicts` and `complements` the only symmetric relations; `Ref` round-trips the six prefixes, including `sym:r1:rust:arbitre_diff::checkout::read_tree` and `sym:r1:rust:c::impl Trait for Type`; refuses `sym:` without repo, `file:r1:../x`, `foo:1`, an empty id.

### T-2 Facts in the store (AC-2, AC-6)
- Files: `kg/fact.rs` (`NodeFact`, `TripleFact`, `TraceFact`, `By`; encode to `LocalChange` records of categories `kg-node`, `kg-triple`, `kg-trace`; decode back; triple id = canonical JSON of `(s, p, o)`).
- RED (`kg_fact.rs`, `SimStore`): a node, three triples and a trace written in one `apply_local` decode back equal, `by` included; a triple's record id equals its `(s, p, o)` key; with `SimStore::full_after(2)` a batch of four changes writes none of them; `By::from(&Principal)` gives the four literal forms.

### T-3 Validation (AC-4)
- Files: `kg/validate.rs` (`fn validate(batch: &[Fact], facts: &dyn Facts) -> Result<(), Refusal>`; `trait Facts { node(id), has_triple(s, p, o), concept_name_active(scope, name), concerns_count(id) }`, implemented in tests by a map and by ST-121 on the index).
- RED (`kg_validate.rs`): one test per refusal of AC-4 with its error id, each beside the same batch made valid (passes); a batch adding a Finding and its `concerns` together passes; unlinking a Finding's only `concerns` is refused, unlinking one of two passes.

### T-4 Reach (AC-5)
- Files: `kg/reach.rs` (`fn readable(p, bound: Option<&Project>, environment) -> Vec<Scope>`, `fn may_write(p, bound, scope) -> Result<(), Refusal>`).
- RED (`kg_reach.rs`): the five principals of AC-5 by table (read set, write allowed or refused with its id); `LocalCli` write without a scope refused.

Coder: Sonnet. Receives the red commit, this plan, `kg-model.md`.
