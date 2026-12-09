# ST-120: plan

New module `crates/memory/src/kg/` next to the v1 code, which ST-122 removes. Zone Full. Reuse: `arbitre_core::{Principal, Store, LocalChange, normal_form}`, `record::{Scope, Project}` (registry, kept).

### T-1 TBox and ids (AC-1, AC-3)
- Files: `kg/mod.rs`, `kg/tbox.rs` (`Class`, `Polarity`, `Rel`, `fn signature(Rel) -> Signature {domain, range, symmetric, functional, inverse_functional, acyclic, same_class}`), `kg/refs.rs` (`Ref` parse/print).
- RED (`crates/memory/tests/kg_tbox.rs`): every row of `kg-model.md` 3.3 as a literal table compared with `signature` (one assertion per relation); `contradicts` and `complements` symmetric, nothing else; `Ref::parse` round-trips the six prefixes; refuses `sym:` without repo, `file:r1:../x`, `foo:1`, an empty id.

### T-2 Facts in the store (AC-2, AC-6)
- Files: `kg/fact.rs` (`NodeFact`, `TripleFact`, encode to `LocalChange` records of categories `kg-node`, `kg-triple`; decode back; triple id = canonical JSON of `(s, p, o)` as today's `edge_id`).
- RED (`kg_fact.rs`, `SimStore`): a node and three triples written in one `apply_local` decode back equal; a triple's record id equals its `(s, p, o)` key; a batch whose second record fails to encode writes nothing.

### T-3 Validation (AC-4)
- Files: `kg/validate.rs` (`fn validate(batch: &[Fact], facts: &dyn Facts) -> Result<(), Refusal>`, `trait Facts { node(id), has_triple(s,p,o), concept_name_active(scope, name), has_concerns(id) }`).
- RED (`kg_validate.rs`, an in-memory `Facts`): one test per refusal of AC-4 with its error id, each next to the same batch made valid (passes); a batch that adds the Finding and its `concerns` together passes.

### T-4 Reach (AC-5)
- Files: `kg/reach.rs` (`fn readable(p: &Principal, bound: Option<&Project>, env) -> Vec<Scope>`, `fn may_write(p, bound, scope) -> Result<(), Refusal>`).
- RED (`kg_reach.rs`): the four principals of AC-5 by table (read set, write allowed or refused with id); `LocalCli` write without a scope refused.

Coder: Sonnet. Receives the red commit, this plan, `kg-model.md`.
