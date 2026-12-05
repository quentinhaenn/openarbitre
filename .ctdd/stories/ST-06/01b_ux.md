# UX — ST-06: `arbitre plan`, the stack, the score, the current gesture

Input: `01_story.md`. Constraints taken as given (same as ST-05 UX): the single generic human renderer (`arbitre_core::render`: one `path: value` line per leaf, keys alphabetical, a list repeats the path, an empty list prints nothing), exit codes (refusal 1, usage 2), the frozen input schema subset (**an optional input may not be a boolean or a list**), ids accepted as a unique prefix of 4+ characters (ST-05). ST-06 owns `arbitre-plan` only: **the human output is designed through key names and by leaving keys out.**

## 1. Context of use

| Who | Where | Attention |
|---|---|---|
| Quentin between two agent runs | terminal next to the editor, agents running | very low: wants one answer, then back to the work |
| Quentin planning (Monday, after a burst of arrivals) | same terminal | medium: scans 20 to 300 items, moves a few |
| The assistant | tool call, JSON | none |

Frequency: `now` many times a day; `list` a few; `move` a few a week; `weights` and `apply` rarely.

## 2. Journeys

**J1. What now?** `arbitre plan now` returns the one current gesture, the pinned question if any, an announcement if the gesture changed. Never the pile. Retained between steps: nothing.

**J2. I just finished it.** `plan done --id 3fa9` ⇄ *context switch: retype the id* (already kept short by prefixes). Then `plan now`. To save a step, `plan now` prints the exact `plan done --id <prefix>` in its `hint` line (copy, no lookup).

**J3. Read the stack.** `plan list` lists in stack order, with `position`. `plan list --scores yes` adds the score per item. `plan show --id` gives one item's full breakdown. Reading is in one command each: no mode to switch.

**J4. Move one.** `plan move --id 3fa9 --to 1` returns the item with its new position; the neighbours are not repeated.

**J5. Ask what the tool would do, then do it.** `plan list --order proposed` = the stack as `apply` would leave it (same lines, plus `moves`), `plan apply` does it and says how many moved ⇄ *two commands by design: the preview is read-only so a script or the assistant can look without risk.*

**J6. Tune.** `plan weights show`, `plan weights set --urgency 40 --priority 20`; other weights stay.

**J7. Mistake.** `plan move --id 3fa9 --to 999` → `error: position 999 does not exist: the stack has 14 items (1 to 14)`, exit 1.

## 3. Command shape

| Command | Options (required in bold) |
|---|---|
| `plan now` | none |
| `plan list` (ST-05, now in stack order) | `--status active\|done`, `--scores yes`, `--order stack\|proposed` |
| `plan show` | **`--id`** (now with the breakdown) |
| `plan move` | **`--id`**, **`--to N`** (1 = first) |
| `plan apply` | none |
| `plan weights show` | none |
| `plan weights set` | any of `--priority N`, `--fits N`, `--urgency N`, `--short N`, `--unblocks N` (0 to 100, whole numbers) |

Choices made for the reader:
- **Weights are whole numbers 0 to 100**, defaults summing to 100 (Q1): readable as "percent of the score", no decimals to type; the score prints on a 0 to 100 scale too, so `contribution` adds up to `score` by eye.
- **Factor names in the output are the user's words**: `priority`, `time available` shown as `fits`, ... ; the key is `fits` with the value text "capacity unknown" when unknown. One word per factor, the same in options, keys and messages.
- `--order proposed` is an enum, not a boolean (schema rule).
- No `plan next`/`plan current` alias: one verb, `now`.

## 4. Output (human)

### `plan now`
```
$ arbitre plan now
announcement: the current gesture changed: "review the contract" (a1b2) was first; "fix the build" is now first because it is marked urgent
current.due: 2026-12-11
current.duration: 30
current.id: 7c0de417a3
current.position: 1
current.title: fix the build
current.type: gesture
current.why: first playable item of your stack
hint: when done: arbitre plan done --id 7c0d
question.id: 55ab09e211
question.title: keep the old API for v1 clients?
question.waiting: 2 more questions wait
```
- `announcement` sorts first and is **one sentence that says what, then why**; it is absent when nothing changed. It is shown once per device (the next `now` will not repeat it).
- When an urgent item is shown with a pinned question, `current` is the urgent item (its `why` says `marked urgent`, and the announcement names the gesture it jumped ahead of), and `question.*` stays: both visible, nothing hidden.
- `question.waiting` only when others are waiting; `question.*` absent without an open question.
- `current.due`, `current.why` etc. are left out when empty.
- Nothing playable: no `current`; `waiting: 3 items wait on others` and `hint: list them with arbitre plan list`.
- Empty: `note: nothing to do; add an item with arbitre plan add`.

