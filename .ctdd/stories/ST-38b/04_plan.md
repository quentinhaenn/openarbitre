# Implementation plan: ST-38b, Sessions: resume, one model per role, sandbox choice, pushed reply (v2)

v2 folds DA iteration 1 (`05_da_review.md`, `history/04_plan_v1.md`): F-1 (scan scope and `Done` gestures), F-2 (`push list` filtered by identity), F-3 (identity after a resume, watched rule), F-4 (`resuming` stamp skipped by the poll), F-5 (sidechain and synthetic lines), F-6 (checks before the stop), F-7 to F-10 as notes.

Phase 4 applied by hand: the `planner` skill returned instructions only; its format and rules were followed.

## Traceability
- Inputs: `01_story.md`, `02_specs.md` (RG-ST38b-*, INV-ST38b-*, PROP-ST38b-*), `03_archi.md`; frame `.ctdd/cadre/04_plan.md` v4.1 § ST-38b (M, arbitrage moyenne, 296 min) and v4.2 (lane A, 2.5 h of session; ST-43 and ST-50 read this story).
- **Start condition**: none beyond `main` (ST-38a and ST-39 merged). `crates/agents/` and `agents_session.rs` are touched by no other open story at `e8bad62`; rebase on `main` before T-1 and re-read `agents_session.rs`.
- **Arbitrations that change code**: A-1 (the pilot-only `send`), A-3 (no `model` on launch), A-4 (transcript read), A-8 (slicing). The rest are defaults. A-6 (live contract run) gates the **merge of PR 2**, not its writing.
- Mutation testing is **suspended this sprint** (`AGENTS.md`): no task runs it; the catch-up covers `role.rs` and `wake.rs`. Every test asserts literal values and boundaries; each is tried against one broken variant and the PR says so ("wrong case tried").
- Estimates are human-scale. Sum of tasks: 600 min against 296 in the frame (+100%: the frame counted roles, resume and the push as one line each; the answer scan, the delivery tick, attach, the transcript read, `where` and the restart test were not itemised). Divided as agents work (at least 3) it is about 3.3 h against the 2.5 h of v4.2: if time is short, **PR 3 is the cut** (T-8 `where` and the live cases move to a follow-up) and ST-43 and ST-50 are not blocked by it.
- **Task status**: `state.json` holds the `tasks` map; the implementing agent updates it at the start and end of each task (`AGENTS.md`).
- Three PRs, each green by itself: **PR 1** (T-1 to T-4: roles, models, sandbox, port and adapter, nothing pushed), **PR 2** (T-5, T-6: resume, attach, push), **PR 3** (T-7, T-8: `where`, restart, live cases, documents).

## Technical context
- **Codebase**: `arbitre-agents` (new `role.rs`, `wake.rs`; edits to `launcher.rs`, `session.rs`, `adapters/claude_code.rs`), wiring (new `agents_role.rs`, `agents_wake.rs`; edits to `agents.rs`, `agents_session.rs`, `arbitre_item.rs`).
- **Stack**: Rust 2024, `proptest`, `SimLauncher`, `SimRepo`, fake `claude` binary and recorded fixtures for the adapter. **No new dependency, no new crate.**
- **Patterns**: pure rules plus thin wiring; record first, tool second; launch lock; `pilot_only`; add-only fields (`03_archi.md`).

## Pre-plan analysis

### Over-engineering detected
- A role table with history, a delete action, fallback models, several providers: not built (RG-30.5, ST-43).
- Automatic link by name or directory: not built (A-5); the pilot attaches.
- A push for a running or permission-blocked session (hooks answering prompts, injecting text): not built (no path, S7).
- A new loop thread or timer for delivery: not built; the existing 10 s tick.
- A generic message bus or per-session inbox: not built; one record kind `push`.
- A cache of declarations or of the transcript: not built (`ponytail:` on the tail read).
- Hooks on `grant`, `send-back`, `item.choose` to enqueue: not built; the scan.
- A screen: not built.

### Under-engineering detected
- ST-38a never ran against the real tool (no trusted scratch repo). This story adds three tool behaviours (resume, copy note, transcript) known only from S7's text and one local field read. A-6 is the mitigation; until then the live cases are `#[ignore]` and the adapter is proven by fixtures only (R-1).
- The launch lock is held for reads and writes, not across tool calls; a resume racing a launch is covered by the reservation (state `unknown` counts as live).
- Old answered gestures would be pushed on first run: the baseline (RG-ST38b-3.2).
- `session_stop` refuses a copy with an authorized gesture; the push must stop that session: it bypasses by design (RG-ST38b-3.5, matrix row 59).
- The input schema forbids extra properties: the `model` removal breaks callers; T-4 greps and updates the repository's own tests and docs.

