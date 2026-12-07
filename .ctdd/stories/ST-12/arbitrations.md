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
- **Default**: (a). Fill mode only gives a day to items that had none, so a direct apply from the CLI is safe; the interface and `replan` go through the shown proposal.
- **Recommendation**: (a).

## A-6: Times inside a day
- **Question**: does this story place items on a timeline (free intervals of ST-09)?
- **Options**: (a) no: a day holds a set of items in stack order; (b) yes, now.
- **Default**: (a). The week plan only needs capacities. Times are decided when "Arbitrate the day" or the block plan (ST-14) needs them; the free intervals from ST-09 stay available.
- **Recommendation**: (a).

## A-7: Interface as a second PR
- **Default**: yes. PR 1 is the Full-zone rules and actions; PR 2 is the Gen-zone week view, opened after PR 1 merges. A single PR would mix a mutation-gated Rust change with a screen.

## A-8: Who may declare a recurring block
- **Options**: (a) any caller of the module, like `plan.add`; (b) `pilot_only` (needs the presence window).
- **Default**: (a). A block only lowers capacity, it moves no item and authorizes nothing; (b) would make the CLI useless for it.
- **Recommendation**: (a).

## A-9: Do blocks reduce today's capacity in `plan.day`?
- **Options**: (a) yes: one capacity function, so the Today header and the week view agree; (b) week plan only.
- **Default**: (a). With no block declared nothing changes (ST-09 behaviour).
- **Recommendation**: (a).
