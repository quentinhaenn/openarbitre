# Arbitrations for Quentin: ST-12

Defaults below are taken and the work continues; a different answer is cheap to apply (most are one rule in `week.rs`).

## A-1: Which days make "the week"? (AMB-5)
- **Question**: the v3 sheet says from the day of execution to Friday. The pilot plans Monday morning or Friday evening.
- **Options**: (a) `from` defaults to today, the window ends on Sunday of that week; Friday evening he asks for next week with `from` = next Monday (the interface offers "this week" and "next week"); (b) a rolling 7 days from today; (c) always the next calendar week.
- **Default**: (a). Closed days (weekend, absence) take nothing, so Sunday as end costs nothing; (b) would plan Friday evening onto the rest of Friday.
- **Recommendation**: (a).

## A-2: First fit or stack order of days? (INV-53)
- **Question**: a small low-ranked item may land on an earlier day than a larger higher-ranked one that did not fit there.
- **Options**: (a) first fit per item in rank order (v3 INV-53, case 2); (b) a cursor that never goes back: days follow the stack order strictly, gaps stay empty.
- **Default**: (a): fewer unplaced items, the stack order still decides who gets the room first. "Items keep their stack order" is read as the order of placement.
- **Recommendation**: (a). If you want the days to follow the stack strictly, (b) is a three-line change.

## A-3: Rebuilding a week that already has days (RG-13.2)
- **Default taken 2026-12-07**: fill only; `replan` is deferred (see A-12).
- **Question**: what does a second run do?
- **Options**: (a) default fills only what has no day (and slipped items) and keeps every planned day; explicit `replan` moves everything planned inside the window (items planned between today and `from`, or after the end, stay); (b) always replan; (c) never replan, remove days by hand.
- **Default**: (a). `replan` shows, for each moved item, the day it leaves, and is never the default control in the interface.
- **Recommendation**: (a).

## A-4: Items planned before today (slipped)
- **Question**: INV-54 says no planned day changes; a slipped item has a past day.
- **Options**: (a) a past day is not a decision for the future: the item is placed again, the answer shows `from`; if nothing fits it keeps its old day; (b) slipped items keep their day until "Arbitrate the day".
- **Default**: (a). Otherwise a week plan made on Monday would leave last Friday's leftovers off the week.
- **Recommendation**: (a).

## A-5: Confirm first or apply directly?
- **Question**: ST-59's push shows a proposal and applies exactly what was shown.
- **Options**: (a) `plan.week` shows, `plan.week.apply` applies; an optional `changes` list guards against a stack that changed in between (the interface always sends it, the CLI may omit it); (b) one action that writes at once; (c) the guard required on every call.
- **Default**: (a). Fill mode only gives a day to items that had none, so a direct apply from the CLI is safe; the interface goes through the shown proposal.
- **Recommendation**: (a).

## A-6: Times inside a day
- **Question**: does this story place items on a timeline (free intervals of ST-09)?
- **Options**: (a) no: a day holds a set of items in stack order; (b) yes, now.
- **Default**: (a). The week plan only needs capacities. Times are decided when "Arbitrate the day" or the block plan (ST-14) needs them; the free intervals from ST-09 stay available.
- **Recommendation**: (a).

## A-7: Interface as a second PR
- **Default**: yes. PR 1 is the Full-zone rules and actions; PR 2 is the Gen-zone week view, opened after PR 1 merges. A single PR would mix a mutation-gated Rust change with a screen.

