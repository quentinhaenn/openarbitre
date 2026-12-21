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
| `decide` | 288-299 | **no window step** (no `ensureWindow`), `pilot` (292), returns `r.ok`; the same |
| `switchModule` | 317-327 | `ensureWindow` (320), `pilot` (322), returns the result or `null` |
| `runInWindow` | 329-341 | `busy` -> `null` (330); `ensureWindow` false -> `null` (333); `pilot` (334); `Unreachable` from **either** `ensureWindow` or `pilot` -> says `Nothing was sent` (337) and `null` (338) |

**Path B: the window must already be open.**

| Function | Lines | Today |
|---|---|---|
| `run` | 300-315 | `busy` or window closed -> `null` (302); `pilot` (305), then `refresh`; `Unreachable` -> `{ok: false, id: 'unreachable', message: ''}` (310); its sentence (`card.ts:319`) says `nothing was sent` |

### How `null` after a lost response is conflated today

In `runInWindow`, four different things return the same `null`: the page is busy (330); Touch ID cancelled or refused (333, `ensureWindow` false, with its own line already set); `Unreachable` thrown **inside the window step** (the action did not leave: the claim "Nothing was sent" is true); and `Unreachable` thrown by the **send** (337: the claim is false, the action may be applied). Every caller then reads `null` as "nothing was sent" (`Nothing was sent: the window closed or another action is running.` appears in `AgentPanel`, `Project`, `SetupPanel`, `Agenda`, `Knowledge`, `Panel`, and the generic line of `Inbox`). In path B the lost response is an `ok: false` result that every caller shows as a refusal sentence saying "nothing was sent". The only machinery that treats an unknown outcome correctly is the **gesture run** (`card.ts:80-143`, `liveCheck`), which is another mechanism (go-authorized runs recorded by the server).

## The new result and the flow functions

No new Result type. `outcome_unknown` is a client-side error id on the existing `Result` with `message: NOT_CONFIRMED` (arbitration 1; the alternative is a union). `npm test` is `node --test src/`: no DOM, no React renderer, no new dependency (AC-7), and no test reaches the `useCallback`s of `StoreProvider` today. So each path's **whole flow**, not only the three-way decision, lives in a new module `crates/web/ui/src/pilotSend.ts` as plain async functions over injected deps; `store.tsx` only binds them, one line per function, which the border review reads (RG-09, RG-15; amended by I-1).

```ts
type Deps = {
  busy: { current: boolean }
  window: (why: string) => Promise<boolean>   // ensureWindow(why); for `run`: () => presence open
  send: (action: string, body: Obj) => Promise<Result>   // the one pilot(action, body)
  reread: () => Promise<void>                 // refresh(), may throw Unreachable (the store sets conn down)
  say: (s: Say) => void
}
export async function runFlow(d: Deps, action: string, input: Obj): Promise<Result | null>                 // path B: run
export async function windowFlow(d: Deps, action: string, input: Obj, why: string): Promise<Result | null> // runInWindow, switchModule
export async function aloneFlow(d: Deps, body: (send: SendOnce) => Promise<void>): Promise<void>           // setting, decide
export async function actFlow(d: Deps, step: { before: () => Promise<boolean | Obj> ; call: Call; finish: (r: Result) => Promise<void> }): Promise<void> // act: confirm text and critical proof injected
export const guardPrompt: (run: () => Promise<{ ok: boolean; text?: string }>) => typeof run             // RG-16
export const unknownIfSynthesized: (r: Result) => Result                                                   // RG-17, used by the flows and by PR 2's plain-route writes
export const sayMs: (s: Say) => number                                                                     // RG-08
```

Each flow: window step in its own `try` (an `Unreachable` there is outcome 1: say `The server cannot be reached. Nothing was sent.`, return `null`); then **one** `send` in its own `try` (an `Unreachable` there, or a result `unexpected` with `UNEXPECTED`, is outcome 3: `reread` once, `say(NOT_CONFIRMED)`, return `{ok: false, id: 'outcome_unknown', message: NOT_CONFIRMED}`); anything else is rethrown as today. A flow never calls `send` twice, owns no timer, and never reads what `reread` produced (RG-18). `store.tsx` builds `Deps` from `ensureWindow`, `pilot`, `refresh`, `busy`, `setSay`; `act`'s confirm prompt and critical Touch ID proof stay in `store.tsx` as the injected `before` step (it needs `askConfirm`, `askTouch`, `touchId`).

