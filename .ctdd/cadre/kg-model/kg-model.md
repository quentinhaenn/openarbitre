---
title: "Knowledge graph v2: data model"
subtitle: "Chantier 3, memory v2. Draft agreed with the pilot on 2026-12-09, before traversal."
geometry: "a4paper, margin=18mm"
mainfont: "Helvetica Neue"
monofont: "Menlo"
fontsize: 10pt
---

# 1. Scope

This document fixes the data model of the knowledge graph (TBox, ABox, provenance, invariants). Traversal algorithms and their data structures come in a second document. Nothing here is implemented yet; section 8 lists what changes from the current `crates/memory`.

Principle applied throughout: **one source of truth per fact.** An entity that already has an owner (code, plan, C-TDD specs, project registry) is *referenced* by a stable identifier and read from its owner on demand. It is never copied into the knowledge graph.

# 2. Graph

- One knowledge graph per **environment**. Environments are disjoint: no triple ever joins two environments.
- A stored node's **scope** is the pair `(environment, project)`, the project being optional: a node belongs to one project of its environment, or to the environment itself. One store holds several environments (`employer`, `personal`), so the environment is always explicit. The former `global:<environment>` scope is gone.
- A stored fact is a triple $(s, p, o)$: $p$ a relation of the TBox, $s$ and $o$ stored or referenced nodes, **at least one of them stored**; the triple takes the scope of its stored end. A referenced end (symbol, file, slot, spec item, project) is visible at environment level. At most one triple per $(s, p, o)$.
- Every stored node and triple carries provenance annotations (section 5).

# 3. TBox

## 3.1 Classes

![Classes: stored and referenced](classes.png)

| Class | Kind | Source | Identifier |
|---|---|---|---|
| `Decision` | stored | knowledge graph | generated id |
| `Finding` | stored | knowledge graph | generated id |
| `Hypothesis` | stored | knowledge graph | generated id |
| `Convention` | stored | knowledge graph | generated id |
| `Question` | stored | knowledge graph | generated id |
| `Concept` | stored | knowledge graph | generated id |
| `Repository`, `File`, `Symbol` (`CodeAnchor`) | referenced | codegraph | repo; repo + path; repo + `symbol_id` |
| `Rule`, `Invariant`, `Property` (`SpecItem`) | referenced | C-TDD specs (compiled by chantier 4) | spec id (`RG-..`, `INV-..`, ..) |
| `Epic`, `Task`, `Subtask` (`Slot`) | referenced | plan module | plan item id |
| `Project` | referenced | project registry | project name |

`Symbol.kind` is codegraph's kind: module, struct, enum, trait, impl, fn, const, type, macro, interface, component.

## 3.2 Data properties

| Property | On | Type | Rule |
|---|---|---|---|
| `statement` | every stored class | text, 1 to 2000 characters, trimmed | required |
| `scope` | every stored class | `(environment, project or none)` | required, immutable |
| `by` | every stored node and triple | `pilot`, `cli`, `agent:<session>` or `system` | required; written once with the record |
| `name` | `Concept` | text, 1 to 64 characters, normal form | required, unique among active Concepts of one scope |
| `polarity` | `Finding`, `Hypothesis` | `Polarity`: `positive` or `negative` | required, no default; one type shared by both classes |

A `Finding` is observed on code at a revision; a `Hypothesis` is expected, on something that may not exist yet. A negative `Finding` is what the old model called a trap; an anticipated trap is a negative `Hypothesis`. A `Concept` is a notion of the domain (a term, an idea) that knowledge defines or uses; its `statement` is its short description, its definition is the knowledge that `defines` it.

## 3.3 Relations

![Relations between classes](relations.png)

| Relation | Domain | Range | Characteristics | Stored or read |
|---|---|---|---|---|
| `contradicts` | Decision | Decision | symmetric | stored |
| `complements` | Decision | Decision | symmetric | stored |
| `derives_from` | Decision | Decision | acyclic | stored |
| `answers` | Decision | Question | at most one active per Question | stored |
| `raises` | Question | any node | at least one per Question | stored |
| `defines` | Decision, Convention | Concept | at most one active per Concept | stored |
| `uses` | Decision, Finding, Hypothesis, Convention, Question | Concept | | stored |
| `motivates` | Decision | SpecItem | | stored |
| `motivates` | Finding | Decision | | stored |
| `about` | Finding | Decision | | stored |
| `about` | Hypothesis | Decision, Convention, Slot | | stored |
| `confirms`, `refutes` | Finding | Hypothesis | | stored |
| `violates` | Finding | SpecItem, Convention | subject polarity must be negative | stored |
| `concerns` | Decision, Hypothesis | CodeAnchor | | stored |
| `concerns` | Finding | CodeAnchor | at least one per Finding | stored |
| `applies_to` | Convention | Project, CodeAnchor | | stored |
| `realizes` | Slot | Decision | | stored |
| `supersedes` | any stored class | same class | functional, inverse functional, acyclic | stored |
| `imports`, `calls`, `uses_type`, `implements`, `tested_by` | Symbol | Symbol, File | resolution exact, heuristic or ambiguous | read (codegraph) |
| `verifies` | Symbol (test) | Rule | from the test's `RG-` tags | read (codegraph) |
| `part_of` | Slot | Slot | functional, acyclic: a tree, one direction | read (plan) |
| `blocks` | Slot | Slot | inverse `blocked_by`, read backwards, never stored | read (plan) |
| `refines`, `complements` | Slot | Slot | between two plan items: owned by the plan module (later, when a use needs them) | read (plan) |

