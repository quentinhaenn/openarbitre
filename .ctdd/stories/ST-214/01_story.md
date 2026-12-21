# ST-214 — Presence fix: the three outcomes of a pilot action (full cycle, Full zone)

Phase 1 (story). Decided by the pilot on 2026-12-21 (option A of ST-205 I-3 / L-19): correct the Touch ID window wrapper **globally, in a separate PR**, not inside the law story. Consumers waiting for it: [ST-213](../ST-213/04_plan.md) (LW-95, `law.save`), [ST-205](../ST-205/02_specs.md) (Am-6, LW-34, LW-35). Size M (two PRs, honest estimate in `04_plan.md`). Zone **Full** (presence: `crates/web/ui/src/store.tsx` is the presence wrapper). Language: English. Branch of this plan: `docs/st-214-plan`; code branches `story/st-214-outcomes` (PR 1) and `story/st-214-consumers` (PR 2).

## Need

A pilot action sent from the page (`store.runInWindow`, `store.run`, and the `act`, `setting`, `decide`, `switchModule` family) ends in one of **three** situations, and the page cannot tell two of them apart today:

1. **Cancelled before sending**: the window did not open (Touch ID cancelled or refused by the browser, a closed prompt) or another action holds the page. Nothing left the browser.
2. **Explicit refusal**: the server answered `{ok: false, id, message}`. It did not apply the action.
3. **Unknown result after a write attempt**: the request was sent and the answer never came back (`fetch` rejected, `api.ts` throws `Unreachable`), **or** came back unreadable or cut (`api.ts:10-22` turns it into the local error `unexpected`). The action **may or may not** have been applied, may still be running (the server runs an action to its end once the request is read), and a refresh of the state does not prove either. A **well-formed server refusal** is the only thing that reads "Refused".

Today `runInWindow` (`store.tsx:329-341`) returns `null` for (1) **and** catches `Unreachable` for (3), says `The server cannot be reached. Nothing was sent.` and returns `null` too. A save, a merge or a message that the server committed is announced as "Nothing was sent". `run` (`store.tsx:300-315`) returns `{ok: false, id: 'unreachable'}` whose sentence (`card.ts:319`) also says `nothing was sent`. The `alone` family (`store.tsx:222-233`) says it as well (line 229). The pilot then retries a merge or a message that already happened, or trusts a failure that was a success.

## Decision of the pilot (recorded)

"Presence I-3: correct globally in a separate PR. Distinguish (1) cancelled before sending, (2) explicit refusal, (3) unknown result after a lost response. No automatic replay. Verify BOTH paths of store.tsx." The two paths: **path A** the wrapper that opens the window first then sends (`runInWindow`, and `act`, `setting`, `switchModule` that open it through `ensureWindow`; `decide` has no window step of its own, only the busy guard and the send), **path B** the wrapper that needs the window already open (`run`). Both are fixed by the same rule.

## Acceptance criteria

- **AC-1** For every action sent through `store.tsx`, the page can tell (1), (2) and (3) apart; the words, the state and the caller's value follow the table in `02_specs.md` ("Outcome table").
- **AC-2** A lost or unreadable response after the send is never worded "Nothing was sent", "Refused" or "failed"; it says it is **not confirmed**, that it may still be finishing, and tells the pilot to check the state before acting again. A client-synthesized error (`unexpected`, `Unreachable`) is kept apart from a valid server refusal.
- **AC-3** Nothing is sent a second time without a new explicit action of the pilot: no retry, no timer, no loop, in the store or in a screen. A sequence of calls stops at the first unknown outcome. No request id and no outcome-lookup mechanism are built; ST-208's own protections stay as they are.
- **AC-4** An unreachable error raised **before** the action's own request (opening the window) stays outcome (1), not (3).
- **AC-5** Both paths of `store.tsx` and **every call site** listed in `03_archi.md` read the three outcomes; none clears an input, ticks a step done, navigates or advances on an unknown outcome.
- **AC-6** Reads (`read`, `useRead`, the read-only `pilot(...)` calls) are untouched: a lost read is not an outcome to confirm.
- **AC-7** `api.ts`, `presence.ts`, `serve/*`, `docs/contract/` and every `.rs` file are unchanged. No new server action, no new dependency.
- **AC-8** ST-213 LW-95 and ST-205 LW-34/LW-35 can read the three outcomes with one adapter function; this story changes no law file. After PR 1 `run` never returns the id `unreachable`: their adapter keys on `outcome_unknown` (and `null` for not sent, `NOT_CONFIRMED` for the words), not on `unreachable`.
- **AC-9** An unknown outcome is never turned into success because a re-read succeeded: the re-read only informs.
- **AC-10** The guarantees of each protected action are written per action (transition and side effects apart, `02_specs.md` "Guarantees per action") before any manual resend; the page never promises "never a second effect"; the pilot may resend by hand only a write of the protected set.