### Risks
| # | Risk | Probability | Impact | Mitigation |
|---|------|-------------|--------|------------|
| R-1 | The tool's `--bg --resume` output or behaviour differs from S7 (wording of the copy note, flag handling) | Medium | wake fails or a link is missed | parse from S7 fixtures; unknown output = `resume_failed` and the session shown `unknown`, never a guessed link; A-6 run before PR 2 merges |
| R-2 | The transcript path or `message.model` changes | Medium | `model_effective` stays `unknown`, gap never flagged | fail-soft (None); watched row stays; one fixture; replaced by a documented field when the tool has one |
| R-3 | `claude stop` on an idle session also kills a human's attached terminal | Low | a pilot's terminal closes | stated ceiling (RG-ST38b-3.5); pushes exist only after the pilot answered a gesture or sent a message |
| R-4 | A delivery blocks the 10 s tick for up to 75 s | Medium | states age to `unknown` for the tick | `read_at` renewed after; test row 61; own thread if it hurts |
| R-5 | The answer scan reads every active gesture each tick | Low | store reads grow with the pile | only when the launcher can push; the pile is tens of items; measured in T-6 (`ponytail:`) |
| R-6 | Removing `model` from launch breaks scripts | Low | schema error | listed in `01_story.md`; T-4 updates repository callers |
| R-7 | A pushed duplicate after a crash | Low | the session reads a repeated notice | key at the end of the text (stated ceiling) |
| R-8 | `unknown` state hides a running session: resume refused, push waits forever | Medium | a reply waits until a poll resolves it | alert after `D_PUSH`; the read route serves it |

## Tasks

### T-1 : Role declarations and the model gap (pure)
- **Zone**: Core / Full. **Refs**: RG-ST38b-1.1 (validation), 1.2, 1.3, 1.4, 1.5; INV-ST38b-1 to 5; matrix rows 3, 4, 8, 9, 12 to 17.
- **Dependencies**: none.
- **Deliverable**: `crates/agents/src/role.rs`: `Declaration`, `validate_role`, `validate_model`, `validate_effort` (boundaries 1/32 and 1/64, no leading `-`, the five effort words), `assigned`, `effort_of`, `model_matches` (alias, full name, `[…]` suffix, hyphen boundary), `gap`, and the gap alert transition (entry only, as `alert_transition`); the four `Alert` variants in `session.rs`.
- **Completion**: literal tests for rows 3, 4, 8, 9, 12 to 17 at rule level; the matching table includes `sonnet` vs `claude-sonnetx-1` (no), `sonnet` vs `claude-sonnet` (yes), `claude-sonnet-5-5[1m]` (yes), `haiku` vs `claude-sonnet-5-5` (no), empty strings; proptest: for any assigned word, `model_matches(a, "claude-" + a + "-9")` holds and `model_matches(a, "claude-" + b + "-9")` fails for `b ≠ a` made of different words.
- **Effort**: M (60).

### T-2 : The port grows (resume, effective model) and the pure wake rules
- **Zone**: Core / Full. **Refs**: RG-ST38b-2.2 (steps 2 to 4), 2.3, 3.1 (key), 3.4, 3.5 (`plan_delivery`), 3.6 (retry); INV-ST38b-6 to 8; PROP-ST38b-2 to 4; matrix rows 20, 21, 23, 39 to 43, 47, 48, 54, 56, 57.
- **Dependencies**: none (parallel to T-1).
- **Deliverable**: `launcher.rs`: `resume`, `effective_model`, `Resumed`, `Capability::ReplyToBusy`, `Observation.session_id/cwd`; `SimLauncher`: `resume` (same, copy, refuse, untrusted by `Mode`), records `(reference, message)` and the state it had, scripted effective models; `wake.rs`: `check_resume`, `Link` codec, the `resuming` skip in `session::plan_poll`, `PushKey::of`, `push_text`, `plan_delivery`, `Retry` verdicts; the watched rows of `session.rs` (`SendReply` lacking, `ReplyToBusy` always, "identity after a resume" when `linked`); ids in `refusal.rs`.
- **Completion**: literal tests: `plan_delivery` for each of the six states; `check_resume` for each state and capability; the four texts verbatim, the 1000-character cut, the 500-character note cut, control characters stripped, always `OpenArbitre:`-first; key stable for equal input and different for a different `stamp`; the retry boundary at 599 s / 600 s and at 4 / 5 tries; the simulator tests: resume of a stopped entry keeps the reference, the copy mode gives a new one, a running entry is not resumed by the simulator's own rule (a copy), so tests can see the wrong call.
- **Effort**: L (90).

