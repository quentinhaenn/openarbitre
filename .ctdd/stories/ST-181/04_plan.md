# ST-181 plan

- T-1 `crates/prs/src/triage.rs` (pure, no dependency): `Zone`, `Difficulty`, `strictest`, `crates_touched`, `difficulty`, `group`, `Key` + `compare`.
- T-2 `crates/diff`: `zones::declared_zone` (full list, else covering pattern, else `None`), `base_zones(root, sha)` (reuses `zones_of_tree` + `with_list`).
- T-3 `crates/cli/src/wiring/prs_triage.rs`: `with_triage` annotates and sorts the rows of `prs.list`, called by `call.rs::execute` before the schema check (the module `prs` only sees its own store namespace, the clone registry and summaries are in `diff`'s). `diff.rs` gives `clone_of` and `decision_count`. Zones cached per (clone, base) within one read. `prs.rs::pr_props` declares the fields, optional.
