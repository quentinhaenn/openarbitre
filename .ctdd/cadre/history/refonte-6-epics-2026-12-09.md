# Refonte, chantier 6: the interface on the v2 engine (`crates/web/ui`)

Source: `.ctdd/cadre/audit-2026-12-09.md` Part III "Chantier 6", findings 5.2, 5.3, 5.5, 5.6, 6.1, 6.3, 6.4, 6.6 (UI halves), the "Deferred" notes of chantiers 1 to 4, and the pilot's UX notes of the arbitre inbox. Rules: `docs/decisions/engine-first-refonte.md`, `docs/decisions/tests-first-coder.md`. Ids ST-150 to ST-159 all used. Planning only: no code. The audit is a list of claims, each checked below against the code of `origin/main` (file:line); everything is revocable.

Method per epic: the owner session writes each story's skeleton (none here: UI modules are new pure files) and its red tests per task, named in each `04_plan.md`, in their own commit; then ONE fresh coder per epic makes the whole epic green without touching a test; the owner runs `git diff --name-only <start>..HEAD` on return. UI tests are node tests on pure functions (`node --test src/`, as `crates/web/ui/src/*.test.ts`); JSX wiring has no test and is covered by `npm run build` and, once ST-159 exists, by the sandbox journeys.

## Inputs read
- Deferred, chantier 1 (`refonte/ch1-core`): UI-input guard (ST-150); audit 5.6 input fixes belong to chantier 5; nothing under `crates/web/ui` changes in chantier 1.
- Deferred, chantier 2 (`refonte/ch2-codegraph`, "Dependencies on other chantiers"): "`Prs.tsx` drops `NotYet`, shows `impact`" (ST-152).
- Deferred, chantier 3 (`refonte/ch3-memory`): "chantier 6 uses `sides` in `questions.ts` and shows promotion and cross links in `Knowledge.tsx`" (ST-155).
- Deferred, chantier 4 (`refonte/ch4-ctdd-router`): "UI for the tiers (chantier 6)" (ST-138 note), compiler status and `skeleton_lock` (ST-154).
- Chantier 5 (`refonte/ch5-serve-business`): the branch does not exist yet, so its Deferred section is **pending**. This plan therefore assumes, flagged in each story: `seen_version` as `String` and the `by_hand`/`decision` seen checks (ST-151); `plan.day` giving a permanent `base` next to the net `capacity`, `plan.capacity.set` writing the base only (ST-156); `terminal/<id>/out` as a long poll with a `wait_ms` input (ST-157); `prs.list` giving `state`/`queued` and serving the last known state from the store (ST-153); `inbox.accept` applying `proposal_to` (ST-158); a timestamp on the Google connection record (ST-151 T-5). Each story starts by reading chantier 5's `docs/contract/` note and the owner adjusts the literals of its red tests if they differ; a coder never touches a test.

