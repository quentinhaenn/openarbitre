# C · Framing 6 — Prototypes

[Framing index](../README.md) · Open [index.html](index.html) in a browser. It needs no server and makes no network request. The data is fictional: project "Atlas", a document-sharing service. The PR #476 excerpts are public code from this repository. Nothing is wired to a store.

## Files

| File | Role |
|---|---|
| `fixtures.js` | One data set for every direction: asks, sessions, three reports in B's contract-v1 vocabulary, the `sharing.law` draft with a diagnostic, verdicts, Bench rows; round 2 adds the agenda and load, eight pull requests with their checks, knowledge entries and links, three terminals, two agent threads and the Ask Anvil answers per place; round 4 adds the work items that join them by story, a plan to review and an arriving ask |
| `kit.css`, `kit.js` | The shared visual language: Parchment and Forge roles plus material tokens, the type scale, runes for states and registers, constellation glyphs for places, seals, `.law` highlighting v2, terminals, talk, Ask panel, ornament levels, motion and its still equivalents, the prototype bar |
| `specimen.html` | Every element of the kit on one page, at ornament 3 |
| `fonts/` | Cinzel 500, Alegreya, Alegreya Sans (and SC), JetBrains Mono, woff2, 232 KB, with `OFL.txt` |
| `a-folio.html` | Direction A, Folio |
| `b-workbench.html` | Direction B, Workbench |
| `c-bench.html` | Direction C, Bench |
| `d-relic.html` | Direction D, Relic (the free direction) |
| `e-hybrid-relic.html` | Rounds 3–4: the recommended hybrid in D's identity, three places and the work item |
| `f-hybrid-folio.html` | Rounds 3–4: the same hybrid in A's elven identity |
| `g-forge-folio.html` | Round 5: E and F fused, three treatments, the #33 verdict made unambiguous |
| `captures/` | A to D: eight views at 1440×900 in the default theme, Needs you and Laws in the other theme, Ask Anvil open, Needs you at 390×844. E and F: nine round-4 views (Needs you, Work, the AT-15 work item, the Bench in the REF-01 decision, #33 on Grounds, the plan, the unblock, an arrival, Laws), two in the other theme, three at 390×844 |

URL parameters for A to D (E and F: see Round 4): `?view=pilot|review|law|pulls|agenda|knowledge|terminals|chat`, `&ask=1` (Ask Anvil open), `&theme=forge|parchment`, `&orn=0|1|2|3`, `&still=1` (no motion).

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

## Round 4: three places and the work item (devil's-advocate reviews, 2026-12-19)

Two reviews ran on round 3: one on the specs and visuals, one against the inspirations (T3 Code, Conductor, Linear, Stately, Zed Delta, Kiro, Rattle). The second found that E and F rebuilt the old UI's defect, navigation by engine module, so the pilot asked for a structural pass. **E and F now share this structure** (04, "Round 4"):

| Region | E · Relic | F · Elven |
|---|---|---|
| Places | Needs you · Work · Laws · More, under carved names | The Watch · The Book of Works · The Laws · More |
| Needs you | Asks, critical first; snooze until the object changes; an ask arrives after 20 s (`&arrive=1`) without taking focus; the next ask opens after a verdict | same |
| Work | Every story or session once, grouped by state; agents shown only here | same |
| Frames | Work item (phase, tasks, sessions with Stop, Redirect, Archive; tabs Asks, Pull request, Terminal, Thread); decision (Gist, Behaviour, Grounds, Source, the Bench as Behaviour for REF-01, tried values pinned); plan review; unblock | same |
| Removed | Pull requests, Agenda, Knowledge, Talk places; the dock, hearth, embers, day staff and load line | Ledger, Almanac, Index, scriptorium, correspondence |

Also fixed after the reviews:
- **Colour roles.** No gold button. Green for success only. Amber and red only for what waits for the pilot; an agent's failed check is ink.
- **Runes.** Redrawn and checked in greyscale. `&glyphs=icons` shows the frozen icons in their place for comparison (C-AR-13).
- **Verdicts.** One per decision, enabled once Grounds has been opened (C-AR-3).
- **REF-01 v2.** Its seal reads "v1 passed · v2 not checked".
- **Textures.** Only at ornament 3.
- **Keys.** `/` opens Ask, `?` shows the keys, and a Keys on/off switch is in the status line.
- **390 px.** Either the list or the frame, with a bottom bar of four entries.

URL parameters for E and F: `?view=pilot|work|law`, `&item=<work id>` (AT-15, AT-11…), `&ask=k1…k6`, `&layer=1..4`, `&arrive=1`, `&theme`, `&orn`, `&still`, `&glyphs=icons`. The round-3 parameters (`pulls`, `agenda`, `knowledge`, `terminals`, `chat`) still work in A to D only.

## Round 5: G, the forge holds the book (pilot request, 2026-12-19)

The pilot asked for a fusion before choosing: **E's structure and instruments, F's surfaces of understanding**, one identity, three treatments, and the verdict ambiguities an independent review (Codex) found on #33 fixed. E and F stay as references. `g-forge-folio.html` covers four screens first: Needs you, the review of #33 (and #476), the law editor, the work item with its terminal.

**The identity.**
- **Two materials, one per job.** *Iron* is what you operate: rails, lists, checks, the Bench, the terminal, the verdict bar. It is flat and dense, in sans and mono. *Vellum* is what you read and judge: the decision, the rule in words. It uses Alegreya, a 64–72 character measure, a Cinzel running head and numbered margin notes.
- **The seam.** A riveted bronze rule marks where vellum meets iron. The seam, the struck runes and the leaf are the three signs of G.
- **Nothing else is ornamental.** There are no knots and no textures by default, no initials, no text under 13 px, and no context repeated across columns.

**Treatments** (`?t=1|2|3`, and the bar's Treatment button):

| | Chrome | Leaf |
|---|---|---|
| 1 · Night forge | Forge | Forge surface; vellum by composition only |
| 2 · Day ledger | Parchment, instruments on a stone band | Parchment surface |
| 3 · Lamp-lit desk (default) | Forge, one step dimmer | Toned parchment `#ECE5D9`, 860 px at most (about a third of 1440), text `#1A222A` |

One new value goes to arbitration: `#F4EFE6`, for code and fields inside the light leaf.

**What the independent review found, and where it shows:**

| Objection | In G |
|---|---|
| DA-C01, the verdict names its object | #33 starts with "To examine": the permission change on line 43, unexplained, with its excerpt at full width (DA-C11). Then "Decision 1 of 1 · Read lock". Every button carries its object: "Accept this decision". The line has its own moves (examine, ask the coder to explain, ask for a revert), and none of them is Accept. |
| DA-C02, accepting is not merging | Accept stays possible while line 43 is unexplained. Merge is a separate line in iron, taken from the common A × B verdict. After accepting (`&demo=accepted`), a receipt reads "You accepted decision 1 (read lock) at head 9f8e7d6. Merge stays blocked by line 43", followed by the table: read lock accepted, permission change unexplained, PR merge blocked. |
| DA-C03, the head | The head and review revision sit in the running head and the receipt. |
| DA-C05, snooze | The count stays the total. Snoozed items remain listed with what wakes them and what they block (`&snz=k2,k1`). |
| DA-C06, grounds memory | Grounds counts as opened per PR × decision × review revision × head, and resets on a new head. |
| DA-C07, the Bench | It shows three provenances: declared, evaluated, executed. REF-01 v2 is "not evaluable: unresolved name link.grace_ends", with the declared examples only. `&eval=1` shows what an evaluation would give. |
| DA-C08, PRs without a story | Work has three projections, Stories · Pull requests · Sessions. #37, opened outside Anvil, and #27 are under "No story holds them". |
| DA-C09, sessions | AT-11 shows attempt 1 as lost (observation unavailable, "Declare it ended", Resume refused with its reason) and attempt 2 as running. For each attempt, what the agent does, what the system observes and what you may do are kept apart. |

URLs: `g-forge-folio.html?t=3&view=pilot&ask=k3` (`&demo=accepted`), `&view=law` (`&eval=1`), `&view=work&item=AT-11`, `&view=work&projection=pulls&pr=37`, `&view=pilot&snz=k2,k1`. The other screens (plan, unblock, arrival) come from E and were not reworked.

Not yet answered from the same review: the contracts with A and B (DA-C03 refusals and inheritance, DA-C04 owners of `law.check` and `law.save`, DA-C09 in A-C2), the measures (DA-C10), mobile editing and degraded states at 390 px (DA-C12), and the degraded scenarios C-X02 to C-X10.

## Recommendation (C-AR-7, revised)

**D's identity on B's structure, with A's reading and C's instruments where they pay.**

- **D gives the shell and the material**: the lintel with the day's load, the pillar of places with rune counts, the hearth of agents with its terminals, the lore wall where Ask Anvil and Talk live side by side. This is what answers "no personal touch": it is the logo made into a room. Ornament 2 by default, 3 only on the brand plate and empty states until paint time is measured.
- **B gives the working structure inside the hall**: list, object frame with four depths, keyboard verbs, the status line. Volume is the daily load.
- **A gives the reading surfaces**: the decision gist, the law in words facing its source, documents, the knowledge entry.
- **C gives instruments, only when data supports them**: the balance for the load, the PR pipeline, the Bench; pair matrices and truth tables when B ships `situations`.

D's names (Rack, Primstav, Hearth, Lore) are UI flavour to arbitrate: the place labels stay plain ("Pull requests", "Agenda") under the carved names, so nothing has to be learnt.

## What is simulated

Verdicts, saving, presence and agent events are simulated in the page. "Save" explains the Touch ID step and writes nothing. Evaluated Bench rows marked *evaluated* stand for contract A-C7; without it the product shows "not evaluable". Start times in C's timeline are illustrative. Talk, terminals and Ask Anvil answer from fixed fixture text; Apply on a load proposal recomputes the totals in the page only.
