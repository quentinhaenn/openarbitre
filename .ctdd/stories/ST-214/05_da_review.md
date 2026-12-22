# ST-214 — Independent devil's advocate (phase 5)

A fresh pass, documents only (no build, no test run). Read: `01_story.md`, `02_specs.md`, `03_archi.md`, `04_plan.md`, `zones.toml`, `state.json` at `3786d463`; against `origin/main` (`f12d7b4c`): `crates/web/ui/src/{store.tsx,api.ts,presence.ts,card.ts,setup.ts,agentPanel.ts,inbox.ts,modules.ts,day.ts,App.tsx,package.json}`, every `runInWindow(` / `run(` / `post(` call site under `screens/`, `crates/cli/src/serve/{routes.rs,expose.rs,mod.rs}`, `CONTRIBUTING.md`, ST-213 LW-95 (`origin/docs/st-213-plan`), ST-205 Am-6, LW-34, LW-35, LW-39 (`origin/docs/st-205-plan`).

Line numbers are of `origin/main`.

## Findings

### I-1 — blocker — the store paths cannot be tested as the plan says (RG-05, 06, 07, 09, 10, 14; T-1; AC-5; "verify BOTH paths")

**Attack.** `npm test` is `node --test src/` (`package.json`): no DOM, no React renderer, no testing library, and AC-7 forbids a new dependency. `act`, `setting`, `decide`, `switchModule`, `run`, `runInWindow` are `useCallback`s inside `StoreProvider` (`store.tsx:222-342`): no test in the repo reaches them (no `*.test.ts` imports `store.tsx`). RG-09 ("one test per function"), RG-07 (`busy` released, the next action accepted), RG-10 (the critical proof in `act`) and RG-06 (one `refresh`) are written as [W] tests on those functions; under `node --test` they can only be written against `sendOnce`, so the pilot's "both paths verified" would rest on the border review alone, and a store that forgets to call `sendOnce` in `setting` or `decide` stays green.

**Fix.** Move each path's flow, not only the three-way decision, into `pilotSend.ts` as plain async functions over injected deps (`busy: {current: boolean}`, `window(why)`, `send(action, body)`, `reread()`, `say(s)`): `runFlow` (path B), `windowFlow` (path A: `runInWindow`, `switchModule`), `aloneFlow` (`act`, `setting`, `decide`, with the extra steps of `act` as an injected pre-send step). `store.tsx` then only binds `useCallback(… => windowFlow({busy, window: ensureWindow, send: pilot, …}))`: one line per function, which the border review can check by reading. RG-05..10 and RG-14 move to those functions; the table "one test per function" becomes "one test per flow plus the binding read in review". Size unchanged (the code moves, it does not grow).

**Recommendation: accept** (before T-1).

### I-2 — blocker — `Unreachable` in the Touch ID modal hangs the page; RG-10 and AC-4 are false on that path

**Attack.** The window step has two halves. `ensureWindow`'s first `run()` (`store.tsx:201`) is inside `try/finally` with no `catch`, so an `Unreachable` there does propagate (outcome 1, as the plan says). But when the browser needs a fresh click, `ensureWindow` returns `askTouch({…, run})` (`:208`), and the modal's button calls `await t.run()` in `App.tsx:266-271` with no `try`: `openWindow` (`presence.ts:78-89`, it posts `presence/challenge` and `presence/open`) throwing `Unreachable` rejects inside the click handler, `setBusy(false)` is never reached, `t.done` is never called, the `askTouch` promise never settles, `runInWindow`/`alone` never reach their `finally`, and `busy.current` stays `true`: every later action returns `null` ("another action is running") until a reload. The same holds for the critical proof of `act` (`store.tsx:251-262`, `touchId` inside `askTouch`): RG-10 says that throw is outcome (1); in the real code it never reaches `act` at all. An injected window step in `sendOnce`'s tests cannot see it.

**Fix.** In `store.tsx` (Full, already in `zones.toml`), `askTouch` wraps the asked `run` once: `run: () => a.run().catch((e) => { if (e instanceof Unreachable) return { ok: false, text: 'The server cannot be reached. Nothing was sent.' }; throw e })`. The modal then shows the line and stays as the retry, `Cancel` resolves `false`: outcome (1). One test on that wrapper (exported from `pilotSend.ts` as a pure function, per I-1). `App.tsx` stays untouched. Add a row to the outcome table: "Unreachable inside the Touch ID prompt: the prompt says it, the pilot retries or cancels; cancel is (1)".

**Recommendation: accept.**

