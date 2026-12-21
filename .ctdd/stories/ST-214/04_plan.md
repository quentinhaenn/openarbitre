# Implementation plan — ST-214: the three outcomes of a pilot action

Inputs: `01_story.md`, `02_specs.md` (RG-ST214-01..19, outcome table, guarantees per action, Q-A1..Q-A5, arbitrations 1..9), `03_archi.md`, `zones.toml`. Language: English. No Rust, no `docs/contract/`, no `scripts/`, no `.github/`, no new dependency. The independent devil's-advocate pass is `05_da_review.md` (13 findings, all folded, see its "Disposition"); amended text is tagged "Amended by I-n/P-n". **Full zone (presence): the pilot signs this plan before T-1** (stop 1).

## Honest estimate

About **6 agent-sessions** (S 1, M 2 each), recomputed after the independent pass and the pilot's additions: PR 1 about 3 (T-1 1, T-2 1, T-3 1), PR 2 about 3 (T-4 1, T-5 1, T-6 1). What moved: the code is the same size (I-1 moves the flows into `pilotSend.ts`, it does not grow); T-1 gets heavier (flow tests with injected steps, the `guardPrompt` test, the real-`fetch` truncation harness of RG-17) but stays one session, **upper bound 7** if the harness needs a second; PR 2 shrinks (`Laws.tsx`, `Review.tsx` leave it, I-4) and gains the plain-route words (arbitration 3) and `validate`'s unknown handling (I-5): still about 3. The per-action table is documentation, already written. **Optional, only if the pilot accepts arbitration 8 option A: PR 3, about +2 sessions** (store mark about 0.5 plus marks on the 5 highest-risk controls about 1.5), total about 8. No machine-bound measure and no engine: all local UI checks, under load use one at a time. No pilot demonstration needed; the pilot signs the plan and the border review of PR 1.

## Two PRs

| PR | Branch | Zone | Content |
|---|---|---|---|
| 1 | `story/st-214-outcomes` | Full | `pilotSend.ts` (the flows), `store.tsx` (bindings, `guardPrompt` on `askTouch`, `sayMs` timer), `card.ts` (`NOT_CONFIRMED`, the `outcome_unknown` special case, the deleted `unreachable` row), tests |
| 2 | `story/st-214-consumers` | Gen | the call sites of `03_archi.md` that still need an edit: `launchState`, `validate` and `SetupPanel` (unticked unknown, `write`), `AgentPanel`, `Environments`, `Agenda`, `Project`, the plain-route words (arbitration 3). **Not** `Laws.tsx`, `Review.tsx`, `Story.tsx`, `modules.ts` (right after PR 1 through `message`, I-4) |

PR 2 starts after PR 1 merged (it reads `outcome_unknown`). PR 1 alone already fixes the words everywhere a screen goes through `outcomeLine` or prints `r.message`; the screens that format `r.message` or advance on `!r.ok` are PR 2. ST-213 and ST-205 are not blocked by either (their provisional path stays valid).

## Test-first split

As in `docs/decisions/tests-first-coder.md`: the story session writes the skeleton (`pilotSend.ts` with `throw new Error('todo')`) and red tests with a literal injected transport; a fresh coder (a mechanical subagent, `docs/decisions/tests-first-coder.md`) makes them green **without touching a test file**; the dispatching session runs `git diff --name-only <start>..HEAD` against `zones.toml` and rejects any test file or out-of-list file. No test asserts on source text; every expected value is a literal.

**Wrong cases to try once before "done" (and say so in the PR):** (a) map `Unreachable` of the **window** step to `outcome_unknown` (RG-03 fails); (b) map every `Unreachable` to `null` as today (RG-03/04 fail); (c) retry the send once on `Unreachable` or on `unexpected` (RG-05 fails: 2 sends); (d) forget `busy = false` on the unknown path (RG-07 fails); (e) keep the word `Nothing was sent` in the unknown sentence (RG-04 fails); (f) in `SetupPanel.validate`, count an unknown step as done (RG-11 fails); (g) clear the typed text in `AgentPanel.send` on unknown (RG-12 fails); (h) treat the synthesized `unexpected` as a refusal (RG-17 cases a-c fail with `applied == 1`); (i) turn an unknown outcome into success when `reread` resolves (RG-18 fails); (j) drop `guardPrompt` (RG-16 fails: the raw `run` throws); (k) in `validate`, stop the loop on an unknown item (RG-11 fails: the other items are not written).

## Tasks

State mirrors in `state.json`.

### PR 1: the store (about 3 sessions)