## Verdicts on the audit (chantier 6 scope)
| Finding | Verdict | Evidence | Story |
|---|---|---|---|
| Part III 6.1 Security and UI contracts (`store.tsx`, `card.ts`, `SetupPanel.tsx`) | partly confirmed | `card.ts:162,173,197-199` and `SetupPanel.tsx:63-79` below; `store.tsx` is named without a defect, `:135-142` read, nothing found | 150, 151 |
| 5.2 `seen`/`fingerprint` bypass, UI half | confirmed | `card.ts:162` `fingerprint ... ?? ''`, `:197-199` `seen` for every kind; the gate is chantier 5 | 151 |
| 5.3 `u64` to `Number` | confirmed | `card.ts:173` `Number(str(main,'seen_version'))` rounds above 2^53 | 151 |
| 5.5 PTY polling at 80 ms, UI half | confirmed | `TerminalDock.tsx:14,93`; zombies, `WouldBlock`, worker pool are server side (chantier 5) | 157 |
| 5.6 `conforms` breaks CLI/MCP vs HTTP | confirmed server side; guard here | UI inputs `Environments.tsx:207` `plan.capacity.show {environment}`, `Knowledge.tsx:37` `states`, `Questions.tsx:29`; fixed in chantier 5, guarded by ST-150 | 150 |
| 6.1 UI half: Google return loses polling | confirmed | `Environments.tsx:61-84` state in `useState`, `:88` `return_to: location.origin` reloads the page; the mirror write is server side | 151 |
| 6.3 `- / +` overwrite the permanent capacity | confirmed | `Today.tsx:110,112`; `day.ts:40-45` | 156 |
| 6.4 Gantt shows foreign milestones | confirmed | `gantt.ts:41,66,77` unfiltered; the forecast math (recurring blocks twice, cycles, `--repo`) is server side | 157 |
| 6.6 `SetupPanel.tsx` | confirmed | `:63-79` no `try/finally`; `setup.ts:81-91` `validate` lets a rejection escape | 151 |
| 6.6 `Overview.tsx` | confirmed | `:77` static stub tile | 153 |
| 6.6 `xtermCsp.ts` | partly confirmed | global monkeypatch never undone (`:10-24`); a leak is unproven until a fake-document test (ST-151 T-4) | 151, 157 |
| Part III 6.2 PR review: `NotYet`, decisions, impact, notes, RG coverage, KPI | confirmed | `Prs.tsx:269-271`, no `impact`/`context_for`/`ctdd.compile` read, `Overview.tsx:77` | 152, 153 |
| Part III 6.3 CTDD status, graph links, tiers | confirmed | no `ctdd.compile`, `hops`, `propose_promotion` reads; `agentSettings.ts:4-5,26` one row per role | 154, 155 |
| Part III 6.4 Today, Gantt, Terminal | confirmed | see 6.3, 6.4, 5.5 rows | 156, 157 |
| "3 days" estimate | unverified | 10 stories of size M; with the divide-by-3 rule of the memory notes, about 3 to 4 working days of owner time, 5 coder runs | none |

## The UX batch (pilot's inbox, "Revue UX en bloc" and "Besoin" notes)
Read with `target/release/arbitre inbox list` from the main checkout. Every note is placed; none is dropped.

| Note | Verdict | Story |
|---|---|---|
| PRs: status icon per PR (draft, open, queued, merged, closed) | confirmed; needs `state`/`queued` from `prs.list` (chantier 5) | 153 T-1 |
| PRs: "no checks" looks like "checks running" | partly confirmed (`prs.ts:100` words differ, icon unverified) | 153 T-2 |
| PRs very slow: last known state at once, refresh in the background, Refresh shows it works | confirmed UI half | 153 T-3 |
| PRs not scoped to the project (earlier friction) | to check, pure filter tested | 153 T-4 |
| Phase documents rendered as markdown, no active HTML | confirmed (`Progress.tsx:190`) | 154 T-1 |
| Progress overdue alerts weak in Tokyo Night | measured by contrast ratio | 154 T-4 |
| Progress double scrollbar | plausible (`Progress.tsx:190` inside `App.tsx:62`), visual | 154 (journey in 159) |
| Today: calendar event contrast | measured by contrast ratio | 154 T-4, 156 T-4 |
| Today: task add not scoped to the project | confirmed (`Today.tsx:24`) | 156 T-2 |
| Today: sync preview says "matches the plan" while a task has no slot | confirmed | 156 T-3 |
| Today: placement, pro blocks on work hours only, personal outside | server side (`draw.rs`) | chantier 5 |
| Settings: GitHub account not shown, Connect always shown | partly confirmed (`Environments.tsx:166,172`) | 158 T-3 |
| Triage: one Accept per proposal, Accept all, manual buttons behind "Other..." | confirmed | 158 T-2 |
| Triage: no progress while the agent runs; background tasks like JetBrains | confirmed | 158 T-1 |
| Gantt ugly: packed, overlapping labels, not full width | confirmed to measure (`Gantt.tsx:9,31`) | 157 T-2 |
| Project: remove button hidden; whole-project setup validation unreadable; setup not replayable | confirmed / partly false (`Project.tsx:156`, `SetupPanel.tsx:77,104`) | 158 T-4 |
| Besoin: sandbox preview, second serve, agent drives it, Touch ID simulated only on a marked store | confirmed need | 159 |
| Inbox seems broken (no repro) | not reproducible | 159 journey `triage` |
| Settings error "identity token is not for this service account" | not UI | none |
| Page cut at the top when scrolled (screen unknown) | no repro | stays in inbox |
| Story states in the database (two notes) | later, server migration | none |