### `plan list` (stack order)
```
$ arbitre plan list
items.creator: plan
items.duration: 60
items.duration_origin: proposed
items.id: 3fa9c1d2e0b4
items.planned: not planned
items.position: 1
items.title: send the quote to X
items.type: commitment
items.creator: plan
...
```
- `position` is the new line that matters; `planned: not planned` is the mark (AC-1.3); `planned` carries the day when there is one. Both are present for every item, so the mark is never missing.
- Unchanged ST-05 rules: absent when empty (`due`, `overdue`, `urgent`), `creator` first, `note` when empty.
- `--scores yes` adds `items.score: 62` (0 to 100). `--order proposed` adds `items.moves: from 9 to 1` only for items that would move.

### `plan show` (breakdown)
```
$ arbitre plan show --id 3fa9
breakdown.fits.contribution: 0
breakdown.fits.value: capacity unknown
breakdown.fits.weight: 10
breakdown.priority.contribution: 15
breakdown.priority.value: 0.5
breakdown.priority.weight: 30
breakdown.short.contribution: 8
...
creator: plan
...
position: 4
score: 62
```
Each factor is a trio `value`, `weight`, `contribution` and the five contributions add up to `score`. The factors sort alphabetically (`fits, priority, short, unblocks, urgency`): that is the order in the weights command too.

### `plan move`, `plan apply`
`plan move` prints the moved item (list shape, one item). `plan apply` prints `moved: 6` and `note: the stack is now in proposed order`; `moved: 0` with `note: already in proposed order`.

## 5. States
| State | What the user sees | What he can do |
|---|---|---|
| Empty stack | `note: nothing to do; add an item with arbitre plan add` | add |
| All blocked | `waiting: 3 items wait on others` | list to see them |
| 1,000 items | full list, no paging (AC-1.1); `--status`/id narrow it | pipe to `head`, or `now` |
| Capacity unknown | `breakdown.fits.value: capacity unknown` | nothing to do until an agenda exists |
| Gesture changed while away | `announcement` on the next `now`, once | read it, continue |
| Unknown or ambiguous id | as ST-05 (candidates listed) | retype |

## 6. Options

| | A. Generic renderer, careful keys (recommended) | B. Custom compact table for `now` and `list` | C. Wide output only (every key, every time) |
|---|---|---|---|
| Sketch | as above | `1  3fa9  commitment  60m  not planned  send the quote to X` | 15 lines per item |
| Solves | JSON = human data; MCP and GUI get the same result for free; zero change in core | densest scan of 300 items | simplest |
| Cost | ~15 lines of key choices | a second renderer, in a frozen module, plus a JSON/human drift | 0 |
| Sacrifices | length: ~8 lines per item | the "one result document for every surface" rule | readability |

**Recommendation: A**, same reasoning as ST-05; the daily gesture is `plan now` (about 12 lines), not the long list. If scanning 300 lines proves painful in real use, a compact flag is a follow-up (backlog), not ST-06.

## 7. Verifiable criteria (for the specificateur)
- UX-1: `plan now` never prints more than one `current` item and one `question`, whatever the stack size.
- UX-2: when the current gesture changed without a pilot action, the first `plan now` after prints one `announcement` containing the former and the new title and a reason; the second prints none.
- UX-3: with an urgent item and a pinned question, both `current` and `question` are present in the same output.
- UX-4: `plan list` prints `position` and `planned` for every item; `planned` is `not planned` when no day is set, in human and in JSON.
- UX-5: `plan show` prints, for each of the five factors, `value`, `weight`, `contribution`; the five contributions sum to `score` (integers, exact).
- UX-6: unknown capacity prints `capacity unknown` as the `fits` value, never `0` or `false`.
- UX-7: `--to 0`, `--to <len + 1>`: refusal naming the valid range; nothing written.
- UX-8: `plan list --order proposed` writes nothing but the first-sight insertion of items not yet ranked (specs H-7); `plan apply` after it yields exactly that order.
- UX-9: every refusal of this story names the fix or the valid range.
- UX-10: `plan now` prints a `hint` with the `plan done --id <prefix>` command of the current gesture, the prefix being unique.
- UX-11: weights are shown and entered as whole numbers 0 to 100; 101, -1, 3.5 are usage errors naming the bound.
