# Implementation plan — ST-214: the three outcomes of a pilot action

Inputs: `01_story.md`, `02_specs.md` (RG-ST214-01..15, outcome table, Q-A1..Q-A3, arbitrations 1..7), `03_archi.md`, `zones.toml`. Language: English. No Rust, no `docs/contract/`, no `scripts/`, no `.github/`, no new dependency. **An independent devil's-advocate pass follows this plan** (a fresh agent; none is written here). **Full zone (presence): the pilot signs this plan before T-1** (stop 1).

## Honest estimate

About **6 agent-sessions** (S 1, M 2 each): PR 1 about 3 (T-1 1, T-2 1, T-3 1), PR 2 about 3 (T-4 1, T-5 1, T-6 1). The code is small (one module of about 40 lines, a dozen call sites); the cost is the red tests with an injected transport, two independent border reviews and the per-site reading of 14 plus about 20 call sites. No machine-bound measure and no engine: all local UI checks, under load use one at a time. No pilot demonstration needed; the pilot signs the plan and the border review of PR 1.

## Two PRs

| PR | Branch | Zone | Content |
|---|---|---|---|
| 1 | `story/st-214-outcomes` | Full | `pilotSend.ts`, `store.tsx` (both paths), `card.ts` sentence and `Say.unknown`, tests |
| 2 | `story/st-214-consumers` | Gen (+ `card.ts` Std already in PR 1) | the call sites of `03_archi.md`, `launchState`, `validate`, the plain-route words (arbitration 3) |

PR 2 starts after PR 1 merged (it reads `outcome_unknown`). PR 1 alone already fixes the words everywhere a screen goes through `outcomeLine`; the screens that format `r.message` or advance on `!r.ok` are PR 2. ST-213 and ST-205 are not blocked by either (their provisional path stays valid).

## Test-first split

As in `docs/decisions/tests-first-coder.md`: the story session writes the skeleton (`pilotSend.ts` with `throw new Error('todo')`) and red tests with a literal injected transport; a fresh Sonnet coder makes them green **without touching a test file**; the dispatching session runs `git diff --name-only <start>..HEAD` against `zones.toml` and rejects any test file or out-of-list file. No test asserts on source text; every expected value is a literal.

**Wrong cases to try once before "done" (and say so in the PR):** (a) map `Unreachable` of the **window** step to `outcome_unknown` (RG-03 fails); (b) map every `Unreachable` to `null` as today (RG-03/04 fail); (c) retry the send once on `Unreachable` (RG-05 fails: 2 sends); (d) forget `busy = false` on the unknown path (RG-07 fails); (e) keep the word `Nothing was sent` in the unknown sentence (RG-04 fails); (f) in `SetupPanel.validate`, count an unknown step as done (RG-11 fails); (g) clear the typed text in `AgentPanel.send` on unknown (RG-12 fails).

## Tasks

State mirrors in `state.json`.

### PR 1: the store (about 3 sessions)

**T-1 Red tests and skeleton (store)** size S, story session. Start after: the pilot signs the plan.
- Rules: RG-ST214-01..10, 13..15.
- Files: `pilotSend.ts` (skeleton: `sendOnce`, `sayMs`, types), `pilotSend.test.ts` (red, literal transports: counting `send`, scripted window step, `Unreachable` thrown in each step, fake clock for RG-05/08), `card.test.ts` (RG-04: sentence literal, the `/nothing was sent|failed|.../` check over the reachable sentences; `outcomeLine({ok:false,id:'outcome_unknown',message:''}).unknown === true`).
- Brief: the table in `02_specs.md` is the oracle; each cell of the table is one test; the body of the recorded request equals today's (RG-14). Existing helpers: `Unreachable`, `Result`, `sentence`, `outcomeLine`.

