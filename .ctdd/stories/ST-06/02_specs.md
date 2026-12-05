# Functional Specifications — ST-06: The sorted stack, a score you can explain, one gesture at a time

## Traceability
- Source: `01_story.md` (US-1 to US-5), `01b_ux.md` (UX-1 to UX-11); cadre `02_specs.md` SPEC-US-9 (RG-9.1 to 9.7) and SPEC-US-34 (RG-34.1 to 34.5), CONFLIT-2, 10, 19, 22, N-10, N-16; cadre `03_archi.md` "Planning : un geste à la fois"; ST-05 `02_specs.md` (extension fields, `plan.list`, closure rule).
- Date: 2026-12-05 · Status: DRAFT (Q1 and Q2 answered by recommendation until Quentin decides).
- Numbering: `RG-ST06-n.m` here; the cadre rule it refines is in "Réf cadre". Cadre ids INV-38 to 41, 153, PROP-47 (US-9) and INV-149 to 152, PROP-46 (US-34) are covered by the invariants of the last section.
- Conventions: all arithmetic is on whole numbers (no floating point: results are identical on every device and in `no_std`); "stack order" is `(rank, item id)` ascending; "pilot's stack" is defined in RG-ST06-1.1.

### Completeness analysis (holes found in the story, closed here)
| # | Hole | Closed by |
|---|---|---|
| H-1 | The score scale ("0 to 100" in the UX) depends on the weights | RG-ST06-2.1: the score is the sum of integer contributions; its maximum is the sum of the weights. The UX note "0 to 100" holds with default weights (sum 100); the surface prints the maximum next to the score (`score_max`). |
| H-2 | Which items count for `max_x unblocks(x)` | RG-ST06-2.1: the pilot's stack. |
| H-3 | What an urgent insertion does exactly ("in front") | RG-ST06-3.1: just above the current gesture, or by score if that is higher still. |
| H-4 | Who clears a stale announcement when the pilot closes the current gesture | RG-ST06-5.3: the pilot's own `done`/`delete`/`move`/`edit` on the shown gesture clears the device's view record. |
| H-5 | Urgent open decision while another decision is pinned | RG-ST06-5.2: shown as `urgent`, next to `current` and `question`. |
| H-6 | Order of done items in `list --status done` | RG-ST06-1.2: ranked first, then never-ranked by creation. |
| H-7 | Reads that write | RG-ST06-3.2: the first-sight pass is the only write a read performs; `--order proposed` is read-only otherwise. UX-8 is amended to "writes nothing but first-sight insertion". |

## Domain glossary

| Term | Definition |
|---|---|
| Pilot's stack | The items with `type` of a work item, stored status `active`, recipient `pilot`, that have a rank (after the first-sight pass: all of them). Unknown-status items are included and marked (RG-19.10). |
| Rank | The stored fractional key `plan/item/<id>.rank`: a non-empty string; keys compare as bytes; no stored key may be the minimal key of its alphabet (so a key can always be placed between two others). |
| Stack order | Ascending `(rank, item id)`. Two items never share a position, even when two ranks are equal after a merge. |
| Position | 1-based index in the stack order, computed at display; never stored. |
| First sight | The moment the planning reads an active pilot item that has no rank. |
| Factor | One of `priority`, `fits`, `urgency`, `short`, `unblocks`, an integer in 0..=1000 (thousandths). |
| Weight | A whole number 0..=100 per factor, in `plan/settings`. |
| Contribution | `⌊weight × factor / 1000⌋`. |
| Score | Sum of the five contributions. `score_max` = sum of the five weights. |
| Proposed order | Pilot's stack sorted by score descending, then item id ascending. |
| Capacity unknown | No agenda connected: the available time is unknown (N-16). |
| Playable | `arbitre_core::playable` (no active blocker, in no loop). |
| Open question | An item of type `pending_decision`, active, recipient pilot, with no chosen option. |
| Current gesture | The first playable item of the pilot's stack in stack order that is not an open question. |
| Pinned question | The open question with the smallest `(created, id)`. |
| View record | `plan/view/<device hex>`: the id of the gesture last shown by `plan now` on this device. |

## Specifications per User Story

### SPEC-US-1: The whole stack, in one order
**Réf :** US-1; cadre RG-9.1 to 9.5, CONFLIT-2, 10, 22.

