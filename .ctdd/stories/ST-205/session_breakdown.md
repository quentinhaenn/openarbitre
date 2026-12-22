# ST-205 + ST-213: where the 61 sessions (62 with the reserve) go, and what each reduction really saves

> Record of the plan of 2026-12-21 (`3d0ed00e`), kept because the scope-reduction note computes from it. The current plan is `04_plan.md`.

**Update 2026-12-21 (pilot decision).** Full scope validated: no reduction below is taken. The draft owner moves above the route switch (new task T-14b, 2 sessions, PR 3), which re-totals ST-205 to 46 and both stories to 61 (62 with the 1 remaining reserve session: the 2 sessions of T-14b come out of 2 of the 3 reserve sessions, envelope 62). Phase 8 review is mandatory (R6 refused). The tables below are corrected to these figures; reductions are kept as a record of what was refused.

Read-only analysis of `ST-205/04_plan.md` (PR #526) and `ST-213/04_plan.md` (PR #531), their specs and archi. No code run. For the pilot, before any cut is proposed. Nothing here recommends a cut.

Legend: **V** = verified in the plans or code (file and line named); **A** = assumption or my judgment (said so). Session scale is the plans' own: S 1, M 2, L 3.

## 0. How the 61 is obtained, and discrepancies

| Item | Sessions | Source |
|---|---|---|
| ST-205: PR F 4 + PR 1 11 + PR 2 8 + PR 3 12 (10 + T-14b 2) + PR 4 11 | 46 | V: task sizes re-added, they match the plan |
| ST-213: PR 1 7 (T-1 S, T-2 M, T-3 M, T-4 M) + PR 2 8 (T-5..T-8, four M) | 15 | V: task sizes re-added, they match |
| Sum | **61** | V (59 before T-14b) |
| Rework reserve left (Q-7, Q-8, Q-9; 3 initial, 2 consumed by T-14b) | +1 | V (`ST-213/04_plan.md` "up to 16") |
| Envelope with reserve | **62** | V (61 + 1; was 59 + 3 = 62 before T-14b, same envelope) |

The old "~60" was 59 (no reserve) to 62 (full reserve); with T-14b it is **61 to 62** (the envelope did not grow). No arithmetic error in either plan's task sizes. Found and **fixed 2026-12-21**:

1. **ST-205 plan, "it was 46 with PR 5 and PR 6"**: PR 5 (1) + PR 6 (2) = 3, so the figure was 47, not 46. The clause is removed from the plan; the plan now says 46 for PR F and PR 1 to PR 4 (a coincidence of numbers: 44 + T-14b's 2).
2. **What the 46 and 15 leave out** (V): specs, plan and devil's-advocate phases are already written and are not in the totals (column S below is 0 by construction). **ST-213's own independent DA pass** ("follows this plan") is in neither total. The pilot's own time is not in sessions (about half a day for ST-213, plus the T-16b review, and the answers to L-5, L-6, L-21, L-8, L-11, Q-7..Q-9).
3. **"About 30 sessions to PR 4 merged"** (critical path): it could not be rebuilt from the plan's graph without choosing the parallelism, so the figure is **removed** from the plan and `state.json` (2026-12-21). The 61 is agent-sessions, not calendar.
4. **Review policy tension: resolved by the pilot, 2026-12-21.** `AGENTS.md` prevails over the 2026-12-08 memory note: the phase 8 review is mandatory on every PR. Table B's R6 is refused; R3 and R4 keep their review.
5. T-5 is sized L = 3 and is the only L; other lead tasks (T-16, T-22) are M = 2 but mix render runs, evidence and review (see allocation rule).

## 1. Table A: feature x kind of work (sessions)

Kinds: **S** specs and plan; **K** skeleton and red tests (story session); **C** coding (fresh coder); **V** independent review / phase-8 review / border review; **P** pilot rehearsal or functional review (agent prep); **W** waits, integration, measurements, evidence, render runs.

**Allocation rule (A, my judgment).** Verified: each task's size and its files and rules. Judgment: a task that serves several features is split by the share of its rules (T-2 red tests: core 1.0, draft 0.5, check 0.25, save 0.25; T-3 skeleton: fixtures 1.0, core 0.5, draft 0.5; T-5: core 1.0, draft 0.75, check 0.5, save 0.75; T-19: draft 1.0, check 1.0; T-18 all draft). Lead tasks (T-6, T-11, T-16, T-22, T-27, ST-213 T-4, T-7) are half V (reviewer, phase 8) and half W (checks, render runs, evidence), except T-22 and the ST-213 reviews, counted 1 V and the rest W. Row totals are exact; the split inside a row is the estimate.

### ST-205 (46)

| Feature (from the plan's tasks) | Tasks | S | K | C | V | P | W | Row total |
|---|---|---|---|---|---|---|---|---|
| `Frame.tsx` restore fix, PR F (key, `restorePlan`, settle gate, focuser registry) | T-26, T-21 | 0 | 1 | 2 | 0 | 0 | 0 | 3 |
| CodeMirror amendment, exact pins, supply-chain check | T-1 | 0 | 0 | 0 | 0 | 0 | 1 | 1 |
| Pure model core: dialect, placement, facts, verdicts (Proof), Bench | T-2, T-3, T-4, T-5 shares | 0 | 1.5 | 3 | 0 | 0 | 0 | 4.5 |
| Draft lifecycle, persistence, locked domain, discard, leave ask, edit mode and toolbar | T-2, T-3, T-5, T-18, T-19 shares | 0 | 2 | 1.75 | 0 | 0 | 0 | 3.75 |
| Draft owner above the route switch (`LawStoreProvider` in `App.tsx`, snapshot slot; added 2026-12-21) | T-14b (red cases absorbed in T-2, T-12, T-17) | 0 | 0 | 2 | 0 | 0 | 0 | 2 |
| Check (pure reducer, check line, diagnostics panel) | T-2, T-5, T-19 shares | 0 | 0.25 | 1.5 | 0 | 0 | 0 | 1.75 |
| Save (pure outcomes, save region, receipt, stale list) and conflict view (mount, render) | T-2, T-5, T-10, T-20 | 0 | 0.25 | 4.75 | 0 | 0 | 0 | 5 |
| Demo and fixtures (F-LAW and F-ATLAS data, fixture port, `Simulate:` controls) | T-3 share | 0 | 1 | 0 | 0 | 0 | 0 | 1 |
| Editor (CodeMirror chunk: language, theme, lint glue, snapshot, Host, byte budget) | T-7, T-8, T-9 | 0 | 3 | 2 | 0 | 0 | 0 | 5 |
| Place, frame, layers 1 to 3 (Reading, Bench, Proof views) and the pilot's read-side review | T-13, T-14, T-16b | 0 | 1 | 2 | 0 | 1 | 0 | 4 |
| Layer 4 read-only editor, Show in source | T-15 | 0 | 0 | 2 | 0 | 0 | 0 | 2 |
| Navigation survival: Host hold, focuser, seen-at on leave, rail mark | T-21b | 0 | 0 | 2 | 0 | 0 | 0 | 2 |
| Render rules and guards (a11y targets, 390 px, colour, CSP, restore matrix are rules here) | T-12, T-17 | 0 | 4 | 0 | 0 | 0 | 0 | 4 |
| Lead checks, evidence, phase-8 review of F, 1, 2, 3, 4 | T-6, T-11, T-16, T-22, T-27 | 0 | 0 | 0 | 3.5 | 0 | 3.5 | 7 |
| **Total ST-205** | | **0** | **14** | **23** | **3.5** | **1** | **4.5** | **46** |

### ST-213 (15)

| Feature | Tasks | S | K | C | V | P | W | Row total |
|---|---|---|---|---|---|---|---|---|
| Wire check (`law.status` v2, `law.check`, port choice) incl. contract diff and URL measurement | T-1..T-4 | 0 | 2 | 2 | 1 | 0 | 2 | 7 |
| Wire save (`law.save` through the window, unknown-outcome adapter) | T-5..T-7 | 0 | 2 | 2 | 1 | 0 | 1 | 6 |
| S1 demonstration with the pilot, close-out | T-8 | 0 | 0 | 0 | 0 | 1 | 1 | 2 |
| **Total ST-213** | | **0** | **4** | **4** | **2** | **1** | **4** | **15** |

### Both stories (61, reserve +1 not allocated: 62)

| | S | K | C | V | P | W | Total |
|---|---|---|---|---|---|---|---|
| ST-205 | 0 | 14 | 23 | 3.5 | 1 | 4.5 | 46 |
| ST-213 | 0 | 4 | 4 | 2 | 1 | 4 | 15 |
| **Sum** | **0** | **18** | **27** | **5.5** | **2** | **8.5** | **61** |

Reconciliation (V): K = T-26 1 + T-2 2 + T-3 2 + T-7 2 + T-8 1 + T-12 2 + T-13 1 + T-17 2 + T-18 1 = 14; C = T-21 2 + T-4 2 + T-5 3 + T-9 2 + T-10 2 + T-14 2 + T-14b 2 + T-15 2 + T-19 2 + T-20 2 + T-21b 2 = 23; remaining 9 = T-1 1 + lead and review tasks T-6, T-11, T-16, T-16b, T-22, T-27 (1+1+2+1+2+1 = 8). Coding is 27 of 61 (44%); red tests and skeletons 18 (30%); review, pilot and integration 16 (26%). There is no a11y task, no "pins" feature in the UI sense (pins = the seven exact dependency pins, T-1), and no "locked domain" task: they are rules inside the rows above (locked domain is LW-25 inside the draft row, about 0.25).

## 2. Table B: reductions, net sessions saved, loss, risk

**Loss class (A, ordinal, not measured):** 0 only mechanics or calendar; 1 a control or gate removed, no outcome changed; 2 a rule or acceptance criterion narrowed; 3 a scenario outcome or a feature removed; 4 the story's purpose removed. **Ratio** = sessions saved / loss class (class 0 = free, listed first). **None is taken (pilot, 2026-12-21: full scope validated).** Savings are **net of what must still be done** and **overlap**: rows are not additive (R10 contains R9, R13 contains most of R9 and R12). "Stop 3" = a scope or contract change the pilot must take (`AGENTS.md`, `CONTRIBUTING.md`). All figures A unless marked.

| # | Reduction | Net saved | Loss class | Ratio | What the pilot loses | Touches | Risk | Reading |
|---|---|---|---|---|---|---|---|---|
| R1 | Merge ST-213 PR 1 and PR 2 into one PR | 1 (one T-4-style check pass; the two reviews stay) | 0 | free | PR 1 cannot land alone: it waits for S-A5 PR 2 (calendar) | none | low | no data to recommend: costs calendar, not function |
| R2 | ST-213 T-4: skip the fresh border reviewer on the read-only `law.check` path (lead checks stay) | 1 | 1 | 1.0 | independent read of the contract row on a path with no presence and no write | `execution.md` §"Independent reviews at the borders" lists "each C wiring task": dropping it is a rule exception (V) | medium: a wrong range or `end` reading would reach the pilot | no data to recommend |
| R3 | Merge PR 3 and PR 4 into one PR (pilot reviews the read side on the branch) | 1 (T-16 evidence pass shares T-22's) | 1 | 1.0 | PR 3 no longer shippable alone, the stop after PR 3 becomes a review of an unmerged branch | the T-16b stop semantics | low | no data to recommend |
| R4 | Carve PR F out as its own light-cycle story (`docs/decisions/light-cycle.md`: size S/M, Gen, no frozen contract, no presence) | 1 (red tests and review in one session) | 1 | 1.0 | a separate story sheet; ST-205 itself is **not** eligible: it carries `law.save` through the presence window (V) and ST-213 touches the contract | story structure | low | no data to recommend |
| R5 | Merge PR F into PR 4 | 0.5 to 1 (T-27's checks fold into T-22) | 1 | ~0.75 | ST-204 (KN-79, KN-80) waits for PR 4 instead of PR F: a cross-story delay of several days (V: plan, hand-off 1) | none | medium (blocks ST-204) | no data to recommend |
| R6 | **REFUSED by the pilot, 2026-12-21** (phase 8 is mandatory; `AGENTS.md` prevails over the 2026-12-08 memory note). Was: drop the phase-8 independent review on PR F, 1, 2, 3 (keep PR 4's read of the pilot-write surface) | 2.5 (0.5+0.5+1+0.5) | 2 | 1.25 | the independent read on four PRs; a defect meets the pilot instead | `AGENTS.md` "phase 8 is still a real review"; memory `feedback_revue_phase8_reelle` (see 0.4) | medium | no data to recommend |
| R7 | Stale-honesty extras: drop `Simulate:` controls for head moved and old result, LW-27 `sinceLeft` banner, rules LW-76 and LW-77 | 1.5 (fixtures 0.5, T-21b seen-at 0.5, rules 0.5) | 2 | 0.75 | checks (c) and (d): a verdict computed on another head or text is no longer shown as stale | LW-26, LW-27, LW-76, LW-77; "nothing reads safer than it is" | medium-high | no data to recommend |
| R8 | Drop the 390 px runs of the render rules | 0.5 | 2 | 0.25 | mobile coverage of the toolbar, 44 px targets, restore at 390 | LW-72, LW-75 matrix, RC-L11 | medium | no data to recommend |
| R9 | Drop the pilot's read-side review (T-16b) | 1 | 2 | 0.5 | the only look before the pilot-write surface; L-8, L-11, L-22 not revisited | execution stop list; the plan's own stop | high | no data to recommend |
| R10 | Conflict view as two read-only panes instead of `MergeView` (drops `@codemirror/merge`) | 1 (T-10 simpler) and about 8.6 kB less bundle | 2 | 0.5 | side-by-side highlighted diff of theirs and mine | LW-73 wording; the validated amendment's pin list (stop 2 or 3: the pilot granted the 7 pins) | medium | no data to recommend; the archi lists it as the budget's cheapest cut |
| R11 | Drop the Bench view (layer 2; keep the Bench model only if Reading needs it) | 1.5 (bench.ts 0.5 C, red tests 0.25, view 0.5, rules 0.25) | 3 | 0.5 | the Behaviour layer: four layers become three | LW-50..53, LW-71, L-11 (stop 3) | medium | no data to recommend |
| R12 | Drop the Proof (Grounds) layer view, keep verdict binding for Reading's hallmarks | 1 | 3 | 0.33 | the four-guarantee and compile-line view; hallmarks on Reading stay (V: Reading shows hallmarks) | LW-71, RC-V3 | high: weakens "nothing reads safer than it is" | no data to recommend |
| R13 | ST-213: drop the S1 demonstration with the pilot (T-8) | 2 | 3 | 0.67 | proof on real engines of S1 steps 3 and 7, V2, V3, V13, V14 | LW-94, AC-11 | high | no data to recommend |
| R14 | Conflict view removed (text-only conflict sentence, no three-way view) | 4 (T-10 2, T-20 about 1, rules and red tests about 0.5; ST-213 about 0.5) | 3 | 1.33 | the three-way view and "Use their version as the base" | RC-L6, S1-V2, LW-73, LW-36 (stop 3) | high | no data to recommend |
| R15 | ST-213: defer Save wiring (keep check wiring; Save stays on the fixture port, RC-L12's cut line: "saving arrives with A's S-A5 PR 2") | 7 (T-5..T-7 6 and T-8 down to 1) | 3 | 2.33 | the real `law.save`: no commit from the UI; S1 step 7 and V2, V3, V13, V14 unproven | RC-L12 (V: the breakdown's own cut line), AC-11 (stop 3) | high, but the pilot-write surface is never exposed | no data to recommend |
| R16 | Defer the whole edit side: no PR 2, no PR 4, no ST-213 (read-only `<pre>` source in layer 4, no draft) | about 25 in ST-205 (PR 2 8, PR 4 11, T-1 1, pure draft, check, save about 3.5, T-15 1, T-12 editor rules 1) and about 12 in ST-213 (check wiring reduced to status v2 reading, about 3, stays) | 4 | 9.25 | editing, check, save, drafts: the story's purpose (AC-3 and the pilot-write surface) | scope of the whole story (stop 3) | the work in progress to protect disappears (see 3) | no data to recommend |

Not worth listing as savings (A): locked-domain warning about 0.25 inside the draft row; a11y has no task; the byte budget is a validated amendment condition (135 000 bytes), not a free cut; dropping the rework reserve (1) is accepting risk, not a saving.

## 3. Keeping Laws <-> Knowledge navigation without losing work in progress

### What happens on a route change today (main, before this story) (V, `Frame.tsx` and archi section 1)

- Laws is rendered as a page (`App.tsx` renders `<Laws />`), so a route change **unmounts** it. Today it holds nothing editable (the law text is a `<pre>`), so nothing is lost.
- `Frame.tsx` stores `{scroll, focus: index}` in `history.state` **on a click inside the frame** (the `save` handler, `replaceState`), and restores them once in a layout effect keyed on `[id, layer]`. The layer per frame id lives in a module variable (`rememberLayer`). `sel`, `l`, `at` carry the object, layer and line range in the hash.
- Limits that matter for the pilot: focus is saved by **index** (a control moved by late content gets the wrong focus); a click **inside the shadow root** of an editor retargets to the host, so editor focus is never saved; late content (the lazy chunk) arrives after the single restore and a taller body clamps `scrollTop`; scroll is saved at the **last click**, so a scroll followed by the browser's Back button with no click in between restores the older value. A hash router cannot veto a place change (V: DA O-21, `route.ts` `go`).
- Selection, undo history, an unsaved draft: no existing mechanism.

### What the plan puts in place (V in specs and archi; code does not exist yet)

| Need | Mechanism | Task | Rule |
|---|---|---|---|
| Same control gets focus back, not the one now at the old index | `data-focus-key`, pure `restorePlan(saved, present)`: key present gives that key; key absent gives the heading, never another control | T-26 (red), T-21 | LW-75 `[U]` |
| Restore after late content | settle gate: `hold()` and `release()`; restore applied again once when the held count hits zero, unless the pilot touched anything (`pointerdown`, `keydown`, `wheel`, `touchstart`); released on chunk success **or failure** | T-21 (frame), T-9 and T-21b (Host holds) | LW-75, LW-69 |
| Focus inside a shadow-root editor | focuser registry: `registerFocuser('law-editor', () => view.focus())`; the frame never calls `focus()` on the host | T-21, T-21b | LW-68, LW-75 (I-21) |
| Selection, scroll, undo history survive a layer switch or a round trip | `Host` snapshots `{selection, scrollTop, history}` **before** `destroy`, hands it to the screen (`onSnapshot`); stored in `lawStore` (memory only); restored on mount through `restoreState` | T-7, T-9 | LW-68 (Am-3) |
| Text and base of the draft survive | draft = text + base + worktree in `lawStore`; `saveDrafts` writes `sessionStorage` entry per unsaved draft on change (`anvil.lawDraft.<key>`, cap 2 097 152 chars, oversize says so); `loadDrafts` on return | T-5, T-19 | LW-20, LW-24 |
| Leaving does not destroy it | inside Laws an inline ask (`Keep as draft` default, `Discard` with confirmation, `Stay`); a layer switch never asks; a **place change** (Laws to Knowledge) keeps the draft silently, marks Laws on the rail (`[data-unsaved-mark]`), and `beforeunload` guards reload and close while any draft is unsaved | T-19, T-21b | LW-23, LW-78 |
| Pilot told what moved while away | `seenAt` on leave, `sinceLeft` on return: `Changed since you left` banner; verdicts shown stale, never struck | T-21b (T-5 pure) | LW-27, LW-76 |
| Proven end to end | four-run round trip at 1440 and 390: warm and cold chunk, with and without list reorder; text, `data-layer`, frame and editor `scrollTop`, focus, selection checked within `RESTORE_DEADLINE_MS` before any input | T-17 (red), T-22 | LW-75, LW-78 |

**Route state.** The plan adds `laws: 'law'` as one entry of the `FIXTURES` map (`route.ts`, ST-210 PR 1) and a `sel` that may be a rule id; the return trip from Knowledge uses `history.back` (the render rule) and ST-204's KN-79 or ST-210's `returnPlan` on the other side.

### Cost

By task share (A): PR F 3 plus its 0.5 of lead check; snapshot (T-7, T-8, T-9 shares) about 1.5; draft store, persistence, leave ask, `beforeunload` (T-2, T-5, T-19 shares) about 1.25; T-21b 2; render rules LW-75, LW-76, LW-78 (T-17 share) about 1.5; evidence runs (T-22 share) about 1. plus T-14b (the draft owner, 2): **about 13 of the 46 ST-205 sessions (28%)**, none in ST-213. Verified: tasks and rules. Assumption: the shares.

### Does it survive each reduction

| Reduction | Survives? |
|---|---|
| R1, R2, R3, R4, R5 (merges, process) | Yes (R5 delays ST-204's use of PR F, not the navigation itself) |
| R6 (fewer reviews) | Refused; the review stays |
| R7 (stale extras) | The draft survives; only the "changed since you left" banner and its rules go |
| R8 (no 390 px runs) | Works, but untested at 390 |
| R9 (no T-16b) | Yes |
| R10, R14 (conflict view) | Yes: unrelated to leaving |
| R11, R12 (layers) | Yes; a dropped layer cannot hold state |
| R13, R15 (ST-213) | Yes: ST-213 is not on the navigation path |
| R16 (no edit side) | Nothing to lose (no draft); only PR F's scroll and focus restore remain, for ST-204 |

### Open gaps (gaps 1 to 3 resolved by the pilot, 2026-12-21; the rest are as written)

1. **RESOLVED: the owner is `LawStoreProvider`, mounted in `App.tsx` above the route switch (T-14b, LW-98).** Was: who owns the in-memory draft across a route change. `lawStore.ts` is "an in-memory map over an injected `Storage`" (V, archi). The archi mentions a `LawStoreProvider` "inside `Shell`, one line in `App.tsx`, PR 3" **only as a conditional** (section 9 row), and no task lists `App.tsx`. If the map lives in a component that unmounts with the Laws page, the draft survives only through `sessionStorage` (text, base, worktree), not the snapshot. A module-level singleton or a Shell-level provider is needed and must be named in T-14 or T-19.
2. **RESOLVED as an accepted limit (LW-99): a reload loses selection, scroll, undo history, focus and layer, and keeps text, base and worktree.** Cost of carrying more, in LW-99. Was: reload. `sessionStorage` keeps text, base and worktree (LW-24), so a reload restores the draft with `Restored an unsaved draft`; the snapshot (selection, scroll, undo history) is memory only and is **lost on reload**, as are the pilot's focus and layer scroll. Oversize drafts (above 2 097 152 serialised chars) are not persisted at all (the page says so). Tab close loses `sessionStorage`. A stale persisted draft whose base hash differs is shown `behind`, never rebased (LW-26).
3. **RESOLVED: the snapshot, undo history included, is kept by the owner above the route switch and restored on remount (LW-98, LW-99, LW-75 extended).** Was: undo history after a place change is lost if the snapshot owner unmounts (gap 1), unlike across a layer switch where `Host` hands it to the screen.
4. **Knowledge to Laws return** depends on the other story: ST-204's KN-79 or ST-210's `returnPlan` (not read here). ST-205 proves the round trip only through the fixture link `Explained in` and `history.back`.
5. **Scroll saved at the last click** (V, today's `Frame.tsx`): a pilot who scrolls then uses the browser Back with no click restores the older scroll. Not addressed by PR F as written (it keeps the existing save handler); worth a rule if the pilot scrolls long documents.
6. **Place change is not blockable** (V): the rail mark and `beforeunload` are the only warnings; two copies of one law in two tabs are not reconciled (key includes the copy, `sessionStorage` is per tab).
7. **The `store.runInWindow` null convention** (a closed window, a busy wrapper and a lost response are all `null`) means that during `saving` a place change cannot say whether the save landed; the draft stays `outcome-unknown` and is re-read on return (LW-35, ST-214). Not a navigation bug, but it decides what the pilot sees after returning mid-save.