**T-2 Green: `pilotSend.ts`, `store.tsx`, `card.ts`** size M, fresh coder (Sonnet, effort medium). Start after: T-1.
- Files: `pilotSend.ts`, `store.tsx` (`runInWindow` 329-341, `run` 300-315, `act` 235-269, `setting` 271-282, `decide` 288-299, `switchModule` 317-327, `alone` 222-233, the `say` timer 174-178, `Say` type), `card.ts` (`SENTENCE` row replaced 319, `outcomeLine` 333).
- Brief: one `sendOnce` for all; `alone`'s catch stays only for the window step; no second send anywhere; `api.ts` and `presence.ts` untouched. Reuse `ensureWindow`, `refresh`, `busy`.

**T-3 PR 1 checks and independent border review** size M, lead plus a fresh reviewer (Opus, one pass, effort medium: Full zone). Start after: T-2.
- Local checks: `npm test`, `npx tsc --noEmit`, `npm run budget`, `npm run build`, `npm run render` (cargo is not needed: no Rust; `cargo nextest ... ui_inputs` only if `inputs.ts` shapes change, they do not). `git diff --name-only origin/main..HEAD` against `zones.toml`; `anvil diff summarize` before the push.
- The reviewer reads `02_specs.md` table and both paths of `store.tsx`, not the summary, and hunts: a second send, an `Unreachable` of the window step that became unknown (and the reverse), a path of `alone` still saying "Nothing was sent", `busy` left set, a re-read that can swallow the outcome. Report in `07_review.md` "PR 1". **Mandatory stop:** the pilot's go before merge (Full, presence).

### PR 2: the consumers (about 3 sessions)

**T-4 Red tests (consumers)** size M, story session. Start after: PR 1 merged.
- Rules: RG-ST214-11, 12 and the unknown line of every site of `03_archi.md`.
- Files (tests only, pure helpers): `agentPanel.test.ts` (`launchState` with `outcome_unknown`, a literal state and words), `setup.test.ts` (`validate` stops on unknown, the step is not in `done`, stays selectable), plus a small pure helper per screen where the logic is not already a function (e.g. `unknownWords`, reusing `outcomeLine`), and a table test in `card.test.ts` that every `runInWindow` call site's handling is listed (no source scan: the test calls the pure helpers).
- Skeleton: the helpers' signatures.

**T-5 Green: call sites** size M, fresh coder (Sonnet). Start after: T-4.
- Files: those of `zones.toml` `Gen`. Brief per site in `03_archi.md` table: keep the input, do not close, do not navigate, do not tick, stop the sequence; the words come from `outcomeLine`. Arbitration 3: `Knowledge.tsx:35`, `ComputeSummary.tsx:22` take the not-confirmed wording only if the pilot accepts it.
- Reuse: `outcomeLine`, `sentence`, `Say.unknown`. Not touched: `store.tsx`, `api.ts`, `presence.ts`, any law file.

**T-6 PR 2 checks and border review** size M, lead plus a fresh reviewer (Sonnet). Start after: T-5.
- Same local checks. The reviewer walks the table of `03_archi.md` site by site against the diff and looks for a site that still reads `!r.ok` as "did not happen". Report in `07_review.md` "PR 2". `git diff --name-only` against `zones.toml`.

## Order

```
[pilot signs] -> PR 1: T-1 -> T-2 -> T-3 -> (pilot go) -> merge -> PR 2: T-4 -> T-5 -> T-6 -> merge
```

## Render and guard rules

No new render fixture: one `Say` boolean, no layout change (`npm run render` is run, expected unchanged). The existing guards (`guards.test.ts`: no palette colours, no bold) cover the new line since it reuses the toast. No new guard.

## Pilot stops (summary)

1. The pilot signs this plan (Full, presence); the pilot's go on PR 1 after the border review.
2. Anything touching `docs/contract/`, a new server action, a request id: stop, ask A (Q-A1..Q-A3).
3. Arbitrations 1 to 7 of `02_specs.md`: recommended answers assumed, open to a veto before T-1.
4. A coder returns with a test or a file outside `zones.toml`: reject.
