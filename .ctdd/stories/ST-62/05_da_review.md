# ST-62 devil's advocate

1. *The incremental result could diverge from the full one.* Mitigated by sharing the planning code, and by the property test (random sequences, two stores, equality after every step) plus the wrong-case run.
2. *A stale stored alert count drifts.* Every reconcile rewrites it when different; the full pass recomputes it; a record without it forces the full pass. Records received from another device bypass reconcile: the limit is declared in the specs (same as before for the questions, which only a later write used to repair).
3. *A popular undefined name loads all its usages on each touching write.* Ceiling, linear in that name's usages only (a name reaching N authors is promoted or asked and leaves the load set once in the vocabulary). Noted with `ponytail:` in `part.rs`.
4. *Questions, versions, compatible, alert-seen are still read whole.* They grow with pilot decisions, not with pieces; ceiling noted in the decision record.
5. *Another incremental rule for edges into a touched knowledge could miss a pairing relation named in another case.* The filter compares `normal_form(name)` to the tbox relation names, as `contradictions` does.
6. *Facet table write cost.* One delete and a few inserts per touched record in the write transaction; measured in the breakdown.
7. *New port = amendment.* Declared; answered by Quentin (A-1).
