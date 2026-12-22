# ST-214: Architecture

Read on `main` at 4c59f0ba. Line numbers are left out: names are stable, lines moved twice in a week.

## Root

Every gap comes from two places, so the fix sits there and not in each caller.

**1. The send.** One function in `api.ts`, next to `unknownOutcome`:

```ts
/** The answer of a write: a lost or unreadable one is an unknown outcome. Never for a read. */
export const sent = (answer: Promise<Result>): Promise<Result> =>
  answer.then((r) => (!r.ok && r.id === 'unexpected' && r.message === UNEXPECTED ? UNKNOWN : r), unknownOutcome)
```

`UNKNOWN` is the value `unknownOutcome` already builds, made a constant. The server has no id `unexpected` or `unreachable` (searched in `crates/` and `docs/contract/`; T-1 repeats it), so neither can be a server refusal.

**2. The window step.** `ensureWindow` (`store.tsx`) and the critical proof of `act` hand a `run` to the prompt. That `run` turns `Unreachable` into `{ok: false, text: 'The server cannot be reached. Nothing was sent.'}`:

- `ensureWindow` then never throws for a dead server: it says the line and returns `false`;
- the prompt shows the line, and Cancel frees the page (G-3);
- opening the window from the header is covered as well (G-4).

One helper in `store.tsx`, used at both places. `App.tsx` and `presence.ts` do not change.

## `store.tsx`, function by function

| Function | Change |
|---|---|
| `ensureWindow` | its `run` uses the helper |
| `act` | the critical proof's `run` uses the helper; `finish(await sent(pilot(…)))` |
| `setting`, `decide`, `switchModule` | `sent(pilot(…))` |
| `alone` | its `catch` is deleted: nothing in it can throw `Unreachable` any more |
| `run` | `sent(pilot(…))`, its `catch` is deleted, so the state is read again after an unknown outcome as after any other |
| `runInWindow` | the inner `try` of the window step is deleted; `sent(pilot(…))`; on an unknown outcome it says the line and reads the state again |
| `enrolHere`, `removeKey`, `recheck`, `toggleWindow` (closing) | `finish(await sent(…))` |
| the status line's timer | 20 s for a text that contains `UNKNOWN_OUTCOME`, else 6 s; a pure function in `card.ts` |

`setting` and `decide` return `r.ok`: `false` on an unknown outcome, with nothing more to change.

`enrol()` asks for a challenge first. A server lost at that step also reads as unknown: too careful, never false.

## `card.ts`

`sentence` returns `UNKNOWN_OUTCOME` for `unreachable`, before the `Refused:` prefix. The `unreachable` row goes.

## Screens

| Screen | Change |
|---|---|
| `Knowledge`, `ComputeSummary` | `sent(post(…))`; the `catch` and its false sentence go |
| `Agenda`, `Inbox`, `Project`, `Sessions`, `Cockpit`, `Environments` (the day's capacity) | `sent(post(…))` on writes; a `catch` left with nothing to catch goes |
| `SetupPanel`, `setup.ts` | `write` is `sent(post(…))`; `attempt` goes; `Outcome` gains `unknown`; an unknown item is unticked; the unknown mark has its words |

Right with no edit, because they print the message or go through `outcomeLine`: `AgentPanel` (send, launch), `MergeBox`, `Review`, `GateReads`, `Environments` (accounts, calendars), `VerbBar`, `Unsettled`, `Story`, `Laws`, `Milestones`, `Epics`, `Orchestrator`, `Panel`, `Settings`. T-3 checks each one.

Left alone: `TerminalDock` (keystrokes and sizes, its own loop), `snapshot.ts` refreshes and `diff.report` (reads in effect), `liveCheck`.

## Tests

- `api.test.ts` [H]: `sent` with a real `fetch` against `node:http` (RG-02, 03, 17) and on literals (RG-13).
- `card.test.ts`, `setup.test.ts` [U].
- New `render/lost-answer.mjs` [J]: the built page, one step per store function, reached through the screen that calls it. The stub counts the action requests and cuts after the headers. The first version could not test the store and moved each path into a new module for that reason; a journey tests the real page, so the module is not needed.
- `render/review-live.mjs` matches the old words of `UNKNOWN_OUTCOME` once: updated in T-1.
- The interface input dump (`inputs.ts`) reads the literal calls: `sent(pilot(…))` and `sent(post(…))` keep them. T-1 checks that the dump does not change.
