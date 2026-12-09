# ST-142: the go gate re-reads what the pilot judged

Chantier 5, epic E5-A. No dependency. Local to `crates/cli/src/serve/gate.rs`; the UI half is chantier 6.

## Need
The gate (`gate.rs`) checks the gesture fingerprint, the forge object and the proof in order, but only `agents.gesture.grant` runs the last two (`:362-365`). A by-hand gesture or a decision (`agents.gesture.done`, `arbitre.item.choose`) is closed without re-reading the object the pilot saw. The version the page sends round-trips through a JavaScript `Number`, which cannot hold a 64-bit hash. A merged or closed PR with a matching version still passes.

## Verdicts
| Finding | Verdict | Evidence |
|---|---|---|
| 5.2 bypass on `by_hand`, `decision` | confirmed in part | fingerprint compared when the card reads (`gate.rs:350-361`); card unreadable skips it (`:57,:351`); forge re-read only for `grant` (`:362-365`); `fingerprint` defaults to "" (`:60`) so an absent `seen` equals an empty fingerprint |
| 5.3 `seen_version` precision | confirmed | `forge.rs:78-83` FNV-1a u64; `card.ts:173` `Number(...)`; `gate.rs:177-180` reads `Value::Int` (i64) |
| 5.3 no `Open` check | confirmed | `gate.rs:142-156` |
| critical proof for by-hand and decision | by design: they authorize nothing to run; question 3 | `grant` alone carries `critical` |

## Acceptance criteria
- AC-1 `seen.version` is accepted as a decimal string (the full u64); a non-negative `Int` up to 2^53 is still accepted until chantier 6; anything else is `input_invalid`.
- AC-2 For a `code_review` object, a state other than `Open` refuses `object_not_open`.
- AC-3 `agents.gesture.done` and `arbitre.item.choose` on a card with a main object re-read it (version and state), as `grant` does; the proof and production confirm stay on `grant`.
- AC-4 A gesture-bound action whose card does not read, or whose fingerprint is empty, is refused `gesture_unreadable`; `arbitre.item.choose` on a non-gesture item keeps passing.

## Contract change (thawed until v2)
`body.seen.version` is a string. New refusal ids `object_not_open`, `gesture_unreadable`.

## Tasks
T-1 string version, T-2 `Open`, T-3 re-read for by-hand and decision, T-4 unreadable card. See `04_plan.md`.

## Out of scope
`card.ts` (`:173`, `:198`) sending a string; a critical proof for decisions.
