# Functional specifications: ST-13, Arbitrate the day

Sources: `01_story.md`, SPEC-US-13 (RG-13.3, 13.5, 13.7, RG-G6), ST-12 specs (`.ctdd/stories/ST-12/02_specs.md`), ST-59 (`dayplan.rs`, `day.rs`: `fits`, `later`, `slipped`), `crates/core/src/item.rs` (`ItemOp::Create`, `Choose`, `valid`, `may_edit`). Written in English.

## Glossary
| Term | Definition |
|---|---|
| today `T` | the clock's local date, read once. |
| week `W` | `week::window(T, None, None)`: from `T` through the Sunday of its week, or through the Sunday of the next week when `T` is a Saturday or a Sunday (ST-12 RG-ST12-1). |
| horizon `H` | the 14 days from `T`. One agenda read for `H` (`capacities`); `W` is a prefix of `H`. |
| `cap(d)` | effective capacity of day `d`: calendar (or setting, weekend closed) minus recurring blocks (ST-12 RG-ST12-2). 0 on a closed day. |
| question item | an item of type `pending_decision` created by module `plan` with an id starting `plan-q-` (RG-ST13-6). It is not work: it has no load and never moves. |
| day list `L` | the active stack members of the pilot (not question items; not invalid items, RG-ST13-7) whose planned day is none, undecodable, or `≤ T`; in stack order `(rank, id)`. |
| later items | members planned after `T`. `load(d)` = Σ duration of the later items planned on `d`, for `d` in `H`. |
| `rem(d)` | `cap(d) − load(d) −` minutes already sent to `d` by this proposal. May be negative. |
| why | per item of `L`, in this precedence: `urgent`, `slipped` (planned before `T`), `new` (no planned day, or one that does not decode), `planned` (planned `T`). |
| first fit `d*(e)` | the first `d` in `H` with `d > T` and `cap(d) − load(d) ≥ duration(e)` (the options of a question). |
| urgent | `marked_urgent(e)`, or `due(e)` is a valid date and `due < T`, or **late by push**: the day the rule below would send `e` to is after `due(e)`, or none (RG-13.3 with `due_late(due, day)` shared with `week.rs`, the day being the destination here and the first fit there). |
| pinned | an item of `L` with a closed question item for today, answered `plan:<T>` (its `origin_object` is the item, its `chosen` is `plan:<T>`). |
| change | `<id>@<YYYY-MM-DD>`: the item's planned day is set (as ST-12). |

## RG-ST13-1: Capacity and window `@Invariant`
- One agenda read for `H`; `agenda` is `none`, `read` or the port error id (ST-12 RG-ST12-2). No window parameter: today only.
- `T` is read once from the clock and threaded through; the result depends on stored data, the calendar and `T` only.

## RG-ST13-2: The day's proposal `@Invariant`
```
room = cap(T)
stay = []
for e in pinned (stack order):              stay += e; room −= duration(e)
for u in L urgent, not pinned (stack order):
    if duration(u) ≤ room:                  stay += u; room −= duration(u)
    else:                                   unfit += u
R = L minus pinned minus urgent, in stack order
k = length of the longest prefix of R whose durations sum to ≤ max(room, 0)
if cap(T) > 0 and stay is empty and unfit is empty and R is not empty: k = max(k, 1)   # ST-59: a lone first task is kept
stay += R[..k]; pushed = R[k..]
for e in pushed (stack order):
    d = first d in W, d > T, with rem(d) ≥ duration(e)
    if d exists:  move e to d; rem(d) −= duration(e)
    else: no-room handling (RG-ST13-4)
```
- **Late by push (fixpoint)**: `U` starts as the marked or overdue items. After the loop, a pushed item with a valid `due` whose destination `d` is after `due`, or that has none, is added to `U` and the loop runs again from the top (at most `|L|` rounds, `U` only grows, so it ends and is deterministic). Without it an item due tomorrow, ranked last, would slip silently past its due date when tomorrow is full: today's own list is not in `load(d)`, so a first fit measured on later items alone always says "today fits".
- Prefix, not first fit: the day keeps the top of the stack and sends the tail away, as ST-59's `plan.overflow` does (A-3). Urgent items go first whatever their rank.
- An item of `stay` whose planned day is not `T` (none, slipped) gets the change `item@T`; planned `T` already: no change. An item pushed gets `item@d`, with `from` the old day when it had one.
- Items planned after `T` are never in a change (INV-54 analog): only items of `L` move.
- `closed` day (`cap(T) = 0`): `room = 0`, nothing stays unless pinned (urgent items become `unfit`); the lone-first-task rule does not apply (a closed day keeps nothing).
- Deterministic: order by `(rank, id)`; nothing depends on the device or on insertion order.
- Idempotent: after applying every change, a second proposal has no change and no new question (RG-ST13-5).

