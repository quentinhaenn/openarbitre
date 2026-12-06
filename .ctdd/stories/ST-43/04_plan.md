# Implementation plan: ST-43, Seeing usage limits coming, and work that goes on without me (v2)

v2 folds DA iteration 1 (`05_da_review.md`): F-1 (reopen on the same key), F-2 (kind sanitised before it reaches a pushed text), F-3 (event of the session that was rejected, scope only for exposure and `decide`), F-4 (existing watched-rules tests change), F-5 to F-7 as notes.

Phase 4 applied by hand: the `planner` skill returned instructions only; its format and rules were followed.

## Traceability
- Inputs: `01_story.md`, `02_specs.md` (RG-ST43-*, INV-ST43-*, PROP-ST43-*), `03_archi.md`; frame `.ctdd/cadre/04_plan.md` § ST-43 (M, arbitrage moyenne, 296 min) and v4.2 (lane A, 2.5 h of session; part of V1 by Q-G5-2).
- **Start condition**: **ST-38b merged** (its `role.rs`, `wake.rs`, `agents_role.rs`, `agents_wake.rs`, the transcript tail read, `model_matches`, `links`, push and `plan_delivery`). Today they exist only on `origin/st-38b/story` as documents. Every task re-reads the merged code first; names below are ST-38b's designed names and are corrected at T-1 if they moved. Rebase on `main` before T-1.
- **Arbitrations that change code**: A-1 (no forecast, events only), A-2 (switch only on a model-scoped limit), A-3 (derived wait), A-6 (module-origin wake push), A-7 (slicing). A-5 (live run) gates the **merge of PR 2** and the **capability** of PR 3, not their writing.
- Mutation testing is **suspended this sprint** (`AGENTS.md`): no task runs it; the catch-up covers `crates/agents/src/limit.rs`. Every test asserts literal values and boundaries; each is tried against one broken variant and the PR says so ("wrong case tried").
- Estimates are human-scale. Sum of tasks: 530 min against 296 in the frame (+79%: the frame counted "limits and fallback" as one line; the event read, the wake with backoff and cancel, the switch execution, the consumption view and the restart test were not itemised). Divided as agents work (at least 3) about 3 h against the 2.5 h of v4.2. If short, **PR 3 is the cut** (fallbacks are the exception path, T-6 is behind a capability that stays off until the live run); PR 1 and PR 2 are the V1 value.
- **Task status**: `state.json` holds the `tasks` map; the implementing agent updates it at the start and end of each task (`AGENTS.md`).
- Three PRs, each green by itself: **PR 1** (T-1 to T-4: read, store, alert, view; nothing woken), **PR 2** (T-5: wake at the lift), **PR 3** (T-6, T-7: fallbacks and switch, restart, live cases, documents).

## Technical context
- **Codebase**: `arbitre-agents` (new `limit.rs`; edits to `launcher.rs`, `session.rs`, `role.rs`, `adapters/claude_code.rs`), wiring (new `agents_limit.rs`; edits to `agents.rs`, `agents_session.rs`, `agents_role.rs`, `agents_wake.rs`).
- **Stack**: Rust 2024, `proptest`, `SimLauncher`, fake claude home with recorded fixtures. **No new dependency, no new crate.**
- **Patterns**: pure rules plus thin wiring; record first, tool second; launch lock; the refresh loop is the only timer; the push is the only delivery path; add-only fields (`03_archi.md`).

## Pre-plan analysis

### Over-engineering detected
- A consumption estimator, a ceiling learned from past hits, a pilot-declared budget, a percentage: not built (A-1; the tool gives no ceiling).
- A `State::WaitingLimit` variant touching every `match`: not built (derived, A-3).
- A scheduler or timer thread for the lift: not built; the 10 s poll compares the clock.
- A second delivery route for the wake: not built; push kind `Limit` on ST-38b's route.
- Several providers, keys, cross-provider fallback: not built (RG-30.5); one provider value.
- A return to the main model, task boundaries: not built (A-4).
- Parsing the human limit text or its local time: not built; the epoch field only.
- A screen: not built.

