# Functional specifications: ST-58, Defer a request

## Traceability
- Source: `01_story.md`; ST-44 specs (pilot actions, `open`, closed state set INV-ST44-4); ST-61 (`show` fields). Code read: `crates/agents/src/pilot.rs`, `crates/cli/src/wiring/{agents_pilot,agents_reply,agents}.rs`, `crates/cli/src/serve/gate.rs`, `crates/cli/tests/pilot.rs`, `crates/web/ui/src/{card.ts,store.tsx,greyed.ts,screens/*}`.
- Status: VALIDATED by default (arbitrations A-1 to A-7 take their defaults).

## Glossary

| Term | Definition |
|---|---|
| Deferral | `deferred_until` on `agents/gesture/<id>`: decimal milliseconds (store clock) as text, like `modified_at`; empty or absent = none. |
| Deferred | `deferred_until` is later than the reader's now. After that time the request is not deferred, whatever the field still holds. |
| Minutes | The input of the action, an integer 0 to 10080 (one week). |

## SPEC-US-1: The action (Ref US-1)

**RG-1.1: the rule** `@Invariant`
- Ref AC: US-1/AC-1.1 to 1.4; A-4, A-7.
- Pure function `pilot::defer(facts, minutes, now) -> Result<Option<i64>, Refusal>` in `crates/agents/src/pilot.rs`. Order of checks, the first failure wins:
  1. `open(f)` (RG-ST44-1.5): done -> `gesture_not_authorizable` "already done"; deleted -> "deleted".
  2. recipient `Agent` -> `gesture_not_authorizable` "addressed to an agent".
- Result: `Some(now + m * 60000)` with `m = minutes` clamped to `0..=DEFER_MAX_MINUTES` (10080; the action's schema already bounds it, the clamp keeps the arithmetic safe); `None` when `m = 0` (clear).
- Does not read `executing`, `authorized`, `stale`, `playable`: ordering is allowed in every state (AC-1.4).

**RG-1.2: the write** `@Property`
- Ref AC: US-1/AC-1.1, 1.2.
- `agents.gesture.defer` (`pilot_only`, `mutating`), input `id` (gesture id), `minutes` (required, integer 0 to 10080). Output `{id, changed, deferred_until?}`: `changed` is false when the new value equals the stored one (clearing an absent deferral); `deferred_until` is present when set.
- When changed: one `apply` of the single field `deferred_until` (text of ms, or empty to clear) on `gesture/<id>`. No item op, no other field, no `modified_at`.
- An unknown id or an item without extension: `gesture_unknown` (as the other pilot actions).

**RG-1.3: the field read** `@Invariant`
- `Extension.deferred_until: Option<i64>`, parsed from text; empty or not a whole number reads as `None` (the request shows at its place; nothing is lost).

**RG-1.4: closed surface** `@Invariant`
- Ref AC: US-1/AC-1.6, 1.5.
- The action is `pilot_only`, so conformance check 7 keeps it off the CLI and the MCP list; `agents.reply` is not changed (no new state word, `next` text identical).

## SPEC-US-2: The reading (Ref US-2)

**RG-2.1: show** `@Property`
- Ref AC: US-2/AC-2.1.
- `agents.gesture.show` output gains `deferred_until` (optional integer, >= 0), present when the extension holds one. Add-only field of an open read.

**RG-2.2: the order** `@Property`
- Ref AC: US-2/AC-2.2, 2.3; A-2.
- Page-side pure function `byDeferral(cards, now)`: the cards not deferred first, then the deferred, each group in the input order (stable). Deferred means `deferredUntil > now` (equal: not deferred). The store applies it to the cards it exposes and re-applies it at the next expiry (timer set to the earliest `deferredUntil` in the future).

## SPEC-US-3: The page (Ref US-3)

**RG-3.1: the choices** `@Property`
- Ref AC: US-3/AC-3.1; A-3.
- Pure `deferChoices(now: Date)` in `card.ts`, in local time: always "in 1 hour" (60); "this afternoon" only when `now.getHours() < 12`, minutes up to 14:00 today rounded up; "tomorrow", minutes up to 09:00 of the next calendar day, rounded up. `minutes` of every choice is in 1 to 10080.

**RG-3.2: the call** `@Property`
- `pilotCall` maps `{t:'defer', minutes}` to `agents.gesture.defer` with `{id, minutes}` and the usual `seen` (the gate's fingerprint check stays).

**RG-3.3: the panel and the row** `@Property`
- Ref AC: US-2/AC-2.4, US-3/AC-3.2 to 3.4; A-1.
- Panel, state `waiting` bar: "Remind me:" with the choices as buttons when the catalogue offers `agents.gesture.defer`; else the existing greyed buttons. When the card is deferred: "Reminds you at HH:MM UTC" and a "Show now" button (`minutes` 0). After a choice, the panel closes (like Refuse).
- Row: a deferred row adds "· reminds you at HH:MM UTC" to its sub-line.
- The action goes through `act` (window first, A-1); success shows the usual "Done.".

## Properties and invariants

- INV-1: a deferral never changes `state`, `fingerprint`, `modified_at`, recipient, `authorized`, `stale` or status (test: field-by-field before and after).
- INV-2: `agents.reply` is identical before and after (state word and next line).
- INV-3: a refused deferral writes nothing (writes count unchanged).
- INV-4: the deferral changes the order only; every card stays in `cards` (counts unchanged).