`supersedes` is versioning (a corrected statement replaces the old one); `derives_from` is a domain link (a decision follows from another). They are never interchangeable.

A symmetric triple is stored once, subject id lower than object id.

# 4. ABox example

![An instance](abox.png)

# 5. Provenance

Every stored node and triple carries:

| Annotation | Meaning |
|---|---|
| `by` | the writer, from the typed principal of chantier 1: `pilot`, `cli`, `agent:<session>`, `system`. A field of the record: the store's write log keeps only a coarse author and loses the session. `Pilot` is granted only with proof, so no separate `verified` flag |
| `at` | hybrid logical clock stamp of the record's first write (store metadata); indexed |
| `revision` | for each code anchor of the subject: `body_hash` of a Symbol, blob hash of a File, at write time |
| `scope_s`, `scope_o` | scope of both ends (triples only), copied from the nodes (INV-KG-2 makes the copy safe) |

Indexes: by `at`, by session, by `(node, scope of the other end)` for traversal.

A session is not a node: its only relation would be "produced", which is provenance. What a session *read* is telemetry, out of this model and later.

# 6. Derived states

States are computed from triples and sources, never stored.

| State | Of | Rule |
|---|---|---|
| active | stored node | its latest trace record (`withdrawn` or `restored`, append-only, one record per change) is not a withdrawal, and no active `supersedes` points at it |
| confirmed, refuted, open | Hypothesis | a `confirms` triple, a `refutes` triple, neither (both: a contradiction, raised as a Question) |
| answered, open | Question | an active `answers` triple, or none |
| fresh, to recheck | node with code anchors | every anchor's current hash equals its `revision`, or one differs |
| unresolved | node with references | a referenced identifier no longer resolves (symbol renamed or deleted, spec item or slot removed); treated as *to recheck*, never deleted or hidden |

# 7. Validation and invariants

Validation is closed and happens at write: a triple whose subject or object class does not match its relation is refused. Nothing is inferred from domains or ranges. The TBox changes only through a `Question` answered by the pilot.

The store syncs across devices: two valid writes can violate a constraint once merged (functional relation, acyclicity, both `confirms` and `refutes`). Such a violation is raised as a `Question` to the pilot.

| Id | Invariant |
|---|---|
| INV-KG-1 | No triple joins two environments. |
| INV-KG-2 | The scope of a stored node never changes. Promotion copies; it never moves. |
| INV-KG-3 | No triple joins two different projects. Project to environment and environment to project are allowed. |
| INV-KG-4 | A triple with an end the caller may not read is absent for that caller: not listed, not traversed, not counted. |
| INV-KG-5 | `polarity` is present on every Finding and Hypothesis, of type `Polarity`. |
| INV-KG-6 | `violates` has a negative Finding as subject. |
| INV-KG-7 | Every Finding has at least one `concerns` triple. |
| INV-KG-8 | `part_of` forms a forest; `supersedes` and `derives_from` have no cycle; `supersedes` joins two nodes of one class. |
| INV-KG-9 | A referenced entity is never stored; only its identifier appears in a triple. |
| INV-KG-10 | A symmetric relation is stored once, in canonical order. |
| INV-KG-11 | States of section 6 are never stored. |
| INV-KG-12 | At most one triple per `(s, p, o)`. |
| INV-KG-13 | A Concept has at most one active `defines`; its `name` is unique among the active Concepts of its scope. |
| INV-KG-14 | A triple has at least one stored end. |

# 8. What changes from the current `crates/memory`

| Today | Model v2 |
|---|---|
| `kinds[]` field on a note, plus `kind_of` triples to class *names* | one class per stored node |
| classes finding, decision, trap, convention, file/component, session, gesture | Decision, Finding (trap merged, `polarity`), Hypothesis, Convention, Question; file, session, gesture leave the stored classes |
| one node per file *per scope*, id hashed from scope and path | a referenced `File` or `Symbol`, one per environment, read from codegraph |
| open world: unknown names flagged "untyped" | closed validation at write |
| `provenance` relation from a non-class `attestation` | provenance annotations on every node and triple |
| `derived_from` used for corrections | `supersedes` |
| questions to the pilot as a separate record type | `Question` nodes, answered by `answers` |
| `global:<environment>` scope | environment level = no project |

# 9. Settled after review

- A milestone is a planned date of a Slot, held by the plan module; no class. It becomes a class only if notes must attach to it.
- A `Question` names what it is about with `raises` (at least one).
- `derives_from` transitivity: settled per traversal usage in the traversal document.