**The prompt wrapper (I-2).** `ensureWindow` returns `askTouch({title, why, run})` when the browser needs a fresh click (`store.tsx:208`), and the modal's button awaits `t.run()` in `App.tsx:266-271` with no `try`. An `Unreachable` in `openWindow` (or in `touchId` for `act`'s critical proof) then rejects inside the click handler: `setBusy(false)` is never reached, `t.done` is never called, the `askTouch` promise never settles and `busy.current` stays true: the page locks until a reload. `store.tsx`'s `askTouch` wraps the asked `run` once with `guardPrompt` (an `Unreachable` becomes `{ok: false, text: 'The server cannot be reached. Nothing was sent.'}`, the modal stays as the retry, `Cancel` is outcome 1). `App.tsx` is untouched.

Reused: `Unreachable`, `UNEXPECTED`, `pilot`, `ensureWindow`, `refresh`, `sentence`, `outcomeLine`. New: `NOT_CONFIRMED` and `NOT_CONFIRMED_HEAD` (`card.ts`), `sayMs` (the 6 s / 20 s rule, keyed on the text: no `Say` field), the `outcome_unknown` special case in `sentence`/`outcomeLine` before the `Refused: ` prefix and the deletion of the `unreachable` row (`card.ts:319`).

`alone`: kept as the busy guard; its catch stays only for a throw that is not from the send step (the window step, the prompt via `guardPrompt`); the flows hand the final send a `send` that never throws `Unreachable` (`SendOnce`: it returns the `outcome_unknown` value after one `reread` and the status line).

## Consumers: every call site found (grep of `crates/web/ui/src`)

### `runInWindow` (14 sites, 6 screens)

| Site | Action | Today on `null` / not ok | Must do on `outcome_unknown` |
|---|---|---|---|
| `AgentPanel.tsx:57` | `agents.session.send` (message to an agent) | `null`: `CLOSED` line; `!ok`: error line; success clears the text | keep the typed text, show `NOT_CONFIRMED` and `the message may already be in the thread` in the error line; never clear; not protected (table): a new click is the pilot's own action |
| `AgentPanel.tsx:69` (`act`) | start / retire / pass | `if (r) setSay(outcomeLine(r))` | the same line shows the unknown words (through `outcomeLine`); unchanged code |
| `AgentPanel.tsx:75` | `agents.session.launch` via `launchState` (`agentPanel.ts:54`) | `null`: idle; `!ok`: `failed` with `r.message` (empty for unknown) | a state of its own (`unknown`) with `NOT_CONFIRMED`, no `launched`; not protected until ST-216: never resent by hand |
| `Review.tsx:166` | `diff.review` | `!r.ok` says through `outcomeLine`; ok clears the form and bumps `n` | already right after PR 1 (`outcomeLine` gives `NOT_CONFIRMED`, the form is kept, `n` bumps = re-read); **no PR 2 edit** (I-4) |
| `Review.tsx:174` | `prs.merge` | ok: `onMerged`; refusals open the override form (`mergeAnywayOffered`, false for the new id: `prs.ts:162`) | already right after PR 1: line through `outcomeLine`, no `onMerged`, no override form, `n` bumps; **no PR 2 edit** (I-4). `prs.merge` is not protected (table): never resent by hand |
| `SetupPanel.tsx:45` (`chain`) | setup sequence (first call in window, rest via `run`) | `null` / `!ok` stops and says | stop; say unknown; do not report the sequence as done |
| `SetupPanel.tsx:62-73` (`write`, `mark`, via `validate` in `setup.ts`) | validate items (independent writes, not a sequence) | `write = post(...).catch(() => null)` reads a lost answer as `nothing was sent`; `validate` reports each item and continues | `write` maps `Unreachable` and synthesized `unexpected` to `outcome_unknown` (`unknownIfSynthesized`); the item's `why` is `NOT_CONFIRMED`, the loop continues, the item is **unticked** (not done, not counted, selectable by a new tick only); unknown `mark` reads "written, mark not confirmed" (RG-ST214-11) |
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

