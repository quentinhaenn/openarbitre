# Implementation plan: ST-50, Orchestrator per project and its chat (v1)

Phase 4 applied by hand: the `planner` skill returned instructions only; its format and rules were followed.

## Traceability
- Inputs: `01_story.md`, `02_specs.md` (RG-ST50-*, INV-ST50-*, PROP-ST50-*), `03_archi.md`; frame `.ctdd/cadre/04_plan.md` v4.3 epic 2, sheet ST-50 (L, strong, ≈ 4 h) and PL-17.
- **Start condition (ST-38b)**: this story's server work reads ST-38b code that is **not on `main` yet** (PR #156 holds phases 1 to 5; implementation is on `origin/st-38b/pr1`, `pr2`, `pr3`, stacked). Which task needs which part:

| Needs from ST-38b | Tasks |
|---|---|
| nothing (pure, uses `session.rs` states only) | T-1 |
| PR 1 merged: role declarations and the launch edits of `agents_session.rs` (`role` word, `model_source`, `parent`, inherited sandbox, the `Rec` fields) | T-2, T-3 |
| PR 2 merged: `agents.session.send`, the `agents/push/<key>` layout, `agents.push.list`, the delivery tick | T-4, T-5 (tests drive the tick), T-8 |
| PR 3 merged: nothing (only `arbitre.item.where` and documents) | none |

  T-1 may be written earlier, but **PR 1 of this story is opened only when ST-38b PR 1 and PR 2 are on `main`**; rebase and re-read `agents_session.rs` before T-2 (ST-38b changed it by 304 lines).
- **One writer at a time**: PR 1 below is the only PR of this story that touches `crates/agents/` and `agents_session.rs`; no other lane-A story may hold either while it is open (v4.3 rule for epic sessions). PR 2 touches only `crates/web` (lane U) and may overlap another lane-A story.
- Mutation testing is **suspended this sprint** (`AGENTS.md`): no task runs it; the catch-up covers `crates/agents/src/orchestrator.rs` and `agents_orchestrator.rs`. Every test asserts literal values and boundaries; each is tried against one broken variant and the PR says so ("wrong case tried").
- Estimates are human-scale. Sum of tasks: 540 min. Divided as agents work (at least 3) it is about 3 h against the ≈ 4 h of the sheet: the margin pays for the ST-38b rebase and the live-run wait. If time is short, **T-8 (Sessions message box) is the cut**: it is the only part the sheet's journey 01 does not need (03a is Journey 3).
- **Task status**: `state.json` holds the `tasks` map; the implementing agent updates it at the start and end of each task (`AGENTS.md`).
- Two PRs, each green by itself: **PR 1** (T-1 to T-5: the server), **PR 2** (T-6 to T-8: the interface, with `crates/web/dist` rebuilt).

## Technical context
- **Codebase**: `arbitre-agents` (new `orchestrator.rs`; one `mod` line, nine ids), wiring (new `agents_orchestrator.rs`; edits to `agents.rs`, `agents_session.rs`), UI (`crates/web/ui/src`, new `screens/Orchestrator.tsx`; edits to `model.ts`, `greyed.ts`, `projects.ts`, three screens), `crates/web/dist` rebuilt.
- **Stack**: Rust 2024, `proptest`, `SimLauncher`, `SimRepo`; React 19, TypeScript, Tailwind (no new package); `node --test` for the pure mappers. **No new dependency, no new crate.**
- **Patterns**: pure rules plus thin wiring; launch lock; `pilot_only`; add-only fields (`03_archi.md`).

## Pre-plan analysis

### Over-engineering detected
- A `talk` action wrapping `session.send` and the thread write: not built; `session.send` is the pilot's side (derived, one source).
- A table of orchestrators, a `project` record in the agents namespace, a resolver port injected into `Agents`: not built (A-3); the project is a label passed by the interface.
- A transcript or `claude logs` parser for the orchestrator's words: not built; `say` (A-2).
- Automatic start, restart after a crash, several orchestrators per project, an orchestrator without repository: not built.
- Paging, retention, search or notifications of the thread: not built (`ponytail:` on the full read).
- A server `line` string: not built; the server states fields, `lineOf` maps them (ST-45 rule).
- A live view or terminal: ST-51.
- A WebSocket or a new timer for the chat: not built; the store generation long poll and the 10 s refresh already carry it.