## RG-ST13-3: Load before and after `@Invariant`
- `before = Σ duration(L)`; `after = Σ duration` of the items that remain on today's list after the changes: `stay`, unfit items and items of no-room handling. `over(x) = max(0, x − cap(T))`. Both are in the answer with `cap(T)` and `cap(T)`'s `blocks`; `free = max(0, cap(T) − after)` is shown so the pilot sees when capacity grew (no pull from later days, A-5).

## RG-ST13-4: When the tool asks `@Invariant`
A question exists only with two or more concrete options (RG-13.5). Option keys: `plan:<YYYY-MM-DD>` (set the item's planned day to that date), `type:gesture`, `title:untitled`, `drop`. Each option has a label saying its effect (day, minutes used, minutes over).
- **`urgent`** (item `u` in `unfit`): options `plan:<T>` (today anyway, `over` minutes over capacity) and `plan:<d>` where `d` is the first day `> T` in `H` with `cap(d) − load(d) ≥ duration(u)`; no such `d`: no question.
- **`overflow`** (item `e` pushed with no day in `W`): options `plan:<T>` (keep today, over capacity) and `plan:<d>` where `d` is the first day in `H` after `W` with `cap(d) − load(d) − (minutes sent there) ≥ duration(e)`; no such `d`: no question.
- No question: a warning instead, `too_long` (duration longer than the widest `cap` of `H`, which is open) or `no_room`; the item keeps its day (no change). The word is the one ST-12 uses (RG-ST12-3).
- **`invalid`** (RG-ST13-7).
- A question exists per item (one question per item and situation); its title names the item, its minutes and what is wrong.
- Question ids (RG-13.7) are the key itself: `plan-q-urgent-<T>-<item id>`, `plan-q-overflow-<T>-<item id>`, `plan-q-invalid-<reason>-<item id>` (`reason` is `title` or `due`; `T` is `YYYY-MM-DD`, so the kind and the date have fixed shapes and the id is unambiguous). Same situation, same id, on every device. No hash: no new FNV copy (`core::item_id` and `agents::key` already hold two), no collision to guard.

## RG-ST13-5: Question lifecycle `@Property`
- **Open**: apply creates the question item for every derived key whose id does not exist: type `pending_decision`, recipient pilot, creator `plan`, `origin_object` = the item, `options`, title. Created in the same write as the accepted changes.
- **No related move while open** (AC-3.4) holds by construction: an item with a derived question is `unfit` or without a day, so it has no change; an item that would get a change has no derived question, and its open question is retired. No separate "held" state.
- **Closed**: answered (`Done`, `chosen` set) or retired (`Deleted`). A closed question is never recreated (its id is taken): the situation then gives no new question that day. A pinned item (answered `plan:<T>`) stays.
- **Retired**: apply retires (sets `Deleted`) every open question item of `plan` whose id is not derived by the current situation (the pilot fixed it, the item was done, the day passed). The proposal lists them in `retire`. **Only when `agenda` is `none` or `read`**: on a port error the capacity is the setting's, a different situation, and retiring would close a question that the next calendar read re-derives with a taken id, so the urgent item would stay over capacity with no question for the day.
- Never two open questions for one key: ids are derived from the key and creation is skipped when the id exists.

## RG-ST13-6: Question items are not work `@Invariant`
- A question item (creator `plan`, type `pending_decision`, id `plan-q-…`) is in the stack like any decision of the pilot, but is excluded from: the day list, `plan.day`/`overflow`/`push` load, the week plan's candidates (ST-12) and every change of this story. One predicate, `Pile::is_plan_question`, used by all.
- The generic pilot routes `arbitre.item.choose`, `done` and `reopen` refuse a question item, recognised by the predicate and not by the id prefix alone: `use_item_answer` (as `ph-`/`cl-` items, `arbitre_pilot.rs` `guard`); the answer is `arbitre.item.answer`.

## RG-ST13-7: Invalid items `@Invariant`
- An active pilot member `i` with `core::valid(i)` failing is **invalid**: empty title (`reason title`) or a dated commitment without due date (`reason due`); title is checked first. It is excluded from `L` (no load, no move) and derives one `invalid` question: reason `title`: options `title:untitled` ("Title it (untitled)") and `drop`; reason `due`: options `type:gesture` ("Make it a gesture, keep the title") and `drop`.
- `drop` sets the item `Deleted` (a tombstone; the discarded values stay in the log, RG-2.4). The scan is by `plan.arbitrate.apply`; `Module::revalidate` is not extended (it receives only the module's own records).

## RG-ST13-8: Actions `@Invariant`
- `plan.arbitrate {}`: not mutating, like `plan.day` it ranks first-sight items. Answer: `{date, agenda, capacity, blocks, before, after, free, stay: [{id, title, duration, why}], moves: [{id, title, duration, why, from?, to}], questions: [{id, kind, item, title, options: [{key, label}], state}], retire: [id], warnings: [{id, title, duration, reason}], changes: [..]}`. `state` is `new` (to be created), `open` or `closed`. `before`/`after` are `{load, over}`. `changes` are the ids and days of every move, in stack order; `questions` sorted by id.
- `plan.arbitrate.apply {changes?}`: mutating, open to any caller (A-4). Recomputes. With `changes` given (a comma-separated or list of `id@day`, an empty text is the empty set): every given change must be in the recomputed `changes`, else refusal `proposal_changed`, nothing written; given a subset, only those are written. With none given: all. In one write: the accepted planned days (extension record created when missing, as `plan.push`), the question items to create, the question items to retire. Returns `{planned, asked, retired}`.
- `arbitre.item.answer {id, option}`: `pilot_only` (`Author::UiUser` only), wiring layer (`arbitre_pilot.rs`, next to `arbitre.item.choose`; the name stays under `item` because a first command word `plan` would be reserved by the foundation and the catalogue would refuse the module `plan`, `Catalog::build`). Refusals: `not_a_question` (not a question item), `question_closed`, `option_invalid` (not among the stored options), `question_stale` (a `plan:<date>` option dated before today). Effect and `Choose` in one apply as the pilot: `plan:<date>` writes the planned day (extension record created when missing); `type:gesture` updates the type; `title:untitled` the title; `drop` sets `Deleted`; then the question is chosen and `Done`. Nothing else changes (RG-13.5).
- Neither apply action touches durations, ranks or priorities beyond first-sight ranking.

## Cases
| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | Monday cap 360, list 120/120/120 all planned today | all stay, no change, `after` 360, `over` 0 | 2, 3 |
| 2 | cap 360, list 4 x 120 planned today | 4th goes to Tuesday (`to`), `from` Monday | 2 |
| 3 | no urgent, slipped, new; cap > 0 | moves equal `plan.overflow`'s tail, day differs only | 2 |
| 4 | slipped item (planned yesterday), room today | change `@Monday`, why `slipped`, `from` yesterday | 2 |
| 5 | slipped item, day full | goes to first later day with room, why `slipped` | 2 |
| 6 | new item (no day), room | change `@Monday`, why `new` | 2 |
| 7 | new item, day full | first later day with room | 2 |
| 8 | agent request waiting for the pilot | arbitrated like any item | 2 |
| 9 | item planned Wednesday | never in `changes`; its minutes lower Wednesday's `rem` for pushed items | 2 |
| 10 | marked urgent item fits (60), day full of planned items | comes in, tail of the others pushed | 2 |
| 11 | urgent item ranked last, others above it | taken first whatever its rank | 2 |
| 12 | overdue (due yesterday) | urgent: same as 10 | 2 |
| 13 | due today, today closed (cap 0), first fit Tuesday | urgent, `unfit`, question | 2, 4 |
| 14 | urgent 480, every cap 360 | no question, warning `too_long`, no change | 4 |
| 15 | two urgent of 240, cap 360 | first stays, second `unfit`: question with `plan:<T>` and `plan:<first fit>` | 2, 4 |
| 16 | today closed, list of three items and one urgent | the three go to later days, urgent asks | 2, 4 |
| 17 | cap 360, first item 480 alone, nothing urgent | kept (ST-59) | 2 |
| 18 | same with an urgent 60 coming in | the lone-task rule does not apply (`stay` not empty): the 480 is in `pushed` but no day has 480 free, so warning `too_long`, no change, it stays; `after` 540, `over` 180 | 2, 4 |
| 19 | Friday, window Fri-Sun, pushed item, Monday has room | `overflow` question: `plan:Fri`, `plan:Mon` | 4 |
| 20 | pushed item, every day of the 14 full | no question, warning `no_room`, no change | 4 |
| 21 | pushed item longer than the widest open day | warning `too_long` | 4 |
| 22 | item with an open urgent question, then the pilot shortens it so it fits | question retired; the item gets its change; nothing moved while it was open | 5 |
| 23 | closed question answered `plan:<T>` | pinned: stays, takes room first, no question | 2, 5 |
| 24 | pinned item and a full day | the others are displaced to fit around it | 2 |
| 25 | closed question answered `plan:<later>` | item is later, not in `L` | 2, 5 |
| 26 | apply, then apply again | second proposal has no change, no new question | 2, 5 |
| 27 | apply with a subset of `changes` | only those written; questions still created | 8 |
| 28 | apply with a change not in the proposal | `proposal_changed`, nothing written (no question either) | 8 |
| 29 | `changes` in another order, duplicated | accepted (set) | 8 |
| 30 | no `changes` given / empty text | all accepted / none moved, questions created | 8 |
| 31 | before and after | literal minutes for a day with slipped, new, urgent | 3 |
| 32 | agenda fails | capacity from the setting, `agenda` = port error id | 1 |
| 33 | 3 h of meetings today | capacity 180, more pushed | 1, 2 |
| 34 | capacity raised, nothing slipped | no pull from later days; `free` shown | 3 |
| 35 | recurring block 30 min today | capacity net | 1 |
| 36 | empty stack | no change, no question | 2 |
| 37 | same data in two insertion orders | identical output | 2 |
| 38 | planned day stored as `soon` | new | 2 |
| 39 | planned today, capacity dropped | tail pushed to a later day | 2 |
| 40 | `T` a Saturday | `cap(T)` 0: all of `L` goes to Monday or later (window = next week) | 1, 2 |
| 41 | question item exists in the stack | not in `L`, `before`, week plan, `plan.day` load | 6 |
| 42 | same situation computed on two devices, then merged | same id (`plan-q-urgent-<T>-<id>`); one question item after the exchange | 4, 5 |
| 43 | open question, the pilot lowers the duration so it fits | next apply retires it (`Deleted`), `retire` lists it | 5 |
| 44 | question of yesterday still open | retired by today's apply; today's situation gets its own key | 5 |
| 45 | derived question whose id exists as retired | state `closed`, not recreated | 5 |
| 46 | answer `plan:<d>` | planned day written, question `Done`, `chosen` set, one write, nothing else | 8 |
| 47 | answer a closed question; unknown option; non-question id; author CLI/assistant | `question_closed`; `option_invalid`; `not_a_question`; `pilot_only` (through the dispatcher, as the memory answer test does: `execute` alone never checks it); nothing written | 8 |
| 48 | answer `plan:<yesterday>` | `question_stale`, nothing written | 8 |
| 49 | `arbitre.item.choose`/`done`/`reopen` on a question item | `use_item_answer` | 6 |
| 50 | simulated merge: A makes it a dated commitment with a due date, B later clears the due date; exchange | merged item invalid, one `invalid` question (`type:gesture`, `drop`) | 7, 4 |
| 51 | invalid item, empty title | question `title:untitled`, `drop` | 7 |
| 52 | invalid item | no load, no move; stays out of `L` | 7 |
| 53 | answer `type:gesture` / `drop` | item valid / `Deleted`; question `Done` | 7, 8 |
| 54 | apply twice on a fresh invalid item | one question item | 5 |
| 55 | Monday, item due Tuesday ranked last, Monday full of planned items, Tuesday full of later items, Wednesday free | round 1 pushes it to Wednesday, after its due date: it becomes urgent, round 2 takes it first today (change `@Mon`, why `urgent`) and the tail of the others is pushed; not a silent push to Wednesday | 2 |
| 56 | an urgent question is open, the agenda then fails (setting capacity) and the apply runs | the open question is **not** retired; with the agenda back it is still the one open question | 5 |
| 57 | the pilot shortens an urgent item (question retired), then lengthens it again the same day | no second question (id taken), item over capacity, warning only: Known consequence | 5 |

## Known consequences (not defects)
- An item with an open question stays where it is: until the pilot answers, the day can be over capacity by it (`after` shows it).
- A question never comes back for the same key once closed (answered or retired): an item that becomes invalid again after being fixed gets no second question (same key, id taken); an answered urgent question is not re-asked the same day.
- Nothing is pulled forward from later days when capacity grew (A-5); `free` tells the pilot.
- Questions are not rate-limited: five overflowing items give five questions. Grouping is deferred (RENVOI-6, A-6).
- Two devices with different calendars derive different options for one key: the fields merge per field (last write wins) and the pilot sees one question.
- Creation, retirement and the planned-day writes are one write; the read before them is not atomic with it (a gesture added in between is caught by the next call).
- A question item takes a rank like any decision of the pilot and is listed in the stack; the generic choose on it is refused with a pointer. `plan.edit` and `plan.move` still reach it (the module created it): retyping it makes it work for the predicate; accepted, the pilot's own tools.
- Today's capacity is the whole local day whatever the hour (ST-09 A-2).
- An urgent or overdue item the pilot planned after today is a later item: never moved, no warning (A-9).
- A module can squat a question id (ids derive from the key) and so suppress the question; agents are semi-trusted (errors and traceability), accepted.
- `after` counts unplanned and unfit items as on today's list, as ST-59 counts an unplanned item.
