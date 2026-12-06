# ST-62 specs

Rules (RG-ST62-n):

- RG-ST62-1 `RecordIndex::lookup(facet, key)` returns the present records of `arbitre/<facet.category>` whose field holds `key`, by id; for a `normal` facet the key is compared in `normal_form` (trim, lowercase, inner whitespace collapsed). A list field gives one key per string. Facets (`FACETS`): edge `from`, edge `to`, edge `to` normal, edge `name` normal, attestation `knowledge_id`, knowledge `kinds` normal.
- RG-ST62-2 The SQLite index is a table `index_facet_v1` updated in the same transaction as the writes (`apply_local`, `apply`), rebuilt from the log when missing, equal to a rebuild after any sequence of writes. `SimStore` answers by scanning (tests only).
- RG-ST62-3 Incremental reconcile applies to a write whose events are only `Knowledge`, `Trace`, `Attestation`, `Edge`, `Retire`, `Seen`, and whose group record carries `alerts` (or does not exist). Otherwise: full pass.
- RG-ST62-4 Contradictions: the subjects are the touched knowledge, the sources of touched edges, the sources of edges into a touched knowledge when the relation can pair (`contradicts` or single-valued), and the subjects of the open contradiction questions. The pairs are those of the universe made of the subjects' edges and their targets; a question is raised, reopened (new generation) or lifted exactly as in the full pass.
- RG-ST62-5 Promotions: the names are those the write uses (kinds of touched knowledge, names and `kind_of` targets of touched edges and of the edges of touched knowledge) that are well formed and neither in the vocabulary nor refused, plus the keys of open promotion questions. For each name every usage (knowledge by kind with its attestations, edges by name or `kind_of` target with their attestation and source) is read; candidacy, new question, moot and counting authors are those of the full pass.
- RG-ST62-6 Alerts: the grouped title counts `open + alerts`. `alerts` is the count stored in the group record at the last reconcile, minus the alerts of the touched ids before the write, plus those after. Every reconcile writes the new count when it differs. The full pass recomputes it.
- RG-ST62-7 Open count: starts from the open contradiction and promotion questions, minus the lifted and moot ones, plus the new or reopened ones.

Invariant: from a reconciled store, one incremental write leaves it reconciled (the full pass finds nothing to do). Declared limit: records received from another device without a reconcile are caught by the next full pass (`memory reconcile`) or a vocabulary change, not by an unrelated write.