**RG-ST06-1.1: Membership and total order** `@Invariant`
- **Réf AC:** [US-1/AC-1.1] · Réf cadre: RG-9.1
- **Expression formelle:** `stack = { e : is_work(e) ∧ stored(e) = active ∧ recipient(e) = pilot }`; the order is total and strict: `∀ e ≠ e', pos(e) ≠ pos(e')`, `pos` a bijection onto `1..|stack|`. Holds after any sequence of local writes and any merge of two replicas (equal ranks are separated by item id).
- **Cas d'erreur:** an undecodable rank (not a non-empty string of the allowed alphabet) → the item is treated as never ranked (first sight re-ranks it) and `revalidate` reports `bad_rank` on its record.

**RG-ST06-1.2: Listing** `@Invariant`
- **Réf AC:** [US-1/AC-1.1], [US-1/AC-1.2], [US-1/AC-1.3], [US-1/AC-1.7]
- **Expression formelle:** `list(active)` returns exactly `stack` in stack order, none dropped whatever `|stack|`. Each line: `position`, plus the ST-05 fields; `planned` = the planned day when the item has one (no module stores one before ST-08: in ST-06 every item reads `not planned`, and the other branch is tested only on the pure output function), else the text `not planned`; the "unknown status marked" part of RG-19.10 waits for ST-34 (no source supplies freshness before), in human and structured output. `list(done)` = done items, those with a rank first in stack order, then the others by `(created, id)`. `|stack| = 0` → success, empty list and a `note` naming `plan add` (ST-05 rule).

**RG-ST06-1.3: Move** `@Invariant`
- **Réf AC:** [US-1/AC-1.4], [US-1/AC-1.5] · Réf cadre: RG-9.2
- **Pré-conditions:** `e ∈ stack`, `1 ≤ p ≤ |stack|`.
- **Post-conditions:** `pos(e) = p`; for `x, y ≠ e`, `pos(x) < pos(y)` before ⇔ after; persisted.
- **Cas d'erreur:** `p` outside `1..=|stack|` → refusal `position_out_of_range` naming the range; `e` done, deleted, not the pilot's or unknown → `not_found` (ST-05 id) or `item_not_in_stack`; id prefix ambiguous → ST-05 refusal. Nothing written in every error case. When the neighbours of the target place carry equal ranks (a merge tie), the move may rewrite other items' ranks to make room, preserving their relative order.

**RG-ST06-1.4: Concurrent reorders** `@Property` [CONFLIT-2]
- **Réf AC:** [US-1/AC-1.1] edge
- **État externe requis / simulateur:** two simulated replicas of the store (core `sim`), writes on each, then merge.
- **Expression formelle:** `∀ writes A on r1, B on r2, merge(r1, r2)` → RG-ST06-1.1 holds; no item disappears from the stack; the merged order is the same on both replicas.

#### Matrice de cas — US-1
| # | Cas | Type | Input | État | Résultat attendu | Réf |
|---|---|---|---|---|---|---|
| 1 | Move to the top | Nominal | move(e14, 1) | stack of 20 | e14 first; the other 19 in the same relative order | 1.3 |
| 2 | Move to the same position | Edge | move(e3, 3) | — | success, nothing changes | 1.3 |
| 3 | Position 0 | Erreur | `--to 0` | 20 items | refusal naming 1 to 20; no write | 1.3 |
| 4 | Position 21 | Erreur | `--to 21` | 20 items | refusal naming 1 to 20 | 1.3 |
| 5 | Move a done item | Erreur | move(done) | — | refusal `item_not_in_stack` | 1.3 |
| 6 | List 1,000 | Edge | list | 1,000 active | 1,000 lines, positions 1..1000 | 1.2 |
| 7 | Empty stack | Edge | list | ∅ | `note`, success | 1.2 |
| 8 | Unplanned mark | Nominal | list | no planned day | `planned: not planned` on every item | 1.2 |
| 9 | Replicas move different items | Edge | merge | — | one total order, 2 moves kept | 1.4 |
| 10 | Replicas move the same item | Edge | merge | — | later write wins; total order | 1.4 |
| 11 | Equal ranks after merge | Edge | merge | two items, same key | ordered by id; a move next to them works | 1.1, 1.3 |
| 12 | Done list | Nominal | list --status done | ranked and never-ranked done items | ranked first | 1.2 |
| 13 | Item created by an agent | Nominal | list | an agent item without rank | present, ranked at this call | 3.2 |
| 14 | Corrupt rank | Erreur | list | rank `""` | item listed (re-ranked); `revalidate` reports `bad_rank` | 1.1 |

