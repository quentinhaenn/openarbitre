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
| G-4 | `enrolHere`, `removeKey`, `recheck`, `checkLive`, closing or opening the window from the header | nothing at all: the error is not caught |
| G-5 | `card.ts` `sentence` | "Refused: the server stopped answering; this may have been received" |
| G-6 | writes on the plain route: `Knowledge`, `ComputeSummary`, `SetupPanel` | "Nothing was sent" |
| G-7 | other plain-route writes: `Agenda`, `Inbox`, `Project`, `Sessions`, `Cockpit`, `Environments` (capacity) | "The server cannot be reached." with no word on the doubt, or nothing |
| G-8 | the status line | gone after 6 seconds, the only trace of the doubt on most screens |
| G-9 | a cancelled Touch ID | "Refused: Touch ID did not complete", or nothing at all; nothing either when another action holds the page |
| G-10 | `Panel`, `VerbBar`, `Inbox`, `Agenda`, `Project`, `Sessions` | the form closes or the typed text is lost, whatever the answer; `Milestones` shows no outcome at all |
| G-11 | `Inbox`, handing an item to an agent | when marking the item gets no answer: "could not be marked: it stays new" |
| G-12 | `pr_merge_unconfirmed`, a doubt the server itself states | "Refused: the merge may or may not have happened" |

## Decision of the pilot (recorded, 2026-12-21)

"Presence I-3: correct globally in a separate PR. Distinguish (1) cancelled before sending, (2) explicit refusal, (3) unknown result after a lost response. No automatic replay. Verify BOTH paths of store.tsx."

**Validation of this plan (pilot, 2026-12-22)**, relayed by the orchestrator, with four conditions:

1. The browser's own resend (RG-21) is accepted **for now**.
2. The page never replays an action by itself.
3. A wait without an answer ends in an unknown outcome the pilot can act on, never in a frozen page. The first text left this out (RG-23): it is now built.
4. What the pilot typed is kept.

The stop before the merge stays.

## Acceptance criteria

- **AC-1** Every write of the page gives one of the three outcomes, in the words of `02_specs.md`. Outcome (1) is always said, and never as a refusal.
- **AC-2** A lost or unreadable answer is never worded "Nothing was sent", "Refused" or "failed".
- **AC-3** The page never sends an action a second time without a new click of the pilot. A sequence stops at the first unknown outcome; independent items sent together each get their own. (What the browser itself may do: RG-21.)
- **AC-4** A server that cannot be reached while the window opens is outcome (1), and never locks the page.
- **AC-5** What the pilot typed is kept until the server has accepted: its form stays open, or opens again with the text in it. A confirmation question or a selection may close: the next send then needs a new choice.
- **AC-6** Reads keep their behaviour.
- **AC-7** No `.rs` file, `docs/contract/`, `presence.ts`, `App.tsx`, server action or dependency changes.
- **AC-8** ST-213 and ST-205 read the three outcomes with one adapter: `null` not sent, id `unreachable` unknown, any other id refused. Two server ids state a doubt and count as unknown too: `pr_merge_unconfirmed`, and `session_lost` as the answer of a launch, whose words on the page do not change.
- **AC-9** A successful re-read never turns an unknown outcome into a success or a failure.
- **AC-10** What each action guarantees when sent twice is written before any resend by hand (`02_specs.md`).

- **AC-11** No request of the page waits for ever: at its limit, a write is unknown, a window step is "Nothing was sent", a read shows the service as down, and the page is free (RG-23 to RG-25).

## Size, zone, stops

Size **M**: three tasks, one PR (`04_plan.md`). Zone **Full**: `api.ts`, `store.tsx` and `Panel.tsx` carry presence and the authorization gesture. Full cycle.

1. **The pilot signs the plan** before any red test (done, 2026-12-22), and gives a go on the PR after the border review: presence and authorization.
2. A need for a contract row, a server action or a request id: stop and report.
3. A coder returns with a test file or a file outside `zones.toml`: reject.

## Not in scope

- No retry, no "send again" button, no request id, no lookup of an outcome.
- No new screen, dialog or persistent warning (arbitration 4).
- Reads, `readSetting`'s own send included.
- The merge box of ST-220 (#586), which already keeps an unknown outcome written in place.

## Dependencies

PRs #584 and #586 (ST-220) merge first: #586 brings the merge box, and a journey that matches the present words of an unknown outcome.

Stream C (Work, Needs you) also edits shared files: `store.tsx`, `api.ts`, `card.ts`, `Panel.tsx`, `VerbBar.tsx`, `Sessions.tsx` and `Cockpit.tsx` are announced to it before T-2.