### T-3 : Claude Code adapter: resume, effective model, parsing
- **Zone**: Generic (adapter). **Refs**: RG-ST38b-2.3, 1.5; `03_archi.md` "Claude Code facts".
- **Dependencies**: T-2.
- **Deliverable**: `adapters/claude_code.rs`: `resume_args(reference, message)` (`--bg --resume <reference>` and the message positional, no other flag), `parse_resumed(stdout)` for the S7 wordings (`backgrounded · <short> · <name>` for the same reference, `started a copy as <short>` for a copy; unknown wording = error), `Launcher::resume`, `Launcher::effective_model` (the tail read of `<claude home>/projects/*/<tool_session>.jsonl`, last assistant line's `message.model`), capabilities `SendReply`, `Resume`, `ModelEffective` added, `parse_agents` reads `sessionId` and `cwd`; fixtures made from the S7 texts and from the field names read locally.
- **Completion**: argv asserted with a fake binary (no extra flag, message last, the reference exactly); both wordings, an unknown wording, a refusal text with `not trusted` (mapped as launch); the transcript fixture: last assistant model returned, a sidechain line and a `<synthetic>` line after it ignored (row 77), a non-assistant tail returns `None`, a missing file `None`, a 64 KB tail that cuts a line in half is skipped; `parse_agents` keeps entries without `sessionId` (`None`).
- **Effort**: M (80).

### T-4 : Roles and models at launch, sandbox inheritance (wiring) · PR 1
- **Zone**: Core / Full for the launch changes (by omission in the zones file), Generic for descriptors. **Refs**: RG-ST38b-1.1 to 1.6, 4.1; INV-ST38b-1 to 5, 9; matrix rows 1 to 11, 14 to 18, 63 to 67.
- **Dependencies**: T-1, T-2, T-3.
- **Deliverable**: `agents_role.rs` (`role set` pilot only, `role list`, the declaration reader); `agents_session.rs`: launch reads the declaration, drops `model`, validates the role word and the effort, stores `model_source`, `parent`, inherits the sandbox, raises `role undeclared`, the poll reads `effective_model` and `sessionId` and writes `model_effective`, `gap`, `tool_session` and the alert, `list` gets `model_source`, `model_gap`, `parent`; `agents.rs` descriptors and dispatch; every repository caller and doc that passed `model` updated (`grep`).
- **Completion**: rows above against a real store and `SimLauncher`: launch passes the role's model and effort; effort `max` leaves the declaration (compared byte for byte); input `model` rejected by the schema; undeclared role launches with no model, alert once, shown; phase refusal still first and writes no declaration read (row 18); gap alert once, again on re-entry, never on unknown; a pre-existing session record (fields absent) reads and is compared when it has a `model`; sandbox: omitted by a sandboxed proven session gives on, with `parent` stored; `session` catalogue lacks `role.set` (`pilot_only` check, as ST-39); `scripts/ci.sh` green.
- **Effort**: L (90).

### T-5 : Resume, unlinked, attach (wiring) · PR 2
- **Zone**: Core / Full. **Refs**: RG-ST38b-2.1, 2.2, 2.3, 2.4; INV-ST38b-6 to 8; matrix rows 19 to 38 and 74 to 76 (62 with T-6).
- **Dependencies**: T-4.
- **Deliverable**: `agents_wake.rs`: `resume` (the seven checks in order under the lock, the reservation by stored state `unknown` plus the `resuming` stamp that `plan_poll` skips for 120 s, the tool call outside the lock, restore on failure, link on a changed reference), `unlinked`, `attach`; `agents.rs` descriptors and dispatch.
- **Completion**: rows 19 to 37 against a real store, `SimLauncher`, `SimRepo`: same reference leaves no link and untouched gestures; a copy records one link and the gestures still name the same id (checked on the gesture records); every refusal id with the tool not called (counter on the simulator); a refused tool restores `stopped` (row 23); a poll during the tool call leaves `unknown` (row 76); two concurrent resumes at `N - 1` leave one winner (row 26, two tasks racing on the lock); phase check reuses `launch_allowed` (row 27, a chantier without record not gated); attach: candidates only by `cwd`, claimed reference refused, unknown reference refused, state cleared; the pilot-only actions absent from the sessions' catalogue.
- **Effort**: L (90).

### T-6 : The answer scan, `send`, `push list`, delivery · PR 2
- **Zone**: Core / Full. **Refs**: RG-ST38b-3.1 to 3.8, 2.5 (pushes); PROP-ST38b-1 to 4; matrix rows 39 to 62.
- **Dependencies**: T-5.
- **Deliverable**: `agents_wake.rs`: the scan (reading of `Active` and `Done` gestures whose carrier is an unreleased session, baseline record, keyed insert), `send`, `push list` (filtered by the proven caller, text for the pilot only), the delivery tick (oldest pending, the checks (copy, phase, cap) first, then `plan_delivery`, the fresh read before the stop, `launcher.stop` directly, `resume` with the text, outcome, retries, the two alerts, the second read of the tool to renew `read_at`), called from `agents.session.refresh` after the poll's write and only when the launcher has the three capabilities.
- **Completion**: rows 39 to 62 and 72, 73: every state of the carrier (row 40 on a `Done` gesture with `chosen`); the **wrong case**: a simulator that reports `active` at the fresh read after `inactive` was stored, asserting `stop` was not called (PROP-ST38b-2); two sessions and the answer to A, B's records and the simulator's call log untouched (PROP-ST38b-1); a launcher without `SendReply` produces no push records and the same `agents.reply` output as before (compared to a recorded reading); baseline: three old answers `skipped`, the fourth `pending`; same answer scanned ten times, one record; tool failure five times, `failed` and one alert; clock at 599 s and 600 s; a copy answer to the wake records the link and `via copy`; the row-59 stop is not refused by `copy_in_use`; `read_at` renewed after a slow wake (row 61, via a clock the simulator advances during `resume`); a process rebuilt on the same store keeps pending pushes (row 62).
- **Effort**: L (100).

### T-7 : Where were we · PR 3
- **Zone**: Supporting / Std. **Refs**: RG-ST38b-5.1; INV-ST38b-10; matrix rows 68 to 71.
- **Dependencies**: none (parallel to T-5, T-6; kept in PR 3 for size).
- **Deliverable**: `arbitre.item.where` in `arbitre_item.rs` (read-only, same reading as `arbitre.item.list`, `waiting_pilot`, order, counts); descriptor; catalogue parity test (CLI and tool server).
- **Completion**: rows 68 to 71 against a real store with items of every status and recipient; no `done` or `deleted` row ever (a property over generated piles); order literal.
- **Effort**: S (40).

### T-8 : End to end, live cases, documents · PR 3
- **Zone**: Generic. **Refs**: all.
- **Dependencies**: T-6, T-7.
- **Deliverable**: `crates/cli/tests/agents_wake.rs`: the binary against the store with `SimLauncher`: restart (process dropped and rebuilt) with a stopped session, a link, two pending pushes and a role (rows 38, 62, 70); the whole chain (go given in a second process, the loop tick delivers) once. `agents_session_live.rs`: `#[ignore]` cases (A-6): resume of a stopped session (same reference or copy), the positional message form, `--name` and settings kept by a copy, `--bg` with sandbox, the transcript read, `stop` on an idle session; results recorded in `s7_replay.md`-style notes in `docs/decisions/ST-38b-resume-push.md`. The decision document (the why: identity versus reference, notice not truth, scan not hook, idle-only, no `copy_in_use`, effective model source, ST-50 notes). `CONTRIBUTING.md`: ids, records, actions, glossary (`role declaration`, `link`, `push`, `carrier`, `wake`). The list of pilot actions for the interface fiche.
- **Completion**: `scripts/ci.sh` green; the live cases run by hand once if A-6 is answered yes and their results pasted in the PR body; the PR body states the wrong cases tried and where the trade-offs are.
- **Effort**: M (80).

## Execution order

```
PR 1:  T-1 ──┐
       T-2 ──┼─→ T-3 ──→ T-4
PR 2:  T-4 → T-5 → T-6                      (merge after A-6 run)
PR 3:  T-7 (parallel) , T-6 → T-8
```

## C-TDD invariants to verify after implementation

| Invariant / Property | Tasks | Verification |
|---|---|---|
| INV-ST38b-1 | T-1, T-4 | rows 1 to 5; catalogue test (`pilot_only`) |
| INV-ST38b-2 | T-4 | rows 6, 7 |
| INV-ST38b-3 | T-1, T-4 | rows 12 to 17 |
| INV-ST38b-4 | T-4 | row 8 (declaration unchanged) |
| INV-ST38b-5 | T-4 | row 10 |
| INV-ST38b-6 | T-2, T-5 | rows 19, 20, 32 to 35 (gesture records unchanged) |
| INV-ST38b-7 | T-2, T-5 | rows 21, 36 (tool call counter 0) |
| INV-ST38b-8 | T-5, T-6 | rows 25 to 29, 58 |
| INV-ST38b-9 | T-4 | rows 63 to 67 |
| INV-ST38b-10 | T-7 | rows 68 to 71, property over piles |
| PROP-ST38b-1 | T-6 | row 45, row 50, call log of the simulator |
| PROP-ST38b-2 | T-2, T-6 | rows 41 to 44 (wrong case: busy at the fresh read) |
| PROP-ST38b-3 | T-2, T-6, T-8 | rows 47 to 49, 62 |
| PROP-ST38b-4 | T-2, T-6 | rows 56, 57 |
