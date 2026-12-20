# C · Framing 6 — The reference prototype (G)

[Framing index](../README.md) · Open [index.html](index.html) in a browser. It needs no server and makes no network request. The data is fictional: project "Atlas", a document-sharing service; the PR #476 excerpts are public code from this repository; ST-88's phase documents are paraphrased from this repository. Nothing is wired to a store. Every simulated result says so.

**Decided by the pilot (2026-12-19).** G, "the forge holds the book", is the only reference: one interaction model, one design system. **G3 Lamp-lit desk** is the reference treatment; G1 and G2 are its dark and light variants. No new art direction is explored. The materials, grounds, textures, ornaments and motion shown here set a direction, not the final quality: they are refined during implementation and the final polish.

## Files

| File | Role |
|---|---|
| `g-forge-folio.html` | The prototype: four places, the frames, the degraded scenarios |
| `fixtures.js` | One fictional data set: asks, work items and sessions with A's lifecycle, three reports in B's vocabulary, outstanding refusals, the `sharing.law` draft, the Bench, Knowledge (documents, phase documents, decision records, diagrams, graph nodes), the scenarios |
| `kit.css`, `kit.js` | The shared visual language: roles and material tokens, type scale, runes for states and registers, seals, `.law` highlighting, the prototype bar |
| `specimen.html` | Every element of the kit on one page |
| `fonts/` | Cinzel 500, Alegreya, Alegreya Sans (and SC), JetBrains Mono, woff2, 232 KB, with `OFL.txt` |
| `captures/` | 37 screenshots at 1440×900 and 390×844, named `g-forge-folio-<view>.jpg` |

Directions A to F (rounds 1–4) and their screenshots were removed after the choice; they are in git history at `00c61900`, under this folder. Their lessons are in [02](../02-references.md), [04](../04-information-architecture.md) and [05](../05-design-system.md).

## The identity

- **Two materials, one per job.** *Iron* is what you operate: rails, lists, checks, the Bench, the terminal, the verdict bar, the merge line. Flat and dense, in sans and mono. *Vellum* is what you read and judge: a decision, a rule in words, a document. Alegreya, a 64–72 character measure, a Cinzel running head, numbered margin notes.
- **The seam.** A riveted bronze rule where vellum meets iron. The seam, the struck runes and the leaf are the three signs of G.
- **Sobriety.** No knots, no textures by default, no initials, no text under 13 px, no context repeated across columns.

| Treatment (`?t=`) | Chrome | Leaf |
|---|---|---|
| **3 · Lamp-lit desk (reference)** | Forge, one step dimmer | Toned parchment `#ECE5D9`, 860 px at most, text `#1A222A` |
| 1 · Night forge | Forge | Forge surface; vellum by composition only |
| 2 · Day ledger | Parchment, instruments on a stone band | Parchment surface |

Values outside `palette.css` go to arbitration P-5 ([07](../07-breakdown.md)): `#F4EFE6` (code and fields inside the leaf) and `#D5CDC0` (leaf rule), with the stones and bronzes listed there.

## Four places

All URLs are `g-forge-folio.html?t=3&…`.

| Place | Main views |
|---|---|
| **Needs you** | `view=pilot`; snoozed asks still counted `view=pilot&snz=k2,k1`; #37's unrouted clarification `ask=k8` |
| **Work** | `view=work`; projections `projection=pulls` (with #37 and #27, no story); the AT-11 work item with A's lifecycle `item=AT-11` |
| **Laws** | `view=law`, the same surface in edit `view=law&edit=1`; the Bench `eval=1` |
| **Knowledge** | `view=knowledge`; a document `kn=doc:spec`; a phase document `kn=ph:ST-88/02_specs.md`; decisions `kn=dec:ADR-004`, superseded `kn=dec:ADR-002`; a diagram `kn=dia:link-states` (`&src=1` for its source); a graph node `kn=gn:g-ref`; search `kq=grace` |

## The review frame

Every PR review (#33 `ask=k3`, #476 `ask=k2`, #29 `ask=k4`) shows six notions, in order: **Alert** (why it reached you, raised by), **Decision under review** ("Decision n of N"), **Evidence**, **Unexplained changes** (in lines, with Examine and a request that names its target), **Verdict on this decision** (buttons that name their object), **Merge authorisation** (one line from the common A × B verdict, never a verdict). The decision renderer is generic: it draws only what the fixture carries; a specialised view (the #33 permission table) appears only with its data and a provenance line. After accepting the lock on #33 (`ask=k3&demo=accepted`), the receipt says what was accepted, at which head, and what still blocks the merge. `&gate=warn` replaces the evidence gate by a non-blocking warning (C-AR-3, hypothesis).

## The law surface

Reading and editing are one component: the same colouring, gutter, line numbers, rule ids, diagnostics and guarantee marks, and the same position when switching. After an edit, diagnostics read "stale until checked". **Check (simulated)** stands for `law.check`, **Save (simulated)** for `law.save`; both are A's, Check in S-A5 PR 1 and Save in S-A5 PR 2 (RA-G11, RA-G12; [08](../08-contracts.md), A-C5a, A-C5b). The prototype layers a transparent text area over the highlighted text, so titles and comments are in mono italic to stay aligned; the product uses one CodeMirror instance (C-AR-5a). At 390 px the toolbar holds Check, Save and Read, and the diagnostics sit under the text.

## Degraded scenarios

| URL | Scenario |
|---|---|
| `scn=x02` | Decision refused then withdrawn: the refusal is still owed; Acknowledge |
| `scn=x03` | Report unavailable after a refusal: the refusal stays; merge blocked |
| `scn=x04` | Refusal inherited by two successors: two obligations |
| `scn=x05` | Session lost, then a new attempt: which session holds authority |
| `scn=x06` | Main integrated with an identical patch: verdict kept, checks to run again on the new head |
| `scn=x07` | Proposed rule with an unresolved name: not evaluable |
| `scn=x08` | Concurrent save of a law: base, theirs, mine; rebase or discard, never overwrite |
| `scn=x09` | PR without a work item and an open clarification |
| `scn=x10` | A stale decision at 390 px |
| `scn=x11` | Common scenario 5: understanding an existing product from Knowledge |

They are also in the More menu. What each one must make understood is in [09](../09-review-answers.md).

## What is simulated or not available

Verdicts, checks, saves, rebase, routing, agent events and the Bench's evaluated rows are simulated in the page and say so; the requirements in [03](../03-requirements.md) govern the product, not these simulations (no evaluator in the MVP: "not evaluable", RC-B2). The diagram `kn=dia:link-states` is drawn for the prototype; in the product a diagram is its labelled source, with a committed image only where one exists beside it (RC-K6, XR-18). Shown as **not available yet**, because the engine does not serve them: document full text in search, a document's history, a graph node's time and revision, relation names on graph neighbours, phase documents of stories kept in the store (ST-197), diagram generation, graph drawing. Ask Anvil appears only as "after the study" in the status line.
