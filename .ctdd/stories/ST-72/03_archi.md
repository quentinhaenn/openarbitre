# Architectural framing: ST-72, No re-run on an unknown outcome

## Codebase perimeter

| Module | Current role | Impact | Action |
|---|---|---|---|
| `crates/agents/src/exec.rs` | take rules, `settle`, recovery | the state rule and its step | Add `outcome_unknown_since_go`; extend `take_checks` |
| `crates/agents/src/refusal.rs` | refusal ids | one id | Add `OUTCOME_UNKNOWN = "gesture_outcome_unknown"` |
| `crates/agents/src/reply.rs` | `reading`, `NEXT_*` | the session's next line | Add `NEXT_UNKNOWN`; one branch |
| `crates/cli/src/wiring/agents_exec.rs` | envelope take, `close_lost` | one message string | Reword the `OUTCOME_RECOVERED` reason |
| `crates/web/ui/src/card.ts`, `screens/Panel.tsx` | actions under unknown | `go` back in state `waiting`, one sentence | Modify (Gen) |
| `CONTRIBUTING.md`, `docs/decisions/ST-37-executor.md` | frozen error ids, take order | one amendment line each | Edit |

`crates/agents` touched: `exec.rs`, `refusal.rs`, `reply.rs` (a few lines each). Epic 2 (ST-70, ST-52) writes other files of the crate; a conflict is expected only on `refusal.rs` (appended constant) and would be one line.

## Patterns respected
- Pure rules in `arbitre-agents`, wiring reads and sequences: the rule is a function of `Extension`; the take already builds `Facts` and calls `take_checks`.
- One check where every caller routes through it: the envelope's `take` serves CLI, MCP and the page route, so no surface-specific code.
- Closed state set kept: the session's information goes in `next`, not in a new state.
- Rule keyed on stored facts: no new field, no migration.

## Interfaces
- New refusal id `gesture_outcome_unknown` (additive; CONTRIBUTING lists error ids as add-only).
- `agents.reply` output unchanged in shape; only the `next` text differs in the locked case.
- `agents.gesture.run` descriptor unchanged (a refusal id is not part of the input or output schema); its description may gain "refused while the outcome is unknown" if the descriptor text is not frozen (checked in T-1).

## DDD classification

| Component | Zone | Rigor |
|---|---|---|
| `exec.rs` (rule and take order) | Full | authorization and executor: full cycle, mutation target |
| `refusal.rs` | Full (by omission) | constant |
| `reply.rs` | Full (by omission) | reads authorization |
| `agents_exec.rs` | Std | message only; the rule is not here |
| `card.ts`, `Panel.tsx` | Gen | hides or shows actions only |

## Constraints
- Nothing runs, nothing is written on the refusal.
- The rule reads only stored `authorized` and `last_outcome`; the lease file is not consulted.
- Mutation catch-up files (gate suspended): `crates/agents/src/exec.rs`, `crates/agents/src/reply.rs`.

## Anti-patterns seen
- A check in the page or in the CLI front-end would leave the session's MCP route open: kept in `take_checks` only.
- Putting the rule in `taker_rule` would also run it at the step-7 recheck and in anything else that calls it; `take_checks` is the narrower seam.
- Stringly result: `Outcome.result` is a `String` checked against `"unknown"`; `Res::Unknown.as_str()` is the single source, used in the rule.
