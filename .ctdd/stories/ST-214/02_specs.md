# ST-214 — Specs (phase 2)

Rule ids `RG-ST214-nn`. Layers: [U] unit test on a literal, [W] wiring/behaviour test with an injected transport. Each rule is testable; the red tests of T-1 and T-4 carry one case per rule and one wrong case.

## Vocabulary

- **Window step**: `ensureWindow(why)` (`store.tsx:190-212`): opens the Touch ID window, may throw `Unreachable` (it posts `presence/challenge`, `presence/open`).
- **Send step**: the one `pilot(action, body)` call (`api.ts:111`) that carries the action. This is the only place a lost response can mean "applied or not".
- `Result` (`api.ts`): `{ok: true, data}` or `{ok: false, id, message}`.

## Outcome table

| | (1) Cancelled before sending | (2) Explicit refusal | (3) Unknown after a lost response |
|---|---|---|---|
| **When** | the window step returned false (Touch ID cancelled, browser refused, prompt closed), or `Unreachable` was thrown **by the window step**, or another action holds the page (`busy`), or (`run` only) the window is not open | the send step returned `{ok: false, id}` with `id` not `outcome_unknown` (includes `presence_required`, `presence_secret`, every engine refusal) | the send step threw `Unreachable` after the window step succeeded |
| **Did a request carrying the action leave?** | no | yes, and the server answered | possibly; unknown |
| **What the pilot sees** | the line already set by the window step (cancel or refusal of Touch ID) or, when none, `Nothing was sent: the window closed or another action is running.`; the screen's own controls stay as they were | `Refused: <sentence of the id>` (`card.ts` `sentence`), unchanged; for `presence_*` the reopen prompt of today | a status line that stays 20 s instead of 6 s (no dismissal exists on the line today): `Not confirmed: the answer was lost, so it is unknown whether this was applied. Check the current state before doing it again.` |
| **What the store/state holds** | unchanged; `busy` released; no re-read | unchanged except the re-read each path already does (`finish`, `run`'s `refresh`); `busy` released | `busy` released; **one** re-read (`refresh`) so screens show the live state; if the re-read fails too, `conn` is `down`; **no** record of "applied" or "not applied" anywhere |
| **What the caller receives** | `null` (`runInWindow`, `run`, `readSetting`, `switchModule`); `false` (`setting`, `decide`); nothing (`act`) | the `Result` with `ok: false` and its id | `{ok: false, id: 'outcome_unknown', message: ''}` (`runInWindow`, `run`, `switchModule`, `readSetting`); `false` plus the status line (`setting`, `decide`); the status line (`act`) |
| **Replay** | none | none | **none**: nothing is sent again by the store or by any screen |
| **Idempotence key** | none | none | none (see RG-ST214-14) |

`outcome_unknown` is the one new error id of the **page** (a client-side id, never produced by the server, never in `docs/contract/`).

## Rules

**RG-ST214-01 [U] Not sent keeps `null`.** A window step that returns false, a `busy` page, or (`run`) a closed window gives `null` from `runInWindow` and `run`, and no `pilot` call is made (a counting transport reads 0 sends).

**RG-ST214-02 [U] Explicit refusal passes through.** A send step answering `{ok: false, id: 'x'}` returns exactly that value, for `id` in `{'pr_not_open', 'presence_required', 'presence_secret', 'x'}`; its words are `Refused: ...` as today. A server answer whose `id` is literally `outcome_unknown` is treated as a refusal id of the server, never mapped to the page's own words (the id is reserved: see RG-ST214-04).

**RG-ST214-03 [W] Unknown only from the send step.** `Unreachable` thrown by the send step returns `{ok: false, id: 'outcome_unknown', message: ''}`. `Unreachable` thrown by the window step returns `null` and says `The server cannot be reached. Nothing was sent.` (it is true there). Two tests with the same injected `Unreachable`, one thrown in each step, give two different values.

**RG-ST214-04 [U] The words of the unknown outcome.** `sentence('outcome_unknown', '')` is exactly `Not confirmed: the answer was lost, so it is unknown whether this was applied. Check the current state before doing it again.` (the existing `unreachable` row, whose text says `nothing was sent`, is **deleted**: nothing emits it after this story). Over every sentence reachable by the three outcomes, only the not-sent ones contain `Nothing was sent`; the unknown one matches none of `/nothing was sent|failed|refused|did not happen|not applied/i`.

**RG-ST214-05 [W] No replay.** After an unknown outcome, the number of `pilot` sends of the action is exactly 1, after a pause longer than any timer of the store (fake clock advanced past `RETRY_MS` and `POLL_MS`). A wrong case: a version that retries once fails this test.

**RG-ST214-06 [W] Live state re-read once.** An unknown outcome triggers exactly one `refresh()`; a `refresh()` that throws `Unreachable` sets `conn` to `down` and does not change the returned outcome; a `refresh()` that answers does not change it either.

**RG-ST214-07 [U] `busy` is always released.** After each of the three outcomes (and after an unexpected non-`Unreachable` throw, which is re-thrown as today), the next action is accepted.

**RG-ST214-08 [U] The status line stays longer.** `outcomeLine` of an `outcome_unknown` result carries `unknown: true`; the store's timer (`store.tsx:174-178`) clears a `Say` with `unknown: true` after 20 s, any other line after 6 s as today; the next `setSay` replaces either at once. The delay is a pure function `sayMs(say)` tested on literals. The line of `App.tsx:126-131` is a toast with no dismissal: none is added (UX redesign, out of scope).

**RG-ST214-09 [W] The `alone` family and `run` read the same three outcomes.** `act`, `setting`, `decide`, `switchModule`, `runInWindow` and `run` follow the table (path A and path B). In particular the `catch` of `alone` (`store.tsx:227-229`) no longer says `Nothing was sent` for a throw of the send step; `setting` and `decide` return `false` on an unknown outcome; `act` returns after the status line. One test per function.

**RG-ST214-10 [W] The critical proof is not the send.** In `act`, `Unreachable` thrown while asking the second Touch ID proof (`touchId`, `store.tsx:253-262`) is outcome (1); only the final `pilot(call.name, ...)` (`store.tsx:265`) can give (3).

**RG-ST214-11 [W] A sequence stops at the first unknown outcome.** The sequences of `SetupPanel.tsx` (`chain`, `validate`) and `Project.tsx` (`replay`) stop on `outcome_unknown` as on a refusal, say the unknown words, and do not count the step as done; a step reported unknown is **not** ticked off in the setup list and stays selectable (a later click is the pilot's explicit new action).

**RG-ST214-12 [W] No consumer advances on unknown.** On `outcome_unknown`: `AgentPanel` keeps the typed message in the box; `Review` does not clear the rejecting form, does not call `onMerged`, does not close the panel; `Environments` does not report the account as set nor as unset; `Agenda` shows the words and re-reads; `launchState` (`agentPanel.ts:54`) maps it to a state of its own with the unknown words (not `r.message`, which is empty). The detailed per-site behaviour is in `03_archi.md`.

**RG-ST214-13 [U] Reads keep their behaviour.** `read`, `useRead`, `readSetting` (a read through the pilot route: it keeps its `null`-on-no-window and its uncaught `Unreachable`, a separate defect noted in `01_story.md`) and the read-only `pilot(...).catch(() => null)` calls (Settings, NewProject, Environments) are not routed through the new send step; a lost read is `Unreachable` or `null` exactly as today.

**RG-ST214-14 [U] No idempotence key.** No request id, nonce or key is generated, stored or sent; the `pilot` body is byte-identical to today's for the same input (a test on the transport's recorded body). The unknown outcome is therefore resolved by the pilot **reading the state**, not by asking the server about a key. (An outcome lookup needs a server action: Q-A1.)

**RG-ST214-15 [U] The two-stage rule is a function.** The three-way decision is one pure function over injected steps (`pilotSend.ts`: window step, send step, re-read), so the tests use a literal transport. `store.tsx` only wires it. No test asserts on source text.

## Questions for A (stream A's contract; not invented here)

- **Q-A1** Does the server want, now or later, an **outcome lookup** for pilot writes (a request id the page generates and a read `anvil.pilot.outcome` answering applied, not applied, unknown for N minutes)? Without it the page can only re-read the state. Recommended answer for now: no; this story ships without it.
- **Q-A2** When the browser drops the connection mid-request, does the pilot route run the action to its end and only fail to write the answer (so "applied" is possible), or abort it? (`crates/cli/src/serve/routes.rs`, `pilot_route`, `tiny_http`.) The page's words assume "possibly applied" either way.
- **Q-A3** Which pilot writes are naturally safe to send twice? What the code shows without any lookup: `prs.account.set` and the settings are overwrite-style; `prs.merge` is refused a second time by the forge (`pr_not_open`); `agents.session.launch` has `launch_exists`; a session message (`agents.session.send`) and `plan.blocks.apply` have no visible guard. A to confirm; the answer shapes the sentence per action, not the rules above.

What exists today to find out (read from `crates/cli` and `card.ts`, nothing proposed): the store's own `refresh()` and `reload()` re-read cards, sources and every `useRead`; the PR snapshot and calendar controllers re-read; `agents.exec.recover` ("Check live state", `liveCheck`, `card.ts:356`) settles lost **runs of authorized requests** only, not the pilot writes of this story. There is no generic "did my action apply" action and no request id on the pilot route (`grep` of `crates/cli/src/serve` finds no dedup or request id).

## Arbitrations (numbered, recommendation first)

1. **Shape of the result.** *Recommended:* keep `Result | null` and add the page-side id `outcome_unknown` (null = not sent, `ok:false` other id = refusal, `ok:false` `outcome_unknown` = unknown): 14 call sites keep their `if (!r) return`, TypeScript still compiles, `outcomeLine` already routes the words. Alternative: a discriminated union `{t: 'not_sent'} | {t: 'answered', r} | {t: 'unknown'}` (explicit, 14 sites rewritten, a call site cannot forget a case). Risk of the recommended one: a caller that treats every `!r.ok` as "did not happen". It is covered by RG-ST214-12 and the PR 2 call-site review.
2. **Where the `Unreachable` catch lives.** *Recommended:* in a new `pilotSend.ts` used only by `store.tsx` (the window step and the send step stay separate there). Alternative: in `api.ts` `pilot()`: also changes every read-only `pilot(...)` caller and a Full file for nothing. Rejected: the `observe` hook of `api.ts` (one global slot used by the input dump).
3. **Scope of plain-route mutating calls.** `Knowledge.tsx:35` and `ComputeSummary.tsx:22` catch `Unreachable` from `post(...)` and also say `Nothing was sent`, bypassing the store. *Recommended:* correct their words in PR 2 (same sentence constant, no store change). Alternative: a follow-up story.
4. **The status line stays longer for an unknown outcome.** *Recommended:* one boolean `unknown` on `Say`, 20 s instead of 6 s, no dismissal button (the toast has none; adding one is UX). Alternative: leave 6 s (a merge's unknown outcome would vanish quickly; the caller's own inline text still stays).
5. **Remove the `unreachable` sentence.** *Recommended:* delete it (nothing emits it; its text is the false claim). Alternative: keep it for `read` callers: none uses it.
6. **Two PRs.** *Recommended:* PR 1 = store, `pilotSend.ts`, sentence (Full, the pilot signs, border review); PR 2 = the consumers (Gen). Alternative: one PR (a review of ~16 files in a Full zone: too heavy).
7. **`readSetting` and `switchModule`.** *Recommended:* `switchModule` joins (same pattern, a write). `readSetting` stays out (a read; its uncaught `Unreachable` is noted, not fixed here). Alternative: fix it too (one `catch`), the pilot's call.
