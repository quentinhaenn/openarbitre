# Arbitrations for Quentin: ST-59

Defaults below are taken and the work continues; a different answer is cheap to apply.

## A-1 : Slipped tasks listed first?
- **Question**: frame 04 lists slipped tasks first "until reordered"; the list is the stack, whose order is the pilot's.
- **Options**: (a) mark only; (b) a server-side "slipped first" view that overrides the stack order.
- **Recommendation**: (a). Order stays the one truth (`plan.list`); the badge and banner carry the signal.

## A-2 : Is the capacity setting pilot-only?
- **Question**: `plan.capacity.set` could be `pilot_only` (Touch ID window) or open like `plan.weights.set`.
- **Recommendation**: open, as the weights: a planning preference, reversible, no authorization behind it.

## A-3 : What slips, without a calendar?
- **Question**: no task carries a day today, so nothing slips until a day exists. Days come from `plan edit --planned`, from the push, or (later) from the calendar.
- **Recommendation**: ship as is; a day only exists when the pilot or the push gives one. An automatic "planned today at first sight" would write on every read.

## Quentin's answers (2026-12-06)

A-1, A-2, A-3: defaults accepted (slipped tasks marked, not moved; capacity setting open; nothing slips until a task carries a day).
