# Architectural framing: ST-58, Defer a request

## Codebase perimeter

| Module | Current role | Impact | Action |
|---|---|---|---|
| `crates/agents/src/pilot.rs` | pilot rules (`grant_checks`, `revoke`, `send_back`, `done`), `Extension` | the deferral rule, one field read | Add `DEFER_MAX_MINUTES`, `defer`, `Extension.deferred_until` |
| `crates/cli/src/wiring/agents_pilot.rs` | descriptors, pilot dispatch, writes | one action | Add `DEFER`, descriptor, `defer_gesture` |
| `crates/cli/src/wiring/agents.rs` | catalogue dispatch | one arm | Add `pilot::DEFER` to the pilot arm |
| `crates/cli/src/wiring/agents_reply.rs` | `agents.gesture.show` | one output field | Add `deferred_until` |
| `crates/web/ui/src/{card,store,greyed}.ts*`, `screens/{Needs,Panel}.tsx` | card, list, panel | order, choices, buttons | Modify (Gen) |
| `CONTRIBUTING.md` | glossary, frozen-contract amendments | one line each | Edit |

`crates/agents` touched: `pilot.rs` only (no new file, no `refusal.rs` change: `gesture_not_authorizable` is reused). Epic 2's PR touches other files of the crate; a collision is a merge of main, no rebase.

## Patterns respected
- Pure rule in `arbitre-agents`, wiring reads, decides, writes (`03_archi.md` of ST-44).
- Pilot action = `pilot()` descriptor + `pilot_action` dispatch + gate (presence, fingerprint) already generic: no change in `serve/`.
- Time as decimal-ms text in the gesture record, like `modified_at`; the clock is `ctx.clock`.
- Page: a pure function in `card.ts`, tested with `node:test`; the store applies it once, every screen follows.

## Interfaces
- New action `agents.gesture.defer`: input `{id, minutes}`, output `{id, changed, deferred_until?}`; `pilot_only`.
- `agents.gesture.show` gains optional `deferred_until`. `agents.reply` unchanged.
- No new error id, no new record, no frozen type changed. CONTRIBUTING's amendment list gets one line (actions are listed there).

## DDD classification

| Component | Zone | Rigor |
|---|---|---|
| `pilot.rs` rule, `agents_pilot.rs` action | Full (by omission) | a pilot action beside the go; mutation catch-up target |
| `agents_reply.rs` | Std | one read-only field |
| `card.ts`, `store.tsx`, `greyed.ts`, `Needs.tsx`, `Panel.tsx` | Gen | ordering and buttons |

## Constraints
- The action writes one field and nothing else (INV-1); no item op.
- No surface other than the page route can call it (pilot_only).
- Mutation catch-up files (gate suspended): `crates/agents/src/pilot.rs`, `crates/cli/src/wiring/agents_pilot.rs`.

## Anti-patterns seen
- Ordering in `plan.list` or `arbitre-core` would reach the CLI list but freezes more types for a one-hour story (A-2).
- A new state word `deferred` would break the closed state set (INV-ST44-4) and tell the agent about a private choice.
- Timezone on the server: the host has none the page does not already know (A-3).