### Under-engineering detected
- The exemption from the cap and the phases rests on "no `agents/chantier` record for the pseudo work item": a test must fail if `start` ever creates one (row 1, row 10) and if a push is refused for a phase (row 10 with a record that has no orchestrator role).
- A resumed orchestrator conversation may not carry its token (ST-38b "identity after a resume"): its `say` would be `not_orchestrator`. Covered by ST-38b's watched rule and by the contract run; this story's end-to-end test uses a proven session only. Named in the risks.
- The first instruction is the only way the orchestrator learns to call `say`: it is a literal-tested text (row 14); a resumed conversation keeps it in its history.
- The UI must not call `start` with a repository of another project: the interface takes the first repository of the project row (A-3).

### Risks
| # | Risk | Probability | Impact | Mitigation |
|---|------|-------------|--------|------------|
| R-1 | ST-38b merges late or changes `send` or the push layout | Medium | T-3 to T-5, T-8 rework | the plan lists the dependency per task; read `origin/st-38b/pr2` before T-4; the thread reads push fields by name through one small reader |
| R-2 | The orchestrator does not call `say` (prompt not followed, token lost after a resume) | Medium | silent thread, no activity line | the line still shows the state; the pilot can read the session; row 14 pins the prompt; ST-38b's contract run (A-6) answers the resume-token question |
| R-3 | A message to a busy orchestrator waits long | High | chat feels slow | stated property (AC-3.5); the interface says why; A-1 (terminal transport in ST-51) |
| R-4 | Project label and repository mismatch | Low | wrong project line | A-3; the pilot's interface is the only caller |
| R-5 | The `agents_session.rs` edits conflict with another story | Medium | rebase pain | one writer rule; the edits are field additions and one branch |
| R-6 | The full read of the chat category grows | Low | slow `thread` | `ponytail:` in code and `03_archi.md`; a measure in T-5 (1000 messages) |
| R-7 | Dist drift (build differs from sources) | Low | CI red | `npm ci && npm run build` in T-8, `dist` committed in the same PR |

## Tasks

### T-1 : The pure rules
- **Zone**: Core / Full. **Refs**: RG-ST50-1.1 (validation), 1.2 (`check_start`), 1.3 (`chantier_of`), 1.4 (`prompt`), 2.2 (`doing_shown`), 3.2 (`validate_say`), 3.3 (`thread`, `limit_of`); INV-ST50-6, 7; matrix rows 9, 14, 23, 29 to 32, 36, 38 to 41, 44.
- **Dependencies**: none (ST-38b not needed).
- **Deliverable**: `crates/agents/src/orchestrator.rs` and its tests `crates/agents/tests/orchestrator.rs`; `mod orchestrator;` in `lib.rs`; the nine error ids in `refusal.rs`.
- **Completion**: literal tests: `chantier_of("acme")` is `orch-` plus the 12 hex characters of its sha256 (value written in the test) and a valid work item name; `validate_project` at 0, 1, 64, 65 characters, trimmed, control character; `validate_say` at 0, 1, 4000, 4001 (text), 0, 1, 140, 141 (doing), neither (`say_empty`), whitespace collapse, newline kept in text and removed from doing; `doing_shown` for each of the six states (live and not), with and without a value; `prompt` literal text, ≤ 1000, never starts with `-`, name with a control character; `check_start` empty, one stopped, one active; `thread`: order by `(at, id)`, pilot before orchestrator on equal time and id, `limit` cut keeps the last, empty inputs; proptest: for any two input lists the result is sorted and at most `limit` long and contains the last `limit` of the union.
- **Effort**: M (60).

### T-2 : Start and the launch branch
- **Zone**: Core / Full (launch edits). **Refs**: RG-ST50-1.1 to 1.4; INV-ST50-1 to 3; matrix rows 1 to 16.
- **Dependencies**: T-1; **ST-38b PR 1 merged** (role word, role declaration read, `model_source`, `parent`, sandbox inheritance in `agents_session.rs`).
- **Deliverable**: `agents_orchestrator.rs` with `start`; `agents_session.rs`: `Start.orchestrates`, the branch in `reserve` (no `launch_gate`, no `check_cap`, `check_start` over the non-released sessions with the same `orchestrates`, field written), the refusal of the plain launch with the role (`use_orchestrator_start`), `Rec` fields `orchestrates`, `doing`, `doing_at`, the `orchestrates` column of `session list`; `agents.rs`: the `start` descriptor (`pilot_only`) and dispatch.
- **Completion**: rows 1 to 16 against a real store, `SimLauncher`, `SimRepo`: record fields byte for byte; **no `agents/chantier` record exists after a start** (row 1) and a story at `N_sessions` still lets it start while a phase-gated record lacking the role does not refuse (row 10); the story's live count is unchanged by an orchestrator (row 11); a second start refused with the existing session named, stopped included, released not (rows 2 to 4); two starts racing on the lock leave one session (row 6, two tasks); the catalogue of a session lacks `start` (row 7); the plain launch refused and no record created (row 8); a refused tool leaves no record and no copy (row 15); the **wrong case**: remove the one-per-project check, rows 2, 3 and 6 fail. `scripts/ci.sh` green.
- **Effort**: L (90).

