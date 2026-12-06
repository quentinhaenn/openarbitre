# Devil's Advocate review: ST-43, Seeing usage limits coming, and work that goes on without me

Phase 5 applied by hand: the `devil-advocate` skill returned instructions only; its 7 axes and severities were followed. Same author as phases 1 to 4 (one agent session), so the review is anchored on the design; the findings below were found by re-reading specs against the 12 real limit lines and the ST-38b/ST-38a code and tests, not by re-reading the plan's own claims. Code read to check: `crates/agents/src/{session,launcher}.rs`, `crates/agents/tests/session.rs`, `crates/cli/tests/agents_session.rs`, `adapters/claude_code.rs`; ST-38b specs and archi from `origin/st-38b/story`.

## Iteration 1 (specs v1, plan v1): BLOCKED

### [BLOCKING] F-1 : A wake closes the event it must be able to reopen
- **Axis**: Cohérence. **Source**: specs RG-ST43-1.2 (same fact read again creates nothing), 1.4 (an event closes when the session's last line is no longer the rejection), 2.2 ("a delivered push while the event is still the session's last fact at the next poll means the limit had not lifted"). **Tasks**: T-1, T-4, T-5.
- **Description**: the wake is a pushed notice, which becomes a conversation line after the rejection, so by RG-ST43-1.4 the event closes at the next poll. A renewed rejection then carries the same key (same kind, same `resetsAt`), and RG-ST43-1.2 says a known key creates nothing. RG-ST43-2.2's "still the last fact" can therefore never be observed.
- **Proof**: matrix rows 23 and 24 (`rejected_again`, third failed wake) cannot be produced by the specified rules: after wake 1 the event is `closed` and the repeated fact is ignored, so `wakes` never reaches 3 and "limit not lifting" never fires; the module would also sit with a closed event and an idle, rejected session (the very situation of 2026-12-06).

### [MAJOR] F-2 : The limit kind from the transcript goes into a pushed prompt
- **Axis**: Sécurité & intégrité. **Source**: specs RG-ST43-2.1 (text `…(<kind>)…`), RG-ST43-1.1 (`kind` = `rateLimitType`, any non-empty string); ST-38b RG-ST38b-3.4 (a pushed text is one line, starts with `OpenArbitre:`, control characters stripped). **Tasks**: T-1, T-3, T-5.
- **Description**: `kind` is free text from an undocumented file and is put in a text delivered to a session as a prompt, and in an event key. A line with a crafted kind (the transcript sits in `~/.claude/projects`; the sandbox of S7 Q3 forbids `$HOME` writes but a non-sandboxed session may write there) injects text into another session's prompt.
- **Proof**: INV-ST43-1 says only that the five fields are "valid"; no rule bounds the content of `kind`. The agents' own rule (frame RG-25.6, ST-38b A-1: no session steers another) is bypassed by the transcript route.

### [MAJOR] F-3 : Scope contradicts "the session was rejected"
- **Axis**: Cohérence, Edge cases. **Source**: specs RG-ST43-1.3 (a `Model(w)` event "applies to a session iff `model_matches(w, model in use)`"), matrix rows 14 and 40. **Tasks**: T-1, T-4, T-6.
- **Description**: an event is created from the session's own transcript, which means that session was rejected. Row 14 says that when its model does not match `w` the event "stays" yet the session is "not blocked by it"; row 40 says `Wait` is "not reached: event not applicable". The session shows an open event or it does not; both rows cannot hold, and `waiting_limit` (RG-ST43-1.5) is undefined for it.
- **Proof**: a subagent running another model, or the effective model unknown (ST-38b says "unknown stays unknown"), produces exactly this case; the rules give no single outcome.

### [MAJOR] F-4 : Adding watched rules breaks existing tests the plan says stay unchanged
- **Axis**: Régressions. **Source**: plan T-2 completion ("existing tests unchanged"), specs RG-ST43-4.3 (three new rows in `watched_rules`); code `crates/agents/tests/session.rs` `a_missing_capability_marks_its_rule_watched_with_a_reason` (asserts the rule lists for given capability sets) and `crates/cli/tests/agents_session.rs` (asserts watched strings on the session list). **Tasks**: T-2.
- **Description**: `watched_rules` lists a row for every capability a launcher lacks. Every existing launcher (the simulator, the adapter) lacks the three new capabilities, so their output gains three rows.
- **Proof**: the first test compares the list literally; it fails after T-2 as planned.

### [MINOR] F-5 : Fields stored and read by nothing
- **Axis**: Over/Under-engineering. **Source**: specs RG-ST43-1.1, 1.2 (`overage_blocked`, `tool_fallback_available`). **Tasks**: T-1, T-3.
- **Description**: no rule uses either field; the store and view would carry them for a reader that does not exist (the story's own rule: no field for a value nothing reads).

### [MINOR] F-6 : An alert for a limit already lifted
- **Axis**: Edge cases. **Source**: specs RG-ST43-1.6 (one alert on creation), RG-ST43-1.1 (`resetsAt` may be at most 1 h in the past). **Tasks**: T-4.
- **Description**: a rejection read late (the poll was down, a restart) with a past lift time raises "limit reached until <past time>", a noise the pilot cannot act on.

### [MINOR] F-7 : A stop outside OpenArbitre is not seen as the pilot's intent
- **Axis**: Edge cases. **Source**: specs RG-ST43-2.3, story AC-2.3. **Tasks**: T-4, T-5.
- **Description**: `claude stop` typed in a terminal produces a `stopped` session with an open event; it is woken at the lift. The rule distinguishes only the OpenArbitre stop action. This is a stated ceiling, not a bug, but it is not stated.

### [MINOR] F-8 : Wakes are serial; many sessions wake over many ticks
- **Axis**: Edge cases. **Source**: ST-38b RG-ST38b-3.5 (one delivery per tick, up to 75 s). **Tasks**: T-5.
- **Description**: ten sessions limited together wake one after another (about 10 to 13 minutes in the worst case). Not wrong; the lift moment is not simultaneous for the sessions.

### [MINOR] F-9 : The limits view is open to proven sessions
- **Axis**: Sécurité & intégrité. **Source**: specs RG-ST43-4.1 ("every caller"); ST-38b RG-ST38b-3.3 (a proven session sees only its own pushes). **Tasks**: T-4.
- **Description**: events and token counts of every session are readable by any session. The content is limited (ids, kinds, times, counts), but it differs from ST-38b's stance on cross-session data.

## Axes sans faille détectée
- Complétude (iteration 1): every RG and INV/PROP of SPEC-US-31 has a task (RG-31.1 degraded and 31.2 departures stated, each in `arbitrations.md`); no orphan rule.
- Cas d'erreur: unreadable transcript, unreadable job file, tool refusal at the switch, missing capability and refused checks at the wake each have a row.

## Recommendation
Return to the Specificateur and Planner for F-1 to F-4 (BLOCKING and MAJOR). F-5 to F-9 as notes in the revision.

## Iteration 2 (specs v2, plan v2): PASSE AVEC RÉSERVES

Changes read against the findings:
- F-1: RG-ST43-1.2 now reopens an event on the same key when it has at least one wake (outcome `rejected_again`), RG-ST43-1.4 states that the wake's notice closes the event, RG-ST43-2.2 keys on the reopen; matrix rows 7c and 23. A closed event with no wake ignores a repeated line. Resolved.
- F-2: kind restricted to `[a-z0-9_]{1,32}` in `parse_limit` (INV-ST43-1), tests in T-1 for `Five Hour`, a newline and 33 characters; the key is a digest. Resolved.
- F-3: an event belongs to the session whose transcript carries it; the scope matters only for exposure and `decide` (rows 14, 40 rewritten). Resolved.
- F-4: T-2 now lists the two tests that change. Resolved.
- F-5: both fields dropped from the fact, record and store layout. Resolved.
- F-6: alert only when the lift is in the future (row 7b). Resolved.
- F-7 to F-9: kept as stated ceilings (below).

### [MINOR] F-10 : The reopen rule counts a wake as "delivered" from the outcome copied at the next poll
- **Axis**: Cohérence. **Source**: specs RG-ST43-2.1 (`wakes` gains `{at, outcome: pending}`, outcome copied at the next poll), RG-ST43-1.2 (reopen iff at least one wake). **Tasks**: T-5.
- **Description**: a rejection read in the same poll that would copy the outcome sees `wakes ≥ 1` with outcome `pending`; the reopen rule applies (it only needs the wake to exist), which is the intended reading, but the text does not say the order inside a poll. T-5 pins it with a test at that poll.

### [MINOR] F-11 : Stated ceilings to carry into `docs/decisions/ST-43-limits.md`
- **Source**: F-7, F-8, F-9; plan R-6, R-9. A `claude stop` typed by hand is not the pilot's cancel; wakes are serial; the view shows other sessions' ids and counts; a wake or a switch can disconnect an attached terminal or re-bill the conversation. T-7 writes them.

### Axes sans faille détectée (iteration 2)
- Sécurité: the only text pushed is fixed except one validated word; the module's wake is origin `limit`, creating no new path for a session to steer another (A-6 asks the pilot to accept the module-origin push).
- Régressions: ST-38b's stored fields and actions are extended add-only; the one tested output that changes is named.

Verdict: **PASSE AVEC RÉSERVES**; no iteration 3. Reservations F-10, F-11 accepted.