## A-8: Who may declare a recurring block
- **Scope** (independent read): three mutators, not one: `plan.block.set` and `.remove` (an agent session can set `1440 daily` and zero the pilot's capacity, or delete his routines), and `plan.week.apply` (with `replan`, it reshuffles every planned day).
- **Options**: (a) all open to any caller, like `plan.capacity.set`, `plan.edit --planned`, `plan.push`, none of which is `pilot_only` today; the log keeps the author; (b) `pilot_only` on the three (`check_pilot`: interface only, no CLI, which breaks the Monday-morning terminal use and the "interface offers nothing the CLI lacks" rule); (c) open, except `replan` (apply) which goes with `changes` (already so).
- **Default**: (a) with (c)'s guard. No new attack surface: an agent can already set the capacity to 1 minute or move any item's day. Not an authorization question in the CONTRIBUTING sense (no gesture authorization, presence or executor): the cycle settles it here, no foundation amendment.
- **Default taken 2026-12-07**: (a), all three mutators open to any caller.
- **Recommendation**: (a). If you want planning actions pilot-only, do it for `plan.capacity.set`, `plan.edit`, the blocks and the week together, in a separate story.
- **Decision (Quentin, 2026-12-07):** defaults kept (as taken on 2026-12-07 above).

## A-9: Do blocks reduce today's capacity in `plan.day`?
- **Options**: (a) yes: one capacity function, so the Today header and the week view agree; (b) week plan only.
- **Default**: (a). With no block declared nothing changes (ST-09 behaviour).
- **Recommendation**: (a).

## A-10: Weekend, one rule or two? (independent read)
- **Question**: ST-09 A-5 closes Saturday and Sunday only after a successful calendar read (no calendar or an agenda error: the setting, as ST-59). The week plan must not place work on a weekend whatever the calendar. Two rules, one function with a flag (`capacity_of(date, weekend_closed)`).
- **Options**: (a) two modes: `plan.day` as ST-09, the week plan always closed (specs RG-ST12-7; the Today header and the week view can differ on a Saturday); (b) one rule: weekend always closed in `calendar_day` and in the fallback, amending ST-09 A-5 in PR #204 before it merges (ST-59's `plan.day` on a Saturday then shows 0, "first task kept"); (c) one rule the other way: the week plan follows ST-09 and may place on a Saturday without a calendar.
- **Default**: (a): it holds with ST-09 and ST-59 as merged or proposed.
- **Default taken 2026-12-07**: (b) in ST-12 docs only: the single `capacity_of(date)` lands in PR 1a (T-3), which amends ST-09 A-5; PR #204 is not touched. `plan.day` on a Saturday shows 0 after PR 1a. (ST-09's arbitration file is not on this branch, so no pointer line is added there: when #204 merges, add one line to its A-5 saying "superseded by ST-12 A-10".)
- **Recommendation**: (b). A weekend is not a calendar fact; one source of truth; the pilot who works one Saturday sets it by hand. One line and a test in #204.
- **Decision (Quentin, 2026-12-07):** CHANGED. The weekend is no longer "always closed": capacity is a setting per weekday, with the weekend at 0 by default (a pilot who works one Saturday sets it). This replaces the single `capacity_of(date)` rule of PR 1a that closed Saturday and Sunday outright, and supersedes the ST-09 A-5 pointer. A small follow-up story carries it (per-weekday capacity: record, setting action, `capacity_of` reading it), to land before more Today work.

## A-11: Urgent and overdue items in the week plan (independent read)
- **Question**: RG-13.3 says an urgent item is "not placed automatically" and a question is asked (ST-13). Until then the top of the stack (first sight puts urgent items first) is absent from the week, reserves no capacity, and the only way out is `plan.edit --planned`.
- **Options**: (a) skipped with `urgent` (spec literal, as written); (b) placed first on its first fit, flagged `urgent`, in `changes` (breaks RG-13.3); (c) skipped, but its line carries `suggest`: the first day it would fit (else the first open day), display only, never in `changes`; the screen offers a one-click `plan.edit --planned`.
- **Default**: (a): no spec change taken without you.
- **Default taken 2026-12-07**: (c): `suggest`, display only, never in `changes` (specs glossary, cases 50, 51).
- **Recommendation**: (c): keeps RG-13.3, shows the pilot where the urgent item would go, costs one field and one case. (b) only if ST-13 slips far.
- **Decision (Quentin, 2026-12-07):** defaults kept (as taken on 2026-12-07 above).

## A-12: Keep `replan` in this story? (independent read)
- **Question**: the pilot's framing asks for a plan built on request and amended each morning (ST-13); it does not ask for `replan`. It costs the kept/placeable split by mode, `id@none`, cases 20-22 and 44, the `changes_required` rule, and it clears the day of what does not fit (such items fall back on today's list).
- **Options**: (a) keep (as written); (b) defer: fill mode only, undo by `plan.edit --planned`; add `replan` when asked.
- **Default**: (a).
- **Default taken 2026-12-07**: (b), `replan` deferred and removed from story, specs, archi, plan, cases (numbers 20 to 22, 44, 47 unused) and the `changes_required` id. Listed under Known consequences as later.
- **Recommendation**: (b) (YAGNI; ST-13's daily amend is the way back).
- **Decision (Quentin, 2026-12-07):** defaults kept (as taken on 2026-12-07 above).
