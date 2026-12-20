# ST-211 — Devil's advocate (phase 5): C.5 Work

Read after phase 4: `01_story.md`, `02_specs.md` (WK-01..WK-98), `03_archi.md`, `04_plan.md`, `zones.toml`, checked against `crates/web/ui/src` (`App.tsx`, `shell.tsx`, `route.ts`, `store.tsx`, `Roadmap.tsx`, `Story.tsx`, `Sessions.tsx`, `Orchestrator.tsx`, `model.ts`, `progress.ts`, `terminal.ts`, `api.ts`, `greyed.ts`, `screens/Frame.tsx`, `frame.ts`, `marks.tsx`, `motion.ts`), `render/rules.mjs`, the engine wiring (`crates/cli/src/wiring/agents_chantier.rs`, `agents_session.rs`), the sources (`03-requirements.md` RC-W7 and RC-F, `04-information-architecture.md`, `08-contracts.md`, `cycle/03-requirements.md` §5 to §7, `cycle/04-architecture.md` §6, S4), and the sibling plan ST-210.

**Independence caveat (arbitration A-12).** This pass was run by the planning session, not by a fresh agent. `execution.md` requires an Opus/medium pass only on a Full zone or the merge gate; this story has none. The findings below were nevertheless looked for against the code, not the documents.

Severity: **major** = a green result would mean less than it claims, or a pilot-visible lie, or a contract problem; **minor** = a cost or a wording.

## Findings

