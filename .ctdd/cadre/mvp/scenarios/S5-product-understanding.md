# S5 — Product understanding

[Scenarios](README.md) · Development and rehearsal only, never scored. Real data, read-only.

## Objective and question

The pilot comes back to the project after several weeks. *"How does Anvil stop an agent that does not stop, why that way, which rules guard it, where is it implemented, and what was never recorded?"* The scenario checks navigation across what exists and that gaps are shown as gaps.

## Initial data and provenance

Real, fixture `F-ANVIL`: this repository at the MVP freeze and a read-only copy of the pilot's store. The concept is the **executor lease and the stop of a process group**. What exists today (checked on `225e5c23`):

| Source | What it holds | Path |
|---|---|---|
| Story and specs | ST-37 cycle documents; RG-ST37-3.1 "SIGTERM, 5 s grace, SIGKILL", stop only while the lease is held | `.ctdd/stories/ST-37/` |
| Decision record | Lease as a lock on the output file, no PID file, no heartbeat; stop by group only while held; known limit: a command that daemonizes can outlive the lease (case 17) | `docs/decisions/ST-37-executor.md` |
| Code | `Lease::take`, `probe`, `stop_group`; `STOP_GRACE_SECS = 5` | `crates/agents/src/lease.rs`, `exec.rs` l.17 |
| Tests | Probe and lease tests | `crates/agents/tests/lease.rs` |
| Later use | A reuses the lease for launches (RA-S2); state diagrams of A's machines (Mermaid) | `.ctdd/cadre/mvp/cycle/03-requirements.md`, `04-architecture.md` |
| Diagrams | 20 PlantUML sources, a committed PNG beside 3 of them (`.ctdd/cadre/ctdd-lang/`); `formal/session.puml` (sessions) has none; Mermaid blocks in A's cycle documents | `.ctdd/cadre/formal/`, `kg-model/`, `ctdd-lang/`, `cycle/` |
| Laws | `laws/agents.law`: invariants on cards and refusals on launches (REF-01..03); **no rule on the lease or the stop** | `laws/agents.law` |
| Knowledge | Classes `Decision`, `Concept`, `Convention`, `File`, `Symbol`; relations `Defines`, `Motivates`, `Realizes`, `Supersedes`; actions `anvil.kg.search`, `read`, `context-for`, `lineage` | `crates/memory/src/kg/`, `wiring/kg.rs` |

**Not recorded anywhere found:** why the grace is 5 s; whether a law should guard "never signal a group without the lease"; whether the knowledge graph holds a `Concept` for the lease (store content unknown until measured).

## Actors and permissions

Pilot only, reading. No write in this scenario (an edit becomes S1's flow).

## Nominal flow

| # | Action | Engine result | Visible (Knowledge) |
|---|---|---|---|
| 1 | Search "lease" | `anvil.kg.search` results grouped by type (code symbols only as kg `Symbol` nodes), plus document titles and headings matched by C (RC-K2); "full text: not available yet" said under the field | Results with their type and source |
| 2 | Open the concept or, if none, the decision record | Entry with its source and links; if no `Concept` exists, "No knowledge entry: showing documents that mention it" | Register words: fact (code), intent (specs), decision (record), unknown |
| 3 | Open RG-ST37-3.1 in ST-37 specs, then `docs/decisions/ST-37-executor.md` | `repo.file` at the default branch head (XR-17); Markdown rendered with tables, anchor at the rule; document revision and date | Document reader |
| 4 | Open the state diagrams of sessions: the Mermaid block in A's `04-architecture.md`, then `formal/session.puml`; compare with `ctdd-lang/flow.puml` | Sources shown labelled (XR-10); `flow.png` beside `flow.puml`; no image for `session.puml`, and the page says so (XR-18) | Diagram source with its path and commit |
| 5 | Follow "implemented by" to `stop_group` | `repo.file` on `crates/agents/src/lease.rs` at the current head, range of the symbol | Source layer |
| 6 | Look for "why 5 s?" | Nothing found in the sources searched; graph statements and document titles and headings only (RC-K2) | Scoped absence (CX-08): "No justification found in the sources searched: graph, document titles and headings. Full text not searched." The ST-37 record opened at step 3 reads "not stated in this record". Never "not recorded" without its scope |
| 7 | Ask "which rules guard it?" | `law.status` for `agents`: none references the lease | Explicit gap; the pilot can start an S1 flow |
| 8 | Open the history of the decision | Decision record date and its story; `lineage` if kg nodes supersede each other | Versions with dates |

## Degraded variants and counterexamples

| Id | Variant | Expected |
|---|---|---|
| S5-V1 | The store has no kg node for the lease | Documents and code still found; "no knowledge entry" said, not hidden |
| S5-V2 | A document moved or a link is broken | The link reads broken with its target; nothing opens a wrong file |
| S5-V3 | The code changed since the specs | Both shown with their revisions; the difference is not resolved by the UI |
| S5-V4 | The pilot asks for an explanation in natural language | Out of the MVP (Ask Anvil after the study); the page offers search and links only |
| S5-V5 | 390 px | Documents and search readable; diagrams scroll inside their box |
| S5-V6 | A revision that is not a commit of a declared repository, or an image over the size cap | `repo.file` refuses; the page says why, nothing is shown in its place |

## Revisions and transitions

None: read-only. Each item shown carries its revision (commit of the file, store revision of the kg node).

## Responsibilities

| Stream | Delivers |
|---|---|
| C | C.6: Knowledge place, search, entry, document reader (tables, anchors, links), diagram sources and committed images, gaps as words, links to rules, decisions and code |
| A | Cycle documents in the store with their revisions (S-A4), `law.status` per domain |
| B | Decisions and their rationale sources by PR, when the concept was changed by a reviewed PR; `repo.files`, `repo.file` (B.1, XR-17) |
| Knowledge (existing `anvil-memory`) | `anvil.kg.*` actions as they are, no change in the MVP (XR-09); relation words and node provenance deferred (K-2) |

## Allowed and refused actions

Allowed: search, open, follow links, view source. Refused: none needed; no write is offered from Knowledge in the MVP except an explicit "open in the law editor" that leads to S1.

## Acceptance criteria

1. In under five steps from a search, the pilot reaches the rule text, the decision record, the code and the tests.
2. Four distinct wordings (CX-08): *found* (a source answers, named); *not stated in this document*; *none found in the sources searched* (the scope named); *search unavailable* (the source could not be read). "Why 5 s" reads the third; "which law" reads *none found* over `law.status` of every domain. Test fails if the UI shows a guessed reason or an absence without its scope.
3. Every item shows its revision or date.
4. A Mermaid block and a PlantUML file read as labelled sources; a committed image shows beside its source only where one exists (XR-10, XR-18).

## To measure or arbitrate

- Number of kg nodes in the pilot's store for project `anvil` (before the rehearsal).
- Settled 2026-12-20: B owns `repo.files` and `repo.file`, in B.1 (XR-17).
- Settled: labelled sources, no renderer (XR-10); Knowledge read in C.6 on the existing actions (XR-09).

## Fixtures and tests

`F-ANVIL`; a kg fixture with and without a lease concept. Tests: C unit tests on search grouping and gap wording; document reader on ST-37 specs; link resolution; a rehearsal run with the pilot, recorded and not scored.