## Epics and stories (one coder per epic)
Order: A first (guard and contracts), then B, C, D in any order after their chantier dependencies, E last (needs the rest and chantier 5).

### E6-A Contracts and guards
- ST-150 UI-input guard (light, M): T-1 `callOf` and observer, T-2 canonical dump and fixture, T-3 cases and uncovered ledger, T-4 Rust `fill_defaults` plus `conforms` test.
- ST-151 gesture contract and pilot-screen bugs (full, M): T-1 string version, T-2 no empty fingerprint, T-3 validate survives, T-4 xterm styles, T-5 Google return.
- Needs: chantier 1 (ST-107), chantier 5 contracts. Run ST-150 T-1 to T-3 first (UI only); T-4 once chantier 5 is on `main`.

**Coder brief E6-A.** You receive: the red-test commit (`inputs.test.ts`, `card.test.ts`, `setup.test.ts`, `xtermCsp.test.ts`, `environments.test.ts`, `crates/cli/tests/ui_inputs.rs`), the plans of ST-150 and ST-151, nothing else. Order ST-150 T-1..T-4, then ST-151 T-1..T-5. Make the tests green, touch no test, do not touch `gate.rs` or any server file. A test you find wrong: stop and report the test and the reason. Read only the files each task lists. Checks: `cd crates/web/ui && npm test && npm run build`; `cargo test -q -p arbitre --all-features --test ui_inputs`. Model: Sonnet medium (ST-151 is Full); Haiku for a second pass of fmt and renames.

### E6-B PR review and PR list
- ST-152 PR review screen (light, M): T-1 impact, T-2 decisions order, T-3 notes, T-4 rule coverage, T-5 wiring.
- ST-153 PRs list UX and KPI (light, M): T-1 state icon, T-2 checks states, T-3 last-known view, T-4 project scope, T-5 Overview KPI.
- Needs: chantier 2 ST-118, chantier 3 ST-126, chantier 4 ST-133 (ST-152); chantier 5 for `state`/`queued` and the stored list (ST-153 degrades without them).

**Coder brief E6-B.** You receive: the red commit (`prReview.test.ts`, `prs.test.ts`, `prList.test.ts`), the plans of ST-152 and ST-153, the chantier 2 to 4 `docs/contract/ST-118.md`, `ST-126.md`, `ST-133.md` only to confirm field names. Order ST-153 then ST-152. Touch no test; JSX wiring (T-5, T-3 UI) follows the pure functions. Checks `npm test && npm run build`. Model: Haiku/Sonnet low (mechanical once the tests are red).

### E6-C Progress, graph and agents screens
- ST-154 Progress, compiler status, rendered phase documents, tiers, contrast (light, M): T-1 markdown blocks, T-2 compiler status, T-3 tiers, T-4 contrast.
- ST-155 Knowledge on the two-stage graph (light, M): T-1 sides, T-2 cross links, T-3 promotion, T-4 wiring.
- Needs: chantier 3 (ST-124 to ST-126), chantier 4 (ST-131 to ST-133, ST-137, ST-138).

**Coder brief E6-C.** You receive: the red commit (`md.test.ts`, `ctddStatus.test.ts`, `agentSettings.test.ts`, `theme.test.ts`, `questions.test.ts`, `graphLinks.test.ts`), the two plans, and the contract notes of ST-133, ST-138, ST-124 to ST-126 for field names. Order ST-154 then ST-155. `md.ts` produces data, never HTML: no `dangerouslySetInnerHTML` anywhere (a hard rule, not a test). Touch no test. Checks `npm test && npm run build`. Model: Sonnet low.

