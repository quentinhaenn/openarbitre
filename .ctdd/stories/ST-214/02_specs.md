# ST-214: Specs

Rule ids are stable: a rule kept from the first version keeps its number. Layers: [U] unit test on a literal, [H] test with a real `fetch` against a `node:http` server, [J] journey of the built page in headless Chrome against a stub (the pattern of `render/review-live.mjs`).

## Outcomes

| | (1) Not sent | (2) Refused | (3) Unknown |
|---|---|---|---|
| When | the window did not open, or another action holds the page | the send returned a refusal the server wrote | the send got no answer within its limit (RG-23), or one the page cannot read |
| Value | `null` (`runInWindow`, `run`, `switchModule`), `false` (`setting`, `decide`) | the server's `{ok: false, id, message}` | `{ok: false, id: 'unreachable', message: UNKNOWN_OUTCOME}`; `false` for `setting`, `decide` |
| Words | why, and that nothing was sent (RG-22) | `Refused: …`, as today | `UNKNOWN_OUTCOME`, without "Refused" |
| After | page free | page free, state read again as today | page free, state read again, line kept 20 s |

`UNKNOWN_OUTCOME` becomes: `No readable answer came back: this may have been done, or may still be finishing. Read the state before trying again.`

"May still be finishing" is a fact of the server: once a request is read, its worker runs the action to the end, whether or not the page is still there.

## Rules

- **RG-01 [J]** Not sent is `null` or `false`, and no action request leaves. `decide` has no window step: its only outcome (1) is a page held by another action.
- **RG-02 [H]** A refusal the server wrote is returned unchanged.
- **RG-03 [H]** Only the send of the action can give (3). A server that cannot be reached during the window step gives (1).
- **RG-04 [U]** `sentence('unreachable', …)` and `outcomeLine` give `UNKNOWN_OUTCOME` alone. The page's own ids `touch_id`, `enrol` and `unexpected`, and `pr_merge_unconfirmed`, also lose the "Refused" prefix; that last one reads "The merge may or may not have happened: refresh the list before trying again." The unknown words match none of `/nothing was sent|refused|failed|not applied/i`.
- **RG-05 [J]** After an unknown outcome the page has called `fetch` once for the action. Nothing sends it again, neither a timer nor the end of a wait.
- **RG-06 [J]** After an unknown outcome the state is read again at least once, for plain-route writes as well. If that read fails too, the page shows the service as down.
- **RG-07 [J]** After each outcome the next action is accepted.
- **RG-08 [U]** A status line that says a doubt (`UNKNOWN_OUTCOME`, an unconfirmed merge or mark, a lost session that may be running) stays 20 s, any other 6 s. A newer line replaces it.
- **RG-09 [J]** `act`, `setting`, `decide`, `switchModule`, `run` and `runInWindow` all follow the table: one journey step each.
- **RG-10 [J]** In `act`, the second Touch ID proof is not the send: a failure there is (1). The confirm text and the proof are sent once. An unknown go never reads "Authorized" nor "Refused".
- **RG-11** [J] `SetupPanel.chain` and `Project.replay` stop at an unknown outcome. Handing an item to an agent says that the mark is not confirmed. [U] `validate` writes the other items; an unknown item says so and is **unticked**, so that validating other items does not send it again. An unknown mark reads "written, mark not confirmed".
- **RG-12 [J]** AC-5, on each screen of G-10 and on the message typed to an agent. A form that now stays open turns its button off while it sends. An answer empties a field only if it still holds what was sent, and closes only the box, request or question it was sent from.
- **RG-13 [H]** `read` never gives the unknown outcome: a read that is lost stays `Unreachable`, an unreadable one stays `unexpected`.
- **RG-14 [J]** The body of each write is the same as before: the stub records it, the test compares it with a literal. No key or request id is added.
- **RG-16 [J]** A server that cannot be reached inside the Touch ID prompt shows "Nothing was sent: the server cannot be reached." in the prompt. Cancel frees the page.
- **RG-17 [H]** Four real answers: cut after the headers, JSON cut short, plain text, a refusal. The first three give (3), the last gives (2). The server receives one request each time.
- **RG-18 [J]** The outcome stays unknown when the read that follows shows the action done.
- **RG-19** The page never promises "no second effect". What a resend by hand does: next table.
- **RG-20 [J]** Enrolling, removing a key, re-checking a source, "Check live state" and closing the window say their unknown outcome too. "Check live state" says "Checked" only when both its calls succeeded.
- **RG-21** Known limit, measured: **the browser itself can send a request again**. When a reused connection closes without a single byte of answer, Chrome may resend it, unseen by the page. In one of three such runs, one `fetch` reached the stub six times; the two others, once. An answer cut after its headers was not resent (two runs). `anvil serve` closes a connection that way when its process stops in the middle of a request (read in the code, not reproduced). A pilot action resent to the restarted server is then refused, because the window's secret lives in memory only; a plain-route write has no such guard. Nothing is built for it here (arbitration 6). The test stubs send the headers before they cut.
- **RG-22 [J]** A chain of actions that opened the window itself goes on: its second action never reads "the Touch ID window is closed". Outcome (1) is always said, as "Nothing was sent: " followed by the reason, without "Refused": the page is held ("another action is running."), the window is closed (`run`: "the Touch ID window is closed."), Touch ID was cancelled, or the reason the window, the proof or the production confirmation gave. The browser's own message is kept word for word: `needsFreshClick` reads it.
- **RG-23 [U][H][J]** Every request of the page has a limit (condition 3 of the pilot): 120 s, and 10 min for `law.verify` (it runs `cargo test`), `anvil.calendar.connect` (it waits for a person, 180 s on the server), `diff.summarize` (a fetch, then a model call of 120 s at most) and `diff.report` (a fetch, then an analysis without a limit). The page may also stop a request for its own reason, such as a report replaced by another. At the limit the page stops waiting: a write is unknown, a window step is outcome (1), a read is `Unreachable`. The wait for a change (`/api/changes`) is the exception: the server holds it while nothing changes, so at its limit the page asks again and stays live. A page that drops that wait cancels it: Chrome opens six connections at most to the service. For the same reason the 5 s look at the window waits for the previous one. Touch ID has its own limit in the page, 65 s, because the browser may ignore the `timeout` it is given. The other server limits found in the code are shorter (an agent launch 60 s, a git fetch 60 s); a slower action becomes unknown, and says it may still be finishing.
- **RG-24 [J]** After an unknown outcome the page is free at once: the read that follows (RG-06) does not hold it. After a success or a refusal that read holds the page 5 s at most, against a second click on a button that is about to go. Reads can overlap: one that ends after a newer one is dropped, its failure too. The page reads the window's state right after opening it, and forgets that it is open as soon as an answer says otherwise: the next click offers to open it again. An action clicked before that read ends carries the old `rev`, which the server refuses if the state moved. At most 3 reads are sent at once, the others wait within their own limit: Chrome opens six connections; the wait for a change and one open terminal hold two, and reads without an answer must leave one for the next action. Not covered, when the service is silent: two terminals or more, a second tab of the page, and requests sent in the background as a `POST`; the action then waits for a connection, and is unknown at its own limit.
- **RG-25 [J]** An answer that comes after the limit changes nothing: the request is closed. The server still finishes the action, and the words say so.