**T-1 Red tests and skeleton (store)** size S, story session. Start after: the pilot signs the plan.
- Rules: RG-ST214-01..10, 13..18 (RG-19 is the table, documentation, no test; RG-11/12 are T-4). `grep` of `docs/contract` and `crates/` that no server id is `outcome_unknown` or `unexpected` (repeated in T-1's notes).
- Files: `pilotSend.ts` (skeleton: the flows `runFlow`, `windowFlow`, `aloneFlow`, `actFlow`, `guardPrompt`, `unknownIfSynthesized`, `sayMs`, types, each `throw new Error('todo')`), `pilotSend.test.ts` (red: literal injected deps with a counting `send`, a scripted window step, `Unreachable` thrown in each step, `busy` read after each outcome; the RG-17 truncation harness: a `node:http` server with an applied-writes counter, four cases, `globalThis.fetch` wrapped to its base URL; the `guardPrompt` cases), `card.test.ts` (RG-04: the `NOT_CONFIRMED` literal, no `Refused: ` prefix on it, the `/nothing was sent|failed|refused|did not happen|not applied/i` check over the reachable sentences; RG-08 `sayMs` on three literal texts).
- Brief: the outcome table in `02_specs.md` is the oracle; each cell is one test; the body asserted is the one the flow built from its input (RG-14). Existing helpers: `Unreachable`, `UNEXPECTED`, `Result`, `sentence`, `outcomeLine`, the stubbed-`fetch` style of `api.test.ts`.

**T-2 Green: `pilotSend.ts`, `store.tsx`, `card.ts`** size M, fresh coder (Sonnet, effort medium). Start after: T-1.
- Files: `pilotSend.ts`, `store.tsx` (bindings of `runInWindow` 329-341, `run` 300-315, `act` 235-269, `setting` 271-282, `decide` 288-299, `switchModule` 317-327, `alone` 222-233; `guardPrompt` on `askTouch` ~l.205; the `say` timer 174-178 through `sayMs`), `card.ts` (`NOT_CONFIRMED`, `SENTENCE` row 319 deleted, `sentence`/`outcomeLine` 325-333).
- Brief: the flows of `03_archi.md`; `store.tsx` only binds them; `alone`'s catch stays only for a throw outside the send step; no second send, no timer in a flow; `api.ts`, `presence.ts`, `App.tsx` untouched. Reuse `ensureWindow`, `refresh`, `busy`.

**T-3 PR 1 checks and independent border review** size M, lead plus a fresh reviewer (Opus, one pass, effort medium: Full zone). Start after: T-2.
- Local checks: `npm test`, `npm run build` (it runs `tsc --noEmit`), `npm run render` (there is no `budget` script; cargo is not needed: no Rust; `cargo nextest ... ui_inputs` only if `inputs.ts` shapes change, they do not). `git diff --name-only origin/main..HEAD` against `zones.toml`; `anvil diff summarize` before the push.
- The reviewer reads `02_specs.md` (outcome table, guarantees per action) and both paths of `store.tsx`, not the summary; **reads each binding line of `store.tsx`** (the one check of RG-09's wiring) and **confirms the per-action table against ST-208 PR 1** (the cells restate A's answers); and **checks that an unknown `act`/`go` never reads as "Authorized" nor "Refused" and that the confirm text and proof are sent once** (authorization, I-10); hunts: a second send, a `guardPrompt` missing on a prompt, an `Unreachable` of the window step that became unknown (and the reverse), a path of `alone` still saying "Nothing was sent", `busy` left set, a re-read that can swallow the outcome. Report in `07_review.md` "PR 1". **Mandatory stop:** the pilot's go before merge (Full, presence).

### PR 2: the consumers (about 3 sessions)

**T-4 Red tests (consumers)** size M, story session. Start after: PR 1 merged.
- Rules: RG-ST214-11, 12 and the unknown line of every site of `03_archi.md` that still needs an edit.
- Files (tests only, pure helpers): `agentPanel.test.ts` (`launchState` with `outcome_unknown`: a literal state `unknown` and `NOT_CONFIRMED`), `setup.test.ts` (`validate`: an unknown item gets `why: NOT_CONFIRMED`, the loop continues and writes the other items, a non-`Unreachable` throw is re-thrown, an unknown `mark` reads "written, mark not confirmed"; the unknown item is not in the done set), plus a small pure helper per screen where the logic is not already a function. **No call-site table test** (a test that lists the sites it chose cannot fail when a new site ignores the outcome, I-7); the guard against a new site is structural (RG-12: no site advances on `!r.ok`) and PR 2's border review.
- Skeleton: the helpers' signatures.

**T-5 Green: call sites** size M, fresh coder (Sonnet). Start after: T-4.
- Files: those of `zones.toml` `Gen`. Brief per site in `03_archi.md` table: keep the input, do not close, do not navigate, do not tick, stop a true sequence (continue independent writes); the words come from `outcomeLine`/`NOT_CONFIRMED`. Arbitration 3: `Knowledge.tsx:35`, `ComputeSummary.tsx:22` take the not-confirmed wording only if the pilot accepts it.
- Reuse: `outcomeLine`, `sentence`, `Say.unknown`. Not touched: `store.tsx`, `api.ts`, `presence.ts`, any law file.

**T-6 PR 2 checks and border review** size M, lead plus a fresh reviewer (Sonnet). Start after: T-5.
- Same local checks. The reviewer walks the table of `03_archi.md` site by site against the diff and looks for a site that still reads `!r.ok` as "did not happen" (`launchState`, `validate`, `Laws`) or ticks an unknown item. Report in `07_review.md` "PR 2". `git diff --name-only` against `zones.toml`.

## Order

```
[pilot signs] -> PR 1: T-1 -> T-2 -> T-3 -> (pilot go) -> merge -> PR 2: T-4 -> T-5 -> T-6 -> merge
```

## Render and guard rules

No new render fixture: one `Say` boolean, no layout change (`npm run render` is run, expected unchanged). The existing guards (`guards.test.ts`: no palette colours, no bold) cover the new line since it reuses the toast. No new guard.

## Pilot stops (summary)

1. The pilot signs this plan (Full, presence); the pilot's go on PR 1 after the border review.
2. Anything touching `docs/contract/`, a new server action, a request id, an outcome-lookup mechanism: stop, ask A. Q-A1..Q-A3 are closed (answered); Q-A4 and Q-A5 are open and **none blocks T-1**: the signature is not held for A.
3. Arbitrations 1 to 7 of `02_specs.md`: recommended answers assumed, open to a veto before T-1. **Arbitrations 8 (a local warning: PR 3 recommended, +2 sessions) and 9 (a flag in `api.ts`: not recommended) need the pilot's answer**; neither is in the tasks until then.
4. A coder returns with a test or a file outside `zones.toml`: reject.
