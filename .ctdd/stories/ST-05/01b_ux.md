# UX — ST-05: `arbitre plan`, the user's own items

Input: `01_story.md`. Constraints taken as given: the single generic human renderer (`arbitre_core::render`, RG-ST03-2.3: one `path: value` line per leaf, keys in alphabetical order, a list repeats the path, an empty list prints nothing), the exit-code table (refusal 1, usage 2), the frozen schema subset (**an optional input may not be a boolean or a list**, `catalog.rs`), ST-04's "module not enabled" message. ST-05 owns `arbitre-plan` and `wiring/plan.rs` only: like ST-22, **the human output is designed through key names and by leaving keys out**.

## 1. Context of use

| Who | Where | Attention |
|---|---|---|
| Quentin, between two agent runs or leaving a meeting | a terminal already open next to the editor | low: types one line, wants a confirmation and the id |
| Quentin reviewing his day | same terminal, `plan list` | medium: scans 5 to 30 items |
| The assistant (MCP, ST-07) | tool call, JSON | none: structured result |

Frequency: several adds a day, a list a few times a day, done/edit as often as adds.

## 2. Journeys

**J1. Note something.** `arbitre plan add --title "send the quote to X" --type commitment --due 2026-12-11` → the created item, `id` among the lines. Nothing to remember after, except that it is there.

**J2. Finish it.** `arbitre plan list` → find the line → `arbitre plan done --id 3fa9` ⇄ *context switch: read an id, retype it.* Kept short by accepting a **unique id prefix of at least 4 characters** (git-style); an ambiguous prefix is refused and lists the candidates' id and title.

**J3. Correct it.** `arbitre plan edit --id 3fa9 --priority high --minutes 90` → the item after the change. One command, several fields.

**J4. Look back.** `arbitre plan list --status done` → the history, same lines.

**J5. Mistake.** `arbitre plan add --title "call bank" --type commitment` → `error: a dated commitment needs a due date: add --due YYYY-MM-DD`, exit 1, nothing written. The message says the fix, so no help lookup.

## 3. Command shape

| Command | Options (required in bold) |
|---|---|
| `plan add` | **`--title`**, **`--type gesture\|decision\|commitment`**, `--due YYYY-MM-DD`, `--priority high\|normal\|low` (default normal), `--urgent yes\|no` (default no), `--minutes N` |
| `plan edit` | **`--id`**, then any of `--title`, `--type`, `--due`, `--remove-due yes`, `--priority`, `--urgent yes\|no`, `--minutes N` |
| `plan done` | **`--id`** |
| `plan delete` | **`--id`** (declared as a deletion) |
| `plan list` | `--status active\|done` (default active) |
| `plan show` | **`--id`** |

Choices made for the reader, not for the code:
- **Short type names** `gesture`, `decision`, `commitment`: the foundation's `pending_decision` / `dated_commitment` are mapped in the module; the same short names come back in the output.
- **Priority as words** (`high`, `normal`, `low`), stored as 0/1/2 (RG-9.6). Nobody remembers that 0 is the highest.
- **`--urgent yes|no`** and **`--remove-due yes`**: enums, because an optional boolean is not allowed in an input. `--remove-due` reads as what it does; `--due ""` would be a trap.
- **`--minutes`**: the unit is in the option name, so `--minutes 90` cannot be misread. Durations like `1h30` are skipped (one parser more for a rare gain).

## 4. Output (human)

Keys of an item, alphabetical, as the renderer prints them. **A key is left out when it has nothing to say**: `due` when there is none, `overdue` and `urgent` when false. So a typical item is 7 lines, not 11, and a mark that is present is a mark that is true.

```
$ arbitre plan list
items.creator: plan
items.due: 2026-12-04
items.duration: 60
items.duration_origin: proposed
items.id: 3fa9c1d2e0b4
items.overdue: true
items.priority: normal
items.title: send the quote to X
items.type: commitment
items.creator: plan
items.duration: 90
items.duration_origin: you
items.id: 81bb04aa9c17
items.priority: high
items.title: review the contract
items.type: gesture
items.urgent: true
```

- `creator` sorts first in every item, so a repeated `items.creator:` marks a new item (the ST-22 trick, for free).
- `duration_origin` is `proposed` or `you`, not `fixed`: it answers "who said so?" in one word.
- `status` is shown by `show` only; in a list, the `--status` asked already says it.
- Lists are in creation order until ST-06 ranks the pile.

**Empty states.** The renderer prints nothing for an empty list, which looks like a hang. Each list result carries a `note` when empty (`note: no active items; add one with arbitre plan add`, `note: nothing done yet`), as ST-22 does. `--json` gets `items: []` and the note.

**Errors** (stderr, `error: <message>`, exit 1 refusal / 2 usage), each message names the fix:
- `a dated commitment needs a due date: add --due YYYY-MM-DD`
- `the title is empty`
- `--minutes` outside 1 to 2400: the catalogue's usage message (exit 2), which names the option and the bound
- `no item 3fa9` / `3fa9 matches 2 items:` followed by `candidates.id` / `candidates.title`
- `this item was created by agents: close it from the local interface` (CONFLIT-32)
- `this item is done: it can no longer be changed`
- `nothing to change: give at least one of --title, --type, …` (refusal, exit 1: see specs RG-ST05-4.1)

## 5. Options

| | A. Full items, absent keys omitted (recommended) | B. One summary line per item | C. Full items, every key always |
|---|---|---|---|
| Sketch | as above | `items: 3fa9 ! send the quote to X · commitment · due 12-04 (late) · 60 min? · normal` | 11 lines per item, `urgent: false`, `due:` empty |
| Solves | readable, JSON = human data, no renderer change | densest scan, 1 line per item | simplest code |
| Cost | ~10 lines (skip on `None`/`false`) | a formatting function, and JSON gets a string or a duplicated field; drifts from ST-06's pile view | 0 |
| Sacrifices | length (~7 lines per item) | structured JSON or a single source of truth | readability: 30 items = 330 lines |

**Recommendation: A.** B fights the generic renderer and the "one result document for every surface" rule; ST-06 redesigns the pile view (one current gesture) anyway, so the list's density matters for a few weeks only.

## 6. Verifiable criteria (for the specificateur)

- UX-1: `plan add` with only `--title` and `--type gesture` succeeds; the result shows `duration_origin: proposed` and `priority: normal`.
- UX-2: Any command taking `--id` accepts a unique prefix of ≥ 4 characters; an ambiguous prefix is refused (exit 1) and lists every candidate's id and title; a prefix under 4 characters is a usage error (exit 2).
- UX-3: In human output, `due`, `overdue` and `urgent` lines appear only when they carry a value or are true; JSON follows the same rule (absent key, not `null` or `false`).
- UX-4: Every item in a list prints `creator` as its first line.
- UX-5: An empty list prints a `note:` line naming the next command; `--json` gives `items: []` plus `note`.
- UX-6: Every refusal message of § 4 names the fix (the option or the place to act).
- UX-7: Types and priorities are entered and shown as the words of § 3, never as internal names or numbers.
