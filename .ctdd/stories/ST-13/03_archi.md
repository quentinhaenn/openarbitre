# Architecture: ST-13, Arbitrate the day

Zone: **Full** for the rules and actions (`arbitrate.rs`, `question.rs`, `dayarb.rs` of `arbitre-plan`; the `Pile` predicate and the `day_list` filter in `lib.rs`/`dayplan.rs`; `crates/cli/src/wiring/plan_question.rs`; the `guard` edit in `arbitre_pilot.rs`); **Gen** for the interface (third PR). No new crate, no new dependency. Frozen contract untouched: `Context`, `Module`, `Clock`, `Store`, `ItemOp`, `Actor` unchanged. A question is an existing item type (`pending_decision`) with existing fields (`options`, `origin_object`, `chosen`); no new record category; new error ids are add-only (`question_closed`, `question_stale`, `not_a_question`, `use_plan_answer`; `option_invalid`, `proposal_changed`, `pilot_only` exist). Builds on ST-12 PR 1a (`capacities`, `capacity_of`, merged), PR 1b (`week.rs`, `weekplan.rs`, PR #216) and ST-59 (`day.rs`). **Code starts after #216 merges** (shared `urgent` rule and `propose` filter); the interface after #219.

| File | Role | Change |
|---|---|---|
| `crates/plan/src/arbitrate.rs` | pure `arbitrate_day(today, caps, later, list, pinned) -> Proposal`: stay, moves, unfit, warnings, question seeds, before/after | new |
| `crates/plan/src/question.rs` | pure: question keys, ids (FNV-1a 64), titles, options, the invalid scan, `derive`/`diff` against existing question items (create, retire, held, closed) | new |
| `crates/plan/src/dayarb.rs` | actions `plan.arbitrate`, `plan.arbitrate.apply`: read pile and agenda, call the pure functions, one write | new |
| `crates/plan/src/week.rs` | `urgent` rule factored out (`due_late(due, first_day)`), used by both | extend |
| `crates/plan/src/lib.rs`, `dayplan.rs`, `weekplan.rs` | `Pile::is_question`; question items excluded from `day_list`, week candidates; descriptors, dispatch | extend |
| `crates/cli/src/wiring/plan_question.rs` | `arbitre.plan.answer`, `pilot_only`, one apply as the pilot (ST-34 D-6 pattern) | new |
| `crates/cli/src/wiring/arbitre_pilot.rs` | `guard`: refuse question items by the predicate, not the prefix (`use_plan_answer`) | extend |
| `crates/plan/tests/arbitrate.rs`, `crates/cli/src/wiring/plan_question_tests.rs` | module tests with `SimAgenda`, `SimStore`, two stores merged | new |
| `crates/web/ui/src/day.ts`, `screens/Today.tsx`, `greyed.ts` | proposal and questions (PR 3) | new, extend |

Decisions
1. **One pure function for the day**, no I/O and no clock, on literals: the same prefix rule as `plan.overflow`, plus urgent first, pinned first, and the first fit among the later days of the week (the rule of `plan_week`). `plan.overflow`/`plan.push` stay (ST-59): one shows tomorrow, the other the week; same prefix (regression case 3).
2. **Amend, never rebuild.** Only items of today's list can get a change; items planned later are read as load. The week plan is the planned day of each item (ST-12 decision 2): nothing new is stored for the proposal.
3. **The question lives in the foundation stack**: an item of type `pending_decision`, recipient pilot, creator `plan`, `origin_object` = the item concerned, options as `(key, label)`. It is deterministic: `plan-q-<fnv64(key)>`, key from the situation (`urgent|T|id`, `overflow|T|id`, `invalid|id|reason`). Creation is skipped when the id exists, so two runs, or two devices after a merge (record fields merge per field), give one question (RG-13.7, AMB-22). A retired question (`Deleted`) keeps its id: no recreation (the id is taken).
4. **Option keys are effects** (`plan:<date>`, `type:gesture`, `title:untitled`, `drop`), and every date is in the key. The answer applies exactly the stored option; staleness is a date compare. No option needs a typed value (YAGNI; the pilot uses `plan.edit` and the question retires itself).
5. **Who writes what.** The module (`Actor::Module("plan")`) creates and retires its own question items and writes planned days (its own extension records); it may not edit a foreign item (`may_edit`), and `Choose` needs the pilot. So the answer is a **wiring action as the pilot** (as `source answer`, ST-34 D-6, and `memory answer`, ST-42): effect on any item, planned day, `Choose` and close, in one `apply_items`. It is `pilot_only` (`Author::UiUser`): an agent session does not decide for the pilot. The proposal apply is open to any caller (ST-12 A-8 reasoning: it only moves planned days, the log keeps the author).
6. **Question items are not work.** One predicate `Pile::is_question` (creator `plan`, `pending_decision`, id prefix `plan-q-`) removes them from the day list, the week candidates and every change; without it a question would be planned on a day with 15 minutes (`default_duration`) and could ask about itself. The generic `arbitre.item.*` pilot routes refuse them with a pointer, as for `ph-`/`cl-` items.
7. **Held and pinned come from stored questions only**: open question for a derived key suppresses that item's change (the day is computed as if it moved); a closed one answered `plan:<T>` pins the item first in the day. No extra state.
8. **Invalid items are scanned, not revalidated**: `Module::revalidate` is frozen and sees only the module's own records, but a merge can break a foundation item. The apply scans active members with `core::valid`; the item is out of the day until fixed. `plan`'s `revalidate` keeps its role for its own records.
9. **Calendar read once** for `H` (14 days) through `capacities`; `W` is its prefix. A port error falls back as in ST-12.
10. **Interface in a third PR**, Gen zone, calling catalogued actions only (`greyed.ts` `availability`).
11. Not done (YAGNI): times inside the day (A-1), pull-forward (A-5), grouped questions, expiry, typed answers, a scheduled run (ST-11), a cache of the calendar, an undo of an applied day.

Flow of `plan.arbitrate.apply`: `first_sight` (ranks) → one agenda read for `H` → read stack, later loads, question items → `arbitrate_day` → `question::derive` (create, retire, held) → compare `changes` as a subset → one `write` (planned days, creates, retires).

Flow of `arbitre.plan.answer`: read the question item and its options → refuse closed, stale, unknown → ops `[effect, Choose]` and the planned-day change → one `apply_items` as `Actor::Pilot`.