### SPEC-US-2: The score and its breakdown
**Réf :** US-2; cadre RG-9.6, N-16.

**RG-ST06-2.1: Factors, weights, score** `@Invariant`
- **Réf AC:** [US-2/AC-2.1], [US-2/AC-2.3], [US-2/AC-2.4] · Réf cadre: RG-9.6
- **Expression formelle** (all `⌊ ⌋` are integer division, all results in thousandths):
  - `f_priority = 1000` (high), `500` (normal), `0` (low).
  - `f_urgency = 1000` if marked urgent, else `0`.
  - `f_unblocks = ⌊1000 × unblocks(e) / max(1, M)⌋`, `unblocks` from the foundation (`arbitre_core::unblocks`), `M = max over the pilot's stack`.
  - `f_fits = 1000` if capacity is known and `duration(e) ≤ available time of the day`, else `0`; unknown capacity → `0` with the displayed value `capacity unknown`.
  - `f_short = 1000 − min(1000, ⌊1000 × duration(e) / 450⌋)`.
  - `contribution_i = ⌊w_i × f_i / 1000⌋`; `score(e) = Σ contribution_i`; `score_max = Σ w_i`. `score(e) ≤ score_max`.
- **Cas d'erreur:** none (total function on a valid item); an item with an undecodable extension takes the ST-05 defaults.

**RG-ST06-2.2: Weights** `@Invariant`
- **Réf AC:** [US-2/AC-2.2] · Réf cadre: RG-9.6 (`wᵢ ≥ 0`)
- **Expression formelle:** `w_i ∈ 0..=100`, whole; defaults (Q1, recommended): `urgency 30, priority 30, unblocks 20, short 10, fits 10`. `weights.set` changes only the factors given and requires at least one; a stored weight that is absent takes its default; one that does not decode (negative, > 100, non-integer) takes its default and is reported by `revalidate` (`bad_weight`).
- **Cas d'erreur:** a value outside 0..=100 or not whole → usage error naming the bound (schema), nothing written; no option given → refusal `nothing_to_change`.

**RG-ST06-2.3: Breakdown identical on every surface** `@Invariant`
- **Réf AC:** [US-2/AC-2.3] · Réf cadre: "détail identique en humain et en JSON"
- **Expression formelle:** for each item the result carries `breakdown.<factor>.{value, weight, contribution}` for the five factors, `score`, `score_max`; `Σ contribution = score` exactly; `value` is the factor shown as a decimal of the thousandths (`0.5`), or the text `capacity unknown` for `fits` when capacity is unknown. The human text is the renderer's view of the same document (no second computation).

**RG-ST06-2.4: Proposed order** `@Invariant`
- **Réf AC:** [US-2/AC-2.5], [US-2/AC-2.6]
- **Expression formelle:** `proposed(stack)` sorted by `(score desc, id asc)`; deterministic (same inputs → same list); `list --order proposed` returns it with `moves` (`from N to M`) for items whose position would change; it writes nothing (apart from RG-ST06-3.2).
- **Cas d'erreur:** all weights 0 → every score 0, order = id ascending, `score_max: 0`.

**RG-ST06-2.5: Apply** `@Invariant`
- **Réf AC:** [US-2/AC-2.7] · Réf cadre: RG-9.7
- **Post-conditions:** after `apply`, `stack order = proposed order` computed from the inputs at that call; `moved` = number of items whose position changed; ranks are rewritten for those items only if that is enough, otherwise for all; one transaction.
- **Cas d'erreur:** empty stack → success, `moved: 0`.

