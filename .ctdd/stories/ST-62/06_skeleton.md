# ST-62 skeleton

No separate skeleton: the story adds one port and one module, both small. Signatures as built:
- core: `Facet { category, field, normal }`, `FACETS: [Facet; 6]`, `facet_keys(&Facet, &RecordState) -> Vec<String>`, `normal_form(&str) -> String`, `trait RecordIndex { async fn lookup(&self, &Facet, &str) -> Result<Vec<(RecordId, RecordState)>, StoreError> }`, impl for `SimStore`.
- sqlite: `facet.rs` (`ensure`, `upkeep`, `reindex_all`, `lookup`, `rows`), `RecordIndex for SqliteStore`, hooks `facets()`, `rebuild_facets()`.
- memory: `Snap::load_part(store, &[Ev]) -> Option<(Snap, Part)>`, `Snap::plan(.., Option<&Part>)`, `commit` (incremental by default, full when `Ctx::full`), `commit_full`, `Pile::small`, `Out::group_alerts`, `decode_group_alerts`.
