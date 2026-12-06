# ST-45 prototype v5: adversarial review

Reviewed: story + 4 feedback files (branch `st-45/story`), prototype code (`.claude/worktrees/agent-aa10b65a20dee3455/prototype/ui/src`), 23 headless screenshots (this folder), `crates/cli/src/serve` and the action catalogue. Read-only.

## Verdict: READY WITH FIXES

As a wireframe (annotated screenshots, desktop only, per Q-ST45-6) it is strong: the architecture (overview > project > needs you / progress / today / PRs / knowledge), the gesture drawer, the story screen with plan review, and the zone model all follow Quentin's four rounds of feedback. It cannot be frozen as is, because (1) a few stubs show behaviour that would be unsafe or false in the real product and must be annotated or corrected in the wireframe, (2) several states the story demands are missing (unknown outcome, stale gesture, empty/error/loading), (3) accessibility fails basics (mouse-only rows, low contrast in 2 themes), (4) the deliverable the story names (jargon list AC-9.3, notifications list AC-8.1, annotated screenshots per journey) does not exist yet.

Counts: blocking 5, important 11, minor 12.

## Blocking findings

B1. **Presence chip is a toggle with no Touch ID.** `App.tsx:142` `setPresence(s.presence ? 0 : 15)`: clicking "Touch ID window closed" opens the window. In the real product this is exactly the local-agent bypass the story forbids (AC-2.3, AC-7.2). Wireframe must show the chip as read-only status plus "Close the window" only; opening happens only through a Touch ID prompt triggered by an action.
B2. **The two merge gestures are not distinguishable and the "hand to an agent" flow is circular (AC-7.4).** A session already deposited "Merge PR #212" (a gesture, route b). The drawer then offers "Merge it myself" (which runs `act(...,'authorize')`, i.e. the executor path, not the pilot-only route) and "Hand the merge to an agent", which creates a second request "An agent merges PR #212" needing another Authorize. The row says "Authorize" for the same thing. Needed: on an agent-held merge, one primary "Authorize the merge (the agent runs it)"; on a PR the pilot holds (PRs screen), "Merge into main" (pilot-only, presence window) and "Hand to an agent" which deposits the order. "Merge it myself" must not appear on a gesture that an agent already owns.
B3. **Stale gesture still offers Authorize (AC-1.3).** `stale` only adds an 11px amber "source changed" next to the title; the row keeps a primary Authorize and the drawer keeps all actions. A stale entry must be visibly not to-do (struck/greyed, "PR already merged", only "Dismiss"), and Authorize disabled. Backend already carries `stale` (reconciled pile, ST-34).
B4. **Execution outcome incomplete (AC-2.4).** `RunState` has running/success/failed/refused/deferred/answered but no **unknown** (ST-37: outcome can be success, failure or unknown, e.g. connection lost mid-run). The failure message is invented ("Failed at step 2 of 3 ... old version still serves") and the fake 3.5 s timer shows an outcome that the real executor reports through polling. Add an "unknown: check before retrying" state and make "Try again" absent in that state (a retry on unknown can double-deploy).
B5. **Accessibility basics fail (see section 4).** Gesture rows and PR rows are `div/tr onClick` with no role, no tabindex, no key handler: the core flow (open, decide) is unreachable by keyboard. "Details" is `opacity-0` until hover and stays invisible when focused.

## Important findings