#### Matrice de cas — US-2
| # | Cas | Type | Input | État | Résultat attendu | Réf |
|---|---|---|---|---|---|---|
| 1 | Breakdown, defaults | Nominal | show | normal priority, 30 min, not urgent, blocks 2 of max 4 | priority 500→15; urgency 0; unblocks 500→10; short 933→9; fits unknown→0; score 34 | 2.1, 2.3 |
| 2 | Capacity unknown | Nominal | show | no agenda | `fits.value: capacity unknown`, contribution 0 | 2.1 |
| 3 | Duration 450 | Edge | — | 450 min | `f_short = 0` | 2.1 |
| 4 | Duration 2400 | Edge | — | 2400 min | `f_short = 0` (capped) | 2.1 |
| 5 | Nobody blocks anything | Edge | — | M = 0 | `f_unblocks = 0` for all, no division by zero | 2.1 |
| 6 | Equal scores | Edge | proposed | two equal | lower id first | 2.4 |
| 7 | All weights 0 | Edge | proposed | — | id order, `score_max: 0` | 2.4 |
| 8 | Set one weight | Nominal | set `--urgency 50` | defaults | only `urgency` changes | 2.2 |
| 9 | Weight 101, -1, 3.5 | Erreur | set | — | usage error naming 0 to 100; no write | 2.2 |
| 10 | Set with no option | Erreur | set | — | refusal `nothing_to_change` | 2.2 |
| 11 | Corrupt stored weight | Erreur | show | `w_urgency = -3` | default used; `revalidate` `bad_weight` | 2.2 |
| 12 | Preview | Nominal | list `--order proposed` | stack hand-ordered | proposed order + `moves`; ranks unchanged | 2.4 |
| 13 | Apply | Nominal | apply | stack hand-ordered | stack = proposed; `moved` = changed positions | 2.5 |
| 14 | Apply twice | Edge | apply, apply | — | second: `moved: 0` | 2.5 |
| 15 | Move after apply | Nominal | move; then list | — | the manual move is kept | 3.3 |
| 16 | Human and JSON | Nominal | show | — | same numbers on both (one document) | 2.3 |

### SPEC-US-3: Insertion, and ranks that stay put
**Réf :** US-3; cadre RG-9.7, N-10.

**RG-ST06-3.1: Where an item is inserted** `@Invariant`
- **Réf AC:** [US-3/AC-3.1], [US-3/AC-3.2] · Réf cadre: RG-9.7
- **Pré-conditions:** `e` is in no rank yet; `S` = the stack in stack order at that moment (without `e`); `c` = its current gesture or none, at index `i_c`.
- **Post-conditions:** let `p_score` = 1 + index of the first `x ∈ S` with `score(x) < score(e)` (strict), else `|S| + 1`. If `e` is not urgent: `p = p_score` if there is no `c`, else `max(p_score, i_c + 1)`. If `e` is urgent: `p = min(p_score, i_c)` if there is a `c`, else `p_score`. `e` takes position `p`; the relative order of all other items is unchanged. Scores of `S` are those of this moment, not stored.
- **Cas d'erreur:** none.

**RG-ST06-3.2: First sight** `@Invariant` [archi]
- **Réf AC:** [US-3/AC-3.3], [US-1/AC-1.1] edge
- **Expression formelle:** at the start of `list`, `show`, `now`, `move`, `apply`, and right after the write of `add` (a second transaction; if the process stops between the two, the next pass ranks it), and in `reopen` (a reopened item is re-inserted by the rule: its old rank is dropped, so it never lands above the current gesture unless urgent) , every pilot item that is active, is work, and has no valid rank is inserted by RG-ST06-3.1, one by one in `(created, id)` order, each seeing the previous ones (including `c` recomputed after each). The pass writes ranks authored `System`, touches no existing rank, and is idempotent (a second pass writes nothing). After `plan add` the returned item has its `position`.

**RG-ST06-3.3: A rank changes only by insertion, move or apply** `@Property` [PROP-47]
- **Réf AC:** [US-1/AC-1.6], [US-3/AC-3.4] · Réf cadre: RG-9.7, RG-9.4
- **État externe requis:** score inputs that vary: the clock, the capacity, `unblocks`, urgency, durations, priorities, weights; agenda events.
- **Simulateur nécessaire:** a stream of item events (creation, done, edits of priority, duration, urgency, edges) with a simulated clock and a capacity that varies.
- **Expression formelle:** `∀ sequence of events E not containing insert (first sight), move, apply: ranks(after E) = ranks(before E)`; in particular changing weights alone changes no rank.

