# C · Framing 6 — Prototypes

[Framing index](../README.md) · Open [index.html](index.html) in a browser. It needs no server and makes no network request. The data is fictional: project "Atlas", a document-sharing service. The PR #476 excerpts are public code from this repository. Nothing is wired to a store.

## Files

| File | Role |
|---|---|
| `fixtures.js` | One data set for all directions: asks, sessions, three reports in B's contract-v1 vocabulary, the `sharing.law` draft with a diagnostic, rule verdicts, the Bench rows |
| `kit.css`, `kit.js` | Shared roles for Parchment and Forge, registers, hallmarks, excerpts, `.law` highlighting with the compiler's 45 keywords, motion and its still equivalents, the prototype bar |
| `a-folio.html` | Direction A, Folio |
| `b-workbench.html` | Direction B, Workbench |
| `c-bench.html` | Direction C, Bench |
| `captures/` | Screenshots at 1440×900 in both themes and at 390×844 |

URL parameters: `?view=pilot|review|law`, `?theme=forge|parchment`, `?still=1` (no motion). B also takes `&pr=33` and `&layer=behaviour`.

## The three directions

Same data, same registers and hallmarks. They differ in organisation and interaction.

| | A · Folio | B · Workbench | C · Bench |
|---|---|---|---|
| **Metaphor** | A register read at a desk | An instrument at a workbench | A test bench |
| **Leads with** | Reading: the PR as a brief, the law as facing pages | Triage: queue, object, inspector, all at once | Behaviour: consequences, situations, comparisons |
| **Layout** | One reading column, margin notes, no sidebar | Three panes: queue, frame with layers, inspector | Full-width bands, drawers, SVG axes and matrices |
| **Default theme** | Parchment | Forge | Forge |
| **Ornament** | Medium: serif, small caps, engraved rules, folio numbers | Low: hairlines, keys, gutter hallmarks | Low: axes, ticks, tabular figures |
| **Moves by** | Scrolling and a table of contents | Keyboard: j/k, 1–4 for depth, a/r/c verbs | Questions: what needs me, what changed, what holds |
| **Best at** | Understanding a decision and its grounds; reading a law in words | Many asks a day; never losing the place; an engineer reaching the source | Showing what changes for a user; spotting a lost guarantee (#476's pairs, #33's truth table) |
| **Weak at** | Volume: twelve asks become a long page; slower to act | Dense; a business reader sees an IDE first | Needs data that rarely exists: pair matrices and truth tables are hand-made here, an engine cannot draw them for every decision |
| **Engine risk** | Low: text and excerpts that B already plans | Low: same | High: each comparison needs a typed `situations` payload (B-C5) or A-C7 evaluation |

## Recommendation: a hybrid (C-AR-7)

- **B's workbench as the frame** for the Watch and Review. Triage volume is the daily load, and the frame keeps the place while depth changes.
- **A's folio for reading.** The decision Gist, the documents, the Register and the law's Reading pane use the serif reading face, margin evidence and folio ids. Reading is where the forge-and-library identity pays, not the chrome.
- **C's comparisons as Behaviour-layer views, only when data supports them.** The Bench table is the MVP: executed tests and compiler boundary examples, with provenance on each side. A pair matrix, truth table or value axis appears when B ships `situations` (B-C5); otherwise the layer says "no behaviour example".

What the hybrid drops: A's single column for the Watch, C's consequence columns as a default (the "if you refuse" text is model reading and would make every row long), and C as a separate place.

## What is simulated

Verdicts, saving, presence and agent events are simulated in the page. "Save" explains the Touch ID step and writes nothing. Evaluated Bench rows marked *evaluated* stand for contract A-C7; without it the product shows "not evaluable". Start times in C's timeline are illustrative.
