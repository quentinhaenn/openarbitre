# ST-214 — Architecture (phase 3)

Files cited are on `origin/main` at the time of writing; line numbers are of `crates/web/ui/src/store.tsx` unless stated.

## The flow today, end to end

A pilot action goes: screen -> store wrapper -> (window step) `ensureWindow` (`:190-212`) -> `pilot()` (`api.ts:111`) -> `post('pilot/<action>')` -> `send()` (`api.ts:79-87`) -> `fetch`. In `send()` **any** rejection of `fetch` or of `.text()` becomes `Unreachable` (`api.ts:83-85`). A browser gives the same rejection when the request never reached the server and when it reached it and the answer was lost: the page cannot tell them apart. So after the send step, `Unreachable` can only mean "unknown".

### The two paths of `store.tsx`

**Path A: the window first (`ensureWindow`, then the send).**

| Function | Lines | Today |
|---|---|---|
| `alone(f)` | 222-233 | one at a time (`busy`); `catch` of `Unreachable` says `The server cannot be reached. Nothing was sent.` (229) whichever step threw |
| `act` | 235-269 | window (241), optional second Touch ID proof (253-262, posts the challenge), then `pilot` (265); `Unreachable` from any of them lands in `alone`'s catch |
| `setting` | 271-282 | `ensureWindow` (275), `pilot` (276), returns `r.ok`; `Unreachable` -> `alone`'s catch, returns `false` |
| `decide` | 288-299 | `pilot` (292), returns `r.ok`; the same |
| `switchModule` | 317-327 | `ensureWindow` (320), `pilot` (322), returns the result or `null` |
| `runInWindow` | 329-341 | `busy` -> `null` (330); `ensureWindow` false -> `null` (333); `pilot` (334); `Unreachable` from **either** `ensureWindow` or `pilot` -> says `Nothing was sent` (337) and `null` (338) |

**Path B: the window must already be open.**

| Function | Lines | Today |
|---|---|---|
| `run` | 300-315 | `busy` or window closed -> `null` (302); `pilot` (305), then `refresh`; `Unreachable` -> `{ok: false, id: 'unreachable', message: ''}` (310); its sentence (`card.ts:319`) says `nothing was sent` |

### How `null` after a lost response is conflated today

In `runInWindow`, four different things return the same `null`: the page is busy (330); Touch ID cancelled or refused (333, `ensureWindow` false, with its own line already set); `Unreachable` thrown **inside the window step** (the action did not leave: the claim "Nothing was sent" is true); and `Unreachable` thrown by the **send** (337: the claim is false, the action may be applied). Every caller then reads `null` as "nothing was sent" (`Nothing was sent: the window closed or another action is running.` appears in `AgentPanel`, `Project`, `SetupPanel`, `Agenda`, `Knowledge`, `Panel`, and the generic line of `Inbox`). In path B the lost response is an `ok: false` result that every caller shows as a refusal sentence saying "nothing was sent". The only machinery that treats an unknown outcome correctly is the **gesture run** (`card.ts:80-143`, `liveCheck`), which is another mechanism (go-authorized runs recorded by the server).

## The new result and the one function

No new Result type. `outcome_unknown` is a client-side error id on the existing `Result` (arbitration 1; the alternative is a union). New module `crates/web/ui/src/pilotSend.ts`:

```ts
type Steps = {
  window: () => Promise<boolean>              // ensureWindow(why), or () => open for `run`
  send: () => Promise<Result>                 // the one pilot(action, body)
  reread: () => Promise<void>                 // refresh(), may throw Unreachable
  say: (s: Say) => void
}
export async function sendOnce(s: Steps): Promise<Result | null>
```

`sendOnce`: window step in its own `try` (an `Unreachable` there is outcome 1: say `The server cannot be reached. Nothing was sent.`, return `null`); then `send` in its own `try` (an `Unreachable` there is outcome 3: `reread` once, return `{ok: false, id: 'outcome_unknown', message: ''}`); anything else is rethrown as today. It never calls `send` twice. `store.tsx` builds the steps from `ensureWindow`, `pilot`, `refresh` and `busy`, and keeps `alone`/`busy` as they are. Reused: `Unreachable`, `pilot`, `ensureWindow`, `refresh`, `sentence`, `outcomeLine`. New: `sayMs` (the 6 s / 20 s rule), the `unknown?: boolean` field of `Say`, the `outcome_unknown` row of `SENTENCE` replacing `unreachable` (`card.ts:319`), `Say.unknown` set by `outcomeLine` (`card.ts:333`).

`alone`: its catch stays for a throw that is not from the send step (the window step); `act`, `setting`, `decide` call `sendOnce` for their final `pilot` call so the unknown outcome becomes a status line and `false`/return instead of a false "Nothing was sent".

## Consumers: every call site found (grep of `crates/web/ui/src`)

### `runInWindow` (14 sites, 6 screens)