I1. **Project home puts the gestures below the fold.** At 1440x960 `Needs you now` starts at y~640; above it: orchestrator card + chat, four KPI tiles, session strip. Quentin accepted "orchestrator chat first" (v3) but the story core is "current gestures within 2 s" (US-1/Q-ST45-2: top 4 to 5). Either the list moves above the KPI tiles and strip, or the chat is collapsed to one line. Also check the cap: the list is not capped at 4 to 5 on project home.
I2. **Information overload and duplication on project home**: "waiting" appears in the KPI tile, the session strip, the header "Sessions 3 waiting", the progress bar legend and the list. KPI "Done today 4 / 4 before this visit" is unclear. Remove the KPI row or the session strip (the strip is the "overview of waiting/idle sessions" Quentin asked for in v1; keep it, drop KPI tiles on project home).
I3. **Critical target is modelled as `scope === 'production'`.** Backend `critical_targets` is a settings list of target/command tokens (`gesture.rs:362`); `is_critical` forces scope production, not the reverse. The drawer must say "critical target: <name>" from the setting, and the always-ask-again rule must be shown for any critical target (merge to a protected repo too), not only production. Settings > Safety shows the list but the drawer does not link to it.
I4. **Always-ask-again is only a sentence.** Nothing in the flow shows a second prompt when the window is open (`needPresence` skips it; the production branch just prints a toast). Wireframe needs an explicit frame: "Touch ID required again" modal for critical targets inside the window.
I5. **One-click Authorize from a list row (medium risk, e.g. merge) with the window open.** Allowed by the story (US-2/US-7), but the row button label "Authorize" gives no sign that it will run `gh pr merge 212 --squash` into main now. Show the target on the button or require the drawer for any merge (AC-7.4 says what is merged and into what before the click). Same for the PRs table: "Merge" shows "into main" only in a tooltip; main branch name must be visible, and the diff size/decisions are there but not the checks-must-pass reason except in tooltip.
I6. **Plan review (v4) is a UI-only fiction today.** Plans have no per-task status and no review step; the story screen derives done from PR merge. The wireframe must be annotated as "needs: plan status file written by the agent, `waiting for plan review` state in the orchestrator" (feedback v4). Also "Approve the plan" has no presence check: acceptable (not a go), but say so, and show what "Request changes" sends (a comment field exists in code only).
I7. **Terms inconsistent across screens**: request / gesture / task / arbitration / "needs you" / "waiting for you" / "Your choice" / "decision" all denote pile entries; "Sessions" (agents) vs "Session" in story strip; "story" (C-TDD) vs "task" ("New task" creates a story); "Pull requests for you" vs "PRs"; "Orchestrator" never explained to a first-time reader. "Presence window" (jargon in the story) appears as "Touch ID window" in the header and "presence window" in the drawer and Settings. Pick one word per concept and publish the list (AC-9.3, missing).
I8. **Jargon left on screen**: "Invariants checked", "Cycle by zone", "Std/Full/Gen" (Settings explains "critical/normal/generic, CRUD" only in a sub-line), "Devil's advocate", "Skeleton", "decision diff" vocabulary, "held by", "scope". The plain-words list required by AC-9.3 does not exist.
I9. **Notifications (US-8)**: list of kinds is a data array, not a written closed list (AC-8.1); mute state is local `useState` and "Turn it back on in Settings" is shown, but the toast text says it is a Settings toggle while the bell mute does not persist; AC-8.3 partly. Browser notifications (Q-ST45-4) are not drawn.
I10. **Stale/empty/error/loading states** (UX framing: "for every screen") are mostly missing: no screenshot shows the backend down (the `err` string is stored but only a bare message), a source not reconciled, a silent session ("Idle 2 h" only), nothing-to-do on project home. Draw them for Needs you, PRs, Progress, Today.
I11. **Today (US-4)**: no day-load "slipped from previous day" by data (`isSlipped` is a regexp on titles `/audit|pricing/`), the page date is hard-coded ("Saturday 6 December" shows a Saturday plan), capacity is local state. AC-4.1 is demonstrated only for a faked item. Calendar events are stubs; week view marked after-V1 is missing (AC-4.3).

## Minor findings

Language and labels
- M1. "Later: in 1 hour / this afternoon / to tomorrow": inconsistent preposition; does it defer the gesture or only my reminder? Backend has no defer.
- M2. "Its agents" (project home link) is cryptic.
- M3. "Needs your hands" risk label (violet) is not a risk; use "By hand".
- M4. Buttons "Choose" on decisions vs "Answer" in drawer vs "Reply to it": three words for replying.
- M5. Toasts disappear after 4.5 s with no history; failure information must persist (see B4).
- M6. "Throwaway prototype" footer text uses the nav space; fine for a prototype, remove from the wireframe.

Visual
- M7. Dracula: the command block `$ ./deploy.sh` renders white with dark text (zinc-950 mapped to white), a glaring box in a dark theme.
- M8. Tailwind palette remap hides many hard-coded colours (indigo links in Dracula nearly equal the muted tone); themes were not verified screen by screen. Keep themes out of the wireframe; they are a later story.
- M9. Risk bars use colour plus label plus icon (good); the Progress squares use glyph plus colour (good); the session strip dots rely on colour plus text (ok).
- M10. Calendar events hatched "grey blocks": no text alternative of who/what.
- M11. 11 px text used about 40 times (`text-[11px]`, `text-xs`).
- M12. The friction inbox: "Attach a screenshot" checkbox is cosmetic; "F" shortcut conflicts with typing in any non-input editable (excluded for inputs only) and has no discoverable hint outside the dialog.

