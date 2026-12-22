# ST-214: Architecture

Read on `main` at 4c59f0ba, plus #586 for `MergeBox`. Line numbers are left out: names are stable, lines moved twice in a week.

## Root

G-1 to G-5 and G-9 come from two places, so the fix sits there and not in each caller. G-6, G-7, G-10 and G-11 are in the screens, G-8 and G-12 in `card.ts` and the line's timer.

**1. The send.** One function in `api.ts`, next to `unknownOutcome`:

```ts
/** The answer of a write: a lost or unreadable one is an unknown outcome. Never for a read. */
export const sent = (answer: Promise<Result>): Promise<Result> =>
  answer.then((r) => (!r.ok && r.id === 'unexpected' ? UNKNOWN : r), unknownOutcome)
```

`UNKNOWN` is the value `unknownOutcome` already builds, made a constant. The server has no id `unexpected` or `unreachable` (searched in `crates/` and `docs/contract/`; T-1 repeats it), so neither can be a server refusal.

**2. The window step.** `ensureWindow` (`store.tsx`) and the critical proof of `act` hand a `run` to the prompt. That `run` turns `Unreachable` into `{ok: false, text: 'Nothing was sent: the server cannot be reached.'}`, and any other failure into the words of RG-22. After a cancelled prompt, both say so:

- `ensureWindow` then never throws for a dead server: it says the line and returns `false`;
- the prompt shows the line, and Cancel frees the page (G-3);
- opening the window from the header is covered as well (G-4).

One helper in `store.tsx`, used at both places. `App.tsx` and `presence.ts` do not change.

**3. The limit.** `send` and `changes` (`api.ts`) pass `signal: AbortSignal.timeout(waitOf(path))` to `fetch`; it also covers the reading of the body. `send` already turns any failure of `fetch` into `Unreachable`, so the three cases of RG-23 need nothing else. `waitOf(path)` is pure: 10 min for the two long actions, 120 s otherwise. Tests shorten the wait by wrapping `AbortSignal.timeout`; the product has no setting for it.

**4. The page is free at once.** `finish`, `run`, `runInWindow` and `switchModule` await the read that follows only when the outcome is known.

## `store.tsx`, function by function

| Function | Change |
|---|---|
| `ensureWindow` | its `run` uses the helper |
| `act` | the critical proof's `run` uses the helper; `finish(await sent(pilot(…)))`; returns whether the server accepted, as `setting` does |
| `setting`, `decide`, `switchModule` | `sent(pilot(…))` |
| `alone` | its `catch` is deleted: nothing in it can throw `Unreachable` any more; a page held by another action is said |
| `run` | `sent(pilot(…))`, its `catch` is deleted, so the state is read again after an unknown outcome as after any other; a held page or a closed window is said before `null` |
| `runInWindow` | the inner `try` of the window step is deleted; `sent(pilot(…))`; on an unknown outcome it says the line and reads the state again; a held page is said before `null` |
| `enrolHere`, `removeKey`, `recheck`, `toggleWindow` (closing) | `finish(await sent(…))` |
| `checkLive` | `liveCheck((a) => sent(post(a)), …)`; `liveCheck` (`card.ts`) returns its second answer when it is not ok, or the page would say "Checked" after a lost one |
| the status line's timer | 20 s for a text that contains `UNKNOWN_OUTCOME`, else 6 s; a pure function in `card.ts` |

`setting` and `decide` return `r.ok`: `false` on an unknown outcome, with nothing more to change.

`enrol()` asks for a challenge first. A server lost at that step also reads as unknown: too careful, never false.

## `card.ts`

`sentence` returns `UNKNOWN_OUTCOME` for `unreachable`, and leaves the `Refused:` prefix out for the ids of RG-04. The `unreachable` row goes. `liveCheck` returns its second answer when it is not ok: one new case in `card.test.ts`.

## Screens

Where a screen has a local helper (`say`, `run`, `useSay`, `useSessionAct`), `sent` goes inside it once, and the helper returns whether the server accepted.

| Screen | Today, whatever the answer | After |
|---|---|---|
| `Panel` | adding a step clears the text; Done, Refuse, Defer, Show now close the panel | both only when `act` returns true |
| `VerbBar` | the form closes before the send; the note is cleared when it opens again | the note is still there when the same gesture opens again; cleared on success, or when another gesture opens |
| `Milestones` | the result is dropped | said, like any other; a date already sent is not sent again when the field loses the focus |
| `Inbox` | add, refine, propose close at once; linking a group clears the typed reference; the mark after a launch is said as failed | close and clear on success; the mark says "not confirmed" |
| `Agenda` | adding a task clears the title, the minutes and the project | cleared on success |
| `Project` | adding a task clears the title; `replay` stops on a refusal | cleared on success; `replay` unchanged |
| `Sessions` | the launch form closes; "Clean up idle" shows the first failure | closes on success; an unknown outcome is shown before a refusal |
| `Knowledge`, `ComputeSummary` | "Nothing was sent" | the unknown words, and the state read again |
| `Environments`, `Cockpit` (capacity) | nothing, or "cannot be reached" | the unknown words, and the state read again |
| `SetupPanel`, `setup.ts` | a lost write is "nothing was sent"; the item stays ticked | `write` is `sent(post(…))`; `attempt` goes; `Outcome` gains `unknown`; one pure function in `setup.ts` says which items stay ticked; the unknown mark has its words |

May close whatever the answer (AC-5): the Retire, Drop and Remove questions (`AgentPanel`, `Orchestrator`, `Epics`), the selections of `Inbox`, the push proposal of `Agenda`.

Right with no edit, because they print the message or go through `outcomeLine`, and keep what was typed: `AgentPanel` (send, launch), `MergeBox`, `Review`, `GateReads`, `Environments` (accounts, calendars), `Unsettled`, `Story`, `Laws`, `Settings`. T-3 checks each one. Changed after that check: `AgentPanel` and `Story` blamed the closed window even when another action was running; they now use `NOTHING_SENT`.

Left alone: `TerminalDock` (keystrokes and sizes, its own loop), `snapshot.ts` refreshes and `diff.report` (reads in effect).

## Tests

- `api.test.ts` [H]: `sent` with a real `fetch` against `node:http` (RG-02, 03, 17) and on literals (RG-13).
- `card.test.ts`, `setup.test.ts` [U].
- New `render/lost-answer.mjs` [J]: the built page, one step per store function, reached through the screen that calls it. The stub counts the action requests and cuts after the headers. It opens the window without a prompt, so: to show the prompt, it answers `presence/open-simulated` with a refusal that asks for a fresh click, then cuts the next one; for the critical proof, it serves a critical card and cuts `presence/challenge`; for a proof that succeeds, the page gets a fake `navigator.credentials.get` before it loads. The first version could not test the store and moved each path into a new module for that reason; a journey tests the real page, so the module is not needed.
- `render/review-live.mjs`, as #586 leaves it, matches the present words of `UNKNOWN_OUTCOME` once: updated in T-1.
- The interface input dump (`inputs.ts`) reads the literal calls: `sent(pilot(…))` and `sent(post(…))` keep them. T-1 checks that the dump does not change.