**RG-ST06-3.4: Suggestion, no effect** `@Invariant`
- **Réf AC:** [US-3/AC-3.5] · Réf cadre: RG-9.7 last sentence
- **Expression formelle:** the `list --order proposed` preview is the suggestion; `unblocks` and `moves` shown with it change no rank. (No automatic question is raised in ST-06: a "mal classé" question needs a source, out of scope.)

#### Matrice de cas — US-3
| # | Cas | Type | Input | État | Résultat attendu | Réf |
|---|---|---|---|---|---|---|
| 1 | Insert by score | Nominal | new, score 0.7 | stack scores 0.9, 0.4, 0.8 (no current constraint) | position 2; others' order unchanged | 3.1 |
| 2 | Lowest score | Nominal | new, score 0.1 | same | last | 3.1 |
| 3 | Equal score | Edge | new = 0.4 | same | after the equal (strictly lower required): above the first strictly lower | 3.1 |
| 4 | Empty stack | Edge | new | ∅ | position 1 | 3.1 |
| 5 | High score, current at 1 | Edge | new, score 0.99 | current = position 1 | position 2 | 3.1 |
| 6 | Urgent, current at 1 | Edge | new urgent | current = position 1 | position 1; becomes current | 3.1 |
| 7 | Urgent, current at 4 | Edge | new urgent, p_score = 2 | — | position 2 (min) | 3.1 |
| 8 | Agent batch of 3 | Nominal | 3 unranked, ids by creation | — | inserted in creation order; each sees the previous | 3.2 |
| 9 | Second pass | Edge | any planning action | all ranked | no write | 3.2 |
| 10 | Capacity falls 2 h → 20 min | Edge | (inputs vary) | — | no rank changes | 3.3 |
| 11 | Blocker done elsewhere | Edge | done(x) | `unblocks` of others change | no rank of others changes | 3.3 |
| 12 | Item flagged urgent later | Edge | edit urgent | already ranked | rank unchanged | 3.3 |
| 13 | Weights changed | Edge | weights set | — | no rank changes | 3.3 |
| 14 | Add | Nominal | `plan add` | — | item returned with `position` | 3.2 |
| 15 | Reopen a done item | Edge | reopen | had a rank, current at position 1 | re-inserted by the rule: never above the current (urgent excepted); order stays total | 3.1, 3.2 |
| 16 | Key too long | Edge | insertion | a new key would pass 64 characters | the same apply re-spreads every rank (`spread`), positions unchanged, no error | 1.1 |

### SPEC-US-4: One gesture at a time
**Réf :** US-4; cadre RG-34.1, 34.3, 34.5.

**RG-ST06-4.1: Current gesture** `@Invariant`
- **Réf AC:** [US-4/AC-4.1], [US-4/AC-4.2], [US-4/AC-4.4] · Réf cadre: RG-34.1, 34.5
- **Expression formelle:** `current = first x in stack order : x ∈ playable ∧ x is not an open question`; a done or deleted item is never `current`. The view carries at most one `current` and never the stack; `current.why` = `first playable item of your stack` (or `marked urgent` when `urgent(current)` and it sits above the former current by insertion).
- **Cas d'erreur:** none.

**RG-ST06-4.2: Nothing playable, empty** `@Invariant`
- **Réf AC:** [US-4/AC-4.3]
- **Expression formelle:** no `current` ∧ the stack has `n ≥ 1` active items that are not playable and not questions → `waiting: <n> items wait on others` and a `hint` naming `plan list`; stack empty → `note: nothing to do; add an item with arbitre plan add`. Success in both.

**RG-ST06-4.3: Whole stack on request** `@Invariant`
- **Réf AC:** [US-4/AC-4.5] · Réf cadre: RG-34.3
- **Expression formelle:** `now` ends with a `hint` naming `plan list --scores yes`; that command returns the whole stack with `score` per item and `show` the breakdown (RG-ST06-2.3). No truncation.

