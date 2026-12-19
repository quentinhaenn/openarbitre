# C · Framing 6 — Prototypes

[Framing index](../README.md) · Open [index.html](index.html) in a browser. It needs no server and makes no network request. The data is fictional: project "Atlas", a document-sharing service. The PR #476 excerpts are public code from this repository. Nothing is wired to a store.

## Files

| File | Role |
|---|---|
| `fixtures.js` | One data set for every direction: asks, sessions, three reports in B's contract-v1 vocabulary, the `sharing.law` draft with a diagnostic, verdicts, Bench rows; round 2 adds the agenda and load, eight pull requests with their checks, knowledge entries and links, three terminals, two agent threads and the Ask Anvil answers per place |
| `kit.css`, `kit.js` | The shared visual language: Parchment and Forge roles plus material tokens, the type scale, runes for states and registers, constellation glyphs for places, seals, `.law` highlighting v2, terminals, talk, Ask panel, ornament levels, motion and its still equivalents, the prototype bar |
| `specimen.html` | Every element of the kit on one page, at ornament 3 |
| `fonts/` | Cinzel, Alegreya, Alegreya Sans (and SC), JetBrains Mono, woff2, 248 KB, with `OFL.txt` |
| `a-folio.html` | Direction A, Folio |
| `b-workbench.html` | Direction B, Workbench |
| `c-bench.html` | Direction C, Bench |
| `d-relic.html` | Direction D, Relic (the free direction) |
| `e-hybrid-relic.html` | Round 3: the recommended hybrid in D's identity |
| `f-hybrid-folio.html` | Round 3: the same hybrid in A's elven identity |
| `captures/` | Each direction and hybrid: eight views at 1440×900 in its default theme, Needs you and Laws in the other theme, Ask Anvil open, Needs you at 390×844 |

URL parameters, same for all six: `?view=pilot|review|law|pulls|agenda|knowledge|terminals|chat`, `&ask=1` (Ask Anvil open), `&theme=forge|parchment`, `&orn=0|1|2|3`, `&still=1` (no motion).

## Round 2: what changed (pilot feedback, 2026-12-19)

The pilot found round 1 generic ("AI made"), without the ancient-forge and high-fantasy inspiration of the logo, and missing modules. Round 2:

- **Identity from the logo**: runes for every state, constellations for places, Cinzel capitals, a calligraphic reading face, patinated bronze plates, stone and vellum, knot corners, vines, cracks on the brand and on broken seals. All behind an **ornament level** (0–3) the pilot can turn down.
- **An information hierarchy**: one hero per screen, a lead sentence that says why, then evidence; six type steps used the same way everywhere.
- **`.law` highlighting rewritten**: keywords in an aligned column, logic dimmed, rule titles as prose, a bracket and a seal per rule, diagnostics as a wavy underline and a note.
- **The missing modules**, in every direction: pull requests with state, checks, queue and gate; agenda with the day, load against capacity, proposals and the week; knowledge search with links; terminals; talk with agent sessions; Ask Anvil about the screen in focus.

## The four directions

Same data and kit. They differ in metaphor, organisation and how much material shows.

| | A · Folio | B · Workbench | C · Bench | D · Relic |
|---|---|---|---|---|
| **Metaphor** | An elven library: Anvil as a great register | A dwarven smithy: every tool on its hook | An assay office: scales, gauges, touchstones | A drowned forge: lintel, pillar, anvil, hearth |
| **Organisation** | Chapters in a running head; one reading column; Ask Anvil as a scribe in the margin | Stone rail of places, list, frame with four depths, inspector (Inspect, Talk, Ask), terminal dock, status line | Navigation by the pilot's questions; Ask bar on top; terminals and talk in a control desk | Places on a stone pillar; the day as a notched staff in the lintel; the object on the anvil; lore wall for Ask and Talk; agents as embers in the hearth |
| **Pull requests** | A ledger by state | A list by state, checks as rows | A pipeline, checks as ticks | Blades on a rack, forged as far as they went |
| **Agenda** | An almanac page and the day's account | A time strip, load bars, a Gantt | A balance scale that tilts and rebalances | A primstav in the header, a trough of minutes, remedies |
| **Knowledge** | A book index with "see also" | A list, the entry, a small graph | A constellation map with a text list | A star map and a reading leaf |
| **Default theme · ornament** | Parchment · 2 | Forge · 2 | Forge · 1 | Forge · 3 |
| **Best at** | Reading a decision or a law; calm | Daily volume; keyboard; never losing the place | Showing consequences and measured comparisons | Identity: it looks like the logo; load and agents always in sight |
| **Weak at** | Volume; slower to act | Dense; an IDE first | Comparisons need data that rarely exists (B-C5, A-C7) | Heaviest paint; metaphors to learn (rack, hearth, primstav); level 3 to measure |

## Round 3: the hybrid, twice (pilot feedback, 2026-12-19)

The pilot found the round-2 recommendation right and A's elven identity strong enough to stand as a theme of its own. E and F build the recommendation with **one structure and one behaviour**, in two identities:

| Region | Structure (common) | E · Relic identity | F · Elven identity |
|---|---|---|---|
| Chrome | Brand, project, places, today's load, presence, Ask | Bronze lintel, the day as a primstav | Running head, chapters, an almanac line |
| Places | Needs you, Review, Pull requests, Laws, Knowledge, Agenda | Stone pillar of bronze roundels, carved names | Chapters in the running head |
| List | B's list pane | Rows on stone, laws as runestones | The chapter's contents, numbered § |
| Object | B's frame, layers 1–4; A's reading prose; C's instruments | The object on the anvil (stone tablet) | The open leaf (vellum), illuminated initial |
| Side panel | Inspect, Talk, Ask | The lore wall | The margin: notes, letters, the scribe |
| Bottom | Agents, terminals, status | The hearth, agents as embers | The scriptorium, a colophon |

Read them side by side: what differs is only the identity. If the pilot keeps both, the identity becomes a theme family (C-AR-16).

## Recommendation (C-AR-7, revised)

**D's identity on B's structure, with A's reading and C's instruments where they pay.**

- **D gives the shell and the material**: the lintel with the day's load, the pillar of places with rune counts, the hearth of agents with its terminals, the lore wall where Ask Anvil and Talk live side by side. This is what answers "no personal touch": it is the logo made into a room. Ornament 2 by default, 3 only on the brand plate and empty states until paint time is measured.
- **B gives the working structure inside the hall**: list, object frame with four depths, keyboard verbs, the status line. Volume is the daily load.
- **A gives the reading surfaces**: the decision gist, the law in words facing its source, documents, the knowledge entry.
- **C gives instruments, only when data supports them**: the balance for the load, the PR pipeline, the Bench; pair matrices and truth tables when B ships `situations`.

D's names (Rack, Primstav, Hearth, Lore) are UI flavour to arbitrate: the place labels stay plain ("Pull requests", "Agenda") under the carved names, so nothing has to be learnt.

## What is simulated

Verdicts, saving, presence and agent events are simulated in the page. "Save" explains the Touch ID step and writes nothing. Evaluated Bench rows marked *evaluated* stand for contract A-C7; without it the product shows "not evaluable". Start times in C's timeline are illustrative. Talk, terminals and Ask Anvil answer from fixed fixture text; Apply on a load proposal recomputes the totals in the page only.