## Section 2. Safety and C-TDD rules as drawn

| Rule | Drawn? | Verdict |
|---|---|---|
| Pilot merge in one click only while the window is open | PRs table "Merge" + sheet text "No Touch ID needed (window open)" / "Touch ID once" | Mostly; B1 (chip toggle), I5 (target not visible) |
| Never Touch ID per merge | Yes (window logic) | OK |
| Critical targets always ask again | Sentence in drawer and Settings; no frame | Partly (I3, I4) |
| Agent-held merge goes through a gesture | "Hand to an agent" creates a new gesture | Present but circular (B2) |
| No action lets a local agent bypass the pilot | UI is the only actor in the prototype; B1 is the only drawn bypass | Fix B1; add the annotation "agents cannot call pilot routes" (backend: `pilot_route` checks origin, `expose.rs`) |
| Plan review before code | Story screen, "Approve the plan" gates the build | Drawn; backend does not exist (I6) |
| Zones (Full/Std/Gen, badge is the edit button, skipped steps "not required in this zone", change never undoes work) | Yes, in Progress, Story, Settings > Cycle by zone, new task | Good; zone is a guess confirmed by Start: drawn |
| Orchestrators outside the session limit | Settings text | OK |

## Section 3. Clarity summary

Strong: plain verbs in the drawer ("What will happen / Why it asks / What bulq-app knows about this"), effect sentences per scope, Progress legend. Weak: the project home (overload, I1/I2), vocabulary drift (I7), jargon (I8). The Overview "My agent" chat plus project cards is clear.

## Section 4. Design critique and accessibility (applied by hand to screenshots and code)

Design critique: hierarchy on the drawer is excellent (title, risk, command, effect, primary action sticky). The project home loses it (I1). Consistency: three kinds of "list of things to do" (Needs you, Today "In order", Progress "waiting for you") with three different row layouts. Primary button style (near-black) is the same for Authorize, Merge, I did it, Approve; a red "risky" only for high risk, which is good.

Accessibility (WCAG 2.1 AA), measured contrast of the muted text token against the card background:

| Theme | muted `z500` on card | lighter `z400` (placeholders, icons, "11px" captions) | secondary `z600` |
|---|---|---|---|
| Light | 4.83 pass | 2.56 fail | 7.73 |
| Tokyo | 5.18 pass | 3.73 fail for text | 7.37 |
| Dracula | 4.53 pass | 3.03 fail | 7.25 |
| Solarized | **3.73 fail** | **2.48 fail** | 4.99 |

Solarized also fails for its status colours used as text on the card (yellow 2.98, green 2.97, cyan 2.93; red 4.29): warnings and "waiting" are hard to read there. Light placeholder text (`zinc-400`) 2.56:1 fails. Recommendation: wireframe in Light only; for themes require a contrast test as a later story.

Keyboard and focus
- Gesture rows, PR rows, project cards: `div/tr onClick`, not focusable (B5). The drawer is a Radix dialog (focus trap, Esc works) but `onOpenAutoFocus` is prevented, so focus stays behind the overlay for a keyboard user.
- Visible focus is defined only on `Button` (`focus-visible:outline-2`); text buttons and links (the many `cursor-pointer` plain buttons) have no focus style.
- "Details" button hidden with `opacity-0` (no `group-focus-within`).
- Drag and drop on Today has the documented keyboard alternative (good); calendar blocks have none.
- Toasts are not in an `aria-live` region; run progress "Running..." is not announced (AC-2.4 says without refreshing; screen readers need a live region).
- No `prefers-reduced-motion` handling (slide, spin, pulse).
- Target sizes: buttons 28 px (`sm`) and 32 px (default); icon buttons 32 px. Passes WCAG 2.2 AA (24 px) but not the 44 px comfortable size; "Later" links are bare text 13 px. Fine for a desktop-only wireframe.
- Colour never alone: mostly respected (labels and icons beside colours).

## Section 1. Acceptance criteria and decided answers