### T-3 : Say and list
- **Zone**: Core / Full (`say` is an identity rule). **Refs**: RG-ST50-2.1, 2.2, 3.2; INV-ST50-4, 6; matrix rows 17 to 19, 21 to 35.
- **Dependencies**: T-2; ST-38b PR 1 (the `gap` field for `role_gap`).
- **Deliverable**: `agents_orchestrator.rs`: `say` (the caller proof as `deposit`, own record fields, the chat record, one apply), `list` (rows from the sessions, `doing_shown`, `role_gap`; `pending_messages` is added in T-4); descriptors `say` and `list` in `agents.rs`; the order and the label of rows.
- **Completion**: rows 17 to 19, 21 to 35: a proven orchestrator writes text only, doing only, both (one apply: a failing write leaves neither), the bounds at the exact characters; a story session, the pilot and an unproven caller get `not_orchestrator` with nothing written; token of A with a claim of B is `identity_mismatch`; two orchestrators write each its own project; a stopped session shows no activity and keeps the stored value (compared byte for byte); `list` order and release filter; the **wrong case**: show `doing` for a stopped session, row 18 fails.
- **Effort**: M (70).

### T-4 : Thread and pending messages
- **Zone**: Core / Full. **Refs**: RG-ST50-2.1 (`pending_messages`), 3.1, 3.3, 3.5; INV-ST50-5, 7; matrix rows 20, 25, 36 to 44, 46 to 48.
- **Dependencies**: T-3; **ST-38b PR 2 merged** (`agents/push/<key>` fields, `agents.session.send`).
- **Deliverable**: `agents_orchestrator.rs`: `thread` (refused to a proven caller; pilot rows from the push records of the sessions with `orchestrates = project`, released included; orchestrator rows from `agents/chat`; `waiting_on` from `state_now`; merge through `orchestrator::thread`), `pending_messages` in `list` (and zero without the push capability); descriptor in `agents.rs`.
- **Completion**: rows 20, 25, 36 to 44 against a real store: a pushed message of origin pilot appears with its state, a delivered one with an empty `waiting_on`, a pending one to an `active` session with `waiting_on active`; pushes to a story session or another project's orchestrator never appear (row 40); rows from a released orchestrator and its successor both appear (row 41); a proven session reading gets `thread_forbidden` (row 42); unknown project gives an empty list (row 43); `limit` bounds (row 39); rows 46 to 48 through the real `send` and the delivery tick on `SimLauncher`: a stopped orchestrator is woken, a working one is not stopped; the **wrong case**: let a proven session read the thread, row 42 fails.
- **Effort**: L (80).