| Site | Action | Today on `null` / not ok | Must do on `outcome_unknown` |
|---|---|---|---|
| `AgentPanel.tsx:57` | `agents.session.send` (message to an agent) | `null`: `CLOSED` line; `!ok`: error line; success clears the text | keep the typed text, show the unknown words in the error line; never clear |
| `AgentPanel.tsx:69` (`act`) | start / retire / pass | `if (r) setSay(outcomeLine(r))` | the same line shows the unknown words (through `outcomeLine`); unchanged code |
| `AgentPanel.tsx:75` | `agents.session.launch` via `launchState` (`agentPanel.ts:54`) | `null`: idle; `!ok`: `failed` with `r.message` (empty for unknown) | a state of its own (`unknown`) with the unknown words, no `launched` |
| `Review.tsx:166` | `diff.review` | `!r.ok` says; ok clears the form and bumps `n` | say unknown; keep the form; re-read |
| `Review.tsx:174` | `prs.merge` | ok: `onMerged`; refusals open the override form (`mergeAnywayOffered`) | say unknown; no `onMerged`, no override form (it is not a refusal); the PR snapshot refreshes |
| `SetupPanel.tsx:45` (`chain`) | setup sequence (first call in window, rest via `run`) | `null` / `!ok` stops and says | stop; say unknown; do not report the sequence as done |
| `SetupPanel.tsx:63` (`mark`, via `validate` in `setup.ts`) | validate items | per-item `why` | item reads unknown, stays ticked/selectable, not counted done (RG-ST214-11) |
| `Environments.tsx:33` | `prs.account.set` after sign-in | `null`: "not set: connect again" | say not confirmed; do not say set nor unset |
| `Environments.tsx:45` | `prs.account.connect` | `!ok` says; ok starts the poll | say unknown; do not start the poll |
| `Environments.tsx:53` | `prs.account.set` | `!b` return; says | same as :33 |
| `Environments.tsx:116` | `anvil.calendar.connect` | says outcome | say unknown; no redirect |
| `Environments.tsx:161` | `anvil.environment.calendars.set` | says | say unknown; re-read the calendars |
| `Environments.tsx:182` | `anvil.calendar.disconnect` | says | say unknown; re-read |
| `Project.tsx:68` (`replay`) | setup replay sequence (first in window, rest `run`) | stops on `null`/`!ok` | stop; say unknown; no "Setup started" |
| `Agenda.tsx:371` | `plan.blocks.apply` | `show(x)`; reload when ok | `show(x)` falls to `outcomeLine` (`Agenda.tsx:365-369`): the unknown words; the sync is re-read |

(`AgentPanel` and `Review` get the line through `outcomeLine`; the screens above that format `r.message` themselves or branch on `r.id` are the ones PR 2 edits.)

### `run` (path B)

`Inbox.tsx` (`say`, 106, 112, 151, 265-290, 353-378; the generic `useSay`: `null` -> `Nothing was sent: open the Touch ID window first.`), `Knowledge.tsx:192` (`anvil.kg.question.answer`), `Milestones.tsx:40`, `Orchestrator.tsx:68`, `Epics.tsx:25`, `Laws.tsx:109,113` (compile, verify), `Story.tsx:176` (verdict), `Panel.tsx:151`, `AgentPanel.tsx:207`, `Agenda.tsx:130`, `SetupPanel.tsx:45` (rest of chain), `Project.tsx:68` (rest of replay). Each already shows `outcomeLine(x)` for a refusal; the new words come for free where they do, and each must not advance (clear, close, tick) on unknown. `Laws.tsx` (compile, verify) are read-like runs: unknown reads as "not confirmed", never as "no problem found".

### The `alone` family

`act` (`Panel.tsx`, `Requests.tsx`, `AgentPanel.tsx`, `Orchestrator.tsx` call it: authorize, withdraw, send back, defer, tick, done, choose, start, retire), `setting` (`Settings.tsx` 73-202, `NewProject.tsx:51` navigates on `ok`, `Project.tsx:30` removes), `decide` (`Story.tsx` 244-284), `switchModule` (`Settings.tsx:282`). `false` on unknown keeps navigation and `.then(ok && ...)` closed; the line says not confirmed.

### Outside the store (arbitration 3)

`Knowledge.tsx:35` (`useSend`, `post` of mutating, possibly pilot-only actions; `DOWN` says `Nothing was sent`), `ComputeSummary.tsx:22` (`diff.summarize`, a stored summary: `Nothing was sent`), `Inbox.tsx:22` (`The server cannot be reached.`, no claim). `SetupPanel.tsx:62` `write = post(...).catch(() => null)` reads a lost answer as a null: PR 2 reads it as unknown. Reads (`Settings.tsx:55,106`, `NewProject.tsx:24,34`, `Environments.tsx:25,85,101`) are untouched.

### Future consumers

ST-213 `lawEnginePort.save`: one adapter function over the three outcomes (LW-95): `null` -> `Nothing was sent`, refusal -> the refusal's words, `outcome_unknown` -> the unknown-outcome path of LW-34/LW-35; no flag in the reducer. ST-205's I-3 option (a) is this story. ST-204 (Knowledge) uses `useSend` (`post`) and `run` only; it takes the arbitration 3 wording if accepted.

## Constraints

- `api.ts`, `presence.ts` unchanged (AC-7). `store.tsx` and `pilotSend.ts` are Full; consumers are Gen; `card.ts` is Std (`zones.toml`).
- `inputs.ts` scans `runInWindow(`/`run(` literal calls for the UI input dump (`inputs.ts:25`): the call shapes do not change, so `ui-inputs.json` is not regenerated.
- Hooks: `sendOnce` is a plain async function, no React; `store.tsx` keeps its `useCallback`s.
