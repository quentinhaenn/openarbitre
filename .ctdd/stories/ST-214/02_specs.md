# ST-214: Specs

Rule ids are stable: a rule kept from the first version keeps its number. Layers: [U] unit test on a literal, [H] test with a real `fetch` against a `node:http` server, [J] journey of the built page in headless Chrome against a stub (the pattern of `render/review-live.mjs`).

## Outcomes

| | (1) Not sent | (2) Refused | (3) Unknown |
|---|---|---|---|
| When | the window did not open, or another action holds the page | the send returned a refusal the server wrote | the send got no answer, or one the page cannot read |
| Value | `null` (`runInWindow`, `run`, `switchModule`), `false` (`setting`, `decide`) | the server's `{ok: false, id, message}` | `{ok: false, id: 'unreachable', message: UNKNOWN_OUTCOME}`; `false` for `setting`, `decide` |
| Words | the line of the window step, or "Nothing was sent: …" | `Refused: …`, as today | `UNKNOWN_OUTCOME`, without "Refused" |
| After | page free | page free, state read again as today | page free, state read again once, line kept 20 s |

`UNKNOWN_OUTCOME` becomes: `No readable answer came back: this may have been done, or may still be finishing. Read the state before trying again.`

"May still be finishing" is a fact of the server: once a request is read, its worker runs the action to the end, whether or not the page is still there.

## Rules

- **RG-01 [J]** Not sent is `null`, and no action request leaves.
- **RG-02 [H]** A refusal the server wrote is returned unchanged.
- **RG-03 [H]** Only the send of the action can give (3). A server that cannot be reached during the window step gives (1).
- **RG-04 [U]** `sentence('unreachable', …)` and `outcomeLine` give `UNKNOWN_OUTCOME` alone. It matches none of `/nothing was sent|refused|failed|not applied/i`.
- **RG-05 [J]** After an unknown outcome the page has called `fetch` once for the action. No timer, no retry.
- **RG-06 [J]** After an unknown outcome the state is read again once. If that read fails too, the page shows the service as down.
- **RG-07 [J]** After each outcome the next action is accepted.
- **RG-08 [U]** A status line that contains `UNKNOWN_OUTCOME` stays 20 s, any other 6 s.
- **RG-09 [J]** `act`, `setting`, `decide`, `switchModule`, `run` and `runInWindow` all follow the table: one journey step each.
- **RG-10 [J]** In `act`, the second Touch ID proof is not the send: a failure there is (1). The confirm text and the proof are sent once. An unknown go never reads "Authorized" nor "Refused".
- **RG-11 [U]** `SetupPanel.chain` and `Project.replay` stop at an unknown outcome. `validate` writes the other items; an unknown item says so and is **unticked**, so that validating other items does not send it again. An unknown mark reads "written, mark not confirmed".
- **RG-12 [J]** The message typed to an agent stays in its box after an unknown outcome.
- **RG-13 [U]** `read` and `useRead` never give the unknown outcome: a read that is lost stays `Unreachable`, an unreadable one stays `unexpected`.
- **RG-14 [U]** The body of each write is the same as before. No key or request id is added.
- **RG-15** Withdrawn: see "Second version" in `05_da_review.md`.
- **RG-16 [J]** A server that cannot be reached inside the Touch ID prompt shows "The server cannot be reached. Nothing was sent." in the prompt. Cancel frees the page.
- **RG-17 [H]** Four real answers: cut after the headers, JSON cut short, plain text, a refusal. The first three give (3), the last gives (2). The server receives one request each time.
- **RG-18 [J]** The outcome stays unknown when the read that follows shows the action done.
- **RG-19** The page never promises "no second effect". What a resend by hand does: next table.
- **RG-20 [J]** Enrolling, removing a key, re-checking a source and closing the window say their unknown outcome too. Opening the window from the header says "Nothing was sent".
- **RG-21** Known limit, measured: **the browser itself can send a request again**. When a reused connection closes without a single byte of answer, Chrome may resend it, unseen by the page. In one of three such runs, one `fetch` reached the stub six times; the two others, once. An answer cut after its headers was not resent (one run). `anvil serve` closes a connection that way when its process stops in the middle of a request (read in the code, not reproduced). A pilot action resent to the restarted server is then refused, because the window's secret lives in memory only; a plain-route write has no such guard. Nothing is built for it here (arbitration 6). The test stubs send the headers before they cut.

## What a second send does

Read on `main` in `docs/contract/ST-208.md` ("Replay guarantee per action") and `docs/contract/ST-216.md`. "Same payload" means the same click on an unchanged state.

| Action | Second send, same payload | By hand after an unknown outcome |
|---|---|---|
| `decide`, `reopen`, `amend` | nothing written, answers `already`, no launch | allowed |
| `review` | nothing written, answers the review of the first run, no `already` | allowed; the answer does not tell which run did it |
| `end`, `abandon` | no second history entry; the cleanup runs again and may ask an end question again | allowed after reading the state |
| any of these on a state that moved | `rev_stale`, no effect | the pilot reads and decides again |
| `agents.session.launch` on a work item | refused (`launch_exists`, or `session_lost`), nothing started | read the sessions first |
| `prs.merge` | refused by the server (`pr_not_open`) if the first merge is done | read the pull request first |
| `agents.session.send`, `plan.blocks.apply`, `agents.session.resume`, plain-route additions (`plan.add`, `inbox.add`, knowledge nodes) | **may be done twice** | read the state first |
| authorizing, accounts, calendars, settings, modules | no guarantee written | read the state first |

## Arbitrations

Recommendation first. Numbers 1 to 3 and 6 replace the first version's.

1. **The id.** *Keep `unreachable`, already on `main`*, with ST-211's callers and tests keyed on it. The first version planned a new id, `outcome_unknown`: same meaning, more edits.
2. **Plain-route writes (G-6, G-7).** *Include them*: one word per call. Alternative: only the three false claims (G-6), and G-7 later.
3. **One PR.** *Yes*: about 15 files, most with one line changed. Alternative: store first, screens after, which leaves screens saying "Nothing was sent" in between and costs a second review.
4. **A warning that stays on the control.** *Nothing generic.* The screens where it matters most already keep the words in place: the merge box (#586), the agent message, the launch. Alternative: the store map and marks of the first version, a PR of its own.
5. **Telling a refusal in plain text from a cut answer.** *No*: a plain-text 403, 404 or 413 reads as unknown. It is too careful, never false. The one the page can meet is a file over the size limit (413). Alternative: read the HTTP status in `send`, which every call shares.
6. **The browser's own resend (RG-21).** *Accept and write it down.* It needs the service to stop in the middle of a write and be back at once. Alternative: a request id checked by the server, a contract change for its own story.