## Tasks

See `04_plan.md` (T-1..T-6; T-7..T-9 only if arbitration 8 option A is accepted): T-1 red tests (story session), T-2 green store (fresh coder), T-3 PR 1 border review, T-4 red tests of the consumers, T-5 green consumers, T-6 PR 2 border review.

## Size and zone

Size **M**: about 6 agent-sessions (S 1, M 2), see `04_plan.md` (upper bound 7 if T-1's real-`fetch` harness takes a second session; +2 for the optional local warning). Zone **Full**: `store.tsx` and the new `pilotSend.ts` are the presence wrapper and `act` carries the authorization gesture; the consumers are `Gen` (screens), `card.ts` is `Std`. The light cycle does not apply (presence, `docs/decisions/light-cycle.md`).

## Mandatory stops

1. **Full zone, presence and authorization (`act` carrying `go`, its confirm text and critical proof): the pilot signs the plan** (this file, `02`, `03`, `04`) before any red test, and the border review of PR 1 before it merges. The pilot's go covers scaffolding only until the plan is signed.
2. **Anything touching `docs/contract/`**: none is planned (AC-7). If a task finds it needs a contract row (an error id, an action, a field), it stops and reports; a **new server action or an idempotence key is stream A's contract** (questions Q-A1..Q-A3 in `02_specs.md`), never invented here.
3. **Independent devil's advocate** on the plan (a fresh agent; none is written here), then an independent border review of each PR.
4. **A test or a file outside `zones.toml`** appears in `git diff --name-only <start>..HEAD` after a coder returns: reject.
5. Push refused or checks red after two rounds: as written; nothing is worked around.

## Not in scope

- **No automatic replay**, no retry, no backoff, no "send again" button that is not an explicit new click of the pilot.
- **No UX redesign**: same buttons, same places, same status line; only the words and the values behind them. One boolean (`unknown`) keeps the status line on screen 20 s instead of 6; no new screen, no dialog.
- No server work: no new action, no request id, no outcome lookup mechanism, no change of the pilot route (A's contract; Q-A1..Q-A3 are answered, Q-A4/Q-A5 are open and block nothing).
- No local warning that outlives the status line unless the pilot accepts arbitration 8 (`02_specs.md`).
- No change to reads, to `api.ts`, to `presence.ts`, to the window's secret handling or to the Touch ID flow itself.
- No change to the law story (ST-205, ST-213): they consume the result.
- `readSetting` (`store.tsx:284`, a read through the pilot route) does not catch `Unreachable`: a separate, noted defect, not fixed here (arbitration 7).
- The plain-route mutating calls that bypass the store (`post(...)` in `Knowledge.tsx`, `ComputeSummary.tsx`, `Agenda.tsx:320-330`, the `write` of `SetupPanel.tsx:62`) are PR 2 only if the pilot accepts arbitration 3.

## Dependencies

None to start (UI only, `origin/main`). The per-action table restates A's answers; ST-208 PR 1 is not on `origin/main` yet and is checked at T-3. ST-213 and ST-205 consume it; they are not blocked by it (their provisional path reads every `null` as `Not confirmed`).