### E6-D Daily arbiter and terminal
- ST-156 Today (light, M): T-1 base versus net capacity, T-2 project scope, T-3 no-slot sync preview, T-4 event contrast.
- ST-157 Gantt and terminal (light, M): T-1 milestone scope, T-2 scale and labels, T-3 long-poll loop.
- Needs: chantier 5 (net and base capacity, forecast per project, long-poll `out`); ST-154 T-4 provides `EVENT` colours first.

**Coder brief E6-D.** You receive: the red commit (`day.test.ts`, `model.test.ts`, `calendarSync.test.ts`, `gantt.test.ts`, `terminal.test.ts`), the two plans, the chantier 5 contract for `plan.day`, `plan.capacity.set` and `terminal/<id>/out`. Order ST-154 T-4 (already done by E6-C) then ST-156 then ST-157. Touch no test. Checks `npm test && npm run build`. Model: Haiku/Sonnet low.

### E6-E Shell UX and sandbox
- ST-158 shell UX (light, M): T-1 background tasks, T-2 one Accept, T-3 GitHub account, T-4 project page.
- ST-159 sandbox preview (full, L): T-1 sandbox store, T-2 simulated presence, T-3 Google cut, T-4 journeys and runner brief.
- Needs: chantier 5 merged (presence routes, `inbox.accept`), E6-A to E6-D for the journeys to mean something.

**Coder brief E6-E.** Two coders, one per language, same epic. UI coder: ST-158 only (`background.test.ts`, `inbox.test.ts`, `environments.test.ts`, `setup.test.ts`). Rust coder: ST-159 only, after the pilot approves RG-159-2 (simulated presence): the red commit `crates/cli/tests/sandbox.rs`, the plan, nothing else. Neither touches a test; the Rust coder touches no existing presence test (`crates/cli/tests/pilot_only/`). Checks as in each plan. Model: Sonnet medium for ST-159 (Full zone), Haiku/Sonnet low for ST-158.

## Dependencies on other chantiers (summary)
| Story | Needs | Kind |
|---|---|---|
| ST-150 | chantier 1 `fill_defaults`, `conforms`; chantier 5 input fixes | hard for T-4, none for T-1 to T-3 |
| ST-151 | chantier 5 `seen` contract | soft: literals pinned, adjusted by the owner |
| ST-152 | ST-118, ST-126, ST-133 | hard for the real data, fixtures before |
| ST-153 | chantier 5 `state`/`queued`, stored list | soft: degrades |
| ST-154 | ST-131 to ST-133, ST-137, ST-138 | hard for T-2, T-3 |
| ST-155 | ST-124 to ST-126 | hard |
| ST-156, ST-157 | chantier 5 | hard for T-1 (base) and T-3 (long poll) |
| ST-158 | chantier 5 `inbox.accept` | soft |
| ST-159 | chantier 5 serve and presence | hard |

## Open questions for the pilot
1. Chantier 5 is not planned yet: confirm the six assumptions above, or give the contract (`base` next to `capacity`, `wait_ms`, `state`/`queued`) so the red tests are final.
2. ST-159: simulated presence as a separate route `presence/open-simulated` on a store marked at creation (my choice) rather than a serve flag. The marker cannot be added later, only `sandbox init [--copy-from]` makes one. Is that the guard you meant?
3. KPI "Pull requests for you" (ST-153 T-5): open non-draft PRs, with the count of drafts as the subtitle. Say if "waiting for your review" is the real meaning (needs `reviewRequested` in `prs.list`).
4. Tokyo Night and calendar contrast: the bar is WCAG 4.5 for text. Say if you want a different bar or a colour you prefer; the test fixes the number, not the hue.
5. The audit gives 3 days for chantier 6; the plan is about 10 stories and 5 coder runs. The sandbox (ST-159, L, Full) is the one that can slip: cut it to a later chantier if the engine work runs long.
6. "Inbox broken" and "page cut when scrolled" have no repro; ST-159's journeys are meant to find them. Leave them open until then?