| Item | Status | Note |
|---|---|---|
| AC-1.1 one current gesture / top 4 to 5 (Q-ST45-2) | Partly | Ranked list with rank number; not capped at 4 to 5 on project home; below the fold (I1) |
| AC-1.2 session request in the same pile, with origin | Met | "Claude in <session>", Orchestrator tag |
| AC-1.3 stale entry shown as such | Partly | tiny "source changed" only (B3) |
| AC-1.4 phone fit | Out of scope (desktop only) | |
| AC-2.1 exact object, category, risk | Met | command, where/effect, risk badge |
| AC-2.2 three distinct labelled actions | Met | Authorize / Refuse / Answer; no hidden gesture |
| AC-2.3 go always through presence window, no way around | Partly | header toggle (B1) |
| AC-2.4 running then success/failure/unknown, no refresh | Partly | no unknown (B4); outcomes simulated |
| AC-3.1 closed list of session states incl. waiting for permission | Partly | working / waiting for you / idle / finished; "waiting for permission" not a distinct state |
| AC-3.2 launch and stop | Partly | Stop works (stub); launch is a toast "to come" |
| AC-3.3 chat and terminal as screens to come | Exceeded | drawn and clickable (fake shell) |
| AC-3.4 limits and output secondary | Partly | output shown in drawer; usage limits (US-31) not drawn |
| AC-4.1 load vs capacity, slipped items | Partly | load bar yes; slipped faked (I11) |
| AC-4.2 reorder labelled, not drag only | Met | keyboard handle + drag |
| AC-4.3 calendar blocks, week view marked after-V1 | Partly | day calendar drawn (Q-ST45-3 asked for it); week view absent |
| AC-5.1 search field, result page, readable note | Met | Knowledge screen, note cards, popovers |
| AC-5.2 change as list of decisions, code on demand | Met | PR sheet (v4), "Open on GitHub" second |
| AC-6.1 settings grouped, plain-words effect | Met | five groups, effect lines |
| AC-6.2 edit instruction/skill: what, which sessions, explicit save | Partly | file editor stub; "which sessions it affects" to verify per file |
| AC-7.1 open PR one tap | Met | |
| AC-7.2 merge one click in window, Touch ID once otherwise | Partly | logic drawn; B1 |
| AC-7.3 handed merge shows as deposited gesture | Partly | drawn, circular (B2) |
| AC-7.4 what and into what; two gestures distinct | Partly | B2, I5 |
| AC-8.1 closed list of notification kinds written | Missing as a document | data array only (I9) |
| AC-8.2 notification leads to exact gesture/session | Met (stub) | `follow()` |
| AC-8.3 silence a kind | Partly | local only |
| AC-9.1 desktop layout per wireframe | Met | |
| AC-9.2 works with local data, no outside service | Met | local fonts, Vite; GitHub links open externally by choice |
| AC-9.3 jargon list with plain replacements | **Missing** | I7, I8 |
| AC-10.1 project on every item; narrow the pile | Met | tag, project scope, sidebar |
| AC-10.2 one action to the project knowledge, scoped | Met | drawer section + Knowledge |
| AC-10.3 live updates | Partly | gestures polled every 3 s (real); sessions/PRs static |
| AC-10.4 out-of-project chat (my agent) | Met | Overview |
| AC-10.5 cross-project read rule | Not drawn | still "to settle at specs"; the UI shows "My agent reads every project" without the one-explicit-scope-per-query rule |
| Q-ST45-5 edit files in the interface | Met (stub) | |
| Q-ST45-6 annotated screenshots per journey | **Missing** | deliverable not produced yet |
| v1: overview with KPIs, chat, project cards | Met | |
| v1: PR list, session tag, one click | Met | |
| v1: side panel; enter session; knowledge links | Met | |
| v1: calendar in Today, drag, capacity | Met | |
| v1: settings parallel sessions, thinking level; avatar menu | Met | |
| v2: terminals | Met (fake PTY) | |
| v2: C-TDD progress per project | Met | |
| v2: global knowledge | Met | "Global" tag; backend gap noted |
| v2: themes | Met | contrast issues (section 4) |
| v2: orchestrator per project, children sessions | Met | |
| v2: zones, badge, phase profile, Settings edit | Met | |
| v3: orchestrators outside limit; merged PR closes story; terminal belongs to request; 8 squares | Met | |
| v3: story tasks screen | Met | |
| v3: knowledge popover, not full page | Met | |
| v3: back navigation (history + button) | Met | hash history, back chip in header |
| v4: per-task status by the agent, plan review before code | Drawn, no backend | I6 |
| v4: friction inbox | Met | screenshot attachment cosmetic |
| v4: PR click shows decision summary first | Met | |
| v4: C-TDD compiler (V2) | Recorded only | correct |

## Section 5. Backend reality, ordered by "could be real soonest"