### T-5 : End to end, restart, documents · PR 1
- **Zone**: Generic (tests, docs). **Refs**: all of PR 1; PROP-ST50-1.
- **Dependencies**: T-4.
- **Deliverable**: `crates/cli/tests/agents_orchestrator.rs`: the binary against one store: start; the pilot sends; the tick delivers (ST-38b) with `SimLauncher`; the orchestrator (a proven caller with the session's token) says text and doing; `list` and `thread` read the exchange; the process is dropped and rebuilt on the same store, the stop and wake by a push, a release then a second start: the thread reads the same rows plus the new (row 45); a read of 1000 messages is timed and its figure written in the decision file (R-6). `docs/decisions/ST-50-orchestrator.md` (the why: designation field, pseudo work item and its re-check condition, `say` against the transcript, derived pilot side, thread belongs to the pilot, the A-1 transport ceiling and the PL-17 outcome of this cycle, what ST-52, ST-55 and ST-51 read). `CONTRIBUTING.md`: ids, records, session fields, actions, glossary (`orchestrator`, `say`, `doing`, `thread`, `pseudo work item`). The list of pilot actions for the interface fiche.
- **Completion**: `scripts/ci.sh` green; the PR body states the wrong cases tried and where the trade-offs are in the code; draft PR, marked ready when green; opened only after ST-38b PR 1 and PR 2 are on `main`.
- **Effort**: M (60).

### T-6 : Read model and words (UI, pure)
- **Zone**: not Rust (client tests). **Refs**: RG-ST50-4.1 to 4.3, 4.5; PROP-ST50-2; matrix rows 49 to 51, 55, 58, 61.
- **Dependencies**: none to write; **PR 1 merged** to ship (the actions must be in the catalogue; the screens grey them otherwise).
- **Deliverable**: `model.ts`: `Session` gains `orchestrates` and `parent`; `toOrchestrator`, `toThread`, `lineOf`, `deliveryWords`, `groupSessions`; `projects.ts`: `firstRepo(row)`; `greyed.ts`: remove `orchestrator`, rename `messages` to `terminal` (ST-51), keep `answerText`; tests `model.test.ts`, `greyed.test.ts`.
- **Completion**: `npm test` (node --test) with literal expected strings: the six delivery sentences, the age form (89 s none, 120 s "2 min ago", 7200 s "2 h ago"), singular and plural of pending, the order of `groupSessions` (orchestrator, its children, the rest, each group stable), `toOrchestrator` and `toThread` on a malformed row (dropped, not thrown); the **wrong case**: swap `waiting_permission` and `active` sentences, the delivery test fails.
- **Effort**: S (40).

### T-7 : Project home and overview · PR 2
- **Zone**: not Rust. **Refs**: RG-ST50-4.1, 4.2, 4.3, 4.4; matrix rows 49 to 54, 56 to 59, 62.
- **Dependencies**: T-6.
- **Deliverable**: `screens/Orchestrator.tsx` (the line, **Talk to it** with `aria-expanded`, the thread, the text box and Send with Ctrl or Cmd plus Enter, **Start it**); `Project.tsx` (section 1 is the panel, section 2 uses `groupSessions`, the "orchestrator" label), `Overview.tsx` (one `agents.orchestrator.list` read, the line on each card); every action greyed with its story when the catalogue lacks it.
- **Completion**: `npm run build` (typecheck included) clean; by hand against `arbitre serve` on a scratch store and `SimLauncher`-like fixtures or the real server: start, send, see delivery words change, an answer from a scripted `say`; Tab and Enter reach Talk to it, the box and Send; the greyed state with the catalogue lacking the action; "service down" keeps its screen (07b). Screenshots of 01a and 01b in the PR body.
- **Effort**: M (80).

### T-8 : Message box on Sessions, rebuild, documents · PR 2
- **Zone**: not Rust. **Refs**: RG-ST50-4.5; matrix rows 60, 61.
- **Dependencies**: T-7; **ST-38b PR 2 merged** (`agents.session.send`, `agents.push.list`).
- **Deliverable**: `Sessions.tsx`: a **Message** toggle per row with its box and the delivery rows of that session (`push list {session}`), the terminal part greyed with ST-51; `npm ci && npm run build`; `crates/web/dist` committed; the line for the interface fiche in the decision file.
- **Completion**: `npm test` and `scripts/ci.sh` green (the "committed build = sources" check passes); by hand, a message to a stopped session shows pending then delivered; the PR body states the wrong cases tried and the open arbitrations; draft PR, ready when green.
- **Effort**: M (60).

## Execution order

```
PR 1:  T-1 ──→ T-2 ──→ T-3 ──→ T-4 ──→ T-5          (open after ST-38b PR 1 and PR 2 are on main)
PR 2:  T-6 (parallel to PR 1) ──→ T-7 ──→ T-8        (merge after PR 1; T-8 needs ST-38b PR 2)
```

## C-TDD invariants to verify after implementation

| Invariant / Property | Tasks | Verification |
|---|---|---|
| INV-ST50-1 | T-2 | rows 7, 8: catalogue test (`pilot_only`), plain launch refused |
| INV-ST50-2 | T-1, T-2 | rows 2 to 4, 6 (two tasks racing on the lock); wrong case: remove the check |
| INV-ST50-3 | T-2 | rows 1, 10, 11: no chantier record, gate and cap untouched |
| INV-ST50-4 | T-3 | rows 33 to 35: only the orchestrator, only its own project |
| INV-ST50-5 | T-4 | row 42; wrong case: open the read |
| INV-ST50-6 | T-1, T-3 | rows 18, 23 |
| INV-ST50-7 | T-1, T-4 | rows 36 to 41, 44, proptest of the merge |
| PROP-ST50-1 | T-5 | row 45: rebuild, stop and wake, release and restart |
| PROP-ST50-2 | T-6, T-7 | `node --test` of every sentence and label; the build |
