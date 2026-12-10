# ST-131: ctdd, static checks on the law (sorts, model checking)

Specs: `.ctdd/cadre/ctdd-lang/lang.md` 4.3, 4.4, 9.1 (passes 2 and 3), 9.3; decisions L-4, L-15, L-16, L-18 to L-23. Epic: `.ctdd/cadre/refonte-4-epics.md` E4.1. Needs ST-130's tree.

## Need
Before any code exists, the compiler says whether a law is well typed and whether its state machines are coherent, and shows the path to every broken state.

## Acceptance criteria
- AC-1 Sorts (4.3): every path, call and built-in gets one of `int`, `decimal`, `percent`, `duration`, `bool`, `enum`, `instant`, `list`, or one of the kinds `entity`, `text`, `numeric` (lang 4.3), by inference, never declared. Paths through a bound variable are normalized to their list element (`work_item.phases[].state`, lang 4.4). Errors: `sort_unknown` (a compared path with no evidence), `sort_conflict` (two sorts for one path, both spans named), `sort_mismatch` (comparison across sorts, `int` with `decimal` allowed), `arithmetic_refused` (`-` on anything but two instants). An enum's members are the values the law names for that path. Built-ins: `count` is `int`, `length` is `int`, `empty` is `bool`, `first(list of s)` is `s`.
- AC-2 Pass order (9.1): sorts run on the tree alone, model checking on the tree and the sorts; neither reads code.
- AC-3 Model (9.3, L-16, L-23): state variables are the enum paths of `\transition` and `\temporal` rules; a path under a binder `\in` a list is one variable per element, lists from 0 to `bound` elements (each length explored). Initial states: every state where every `\initial` holds for each bound element. One step is one `\allow` applied to one element, all its moves together, guards read before the step; a temporal rule adds an *armed* boolean: its `\when` event (`\created` at the initial state, or a `\becomes` step) arms it, and a firing step, possible wherever it is armed and its `\unless` does not hold, applies `\then` and disarms it (lang 9.3). A guard that is not a comparison of enum paths, values, `count` and `\precedes` (a call, a number) is unknown: both outcomes explored.
- AC-4 Findings, judged over all explored lengths together: `unreachable` (a member never reached at any length, certain), `move_collision` (two moves of one compound step write one element), `contradiction` (an `\allow` and a `\forbid` on the same move, certain), `invariant_broken` (an `\invariant` false in a reached state, with the shortest path as a list of steps; a warning naming the guard when the path passes an unknown guard), `terminal` (reached states with no step out: data for the `.spec`, never an error), `state_space_too_large` (more than 10^6 reached states: the check stops and says so), `not_explored` (a domain without `\initial`: warning).
- AC-5 Deterministic: same law, same findings in the same order, same paths (breadth-first, steps tried in rule order, then element order).

## Out of scope
Names and code (ST-132): sorts here are checked against code there.