### I-3 — major — `sentence()` cannot give the unknown words, and RG-02's last clause contradicts arbitration 1 (RG-02, RG-04; `03_archi.md` "a row of SENTENCE")

**Attack.** `sentence` (`card.ts:325-329`) prefixes `Refused: ` to every row; the archi only replaces the `unreachable` row by an `outcome_unknown` row, which gives `Refused: Not confirmed: …` and fails RG-04's own regex (`/refused/i`). Separately, RG-02 says a server answer whose id is literally `outcome_unknown` "is never mapped to the page's own words", but under arbitration 1 the words are keyed on the id alone: the server's id and the page's id are the same value; no test can tell them apart, so the clause is untestable.

**Fix.** `outcomeLine` (and `sentence`) special-case `outcome_unknown` before the `Refused:` prefix and return `{ok: false, text: NOT_CONFIRMED, unknown: true}`; `NOT_CONFIRMED` is one exported constant (DRY with I-4, I-7). Delete RG-02's last sentence and write instead: "`outcome_unknown` is reserved to the page; no server id may use it (the contract has none today: `grep` of `docs/contract`, `crates/`)". No contract row (the id never crosses the wire).

**Recommendation: accept.**

### I-4 — major — `message: ''` shows a raw id or an empty line at sites PR 2 cannot touch (RG-03, `zones.toml`, T-5)

**Attack.** Several consumers print `r.message` rather than `outcomeLine(r)`: `Story.tsx:177` `x.message || x.id` (shows `outcome_unknown` verbatim), `modules.ts:16` `r.message || r.id` (the same, for `switchModule` results), `Laws.tsx:109,113` `x.message.split('\n')` (one empty line; for verify, a `finish ok:false` with nothing said), `agentPanel.ts:57` `launchState` (`failed` with empty text), `setup.ts:95` `${w.id}: ${w.message}`. `Story.tsx` and `modules.ts` are not in `zones.toml`: the T-5 coder may not edit them, the diff check would reject it, so the raw id ships.

