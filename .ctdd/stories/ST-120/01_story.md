# ST-120: knowledge graph v2, model and validation (chantier 3)

Specs: `.ctdd/cadre/kg-model/kg-model.md` sections 2 to 7. Pilot decisions and devil's advocate fixes: `.ctdd/cadre/refonte-3-epics.md`.

## Need
The memory stores typed knowledge as facts (nodes, triples, traces) and refuses, before writing, any single fact the model forbids. Who may read or write which scope follows from the typed principal.

## Acceptance criteria
- AC-1 The TBox of `kg-model.md` 3.1 to 3.3 is code: one enum of classes (stored and referenced), one `Polarity`, one table of relations with domain, range and characteristics. No other class or relation exists.
- AC-2 A scope is `(environment, Option<project>)`; the environment is always explicit. A node fact holds class, scope (never changed: INV-KG-2), statement (1 to 2000 characters), `polarity` (Finding, Hypothesis: required, INV-KG-5), `name` (Concept: 1 to 64, normal form) and `by`. A triple fact holds `(s, p, o)`, the scope of both ends, the revision of the subject's code anchors and `by`. A trace fact (`withdrawn` or `restored`, `by`) is appended per change, never rewritten. `by` is `pilot`, `cli`, `agent:<session>` or `system`, from the principal: the store's author loses the session.
- AC-3 Referenced ids parse and print in one form: `sym:<repo>:<project-wide symbol id>` (codegraph's `rust:..` / `ts:..` id, which may hold `::` and spaces), `file:<repo>:<path>`, `repo:<repo>`, `slot:<id>`, `spec:<id>`, `project:<name>`; anything else is refused.
- AC-4 `validate(batch, facts)` is pure and refuses, with one error id per rule: wrong class at either end of a relation; missing or extra polarity; `violates` from a positive Finding (INV-KG-6); a Finding left without `concerns` by the batch, including by an `unlink` of its last one (INV-KG-7); a triple across environments or across two projects (INV-KG-1, 3); `supersedes` between classes (INV-KG-8, class part); a symmetric triple not in canonical order (INV-KG-10); a duplicate `(s, p, o)` (INV-KG-12); a triple with no stored end (INV-KG-14); a Concept name already active in its scope (INV-KG-13, name part). Graph constraints (cycles, functional, one active) are ST-121's, inside the write's transaction.
- AC-5 `R(c)`: `Pilot` reads and writes every scope of the environment; `LocalCli` reads every scope and writes only a scope named in the call; `Agent{session: Some}` bound to project P reads P and the environment and writes P only; `Agent{session: None}` and `UntrustedClient` read and write nothing. A write outside `R(c)` is refused before validation.
- AC-6 A valid batch is written in one store transaction (all or none).