| Id | Sev | Finding | Evidence |
|---|---|---|---|
| D-1 | major | `Roadmap()` and `StoryPage` return `Loading` while `catalogue` is null: with the engine down both pages say "Loading" for ever (the same silent lie as the Agents tab), and the fixture could never render in the runner (engine down), so every Roadmap and frame rule would have timed out or passed on a spinner. | `Roadmap.tsx` `if (!catalogue) return <Loading />`; `Story.tsx` `StoryPage`; the runner serves `dist` with no `/api` (ST-203 review M-3). |
| D-2 | major | WK-81 (44 px on Terminal and verbs) is vacuous if no Terminal button is drawn: `attachCommand` needs `tool === 'claude'`, a `copy` and an id of `[a-z0-9-]`; a fixture session without them draws none, and the rule passes on zero elements. | `terminal.ts` `attachCommand`; AGENTS.md "tests must be able to fail". |
| D-3 | major | The frame has no way back to the list on desktop: `Back to list` is `md:hidden`; at 1440 the exits are the Work tabs, whose hrefs carry the project but not `fx`. Untested, and the fixture is left by the first click. | `Frame.tsx` (`md:hidden`); `shell.tsx` `WorkTabs` `href({page, project})`. |
| D-4 | minor | The fixture snapshot lives in a module-level signal; it survives hash changes and is reset by a reload only. Intended (the three views must agree), but undocumented. | archi §5. |
| D-5 | major | The first design drew the served verbs twice: in the frame header (`actions`) and in a Gist `verbs` section, and the header is capped (`HEADER_MAX_PX` 160, R-64) while the verbs are 44 px high at 390: four buttons plus the Talk button plus a two-line `t-hero` title can break the budget. | `rules.mjs` `HEADER_MAX_PX`; `Frame.tsx` header. |
| D-6 | minor | The `Silent` word survives in `Project.tsx` (More › Projects) through `SHOWN.silent` and `silentLine`: the same session reads "Silent" there and an age here. | `Project.tsx` imports `SessionRow`; `model.ts` `SHOWN`. |
| D-7 | major | WK-14 case 7 first read "`fenced` served wins in both directions": a served `fenced: false` on a lower-attempt running session would make it a holder, against RA-S4 (fenced iff the attempt is not current). | `cycle/03-requirements.md` RA-S4. |
| D-8 | minor | `authority` is the one place C compares two numbers to say what A has not said in one field. Honest as written, but it is a derivation and the pilot should own it. | RC-W7 "C presents; it never decides". |
| D-9 | major | The join key is the lowercased name, but work-item names are scoped per project (`list` rows carry `project`; `scope::rows(... Scope::of(&who))`): two projects can each have `AT-10`, and a bare-name join attaches a session to the wrong one, in a screen whose job is to say which session has authority. | `agents_chantier.rs` `list_chantiers` (`project` in each row). |
| D-10 | major | Before S-A3 no item has `blocking`, so `orderItems` puts every item in group 3 and sorts by id: a plan waiting for the pilot (the engine already says so: `stateOf(s) === 'waiting'`) sits among idle items. | `progress.ts` `stateOf`; WK-32 as first written. |
| D-11 | major | An orchestrator session (`orchestrates` set, no chantier) or the pilot's agent has no work item by design; the first draft filed it under "Not attached to a work item" with the reason `no work item`, which reads as an anomaly. | `orchestrator.ts` `groupSessions`; `model.ts` `Session.orchestrates`. |
| D-12 | minor | `last_transition.at`, `since` and the `history[].at` of `show` (epoch seconds today) may arrive in two formats; comparing a string with a number sorts wrongly. | `agents_chantier.rs` history `Value::Int(e.at)`; F-04. |
| D-13 | major | The first WK-55 would pass on a blank plan card: `canReview(s)` needs `source === 'store'`, `waiting === 'plan'`, a non-empty `decision` and no `end`; a fixture story without them draws no button. | `progress.ts` `canReview`. |
| D-14 | major | After S-A3 the same gesture would have two controls: the plan card's `Approve: next step` (a `decide` call) and the served `validate`; likewise `resume`. Two buttons for one authorization, and the card is not "served". | `Story.tsx` `PlanReview`; `04-architecture.md` §6 (`validate`, `resume`). |
| D-15 | major | The wiring tasks assume the descriptor shape of `other_actions` (engine action name and input per verb). Nothing in A's framing fixes it: `04-architecture.md` §6 lists words ("declare ended", "stop session") and RA-C1 only types `actions`. A guess here is a contract change by accident. | RA-C1; F-03; ST-210 N-69 assumes the same shape. |
| D-16 | major | S4 step 4 says the pilot resumes **with a note citing the rejected decision** (RA-T8). C.5 offers `resume` with a note only (A-8); the scenario's expected outcome is touched. | S4 nominal flow step 4; `08-contracts.md` A-X5. |
| D-17 | major | The ordering rule duplicates C.2's owner grammar: if `isPilotOwned` and ST-210's `bandOf` drift (an owner string, `ALWAYS_YOURS`), the Work page and Needs you disagree on who owes what. | ST-210 N-03..N-05. |
| D-18 | major | The plan makes C.5 start after ST-210 PR 2, which the execution graph does not say (C.5: start after plan; C.1). If ST-210 slips, PR 1 stalls although it needs only three small helpers. | `execution.md` §1 row C.2, C.5, C.6; `01_story.md` Dependencies. |
| D-19 | minor | WK-62 counts `post(` literals in a source file: AGENTS.md rejects asserting on source text; the repo already keeps such guards for CSS and write paths. Acceptable only if each guard is shown to fail on a negative fixture (R-66 style). | `guards.test.ts` pattern; ST-210 N-71. |
| D-20 | minor | A time after `now` (clock skew, a view served a second ahead) rendered `just now`, which says "fresh" about a value from the future. | `ageWords(secs)` returns nothing under 120 s, `age` then says `just now`. |
| D-21 | minor | `Frame.tsx` `FOCUSABLE` memory is index-based; a live list that re-renders under it (sessions arriving) can restore the focus on the wrong control. An existing C.1b risk that live data makes likelier. | `Frame.tsx` `save` and the layout effect. |
| D-22 | major | The 44 px target of the frame's **layer links** (36 px, `min-h-9`) is a Work-page problem the carried minor does not name: a pilot on a phone taps the layer bar of a work item. Changing it touches R-64's budget and C.3's frames. | `Frame.tsx` `min-h-9`. |
| D-23 | minor | A refused verb (`rev_stale`) re-reads through `store.reload()`, which also reloads cards, PR snapshots and the catalogue; heavier than one `show`. | `store.tsx` `reload`. |
| D-24 | major | T-10 moves pilot-write code (plan approve, request changes, phase verdicts, "Allow one more round") between components with no unit test of it; a lost `disabled` or a lost `setSelection` effect is silent. | `Story.tsx` `PlanReview`, `PhaseReview`. |
| D-25 | minor | WK-97 and T-6 measure engine calls: `useWork` is the one reader on Work pages, but `Milestones` (inside `Roadmap`) still calls `useStories`, which reads `agents.progress.list` and `agents.chantier.list` again: two reads of each on `#/roadmap`. | `Milestones.tsx` line 60. |
| D-26 | minor | The fixture is kept (A-7) while the epic exit says "no fixture left on a study-critical path": true as long as `fx=work` is the only door and the study never uses it; the PR body must say so, and the labelled status line stays. | `README.md` Integrated MVP criterion. |

## Disposition