## What a second send does

Read on `main` in `docs/contract/ST-208.md` ("Replay guarantee per action") and `docs/contract/ST-216.md`. The first four rows hold for the **same request**, with the `rev` the page held. Once the page has read the state again, a new click carries the new `rev`: it is a new action, judged on the new state. So after an unknown outcome the pilot always reads the state first.

| Action | The same request, received twice |
|---|---|
| `decide`, `reopen`, `amend` | nothing written, answers `already`, no launch |
| `review` | nothing written, answers the review of the first run, no `already` |
| `end`, `abandon` | no second history entry; the cleanup runs again and may ask an end question again |
| any of these on a state that moved | `rev_stale`, no effect |
| `agents.session.launch` on a work item | refused (`launch_exists`, or `session_lost`), nothing started |
| `prs.merge` | refused by the server (`pr_not_open`) if the first merge is done |
| `agents.session.send`, sending an unconfirmed message again, additions (`plan.add`, `inbox.add`, knowledge nodes) | no guard found: **may be done twice** |
| every other write | no guarantee written |

## Arbitrations

Accepted by the pilot on 2026-12-22 (6 for now; 7 follows from condition 3). Recommendation first. Numbers 1 to 3 and 6 replace the first version's.

1. **The id.** *Keep `unreachable`, already on `main`*, with ST-211's callers and tests keyed on it. The first version planned a new id, `outcome_unknown`: same meaning, more edits.
2. **Plain-route writes (G-6, G-7).** *Include them*: one word per call. Alternative: only the three false claims (G-6), and G-7 later.
3. **One PR.** *Yes*: about 20 files, small changes. Alternative: the store and the words first, the screens that lose text (G-10) after. The first would be worth merging alone; it costs a second border review.
4. **A warning that stays on the control.** *Nothing generic.* The screens where it matters most keep the words in place: the merge box (#586), the agent message, the launch, and now each form that stays open. Alternative: the store map and marks of the first version, a PR of its own.
5. **Telling a refusal in plain text from a cut answer.** *No*: a plain-text 403 or 404 reads as unknown. It is too careful, never false. The page can meet one: an action whose module was turned off elsewhere (404). Alternative: read the HTTP status in `send`, which every call shares.
6. **The browser's own resend (RG-21).** *Accept and write it down.* It needs the service to stop in the middle of a write and be back at once. Alternative: a request id checked by the server, a contract change for its own story.
7. **The limits (RG-23).** *120 s, 10 min for four actions*, in one place of `api.ts`. Chosen by the lead from the server's own limits; a change is one number.