`Inbox.tsx` (`say`, 106, 112, 151, 265-290, 353-378; the generic `useSay`: `null` -> `Nothing was sent: open the Touch ID window first.`), `Knowledge.tsx:192` (`anvil.kg.question.answer`), `Milestones.tsx:40`, `Orchestrator.tsx:68`, `Epics.tsx:25`, `Laws.tsx:109,113` (compile, verify: read `x.message`, now `NOT_CONFIRMED`, no edit), `Story.tsx:176` (verdict: prints `x.message || x.id`, now `NOT_CONFIRMED`, no edit), `Panel.tsx:151`, `AgentPanel.tsx:207`, `Agenda.tsx:130`, `SetupPanel.tsx:45` (rest of chain), `Project.tsx:68` (rest of replay). Each already shows `outcomeLine(x)` for a refusal; the new words come for free where they do, and each must not advance (clear, close, tick) on unknown. `Laws.tsx` (compile, verify) are read-like runs: unknown reads as "not confirmed" through `message`, never as "no problem found". Because the page's unknown result carries `message: NOT_CONFIRMED`, every reader of `r.message` (`Story.tsx:177`, `modules.ts:16` `r.message || r.id`, `Laws.tsx`, `agentPanel.ts:57`) is right without an edit and none shows the raw id `outcome_unknown` or an empty line (I-4); `Story.tsx` and `modules.ts` are not in `zones.toml` and not edited.

### The `alone` family

`act` (`Panel.tsx`, `Requests.tsx`, `AgentPanel.tsx`, `Orchestrator.tsx` call it: authorize, withdraw, send back, defer, tick, done, choose, start, retire), `setting` (`Settings.tsx` 73-202, `NewProject.tsx:51` navigates on `ok`, `Project.tsx:30` removes), `decide` (`Story.tsx` 244-284), `switchModule` (`Settings.tsx:282`). `false` on unknown keeps navigation and `.then(ok && ...)` closed; the line says not confirmed.

### Outside the store (arbitration 3; I-11)

`Knowledge.tsx:35` (`useSend`, `post` of mutating, possibly pilot-only actions; `DOWN` says `Nothing was sent`), `ComputeSummary.tsx:22` (`diff.summarize`, a stored summary: `Nothing was sent`), `Inbox.tsx:22` (`The server cannot be reached.`, no claim). `Agenda.tsx:320-330` (`run(post('plan.block.set'|'plan.block.remove'))`: catches every throw as `The server cannot be reached.`, no false claim, no "not confirmed"), `SetupPanel.tsx:62` `write = post(...).catch(() => null)` reads a lost answer as a null: PR 2 reads these as unknown, through `unknownIfSynthesized`. Reads (`Settings.tsx:55,106`, `NewProject.tsx:24,34`, `Environments.tsx:25,85,101`) are untouched.

### Future consumers

ST-213 `lawEnginePort.save`: one adapter function over the three outcomes (LW-95): `null` -> `Nothing was sent`, refusal -> the refusal's words, `outcome_unknown` -> the unknown-outcome path of LW-34/LW-35; no flag in the reducer. After PR 1 `run` never returns the id `unreachable` that LW-35 names: the adapter keys on `outcome_unknown`. `law.save` is not protected (table): no manual resend. ST-205's I-3 option (a) is this story. ST-204 (Knowledge) uses `useSend` (`post`) and `run` only; it takes the arbitration 3 wording if accepted.

## Constraints

- `api.ts`, `presence.ts`, `App.tsx` unchanged (AC-7). `store.tsx` and `pilotSend.ts` are Full; consumers are Gen; `card.ts` is Std (`zones.toml`). `api.ts` keeps `parse` as is: the synthesized `unexpected` is recognised in `pilotSend.ts` by its exact id and message (arbitration 9 if the pilot wants a flag).
- `inputs.ts` scans `runInWindow(`/`run(` literal calls for the UI input dump (`inputs.ts:25`): the call shapes do not change, so `ui-inputs.json` is not regenerated.
- Hooks: the flow functions are plain async functions, no React; `store.tsx` keeps its `useCallback`s, one binding line each.
- Tests: `node --test src/`, no DOM; the real-`fetch` truncation test (RG-17) wraps `globalThis.fetch` to a `node:http` server inside `pilotSend.test.ts`, in the style of `api.test.ts` (each test file runs in its own process, so the stub is isolated).