Every finding is accepted unless said otherwise. Amendments live in `02_specs.md` ("Amendments", `Am-n`) and apply before the tests; they win over the text below them.

| Id | Disposition |
|---|---|
| D-1 | Accepted. **Am-1** and the new rule **WK-57**; `Roadmap`, `WorkItem`, `SessionsScreen` gate on `catalogue \|\| fixture`; T-7 and T-10 carry it. |
| D-2 | Accepted. **Am-5**: fixture sessions carry `tool: 'claude'`, a `copy` and a valid id; WK-81 asserts the controls exist first. |
| D-3 | Accepted. **Am-8**: WK-54 desktop leg (the `Roadmap` tab is current and leaves the item). The tabs keep not writing `fx` (A-7). |
| D-4 | Accepted as documented in archi §5; nothing to change. |
| D-5 | Accepted as a **measured risk with a fallback decided now** (Am-8): WK-50 asserts the header budget at 390; if it breaks at T-12 the verbs move to layer 1's `verbs` section and the header keeps Talk only, without loosening `HEADER_MAX_PX`. Verbs are drawn once, never in both places. |
| D-6 | Accepted as a note (F-ARCH-3): More › Projects keeps today's words; it is listed for the polish pass, not changed. |
| D-7 | Accepted. **Am-2**: a holder needs `fenced !== true`, the current attempt and a live lifecycle; `fenced: false` never adds one. |
| D-8 | Carried to the pilot as **A-6** (accept the derivation, ask A for a `fenced` field; one line to drop the comparison). |
| D-9 | Accepted. **Am-3**: the key carries the project; an ambiguous bare name goes to `unattached` with its reason, never to a guess. |
| D-10 | Accepted. **Am-7**: a no-view item whose story is `waiting` by the engine's own word sits in group 1 with `Waiting for your decision`. |
| D-11 | Accepted. **Am-4**: an `Orchestrators` group first; `unattached` keeps only sessions with neither work item nor `orchestrates`. |
| D-12 | Accepted. **Am-7**: instants compare by value across ISO and epoch seconds; unparseable last. |
| D-13 | Accepted. **Am-5**: `AT-13`'s story has `source 'store'`, `waiting 'plan'`, `decision 'dec-13'`. |
| D-14 | Accepted. **Am-9** and **WK-58**; carried to the pilot as **A-11** (the card keeps its note field and its call; the served verb enables it, it is not drawn twice). |
| D-15 | Accepted as the top risk R1 and open question **Q-2**; the assumption F-03 is shared with ST-210 N-69; T-15's first step reads the merged shape and a difference is stop 3. Carried as **A-10** (ask A to serve `name` and `input` per verb). |
| D-16 | Carried to the pilot as **A-8**; the cite step of S4 step 4 is rehearsed with C.3 at R-stage and the demonstration (T-17) says so. |
| D-17 | Accepted. T-1 adds one test importing `isPilotOwned` and ST-210's `bandOf` and comparing them on six owners (risk R6). |
| D-18 | Carried to the pilot as **A-9**: serialise after ST-210 PR 2 (same lead, one story at a time anyway). Fallback if ST-210 slips: the lead starts T-1 to T-3 (red tests, skeleton, fixture), which need the helper names only, and T-4 waits. |
| D-19 | Accepted. WK-62 states that each guard is shown to fail on a negative fixture; T-7 writes them. |
| D-20 | Accepted. **Am-6**. |
| D-21 | Noted in the risks; not fixed here (C.1b's component; the rule WK-50 asserts one Back step only). Reported to the C.1 owner as a follow-up in T-12's hand-off. |
| D-22 | Carried to the pilot as **A-13** (who owns the layer links' 44 px; recommendation: a follow-up PR on `Frame.tsx` with R-64's budget re-measured, not this story). |
| D-23 | Accepted as is: `rev_stale` triggers the store's re-read; the cost is measured in T-16's call count (WK-97). Not optimised (YAGNI). |
| D-24 | Accepted. T-10's brief: moved, not changed; `git diff -M --stat` read; WK-55 renders the moved plan card with its buttons disabled; the review reads the moved blocks character by character (R2). |
| D-25 | Accepted. WK-97 and T-6 count the reads on `#/roadmap` with `Milestones` included; if the duplicate is real, `Milestones` takes its stories from `useWork` in PR 2 (one line) rather than reading again. |
| D-26 | Accepted. The PR 4 body says `fx=work` is a test door, not a study path; **A-7**. |

## Pilot arbitrations needed (with recommendations)

Asked in one batch with the wave 2 plan batch. None is a mandatory stop on its own except where marked; **A-1, A-2, A-5 and A-8 change a framed scope, a word or a scenario's expected outcome (stop 3 if the pilot declines the recommendation after work started)**.

1. **A-1 Pull request state and checks leave C.5 for C.3.** The breakdown gives C.5 RC-PR1 to PR4 (one PR state, checks with their head, queue position, review state) and a "Pull requests" projection. The pilot fixed the Work tabs as Review, Agents, Roadmap, so those PR rows live in the Review tab, which C.3 rewrites (`review.ts`, `prs.ts`, `Review.tsx`). **Recommend: yes, amend the C.5 row** (RC-PR1..PR4 to C.3); C.5's work item shows the PR locator as text and one link to `#/review`. Exit text becomes: "from Work the pilot tells which session holds authority and why the item is blocked, and follows the link to the PR; why the PR cannot merge, and a PR opened outside Anvil, are C.3's exit". Alternative: C.5 builds a PR section in the work item from `prs.list` (duplicates C.3's mapping).
2. **A-2 No Asks, Pull request, Terminal and Thread tabs in the work item.** The IA's work-item frame has those four tabs; the pilot's navigation has three Work tabs and the frame has four **layers**. **Recommend: accept.** Terminal stays a verb on a live session's row (the existing attach, presence-gated) and the dock under More; the thread is the frame's Talk button (the anchored agent panel of C.1b); asks are Needs you's. RC-C1 (a thread per session, blocked ones first) and RC-T1 ("one key from every screen") are then partly covered and the rest deferred to after the study; say so now if either must be built.
3. **A-3 The four layers of a work item.** Gist: blocking, authority, verbs, PR, plan card; Behaviour: eight steps and tasks; Grounds: sessions and attempts, warnings, rules; Source: history and phase documents. **Recommend: accept** (C's choice; no engine fact moves between layers).
4. **A-4 The work item's URL.** `#/roadmap/<project>?sel=<id>&l=<n>`, `g` kept as an alias for every old link, Back to list clears both. **Recommend: yes.** One line of `Frame.tsx` (`toList` through `listRoute`) is C.1b's file.
5. **A-5 The word "Silent" leaves the Agents tab.** It is a server threshold (`shown: 'silent'`, ST-70) and A has none (INV-A5, RC-W7: silence is an age, never a state). The row shows `last sign 40 min ago` and stays `Running`; silent sessions are in the `Working` filter. The `Silent` filter tab disappears and one test literal changes. More › Projects keeps the old word until the polish pass. **Recommend: yes.**
6. **A-6 Authority is derived from two served numbers.** "Holds authority" = current attempt, live lifecycle, not fenced (RA-S4, RA-S1); `fenced` is used when A serves it; no attempt means "not reported yet". **Recommend: accept**, and ask A (S-A3's plan) to serve `fenced` per session so the comparison disappears.
7. **A-7 `fx=work` is a permanent labelled test door.** The render rules run with the engine down and need data; the key is honoured only on `agents` and `roadmap`, never written by a place link or a tab, the status line says `Fixture data`. Alternative: delete it in PR 4 and keep only golden samples (the render rules would lose their basis). **Recommend: keep.**
8. **A-8 `resume` from Work carries a note, not citations.** S4 step 4 resumes "with a note citing the rejected decision" (RA-T8): choosing which decision to cite needs B's `outstanding_rejections` and the review frame (C.3 T-5, B.3, S-A6). C.5 never builds a chooser. **Recommend: accept**; the cite step is rehearsed jointly with C.3 at R-stage; S4 acceptance 1 (name the session with authority) does not need it. Ask A whether `cites` is optional on `resume` when a rejection is outstanding (Q-2).
9. **A-9 Serialise after ST-210 PR 2, and PR 4 after ST-210 PR 3.** C.5 reuses ST-210's `clean`, `parseOwner`, `ALWAYS_YOURS`, the `fx` key, and `pilotWrites.sendVerb`. The graph says C.5 starts after "plan; C.1"; the stream lead runs one story at a time anyway. **Recommend: yes** (orchestrator to note it in the graph). Alternative: copy about 40 lines now and unify later (rejected: two copies of the owner grammar is the drift D-17 describes).
10. **A-10 Stop, Clean up and Start stay direct calls; served verbs go through one sender.** Until S-A3, the three existing writes are `post(...)` as today (not served by A, not changed). From PR 4 a served `stop_session` replaces **Stop** on a session of a work item; a session with no work item keeps today's call. Two paths exist for one verb during the transition. Also ask A to serve, per verb, the engine action name and input (D-15, Q-2). **Recommend: accept.**
11. **A-11 The plan card and the phase verdicts are moved unchanged, and not drawn twice.** The card keeps its note field, its relay text and its call; from PR 4 a served `validate`/`resume` enables the matching button and is not drawn in the verb bar; a button whose verb is not served is disabled with `not offered for this state` (Am-9). Redesigning those controls is not in C.5. **Recommend: accept.**
12. **A-12 This devil's-advocate pass is the planning session's own, and the demonstration needs you.** No Full zone, so no fresh pass is mandated; **recommend accept**, unless you want one fresh Sonnet or Opus-medium pass on the plan before the batch (about one session). T-17 needs the real launcher, a scratch repository and about 30 minutes of your time after S-A2 and S-A3 have merged; **recommend**: at the end of wave 3, with the orchestrator, before R3.
13. **A-13 The layer links of the frame are 36 px.** The carried minor names the Work tabs only; the frame's layer bar (`min-h-9`) is the next thing a thumb taps on a work item. Changing it touches R-64's header budget and every frame (C.3, C.6). **Recommend: a follow-up PR on `Frame.tsx`**, owned by the C.1 integrator, re-measuring `HEADER_MAX_PX`; not in this story.

## Risks (carried from the plan)

1. **Wave 3 contract drift** (F-01..F-06, the `other_actions` names, the shape of `detail`, whether `list` carries `review` and `attempt`): stop 3 at each wiring task's first step.
2. **Moved pilot-write code** with no unit test (T-10): the `-M` diff read, WK-55, the border review.
3. **`App.tsx`, `route.ts`, `shell.tsx` and `rules.mjs` are shared with C.2 and C.3**: archi §11 lists the lines; ST-210 PR 2 lands first.
4. **Render rules run with the engine down**: real data is exercised only by `[U]` on literals, `[X]` on golden samples and the demonstration.
5. **The demonstration depends on A's launcher and on the pilot** (T-17): if either is missing the story closes PR 1 to PR 4 and reports T-17 as not run.
6. **The Work order and Needs you's bands could drift** (D-17): one test compares them.

## Open questions

- **Q-1** Does `agents.session.list` serve `fenced` per session, and `attempt`, `lifecycle`, `observation`, `last_sign_secs`? (T-13 first step; ask A in S-A2's review.)
- **Q-2** What does an entry of `other_actions` carry (engine action name, input, `expects`, `takes_note`, `disabled` reason)? Is `cites` optional on `resume` when a rejection is outstanding? (T-15 first step.)
- **Q-3** Does `agents.chantier.list` carry `review` (the PR locator), `attempt`, `blocking`, or only `show`? (WK-97; same question as ST-210 Q-1.)
- **Q-4** Is an entry of `detail` a string or `{condition}`; does it carry a count (for "1 rejected decision")? (T-15.)
- **Q-5** After S-A2, do `shown` and `silent_secs` stay on `agents.session.list`? (WK-91.)
- **Q-6** Is a refused late answer (`session_fenced`) listed in `show.history`? If not, S4 step 5 reads "not shown". (WK-73.)
- **Q-7** Is the S4 demonstration run on a scratch repository by the pilot, and when? (A-12, T-17.)

## UX review fold-in (2026-12-20)

The pilot's independent UX and extensibility review asks for no contract change, no new story, no new field and no priority change. For this story one check applies (check 5 of the fold-in): **delivering Agents and Roadmap in Work does not validate the PR review journey.** Disposition:

- Accepted, kept separate. `01_story.md` states it (AC-13 and the section "What this story does not validate"); `02_specs.md` adds **WK-99 [R]** (Work shows no merge verdict, check row or decision verdict; one `#/review` link and the locator only; no link when there is no PR); `04_plan.md` carries it in T-7 and T-10, and T-12 and T-17 say in the PR body that the review journey is not claimed.
- Checked: the exit criteria (AC-12, WK-98, T-17) claim S4 acceptance 1 only. WK-98's earlier sentence on the cite step (S4 step 4) is kept as a C.3 rehearsal and is now stated as outside this story's exit. No other exit or rehearsal text mentions S2, S3 or the review journey (S2 and S3 appear only as "through the link to Review (C.3)").
- No conflict with ST-210, ST-204 or ST-205: none edits Work screens' PR content; ST-205's `Frame.tsx` focus-key fix touches the frame ST-211 reuses (disjoint lines from ST-211's `toList` edit, as ST-205's archi section 9 already says).