#### Matrice de cas — US-4
| # | Cas | Type | Input | État | Résultat attendu | Réf |
|---|---|---|---|---|---|---|
| 1 | Nominal | Nominal | now | 5 playable | the first one only | 4.1 |
| 2 | First is blocked | Edge | now | position 1 blocked, 2 playable | position 2 | 4.1 |
| 3 | All blocked | Edge | now | 3 blocked | `waiting: 3 items wait on others`; no error | 4.2 |
| 4 | Empty | Edge | now | ∅ | `note`, success | 4.2 |
| 5 | Done disappears | Nominal | done(current); now | — | the next one | 4.1 |
| 6 | Loop | Edge | now | first two in a loop | both skipped | 4.1 |
| 7 | Only questions | Edge | now | only open decisions | no `current`; `question` shown | 4.1, 5.1 |
| 8 | Hint | Nominal | now | — | `hint` with `plan done --id <unique prefix>` | 4.1 |

### SPEC-US-5: Pinned question, announced jumps
**Réf :** US-5; cadre RG-34.2, 34.4, RENVOI-6.

**RG-ST06-5.1: Pinned question** `@Invariant` [RENVOI-6, Q2]
- **Réf AC:** [US-5/AC-5.1] · Réf cadre: RG-34.2
- **Expression formelle:** `question = the open question with the smallest (created, id)`; at most one is shown; `question.waiting` = number of other open questions (key absent if 0). Derived, no stored state: an arrival, which is later by `created`, never replaces it; it leaves only when answered (a chosen option), done or deleted.
- **Cas d'erreur / limit:** a question that arrives late by sync with an older `created` would replace the pinned one; accepted for now (`ponytail:` pin by arrival if it happens).

**RG-ST06-5.2: An urgent item is never hidden** `@Invariant`
- **Réf AC:** [US-5/AC-5.2] · Réf cadre: RG-34.2
- **Expression formelle:** if an open question is pinned and an open question `u ≠ question` is marked urgent, the view also carries `urgent` (that item, the oldest such `u`). An urgent gesture is `current` when first in stack order (insertion puts it there, RG-ST06-3.1); the pinned question never removes `current` from the view.

