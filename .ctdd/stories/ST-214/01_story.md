# ST-214 — Presence fix: the three outcomes of a pilot action (full cycle, Full zone)

Phase 1 (story). Decided by the pilot on 2026-12-21 (option A of ST-205 I-3 / L-19): correct the Touch ID window wrapper **globally, in a separate PR**, not inside the law story. Consumers waiting for it: [ST-213](../ST-213/04_plan.md) (LW-95, `law.save`), [ST-205](../ST-205/02_specs.md) (Am-6, LW-34, LW-35). Size M (two PRs, honest estimate in `04_plan.md`). Zone **Full** (presence: `crates/web/ui/src/store.tsx` is the presence wrapper). Language: English. Branch of this plan: `docs/st-214-plan`; code branches `story/st-214-outcomes` (PR 1) and `story/st-214-consumers` (PR 2).

## Need

A pilot action sent from the page (`store.runInWindow`, `store.run`, and the `act`, `setting`, `decide`, `switchModule` family) ends in one of **three** situations, and the page cannot tell two of them apart today:

1. **Cancelled before sending**: the window did not open (Touch ID cancelled or refused by the browser, a closed prompt) or another action holds the page. Nothing left the browser.
2. **Explicit refusal**: the server answered `{ok: false, id, message}`. It did not apply the action.
3. **Unknown result after a lost response**: the request was sent, the answer never came back (`fetch` rejected, `api.ts` throws `Unreachable`). The action **may or may not** have been applied.

Today `runInWindow` (`store.tsx:329-341`) returns `null` for (1) **and** catches `Unreachable` for (3), says `The server cannot be reached. Nothing was sent.` and returns `null` too. A save, a merge or a message that the server committed is announced as "Nothing was sent". `run` (`store.tsx:300-315`) returns `{ok: false, id: 'unreachable'}` whose sentence (`card.ts:319`) also says `nothing was sent`. The `alone` family (`store.tsx:222-233`) says it as well (line 229). The pilot then retries a merge or a message that already happened, or trusts a failure that was a success.

## Decision of the pilot (recorded)

"Presence I-3: correct globally in a separate PR. Distinguish (1) cancelled before sending, (2) explicit refusal, (3) unknown result after a lost response. No automatic replay. Verify BOTH paths of store.tsx." The two paths: **path A** the wrapper that opens the window first then sends (`runInWindow`, and `act`, `setting`, `decide`, `switchModule` that open it through `ensureWindow`), **path B** the wrapper that needs the window already open (`run`). Both are fixed by the same rule.

## Acceptance criteria

- **AC-1** For every action sent through `store.tsx`, the page can tell (1), (2) and (3) apart; the words, the state and the caller's value follow the table in `02_specs.md` ("Outcome table").
- **AC-2** A lost response after the send is never worded "Nothing was sent", "Refused" or "failed"; it says it is **not confirmed** and tells the pilot to check the state before acting again.
- **AC-3** Nothing is sent a second time without a new explicit action of the pilot: no retry, no timer, no loop, in the store or in a screen. A sequence of calls stops at the first unknown outcome.
- **AC-4** An unreachable error raised **before** the action's own request (opening the window) stays outcome (1), not (3).
- **AC-5** Both paths of `store.tsx` and **every call site** listed in `03_archi.md` read the three outcomes; none clears an input, ticks a step done, navigates or advances on an unknown outcome.
- **AC-6** Reads (`read`, `useRead`, the read-only `pilot(...)` calls) are untouched: a lost read is not an outcome to confirm.
- **AC-7** `api.ts`, `presence.ts`, `serve/*`, `docs/contract/` and every `.rs` file are unchanged. No new server action, no new dependency.
- **AC-8** ST-213 LW-95 and ST-205 LW-34/LW-35 can read the three outcomes with one adapter function; this story changes no law file.

## Tasks

See `04_plan.md` (T-1..T-6): T-1 red tests (story session), T-2 green store (fresh coder), T-3 PR 1 border review, T-4 red tests of the consumers, T-5 green consumers, T-6 PR 2 border review.

## Size and zone

Size **M**: about 6 agent-sessions (S 1, M 2), see `04_plan.md`. Zone **Full**: `store.tsx` and the new `pilotSend.ts` are the presence wrapper; the consumers are `Gen` (screens), `card.ts` is `Std`. The light cycle does not apply (presence, `docs/decisions/light-cycle.md`).

## Mandatory stops

1. **Full zone, presence: the pilot signs the plan** (this file, `02`, `03`, `04`) before any red test, and the border review of PR 1 before it merges. The pilot's go covers scaffolding only until the plan is signed.
2. **Anything touching `docs/contract/`**: none is planned (AC-7). If a task finds it needs a contract row (an error id, an action, a field), it stops and reports; a **new server action or an idempotence key is stream A's contract** (questions Q-A1..Q-A3 in `02_specs.md`), never invented here.
3. **Independent devil's advocate** on the plan (a fresh agent; none is written here), then an independent border review of each PR.
4. **A test or a file outside `zones.toml`** appears in `git diff --name-only <start>..HEAD` after a coder returns: reject.
5. Push refused or checks red after two rounds: as written; nothing is worked around.

## Not in scope

- **No automatic replay**, no retry, no backoff, no "send again" button that is not an explicit new click of the pilot.
- **No UX redesign**: same buttons, same places, same status line; only the words and the values behind them. One boolean (`unknown`) keeps the status line on screen 20 s instead of 6; no new screen, no dialog.
- No server work: no new action, no request id, no outcome lookup, no change of the pilot route (A's contract; questions only).
- No change to reads, to `api.ts`, to `presence.ts`, to the window's secret handling or to the Touch ID flow itself.
- No change to the law story (ST-205, ST-213): they consume the result.
- `readSetting` (`store.tsx:284`, a read through the pilot route) does not catch `Unreachable`: a separate, noted defect, not fixed here (arbitration 7).
- The plain-route mutating calls that bypass the store (`post(...)` in `Knowledge.tsx`, `ComputeSummary.tsx`) are PR 2 only if the pilot accepts arbitration 3.

## Dependencies

None to start (UI only, `origin/main`). ST-213 and ST-205 consume it; they are not blocked by it (their provisional path reads every `null` as `Not confirmed`).