### Under-engineering detected
- The only source of a limit is an undocumented transcript line; no documented hook or field. Mitigation: parse strictly (five fields), fail soft, fixtures from the 12 real lines, and a watched rule if a launcher lacks `LimitFacts`.
- The 12 samples are interactive-session lines; the `--bg` behaviour (turn ends? state shown?) is unmeasured: R-1, A-5.
- The wake needs ST-38b's stop-then-resume, never exercised against the real tool either (ST-38b A-6).
- A rejection and the tool's own retry can overlap (the session still `active` with an open event): rule 1.5 shows both and the module does nothing until the poll closes it.
- A restart during a wait: covered by "stop without the pilot's action keeps the event open" (rule 2.3) and the restart property.
- Clock skew between the machine and the tool's `resetsAt`: the margin and backoff absorb a minute; a wake before the real lift is a `rejected_again` and costs one try of three.

### Risks
| # | Risk | Probability | Impact | Mitigation |
|---|------|-------------|--------|------------|
| R-1 | A `--bg` session at a limit does not end its turn (the tool retries or sits `busy`), or `agents --json` shows an unexpected state | Medium | event opens late or never; the wake finds the session busy and waits | detection reads the transcript for `active` too; push waits idle-only; A-5 live run before PR 2 merges |
| R-2 | The transcript line changes name or shape | Medium | no event, session looks merely idle (today's situation) | strict parse, fixtures, watched rule; no worse than before the story |
| R-3 | A model-specific kind exists with a name other than `seven_day_<word>` | Medium | treated as `Account`: wait, no switch (safe) | table is one function; add a line when seen |
| R-4 | A woken session is rejected at once (clock, partial lift) | Medium | wasted wake, three tries then alert | backoff, `K_WAKES`, new event on a new `resets_at` |
| R-5 | The switch loses the saved settings (deposits unverified, sandbox dropped) | Medium | a session unsandboxed after a switch | capability off until the live run shows the flags are re-passed; ST-38b watched rule "identity after a resume"; a sandboxed session may not become unsandboxed (ST-38a rule), asserted at T-6 |
| R-6 | Waking disconnects a human attached to an idle session in a terminal | Low | the pilot's terminal closes | ST-38b stated ceiling; the alert already told the pilot the session waits |
| R-7 | `tokens` in the job file is not what it seems (reset on resume, includes cache) | Medium | misleading count | label "as the tool counts it", never a ratio; `unknown` when unreadable |
| R-8 | ST-38b changes names before merge | Medium | rework in T-2, T-5, T-6 | start condition; re-read first |
| R-9 | Resume-on-another-model re-bills the whole conversation (cache miss) | Medium | cost spike on a switch | stated in the alert text and `docs/decisions/ST-43-limits.md`; the pilot chooses fallbacks knowingly |

## Tasks

### T-1 : Limit rules (pure)
- **Zone**: Core / Full. **Refs**: RG-ST43-1.1, 1.2, 1.3, 1.6 (transition), 2.1/2.2 (`wake_due`), 3.2 (`decide`); INV-ST43-1, 2, 3; PROP-ST43-1 (rule level), 3, 4; matrix rows 1, 5 to 9, 12, 13, 18, 19, 23 to 25, 34 to 40, 45.
- **Dependencies**: none (ST-38b merged for `model_matches`).
- **Deliverable**: `crates/agents/src/limit.rs`: `LimitFact`, `parse_limit` (last conversation line, five-field rule, sidechain and non-conversation lines skipped, 8-day and 1-hour bounds), `scope_of` (table), `event_key`, `Decision`, `decide`, `wake_due` (margin at 60 s inclusive, backoff 300 s, 3 wakes), `EventStatus`, the alert transition; `Alert::{LimitReached, LimitNotLifting}` in `session.rs`.
- **Completion**: literal tests from the fixtures' real values (`resetsAt` 1796528400, kind `five_hour`); boundary tests at 59 s / 60 s, 3rd / 4th wake, 8 days; `proptest`: `decide` returns `Switch(m)` only with `m ∈ fallbacks`, `m ∉ tried`, scope `Model`, capability present, for generated lists; `parse_limit` is `None` for each of the five fields removed or mistyped one by one, and for kinds `Five Hour`, one with a newline, one of 33 characters; the reopen-on-same-key transition (rows 7c, 23) is a pure function tested here.
- **Effort**: M (70).

### T-2 : The port grows (limit facts, consumption, resume on a model) and the simulator
- **Zone**: Core / Full. **Refs**: RG-ST43-1.4 (`Read`), 3.3 (`resume_on`), 3.6, 4.2, 4.3; INV-ST43-4; matrix rows 4, 29, 39, 51, 53.
- **Dependencies**: T-1.
- **Deliverable**: `launcher.rs`: `Capability::{LimitFacts, LimitCeiling, ResumeWithModel}`, `limit_event`, `consumption`, `resume_on`; `SimLauncher` scripts a fact per poll (`Read::Ok(Some/None)`, `Unread`), tokens, a resume on a model (same, copy, refuse); `session.rs` `watched_rules` three rows; `refusal.rs` `fallbacks_invalid`.
- **Completion**: simulator unit tests (scripted sequence read in order); `watched_rules` literal output for a launcher with only `LimitFacts`; `crates/agents/tests/session.rs` `a_missing_capability_marks_its_rule_watched_with_a_reason` and `crates/cli/tests/agents_session.rs` (watched strings) are updated: every launcher lacking the three new capabilities now lists three more rows, so their literal expectations change in this task.
- **Effort**: M (60).

### T-3 : Claude Code adapter: limit fact and consumption
- **Zone**: Gen (as ST-38b: fixture-proven). **Refs**: RG-ST43-1.1, 4.2; INV-ST43-1, 8; rows 1, 3 to 9, 46 to 49.
- **Dependencies**: T-2.
- **Deliverable**: `adapters/claude_code.rs`: `limit_event` over ST-38b's tail helper (found by `tool_session` under `<claude home>/projects/*/<id>.jsonl`), `consumption` (integer `tokens` of `jobs/<tool_ref>/state.json`), capabilities add `LimitFacts` only; fixtures `rejected_five_hour.jsonl`, `rejected_seven_day.jsonl`, `rejected_sidechain_last.jsonl`, `not_rejected_tail.jsonl`, `job_state_tokens.json` made from the real lines with only the structure and the numbers kept (no conversation text, session ids replaced).
- **Completion**: row 1 with the real `quotaLimits` object returns `kind = five_hour`, `resets_at_s = 1796528400`; the weekly one returns `seven_day`; a truncated last line (cut by the 64 KB window) is `Unread`/`None`, not a panic; tokens `-5`, `"12"`, `1.5`, missing, absent file → `None`.
- **Effort**: M (60).

### T-4 : Detect, store, alert, show (wiring) · PR 1
- **Zone**: Core / Full (store, alert, stop cancel), Supporting (view). **Refs**: RG-ST43-1.2, 1.4, 1.5, 1.6, 1.7, 2.3, 4.1, 4.2; INV-ST43-2, 4, 7; PROP-ST43-1, 2, 5 (cancel part), 6, 7; rows 1 to 16, 21, 46 to 53.
- **Dependencies**: T-1, T-2, T-3.
- **Deliverable**: `agents_limit.rs`: `scan` called from `agents.session.refresh` after the poll's write (reads `limit_event` for the sessions the poll read the transcript of, writes the event under the lock, closes, alerts once), `agents.limits.show` (open, read-only: provider, ceiling `unknown`, events last 10, `waiting`, `exposed`, consumption per session and role labelled, watched rules), `session list` columns `limit`; `session_stop` cancels the open event and skips its pending limit push; descriptor in `agents.rs`.
- **Completion**: store-level tests with `SimLauncher` and a fake claude home for rows 1 to 4, 10 to 16, 21, 46 to 53, with literal outputs; the restart row drops and rebuilds the process on the same store; a test proves an `Unread` poll leaves an open event open (PROP-ST43-2).
- **Effort**: L (100).

### T-5 : Wake at the lift · PR 2
- **Zone**: Core / Full. **Refs**: RG-ST43-2.1, 2.2, 2.4; PROP-ST43-3, 5; INV-ST43-7; rows 17 to 29.
- **Dependencies**: T-4; ST-38b push and `plan_delivery` merged.
- **Deliverable**: in `agents_limit.rs`: the tick creates one `Limit` push when `wake_due`, copies delivery outcomes into `wakes`, sets `rejected_again`, `failed` after three, the alert `limit not lifting`, cancels on an ended or released chantier; `PushKind::Limit` and its `push_text` in `wake.rs`.
- **Completion**: simulated clock tests at 59 s, 60 s, backoff, third wake; the stopped-session wake (restart case); the pilot-stopped case never produces a push; the busy-at-lift case leaves the push pending until idle; the text starts with `OpenArbitre:` and ends with the key. A test pins the order inside one poll (DA F-10): a rejection read in the poll that would copy the wake outcome reopens the event with `rejected_again`. **Merge gate**: A-5 live run done (a real session rejected, or a fixture the live run confirms) or the PR states it unrun and the wake stays behind `ResumeStopped` capability as ST-38b.
- **Effort**: L (90).

### T-6 : Fallbacks and the switch · PR 3
- **Zone**: Core / Full. **Refs**: RG-ST43-3.1, 3.3, 3.4, 3.5, 3.6; INV-ST43-5, 6; PROP-ST43-4; rows 30 to 45.
- **Dependencies**: T-5; ST-38b `role.rs`, `agents_role.rs`, `links` merged.
- **Deliverable**: `role.rs` `fallbacks` (validation: count, distinct, not the model, model syntax) and `agents.role.set/list`; the scan calls `decide`; on `Switch(m)`: reservation, `resume_on`, link, `switches`, `model_source = fallback`, event closed, `model_running` column; the gap comparison reads the session's current `model`; a sandboxed session stays sandboxed after a switch (the call passes the saved flags through the adapter; with the capability off the whole path is `Wait`).
- **Completion**: simulator tests for rows 30 to 45 with literal values; row 41 asserts link, `switches`, `model_source`, no gap alert, role record untouched; row 42 refuses a busy session; row 43 restores state; the capability-off test shows every decision is `Wait` and the watched row appears.
- **Effort**: L (90).

### T-7 : End to end, live cases, documents · PR 3
- **Zone**: Supporting. **Refs**: PROP-ST43-7; rows 16, 20, 28; A-5.
- **Dependencies**: T-6.
- **Deliverable**: `crates/cli/tests/agents_limit.rs` end to end (rejected session, one alert, restart, lift, wake, closed; with fallbacks and a model-scoped fact: switch); `#[ignore = "ST-43 A-5 live run"]` cases in `agents_session_live.rs` (a `--bg` session at a limit: does the turn end, what `agents --json` shows, does `--bg --resume <id> --model m <saved flags>` keep settings and sandbox); `docs/decisions/ST-43-limits.md` (the facts table of `03_archi.md`, the why of each departure, the cost of a switch); `CONTRIBUTING.md` (ids, records, glossary, action); `GREYED.overview` text unchanged, a note in the PR for the interface story.
- **Completion**: `scripts/ci.sh` green; the live cases compile and are ignored with their reason and story id; the PR body lists the A-5 outcome or says it is unrun.
- **Effort**: M (60).

## Order of execution

```
T-1 → T-2 → T-3 → T-4  [PR 1]
                   ↓
                  T-5  [PR 2, gated by A-5]
                   ↓
                  T-6 → T-7  [PR 3, the cut if time is short]
```

## C-TDD invariants and properties to check after implementation

| Invariant / Property | Task(s) | Verification |
|---|---|---|
| INV-ST43-1 | T-1, T-3 | one removed or mistyped field at a time on real fixtures → `None` |
| INV-ST43-2 | T-1, T-4 | same fact twice, one record, literal key |
| INV-ST43-3 | T-1 | table test plus `proptest` over random kinds: unknown → `Account` |
| INV-ST43-4 | T-4 | `State` unchanged; list row carries `limit` |
| INV-ST43-5 | T-6 | stored invalid list read as empty |
| INV-ST43-6 | T-6 | role record bytes unchanged after a switch |
| INV-ST43-7 | T-4, T-5 | stop then scan: event `cancelled`, no push |
| INV-ST43-8 | T-3, T-4 | tokens variants → integer or `unknown` |
| PROP-ST43-1 | T-1, T-4 | N polls, one alert |
| PROP-ST43-2 | T-4 | `Unread` leaves open |
| PROP-ST43-3 | T-1, T-5 | simulated clock, wakes bounded and spaced |
| PROP-ST43-4 | T-1, T-6 | `proptest` on `decide` |
| PROP-ST43-5 | T-5 | stopped by pilot never woken |
| PROP-ST43-6 | T-4 | no estimate key with unknown ceiling |
| PROP-ST43-7 | T-4, T-7 | restart on the same store |