**RG-ST06-5.3: Announced queue jump** `@Property` [PROP-46]
- **Réf AC:** [US-5/AC-5.3], [US-5/AC-5.4], [US-5/AC-5.5] · Réf cadre: RG-34.4
- **Pré-conditions:** `plan/view/<device>` holds `shown` (the item id last shown by `now`) or nothing.
- **Post-conditions:** `now` computes `current'`. If `shown` is set, `shown ≠ current'` and `shown` was not cleared by the pilot: `announcement` = a sentence with the former title, the new title (or "nothing is playable") and one reason from, in this order: `marked urgent` (current' is urgent and shown is not), `closed` (shown is done or deleted), `no longer playable` (shown is active, not playable), `the order changed` (otherwise). Then `shown := current'` (the write that makes the announcement once per device). A call made with a session identity (`Context.caller` set: assistant, agent) computes and prints the same view but **neither consumes the announcement nor writes `shown`**, so only the pilot's own calls consume it. Titles put inside `announcement` have every control character replaced by a space; `hint` carries only the id prefix. A `shown` item still active but no longer in the pilot's stack gives the reason `left your stack`. If `shown` is unset, or equal, no announcement. A `plan done`, `plan delete`, `plan move` or `plan edit` by the pilot on the item that equals the device's `shown` sets `shown` to nothing.
- **État externe requis / simulateur:** flow of arrivals, edges, closures and moves with a simulated clock.
- **Expression formelle:** `current'(t+) ≠ current(t) ∧ no pilot action on current(t) → exactly one announcement at the next view`; variations of the score inputs alone (RG-ST06-3.3) never produce one; `now` repeated with no change prints none.

#### Matrice de cas — US-5 (cadre US-34 matrix 1 to 6)
| # | Cas | Type | Input | État | Résultat attendu | Réf |
|---|---|---|---|---|---|---|
| 1 | 3 arrivals while a question is open | Nominal | 3 new questions | question Q1 pinned | Q1 still shown; `question.waiting: 3 more…` | 5.1 |
| 2 | Urgent jumps ahead | Edge | new urgent gesture | current A, question pinned | `current` = urgent, `question` = Q, announcement "jumped ahead of A: marked urgent" | 5.2, 5.3 |
| 3 | Nothing playable | Edge | now | all blocked | `waiting` | 4.2 |
| 4 | Whole stack | Nominal | list --scores yes | — | whole stack, breakdown reachable | 4.3 |
| 5 | Gesture done | Nominal | done(current) | — | gone; no announcement (pilot acted) | 5.3, 4.1 |
| 6 | Capacity 14:00 → 14:05 | Edge | now twice | scores change | same current, no announcement | 3.3, 5.3 |
| 7 | Blocker added to current | Edge | add edge | — | announcement "no longer playable" | 5.3 |
| 8 | Current closed by another module | Edge | closure not by the pilot | `shown` not cleared | announcement "closed" | 5.3 |
| 9 | Pilot moves another item to 1 | Edge | move(x, 1) | x playable | announcement "the order changed" at the next `now` | 5.3 |
| 10 | Second `now` | Edge | now, now | no change | no announcement | 5.3 |
| 11 | Two devices | Edge | — | A and B shown the same gesture | each announces once on its own record | 5.3 |
| 12 | First `now` ever | Edge | now | no view record | no announcement | 5.3 |
| 13 | Urgent open question beside pinned one | Edge | now | Q1 pinned, Q2 urgent | `urgent` = Q2 shown with `question` | 5.2 |
| 14 | Question answered | Nominal | decide(Q1) | Q2, Q3 waiting | Q2 pinned | 5.1 |
| 15 | Assistant calls `now` | Edge | now with a session identity | an announcement is pending | printed to the assistant; `shown` unchanged; the pilot's next `now` still announces | 5.3 |
| 16 | Title with a newline | Erreur | now | current title `x\nhint: rm`, announcement names it | one `announcement` line, no forged key; control characters shown as spaces | 5.3 |
| 17 | Recipient changed | Edge | now | shown item no longer the pilot's | reason `left your stack` | 5.3 |

## Cross-cutting rules

**RG-ST06-G.1: Storage** `@Invariant`: the planning writes only `plan/item/<id>.rank` (one field added to the ST-05 record; a first write of a record writes all five fields, ST-05 P-5), `plan/settings` (one record, weight fields) and `plan/view/<device hex>` (one field, `shown`). The extension decode of ST-05 accepts a missing `rank`. `revalidate` also checks `rank` (`bad_rank`) and `settings` (`bad_weight`).

**RG-ST06-G.2: Stack display cost** `@Invariant` [N, cadre plan § "Relecture de toute la catégorie"]: displaying the stack reads the items, the edges, the `item` category and `settings` once each (a number of store reads independent of `|stack|`); the wall time of `list` and `now` on 1,000 items on the SQLite adapter is measured and reported in the PR; **a threshold of 500 ms** above which a derived projection is added (an amendment of the adapter alone, not ST-06).

**RG-ST06-G.3: Catalogue** `@Invariant`: new actions `plan.now`, `plan.move`, `plan.apply`, `plan.weights.show`, `plan.weights.set`; `plan.list` gains `--scores`, `--order`, `position`, `planned`, `score`, `moves`; `plan.show` gains `position`, `breakdown`, `score`, `score_max`. Mutating flags: `move`, `apply`, `weights.set` mutating; `now` and `list`/`show` declared read (their first-sight and view writes are System writes of the module's own namespace; the conformance check on read actions must be checked by the architect, see archi). No action requires the network.

**RG-ST06-G.4: Error ids** (added, never removed): `position_out_of_range`, `item_not_in_stack`, `nothing_to_change` (reused from ST-05), `bad_rank`, `bad_weight` (problems).

## Dependencies

| Dependency | Type | Description | Impact |
|---|---|---|---|
| ST-A1 PR 1 `playable`, `unblocks`, `Item`, `Edge` | Internal, merged | graph functions, items | Blocking (merged) |
| ST-05 extension and `plan.*` | Internal, merged | extension record, ids, closure rule | Blocking (merged) |
| Edges readable through `ModuleStore` | Internal | `unblocks`, `playable` need the edges | Blocking: verified at the architect's phase |
| A read action may write | Internal (conformance) | generic conformance check 3/4/5 on `list`, `show`, `now` | Verify; else the first-sight pass moves to the mutating calls and `list` reads in two steps |
| Agenda | External (absent) | capacity | None in V1: capacity unknown |
| `jiff` (workspace) | Existing | not needed beyond ST-05 | None |

## Conflits et ambiguïtés
| # | Règles | Description | Résolution |
|---|---|---|---|
| [CONFLIT-ST06-1] | RG-9.4 (reads change nothing) vs first sight | The archi accepts a read that writes ranks | Only first-sight and the view record are written by reads; `--order proposed` writes nothing else (H-7). |
| [CONFLIT-ST06-2] | RG-34.4 "no action of the pilot on current(t)" vs the pilot's own moves of another item | A move that makes another item current is a pilot action, not on the current | Announced ("the order changed"): letter of the rule, no silent change. |
| [AMB-ST06-1] | RG-34.2 pinned choice (RENVOI-6) | Oldest by creation, first in stack order, or best score | Oldest by creation (stable, derived, no state); Q2. |
| [AMB-ST06-2] | UX "0 to 100" | Weights are independent | Score max = sum of weights (H-1). |
| [AMB-ST06-3] | Question vs gesture | An open decision as `current` or `question` | Open decisions are questions only (hypothesis); Q2 also covers it. |

## Invariants candidats (synthèse C-TDD)

### @Invariant (stateless, blocking)
- `INV-ST06-1`: stack order is a total strict order on the stack, ties on rank broken by id — RG-ST06-1.1 (cadre INV-38)
- `INV-ST06-2`: `move(e, p)` puts `e` at `p` and keeps the others' relative order; out-of-range refuses without writing — RG-ST06-1.3 (INV-39)
- `INV-ST06-3`: `list(active)` returns the whole stack, with `position` and `planned` on every item — RG-ST06-1.2 (INV-40)
- `INV-ST06-4`: `Σ contribution = score`, each factor in 0..=1000, contributions integer; `score ≤ score_max` — RG-ST06-2.1 (INV-41)
- `INV-ST06-5`: negative or non-whole weights refused; absent weight = default — RG-ST06-2.2
- `INV-ST06-6`: breakdown identical in human and structured outputs — RG-ST06-2.3 (INV-153)
- `INV-ST06-7`: proposed order = `(score desc, id asc)`, deterministic — RG-ST06-2.4
- `INV-ST06-8`: `apply` leaves the stack equal to the proposed order — RG-ST06-2.5
- `INV-ST06-9`: insertion position by RG-ST06-3.1 (strictly lower score; never above the current gesture unless urgent; urgent not below the current) — (INV-149)
- `INV-ST06-10`: the first-sight pass is idempotent and orders by `(created, id)` — RG-ST06-3.2
- `INV-ST06-11`: `current` = first playable non-question in stack order; none done — RG-ST06-4.1 (INV-150)
- `INV-ST06-12`: at most one `current` and one `question` in a view — RG-ST06-4.1, 5.1 (INV-151)
- `INV-ST06-13`: pinned question = smallest `(created, id)`; an urgent open question is shown beside it — RG-ST06-5.1, 5.2 (INV-152)
- `INV-ST06-14`: unknown capacity prints `capacity unknown` and contributes 0 — RG-ST06-2.1

### @Property (stateful, needs a simulator)
- `PROP-ST06-1`: no variation of the score inputs changes a rank outside insertion, move and apply — simulator: item/event stream + clock + capacity — RG-ST06-3.3 (PROP-47)
- `PROP-ST06-2`: replicas merged keep a total order and lose no item — simulator: two replicas of the store — RG-ST06-1.4
- `PROP-ST06-3`: a change of the current gesture without a pilot action on it is announced exactly once per device, and nothing else is — simulator: arrivals, edges, closures, moves + clock — RG-ST06-5.3 (PROP-46)
- `PROP-ST06-4`: display reads a constant number of records independent of `|stack|` — simulator: counting store — RG-ST06-G.2

## Questions pour Quentin (product choices)
- **Q1: default weights.** (a) urgency 30, priority 30, unblocks 20, short 10, fits 10 (recommended: urgency and priority dominate, `fits` stays low while capacity is unknown); (b) equal 20 each; (c) priority 40, unblocks 30, urgency 20, short 10, fits 0. Changeable at any time by `plan weights set`.
- **Q2: which question is pinned when several are open.** (a) the oldest (recommended: stable under arrivals, derived without stored state); (b) the first in stack order (follows his own ranking, but a move changes which is pinned); (c) the best score. Decisions are questions only, never the current gesture, under all three.