**Fix.** The page's unknown result carries its words: `{ok: false, id: 'outcome_unknown', message: NOT_CONFIRMED}`. Every `r.message` reader is then right without an edit; `launchState`'s `unknown` state and `validate` stay the only PR 2 logic. Drop `Laws.tsx` from PR 2 (it is ST-205/ST-213's screen, being rebuilt; with the message it reads correctly) and drop `Review.tsx` too (both its branches already go through `outcomeLine`; `mergeAnywayOffered` is false for the new id, `prs.ts:162`). RG-03's literal becomes `message: NOT_CONFIRMED`.

**Recommendation: accept** (it shrinks PR 2).

### I-5 — major — a setup item of unknown outcome stays ticked: the next Validate re-sends it without a click on it (RG-11, AC-3; `SetupPanel.tsx:56-76`, `setup.ts:91-101`)

**Attack.** RG-11 keeps the unknown item "ticked/selectable". `validateIt` re-sends every ticked item on the next click (`setTicked` only removes `done` ones, `:73`): a pilot who clicks Validate for *other* items re-sends the unknown one, which is a replay the pilot did not ask for on that item. The writes are `post(...)` on the plain route (`nodeInput` adds a knowledge node: no visible idempotence, Q-A3), so a duplicate is plausible. Also, RG-11 says `validate` "stops on unknown as on a refusal", but `validate` does **not** stop on a refusal: it writes every item and reports each (`setup.ts:93-96`); stopping there would leave independent items unwritten. And `attempt` (`setup.ts:82-88`) swallows every throw, not only `Unreachable`, as "nothing was sent".

**Fix.** In `validate`: an `Unreachable` from `write` gives that item `why: NOT_CONFIRMED` (not "nothing was sent"), the loop continues with the other independent items (say so in RG-11: "continues, as for a refusal"); a non-`Unreachable` throw is re-thrown. In `SetupPanel`: an unknown item is **unticked** (not done, not counted, still selectable): re-sending it needs a new tick. The `mark` step: an unknown `agents.setup.mark` reads "written, mark not confirmed", not "not marked". `chain` and `Project.replay` (true sequences) stop on unknown, as written.

**Recommendation: accept.**

### I-6 — major — the immediate re-read can show "not applied" while the action is still running; the words invite the replay (RG-06, AC-2; Q-A2)

**Attack.** Q-A2 is answerable from the code: the serve workers are synchronous threads (`serve/mod.rs:262-270`); `pilot_route` reads the whole body, re-checks presence, then runs `gate::go` and only then writes the reply (`routes.rs:489-499`). A dropped connection (laptop sleep, the browser's own timeout, there is no `AbortController` in `api.ts:83`) does not stop an action already past the body read. So when `fetch` rejects, a slow action (`prs.merge`, `plan.blocks.apply`, a launch) may still be running. The one `refresh()` then shows the old state, and the line says "Check the current state before doing it again": the pilot checks, sees nothing, and clicks again.

**Fix.** Words: `Not confirmed: the answer was lost, so it is unknown whether this was applied; it may still be finishing. The page updates when the server reports a change: check it before doing it again.` (RG-04 literal updated; the long poll `changes` already re-reads on the next store generation, `store.tsx:140-156`). Record Q-A2's answer in `02_specs.md` as read from code, not as a question that waits on A. The single `refresh` stays (cheap, and it surfaces a down server).

**Recommendation: accept.**

### I-7 — major — tests that cannot fail (AGENTS.md "Tests must be able to fail"; RG-05, RG-14, T-4)

**Attack.** (1) RG-05 advances a fake clock past `RETRY_MS`/`POLL_MS` on `sendOnce`, which has no timer: a retry written in a store `useEffect` passes it. (2) RG-14 records "the transport's body", but the body is built by the caller and handed to `sendOnce` inside a closure: the test sees what it injected. (3) T-4's "table test in `card.test.ts` that every `runInWindow` call site's handling is listed (no source scan)" calls pure helpers chosen by the test: a new call site that ignores the outcome cannot make it fail.

**Fix.** (1) After I-1, RG-05 asserts exactly 1 `send` on each flow function with a counting transport and a rejected promise, plus wrong case (c); drop the clock. (2) RG-14 asserts on the flow function's call of `send(action, body)` with the literal body the flow built from its input. (3) Drop the call-site table test. The guard against a new site is structural and worth stating in `02_specs.md` as the reason for arbitration 1: today **no** site advances on `!r.ok` (all clear, close, tick or navigate on `ok` only, checked in `AgentPanel`, `Review`, `Environments`, `SetupPanel`, `Project`, `Agenda`, `NewProject`, `Story`), so `outcome_unknown` as an `ok: false` is fail-safe by default; the border review of PR 2 checks the exceptions (`!ok` branches that claim "not applied": `launchState`, `validate`, `Laws` verify). If the pilot wants a mechanical guard, a count of `runInWindow(`/`run(` literals like `inputs.ts:25` is the repo's existing pattern; not recommended now.

**Recommendation: accept** (1)(2)(3).

### I-8 — minor — the 20 s line is lost wherever a site rebuilds `{ok, text}` (RG-08)

**Attack.** `finish` (`store.tsx:182-186`) rebuilds the `Say`; `SetupPanel.say` (`:35`), `Knowledge.useSend` (`:31`), `Agenda.run` (`:322`) build their own objects from `.text`: the `unknown` flag does not survive, so those lines vanish at 6 s.

**Fix.** `sayMs(s) = s.text.startsWith(NOT_CONFIRMED_HEAD) ? 20_000 : 6_000`, keyed on the one constant of I-3; no `Say.unknown` field. Fewer moving parts, and every rebuilt line keeps 20 s. Literal test: one unknown text, one refusal text, one ok text.

**Recommendation: accept.**

### I-9 — minor — inaccuracies in the outcome table and the plan

- `decide` has no window step (`store.tsx:288-299`: no `ensureWindow`); the story and table say path A opens it "through `ensureWindow`". Its window step is "always true"; say so.
- The (2) column says "for `presence_*` the reopen prompt of today": `onLost` (`store.tsx:214-219`) is skipped while `busy.current` is true, and every store path holds `busy` when `pilot()` calls it (`api.ts:113`), so no prompt appears on these paths today. Do not promise it; no test should assert it.
- (2) "It did not apply the action": a refusal is "the server answered with a refusal"; the page cannot claim more. Non-JSON answers (`text(405|403|404)` in `pilot_route`) become `unexpected` (`api.ts:22`) and are pre-action refusals: correct as (2), and no proxy can sit in between (`expose.rs` `host_ok`: localhost only). Write that reasoning in `02_specs.md` (it answers attack (b)).
- `T-3` lists `npm run budget`: no such script (`package.json`). Use `npm test`, `npm run build` (it runs `tsc --noEmit`), `npm run render`.

**Recommendation: accept** (text edits).

### I-10 — minor — `act` is the authorization gesture; the plan names only presence (CONTRIBUTING border, stop 1)

**Attack.** `act` carries `go` with the typed production confirmation and the critical proof (`store.tsx:242-265`). Changing its error path touches authorization's last step. An unknown `go` is settled by the re-read (the card moves to authorized, or stays waiting), and the existing "Check live state" covers runs only.

**Fix.** Name "authorization (`act` → `go`)" in `01_story.md` stop 1 and in T-3's reviewer brief: the reviewer checks that an unknown `go` never reads as "Authorized" nor "Refused" and that the confirm text and proof are sent once. No contract change.

**Recommendation: accept.**

### I-11 — minor — consumers keyed on `unreachable`, and the plain-route writes not listed

- ST-205 LW-35 names `unreachable` as an unknown-outcome input. After PR 1, `run` never returns that id: ST-205's adapter must key on `outcome_unknown` (and `null` for not sent, `NOT_CONFIRMED` for the words). Add one line to AC-8 so ST-213 T-6 and ST-205 read it.
- `Agenda.tsx:320-330` `run(post('plan.block.set'|'plan.block.remove'))` catches every throw as `The server cannot be reached.`: no false claim, but no "not confirmed" either. List it under arbitration 3 with `Knowledge.tsx:35` and `ComputeSummary.tsx:22` (same decision).

**Recommendation: accept.**

### I-12 — minor — buttons stay enabled after an unknown outcome; ST-205 disables Save in the same case (AC-3, e)

**Attack.** `busy` blocks a double click *during* the send (the second click gets `null`, honestly worded). After an unknown outcome, `AgentPanel` keeps the typed text and Send stays enabled: one click re-sends an `agents.session.send`, which has no server guard (Q-A3). ST-205 LW-35 keeps `Save` disabled until the re-read. Two rules for one situation.

**Fix.** Keep this story's rule (a new click is the pilot's explicit action, the decision says so), state it once in `02_specs.md`, and let the `AgentPanel` line say `the message may already be in the thread` (the thread is re-read by the `gen` bump). No disabling logic here.

**Recommendation: accept** (wording only).

### I-13 — minor — questions for A: none blocks; say so

Q-A1 (outcome lookup): recommended "no", the story ships without it. Q-A2: answered from code (I-6). Q-A3: shapes per-action words only. Write "none blocks T-1" in `04_plan.md` "Pilot stops", so the signature is not held for A.

**Recommendation: accept.**

## Checked and holding

- (a) No consumer switches on server ids in a way the new id breaks: `mergeAnywayOffered` (`prs.ts:162`), `isPresenceLost` (`api.ts:36`), `week.ts:96`, `day.ts:154` all fall back to `outcomeLine`; `observe` sees calls, not results (no telemetry of ids).
- (b) `send` turns any rejection of `fetch` or `.text()` into `Unreachable`: a connection refused (server down) also becomes "unknown"; conservative and acceptable (the re-read then sets `conn` down). A body lost after the headers is "unknown", correct: the reply is written after the action.
- (d) `busy` → `null` is "not sent", and `Nothing was sent: … or another action is running` is true there.
- (g) `chain` and `Project.replay` already stop on `!res.ok` (`SetupPanel.tsx:47`, `Project.tsx:70`); after PR 1 alone they say the unknown words; `replayCalls` returns `[]` while a setup runs, which guards a re-click after the re-read.
- (h) Arbitration 1 (`Result | null` + id) is the right call for this codebase, for the fail-safe reason in I-7; a union would rewrite ~34 sites for no guard the compiler adds beyond it.
- (j) Two PRs, PR 1 Full with an Opus border review (effort medium), PR 2 Gen: right. With I-4, PR 2 shrinks to `agentPanel.ts`, `setup.ts`, `SetupPanel.tsx`, `AgentPanel.tsx`, `Environments.tsx`, `Knowledge.tsx`, `ComputeSummary.tsx`, `Agenda.tsx` (arbitration 3).
- (l) No contract row, no server action, no `.rs` file, no dependency: holds (AC-7), given I-2's fix lives in `store.tsx`.

## Counts and verdict

13 findings: 2 blockers (I-1, I-2), 5 major (I-3..I-7), 6 minor (I-8..I-13).

**Verdict: not ready to sign as written; ready after plan-text amendments.** I-1 and I-2 change where the code sits and add one wrapper in `store.tsx`; I-3..I-7 change literals, two rules and drop three hollow tests. None changes the pilot's decision (three outcomes, no replay, both paths), the size (M, about 6 sessions) or the zones of PR 1. Amend `02_specs.md`, `03_archi.md`, `04_plan.md`, then the pilot signs.

## Disposition of the independent pass

Each finding was checked against the code on `origin/main` before acceptance (fetched 2026-12-21). Result: **13 accepted, 0 rejected, 0 arbitrated** (three accepted with an adjustment, marked). Where applied: `02_specs.md` (rules tagged "Amended by I-n/P-n"), `03_archi.md`, `04_plan.md`, `zones.toml`, `state.json`, `01_story.md`.

| I-n | Decision | Verified on origin/main | Where applied |
|---|---|---|---|
| I-1 | accept (adjusted: `actFlow` takes `act`'s confirm text and critical proof as an injected `before` step; `setting`/`decide`/`switchModule` are thin over `aloneFlow`/`windowFlow`) | `npm test` is `node --test src/`; no DOM, no React test library; no test imports `store.tsx` | RG-01, 05..07, 09, 10, 14, 15 amended; `03_archi.md` "flow functions"; T-1/T-2; RG-09 names the binding read as the one check of the wiring |
| I-2 | accept | `App.tsx:266-271` awaits `t.run()` without `try`; `ensureWindow` returns `askTouch({run})` at `store.tsx:208` | new RG-16 (`guardPrompt`); outcome table column 1; RG-10 amended; `03_archi.md` "prompt wrapper" |
| I-3 | accept | `sentence` (`card.ts:325-329`) prefixes `Refused: ` to every row | RG-02 (clause deleted), RG-04 (`NOT_CONFIRMED`, special case before the prefix) |
| I-4 | accept | `Story.tsx:177` `x.message \|\| x.id`, `modules.ts:16` `r.message \|\| r.id`, `Laws.tsx:109,113` `x.message.split`, `agentPanel.ts:57` `r.message`; `Review.tsx` both branches go through `outcomeLine`; `prs.ts:162` | RG-03 (`message: NOT_CONFIRMED`), RG-12 amended; `Laws.tsx`, `Review.tsx` leave `zones.toml` and PR 2; `Story.tsx`, `modules.ts` stay unedited |
| I-5 | accept | `validate` writes every item and continues on a refusal (`setup.ts:93-96`); `attempt` swallows every throw (`:82-88`); `validateIt` re-sends every ticked item (`SetupPanel.tsx:73`); `write` maps a throw to `null` (`:62`) | RG-11 rewritten (true sequences stop, `validate` continues, unknown item unticked, unknown `mark`); T-4 tests; wrong case (k) |
| I-6 | accept (adjusted: "lost **or unreadable**", P-1) | `serve/mod.rs` worker threads; `routes.rs` replies after `gate::go`; no `AbortController` in `api.ts` | RG-04 words ("it may still be finishing"); Q-A2 closed (A answered yes) |
| I-7 | accept (1)(2)(3) | RG-05 had no timer to test; RG-14 recorded an injected body; a call-site table test chooses its own sites | RG-05 (no clock, counting `send`, wrong case c), RG-14 (body built by the flow), T-4 (no call-site table test), RG-12 states the fail-safe reason |
| I-8 | accept | `finish` rebuilds the `Say` (`store.tsx:182-186`); `SetupPanel.say`, `Knowledge.useSend`, `Agenda.run` build their own | RG-08 (`sayMs` keyed on `NOT_CONFIRMED_HEAD`, no `Say.unknown`); arbitration 4 |
| I-9 | accept | `decide` has no `ensureWindow` (`store.tsx:288-299`); `onLost` skipped while `busy` (`:214-219`); no `budget` script in `package.json` | vocabulary, outcome table (2), the "why (2) claims only" paragraph; T-3 checks |
| I-10 | accept | `act` carries `go`, the confirm text and the critical proof (`store.tsx:242-265`) | `01_story.md` stop 1 and size line; RG-10; T-3 reviewer brief |
| I-11 | accept | `Agenda.tsx:320-330` catches every throw as `The server cannot be reached.` | AC-8, `03_archi.md` future consumers and outside-the-store, arbitration 3 |
| I-12 | accept (wording only) | `agents.session.send` has no server guard (A: not protected) | RG-12 (`the message may already be in the thread`), table row |
| I-13 | accept | A answered Q-A1..Q-A3; none blocks | Questions for A (Q-A1..Q-A3 closed, Q-A4/Q-A5 open, "none blocks T-1"); `04_plan.md` Pilot stops |

Additions of the pilot (not DA findings), applied in the same commit: P-1 (RG-17, outcome table, wrong case h, arbitration 9), P-2 (RG-14, RG-19, AC-3), P-3 (RG-18, AC-9), P-4 (RG-19, AC-10, "Guarantees per action"), the local-warning study (arbitration 8, `02_specs.md`).

One point the pass did not see and the fold found: ST-208 PR 1 is not on `origin/main` (branch `origin/story/st-208-bound-transitions`), so the per-action table restates A's answers and is confirmed against that PR at T-3.

---

# Second version, 2026-12-22

Everything above is about the first version (99cdf9cc). It was never signed. Between the two, `main` moved: #577 (ST-211) fixed `runInWindow` and `run` for a lost answer, with the id `unreachable`; ST-208 and ST-216 were merged and signed; #586 (ST-220) keeps an unknown merge written in its box.

| First version | Second version | Why |
|---|---|---|
| new id `outcome_unknown`, constant `NOT_CONFIRMED` | `main`'s `unreachable` and `UNKNOWN_OUTCOME`, reworded (RG-04) | already used and tested on `main` |
| new module `pilotSend.ts` with four flow functions (I-1, RG-15) | one function, `sent`, and the store as it is | I-1 asked for flows because no test could reach the store; a headless journey now can |
| `guardPrompt` around the prompt (I-2) | the same guard inside `ensureWindow` and the critical proof | same effect, and it also covers the header's buttons |
| `Agenda`, `Knowledge`, `ComputeSummary`, `SetupPanel` | the same, plus nine more (`03_archi.md`) | they lose the doubt, or what was typed (G-7, G-10) |
| not seen | presence verbs called outside the paths (G-4, RG-20), the browser's own resend (RG-21) | found while rereading and by measure |
| per-action table from stream A's answers | the table of the signed contracts | ST-208 and ST-216 are on `main` |
| optional PR 3, a mark on each control | nothing generic (arbitration 4) | the riskiest screens keep the words in place |
| two PRs, about six sessions | one PR, about four | less code |

Measure behind RG-21 (headless Chrome, local stub, one `fetch` of a POST, requests the stub received). Connection closed with no byte of answer: 1, 6, 1. The same with `Connection: close` on every answer: 1, 1. Answer cut after its headers: 1, 1. Few runs: enough to show that a resend happens, not how often.

## Independent pass on the second version, round 1

One fresh reviewer (Opus, read-only, `devil-advocate` and `ponytail-review`) on 5bce0725. **Not ready to sign**: 2 blockers, 7 major, 8 minor. It found the design of `sent` and of the window step sound, and no lock left. Each finding below was checked in the code.

| Finding | Decision |
|---|---|
| B-1 screens lose what was typed or close on any outcome; the "no edit" list was wrong | accepted: G-10, AC-5 restated, screens table rewritten, `Panel`, `VerbBar`, `Milestones` added |
| B-2 a cancelled Touch ID reads "Refused", or says nothing | accepted: G-9, RG-22, RG-04 |
| M-1 `Inbox`, the mark after a launch | accepted: G-11, RG-11 |
| M-2 `checkLive` left out | accepted: G-4, RG-20 |
| M-3 rules given as unit tests that cannot be | accepted: RG-11, 13, 14 move to the journey or to `fetch`; the untick becomes a pure function |
| M-4 the plan needs #586 | accepted: dependency written |
| M-5 doubts stated by the server | accepted: G-12, AC-8 |
| M-6 the table of second sends incomplete, `already` misread | accepted: "read the state first" for all, a row for every other write |
| M-7 the read after a plain-route write | accepted: RG-06 |
| m-1 to m-8 | accepted; m-5 becomes RG-23, m-8 is the measure above |
| Ponytail: one test less in `sent`, `sent` inside the local helpers, RG-15 deleted | accepted |

## Independent pass on the second version, round 2

The same reviewer, on 0b4bd9c9. **No design blocker left; five text corrections asked before the signature**, and six minor ones. All accepted and applied:

- N-1: `run` and `runInWindow` say why nothing was sent, not only `alone` (RG-22).
- N-2: one form of words for outcome (1), true for the window, the proof and the header (RG-22).
- N-3: AC-5 restated, so that `VerbBar` and `MergeBox` meet it.
- N-4: the typed reference in `Inbox`; a date sent twice in `Milestones`; the minutes and project in `Agenda`.
- N-5: `liveCheck` ignored its second answer and would have said "Checked" after a lost one.

The reviewer asked for no third pass, only a check of those lines; the session that wrote the plan did that check.