Real today in `arbitre serve` (catalogue, `crates/cli/src/serve`, `crates/agents`): `agents.gesture.list/show/grant/authorize/decide/done/run/revoke/interrupt/resolve`, `agents.reply`, `agents.report`, `agents.refusal.list`, `agents.session.launch/list/stop/refresh`, `agents.settings.set`, `arbitre.settings.set`, `arbitre.item.*` and `plan.list/add/edit/move/now/show/apply/weights.*`, `arbitre.memory.search/read/assert/classify/project.list/project.set/...`, `arbitre.source.status/refresh/answer`, `arbitre.module.*`, `/api/presence` (WebAuthn open/get), `/api/pilot/<action>` (origin-checked pilot-only writes). The prototype consumes only `agents.gesture.list/show` and `plan.list`. Risk, score, age, project label (taken from the copy name), "mine" tasks all derived client side; `age` is fake.

| Rank | Screen | Real today | Stub / missing | Backend stories needed |
|---|---|---|---|---|
| 1 | Needs you (project home list) + gesture drawer | List, show, authorize, decide (answer), refuse (`revoke`), done, run outcome (ST-37), presence/Touch ID (ST-36), stale flag | Per-gesture project field (derive from copy today), real age, risk as a server field, "unknown" outcome mapping, defer (does not exist) | None for a first real version; small: expose project, created time, risk in `gesture.show`; defer = new tiny action |
| 2 | Presence chip + Settings > Safety (critical targets, max run, window length) | `arbitre.presence_minutes`, `critical_targets` validation (`pilot.rs:453`), `agents.settings.set` | Window time left (read route exists `/api/presence`) | None to little; a settings screen story |
| 3 | Today (own items, order, capacity) | `plan.list/move/edit/now`, item planning fields (ST-05) | Calendar events (no source), slipped-from-yesterday logic, capacity setting | Slipped/derailed-day story; calendar source after V1 |
| 4 | Sessions (strip, drawer, stop, launch) | `agents.session.list/launch/stop/refresh` (ST-38a) | "Waiting for permission" state mapping, orchestrator role, enter-session link | Orchestrator-per-project story; session state closed list |
| 5 | Knowledge (search, note cards, popovers) | `arbitre.memory.search/read/project.list` (ST-41, ST-42) | Global scope (ST-41 requires a project), links from a gesture to notes ("notes about this") | Global scope story; gesture-to-note relevance |
| 6 | Pull requests list + pilot merge | Forge port and executor exist (ST-37); gesture `code_review` object carries the PR locator | List of PRs assigned to me, checks status, "held by" session, pilot-only merge route, decision summary | PR reading source story; pilot merge route behind presence; decision-diff story (US-16/17) |
| 7 | Settings: agents (models, thinking, parallel) | `agents.settings.set` partly (ST-38b/ST-42 per story) | Model/thinking per role, parallel sessions, instruction and skill editor | Settings story; file editor story (no story yet) |
| 8 | Friction inbox | Could ride on `arbitre.item.*` (an item kind) | Kind, screenshot, nav context | Small inbox story |
| 9 | Notifications (bell, mute, browser) | `agents.refusal.list`, gesture list as source | Event list, read state, mute, reviewer-named source | Notifications story (none exists) |
| 10 | Progress, Story, plan review, zones | Nothing: reads C-TDD files through a snapshot script (`ctdd_snapshot.py`) | Task status written by the agent, plan review state, zone config (`zones.toml`) read, phase profile, new task start | Several: plan status file format, orchestrator state, zone profile; biggest gap |
| 11 | Overview "My agent" chat, orchestrator chat, terminals | Nothing | Chat transport, PTY, cross-project read rule (RG-26.7) | Chat story, terminal story, no story yet |

Top three soonest: **(1) Needs you with the gesture drawer, (2) presence chip and Settings > Safety, (3) Today**.

## What must change first (ordered)

1. Fix B1 to B5 in the prototype, re-shoot the affected screens.
2. Produce the three missing documents: jargon/plain-words list (AC-9.3), closed notification list (AC-8.1), annotated desktop screenshots per key journey (Q-ST45-6), each frame marked real / stub with the backend story it needs (the table above).
3. Move the gesture list above the fold on project home and drop the KPI tiles there (I1, I2).
4. Redraw the merge flows as two clearly distinct screens (B2, I5) and the critical-target second prompt (I4).
5. Draw the missing states: stale gesture, unknown outcome, backend unreachable, empty, silent session (B3, B4, I10).
6. Freeze Light theme only for the wireframe; defer other themes (contrast) to their own story.
