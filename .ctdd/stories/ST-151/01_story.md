# ST-151: gesture contract and pilot-screen bugs

Chantier 6, epic E6-A. Audit 5.2, 5.3 (UI half), 6.1 (UI half), 6.6. Full cycle because `card.ts` builds the body that `gate.rs` authorizes (specs and devil's advocate before code). Needs chantier 5 for the `seen` contract (`seen_version` as `String`, `by_hand` and `decision` seen checks); the tests below pin the UI half and the coder reads the chantier 5 `docs/contract/` note first.

## Verdicts
| Finding | Verdict | Evidence |
|---|---|---|
| 5.2 UI side: `seen` bypass on `by_hand` and `decision` | confirmed (UI half) | `card.ts:197-199` builds `seen` for every kind, but `fingerprint: str(d,'fingerprint') ?? ''` (`card.ts:162`) sends an empty fingerprint when the card carries none; the gate side is chantier 5 |
| 5.3 `u64` to `Number` | confirmed | `card.ts:173` parses `seen_version` with `Number(...)`; any value above 2^53 rounds (`Number('18446744073709551615')` is `18446744073709552000`) |
| 6.6 `SetupPanel` | confirmed | `SetupPanel.tsx:63-79` `validateIt` sets `busy` then awaits sends with no `try/finally`; a throw (`Unreachable` from `runInWindow`) leaves the button disabled for the session. `setup.ts:81-91` `validate` lets a rejected `write` or `mark` escape |
| 6.6 `xtermCsp.ts` | partly confirmed | `xtermCsp.ts:5-24` patches `document.createElement` for good (never undone) and removes a sheet only when `el.remove()` is called; whether xterm 6 calls it on `dispose()` is unverified: T-4 settles it with a fake document |
| 6.6 `Overview` | confirmed | `Overview.tsx:77` is a static "Not implemented yet (ST-53)" tile: handled by ST-153 T-5 |
| 6.1 UI half: polling lost on OAuth return | confirmed | `Environments.tsx:61-84` keeps the connecting environment in `useState`; `return_to: location.origin` (`Environments.tsx:88`) reloads the page, so the state is gone and `done` is never reported |
| `store.tsx` named by the audit | no concrete claim | the audit lists the file without a defect; `store.tsx:135-142` (`changes` loop) read, nothing found |

## Rules
**RG-151-1** `Card.mainVersion` is `string | undefined`: kept only when it matches `/^\d+$/`; `pilotCall` sends it as `seen.version` (a string), never a `Number`.
**RG-151-2** `pilotCall(c, a, note?)` returns `null` when `c.fingerprint === ''`; the screen shows "This request has no version to confirm: reload." and sends nothing.
**RG-151-3** `validate(...)` never rejects: a throwing `write` is `{ok:false, why:'nothing was sent'}` for that call; a throwing `mark` is `written, but not marked` for each written call. `SetupPanel` resets `busy` in a `finally`.
**RG-151-4** `adoptStyles()` installs once; `restoreStyles()` puts the original `createElement` back and drops the adopted sheets.
**RG-151-5** On mount `Environments` reads `arbitre.calendar.connection` once: `running` resumes polling for the environment it names; a `done` or `failed` result is reported once (keyed by its timestamp, kept in `sessionStorage`), never again on a later visit.
**INV-151-1** No `Number()` is applied to a server version string anywhere in `src/` (`seen.version` is opaque).

## Acceptance criteria
AC-1 the tests below; AC-2 `npm run build` green; AC-3 with the chantier 5 server, a card with `seen_version` `"18446744073709551615"` is confirmed without refusal (manual, pilot).

## Dependencies
Chantier 5 contract of `seen`. If the connection record has no timestamp, RG-151-5 reports `done` only on the poll path and the missing field is raised to chantier 5.
