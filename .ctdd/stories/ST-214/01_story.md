# ST-214: Presence fix, the three outcomes of a pilot action

Rewritten 2026-12-22 on `main` at 4c59f0ba. The version of 2026-12-21 is in git (99cdf9cc); what changed and why: `05_da_review.md`, "Second version".

## Need

A write sent from the page ends in one of three ways:

1. **Not sent**: Touch ID was cancelled, the server could not be reached to open the window, or another action holds the page.
2. **Refused**: the server answered with a refusal.
3. **Unknown**: the request left and no readable answer came back. The action may be done, not done, or still running.

The page must never say "Nothing was sent" or "Refused" for (3): the pilot would merge or send a second time, or trust a failure that was a success.

**Already on `main` (PR #577, ST-211):** `runInWindow` keeps the window step apart from the send, and answers a lost send with the id `unreachable` and truthful words (`UNKNOWN_OUTCOME`, `api.ts`). `run` answers the same id.

**Still wrong on `main`:**

| # | Where | What the pilot sees |
|---|---|---|
| G-1 | `alone` (`store.tsx`), so `act` (authorize, send back…), `setting`, `decide`, `switchModule` | a lost send says "The server cannot be reached. Nothing was sent." |
| G-2 | every write whose answer is cut or unreadable (`parse` gives `unexpected`) | "Refused: The server answered something this page does not understand." |
| G-3 | the Touch ID prompt, when the server cannot be reached | the prompt stays on "busy", and every later action is ignored until a reload |
| G-4 | `enrolHere`, `removeKey`, `recheck`, closing or opening the window from the header | nothing at all: the error is not caught |
| G-5 | `card.ts` `sentence` | "Refused: the server stopped answering; this may have been received" |
| G-6 | writes on the plain route: `Knowledge`, `ComputeSummary`, `SetupPanel` | "Nothing was sent" |
| G-7 | other plain-route writes: `Agenda`, `Inbox`, `Project`, `Sessions`, `Cockpit` | "The server cannot be reached.", with no word on the doubt |
| G-8 | the status line | gone after 6 seconds, the only trace of the doubt on most screens |

## Decision of the pilot (recorded, 2026-12-21)

"Presence I-3: correct globally in a separate PR. Distinguish (1) cancelled before sending, (2) explicit refusal, (3) unknown result after a lost response. No automatic replay. Verify BOTH paths of store.tsx."

## Acceptance criteria

- **AC-1** Every write of the page gives one of the three outcomes, in the words of `02_specs.md`.
- **AC-2** A lost or unreadable answer is never worded "Nothing was sent", "Refused" or "failed".
- **AC-3** The page never sends an action a second time without a new click of the pilot. A sequence stops at the first unknown outcome. (What the browser itself may do: RG-21.)
- **AC-4** A server that cannot be reached while the window opens is outcome (1), and never locks the page.
- **AC-5** No screen clears an input, ticks an item, closes or moves on after an unknown outcome.
- **AC-6** Reads keep their behaviour.
- **AC-7** No `.rs` file, `docs/contract/`, `presence.ts`, `App.tsx`, server action or dependency changes.
- **AC-8** ST-213 and ST-205 read the three outcomes with one adapter: `null` not sent, id `unreachable` unknown, any other id refused.
- **AC-9** A successful re-read never turns an unknown outcome into a success or a failure.
- **AC-10** What each action guarantees when sent twice is written before any resend by hand (`02_specs.md`).

## Size, zone, stops

Size **S to M**: three tasks, one PR (`04_plan.md`). Zone **Full**: `api.ts` and `store.tsx` carry presence and the authorization gesture. Full cycle.

1. **The pilot signs the plan** before any red test, and gives a go on the PR after the border review: presence and authorization.
2. A need for a contract row, a server action or a request id: stop and report.
3. A coder returns with a test file or a file outside `zones.toml`: reject.

## Not in scope

- No retry, no "send again" button, no request id, no lookup of an outcome.
- No new screen, dialog or persistent warning (arbitration 4).
- Reads, `readSetting`'s own send included.
- The merge box of ST-220 (#586), which already keeps an unknown outcome written in place.

## Dependencies

None. Shared interface files are also edited by stream C (Work, Needs you): `store.tsx`, `api.ts`, `card.ts`, `Sessions.tsx` and `Cockpit.tsx` are announced to it before T-2.
