# Devil's Advocate review: ST-70, Session states as the wireframe lists them

Phase 5 run by the writing session as a separate adversarial pass (the `devil-advocate` skill loaded; its 7 axes and severities followed). It is not an independent reader: the verdict is the author's best attack against the code, to be re-read by Quentin or the reviewer. Code read at `8b3341d`: `crates/cli/src/wiring/{agents,agents_session}.rs` (`deposit`, `caller`, `session_list`, `recs_now`), `crates/agents/src/adapters/claude_code.rs`, `crates/web/ui/src/{model.ts,screens/Sessions.tsx}`, `agents_pilot.rs` `send_back_gesture`.

## Iteration 1 (specs v1, plan v1): PASSE AVEC RÉSERVES

### [MAJOR] F-1 : An unproven caller can put a wait on someone else's session
- **Axe**: Sécurité & intégrité. **Source**: RG-ST70-2.1 ("empty `session` for an unproven caller"); `agents.rs` `deposit` (`("session", ctx.caller.clone().unwrap_or_default())`, `("verified", ...)` as two separate fields); `agents_session.rs` `caller` / `caller_with` (the caller is the *claimed* id, proof checked apart). **Tasks**: T-3.
- **Description**: the `session` field holds the id the caller claims, proven or not; `verified` says whether the token matched. The specs assume an unproven deposit has an empty `session`, so it counts for nobody. It does not: a caller that claims session `a` without its token writes `session = a`, `verified = 0`.
- **Proof**: with the rule as written, such a deposit turns `a` into `waiting_answer`. Display only (INV-ST70-3 holds, nothing is authorized), but it makes the "Waiting for you" filter and the later notification forgeable, and matrix row 10 tests the wrong premise (empty `session`).

### [MAJOR] F-2 : Silent on a long tool run (false positive) is not stated
- **Axe**: Edge cases. **Source**: RG-ST70-3.1; 01_story US-3 ("should be working"); A-1 cost paragraph. **Tasks**: T-2, T-3.
- **Description**: a session that runs one long command (a 40 minute build) writes nothing to its transcript until the command returns, so `active` plus a stale transcript is shown `silent` although it works. The specs call the transcript "the one record of the tool's activity" without stating this case; no matrix row covers it, and the UI line "No sign of life" would be false.
- **Proof**: the transcript is written per message, not per second; the claim in RG-ST70-3.1 is stronger than the source supports.

### [MINOR] F-3 : Time source of the age
- **Axe**: Edge cases. **Source**: RG-ST70-3.1 (age = now minus mtime), `session_list` (`ctx.clock.now()`), CONTRIBUTING "Pinned time `ARBITRE_TEST_NOW`". **Tasks**: T-3.
- **Description**: the clock may be pinned in tests while mtime is the real file time; ages computed across the two are meaningless. Row 11 does not say how the fixture is dated.

### [MINOR] F-4 : Plan effort sum is wrong
- **Axe**: Complétude. **Source**: `04_plan.md` Traceability ("270 min"): tasks sum to 230 (40+30+60+20+60+20).

### [MINOR] F-5 : Name clash with `waiting`
- **Axe**: Cohérence. **Source**: `session_list` already computes `waiting = self.pending_replies(...)` (pushes not yet delivered); `gestures` has a row field `waiting` (who deposited). **Tasks**: T-3.
- **Description**: a third "waiting" in the same function invites a mix-up between undelivered pilot messages and pending asks.

## Axes sans faille détectée
- Complétude: every RG, INV and PROP maps to a task and a matrix row (RG-1.1 T-1; 2.1 T-3; 3.1 T-2/T-3; 4.1 T-5; INV-3 row 12).
- Régressions: add-only fields, `State`, `live`, the cap, `refresh` and the orchestrator untouched; the UI falls back without `shown` (row 14).
- Over/under-engineering: no new variant, port, record or setting; one read per list.
- Cohérence with #212: the only `crates/agents/` file is `adapters/claude_code.rs`, absent from #212's file list (checked with `gh pr view 212`).

## Applied (iteration 2)
- F-1: RG-ST70-2.1 now requires `verified = 1`; matrix row 10 replaced by "claimed id, `verified` 0: no ask" and a test in T-3; plan wrong case added.
- F-2: RG-ST70-3.1 states the false positive and the ceiling; matrix row 11b; arbitration A-1 cost names it; the UI wording is "No sign of activity for N min" (activity in the transcript, not life).
- F-3: T-3 dates the transcript fixture from the context clock (`set_modified` relative to the pinned now).
- F-4: sum corrected to 230. F-5: the new function is named `asks`, the field `ask`; the existing `waiting` is not reused.

Verdict after changes: PASSE AVEC RÉSERVES (reserve: F-2 stays a stated ceiling, decided by A-1 for Quentin).

---

# Iteration 2: independent read (a session that did not write the story), specs v1 / plan v1 → v2

Read against `8b3341d` and the `#212` branch (`gh pr view 212`, plus `ST-43/04_plan.md` on it), frame 03a (PNG), `jargon.md`, `notifications.md`, and a real `~/.claude/projects` tree. Iteration 1 is input, not verdict: its F-1 to F-5 were re-checked against the code and hold; its fixes are kept. Iteration 1's F-5 said the existing `waiting` in `session_list` was a name clash; the other `waiting()` (`agents.rs`) is the helper F-8 below reuses.

## Verdict: PASSE AVEC RÉSERVES

The `verified` filter and the "pending" rule are right. The transcript glob is the real layout. The design has one false assumption about its signal (sub-agents), one layering shortcut, one duplicated reader, and a wrong collision picture with #212. No blocking finding; five major.

## Checked and found right
- **`verified` filter** (`agents.rs:1026-1027`, `proven` `agents.rs:556-566`, `agents_session.rs:396-417`): `verified = 1` means the claimed `session` is a started session whose token matched; a wrong token is refused (`identity_mismatch`), an unstarted id gives `verified = 0`. Iteration 1's F-1 fix is correct.
- **Gesture sent back, refused, authorized, done, deleted**: the screen's "Refuse" is `send back` (`Panel.tsx:124`, `agents_pilot.rs:398-412`: recipient flips to the agent, `authorized` cleared); `done` sets Done (`agents_pilot.rs:414-420`), a session's withdraw sets Deleted (`agents_pilot.rs:319`); a go sets `authorized` (`pilot.rs:51`). The pilot answers a decision by sending it back with a note, so the ask drops at once. `revoke` clears `authorized` and the request is pending again, which is right. The rule "active, pilot, `authorized` empty" covers all of them.
- **Transcript layout**: on this machine 280 `projects/<slug>/<uuid>.jsonl`, ids unique across 135 slugs, same shape `effective_model_in` (`claude_code.rs:225-235`) already relies on (ST-38b). The id comes from `claude agents --json` `sessionId` (`claude_code.rs:141`), stored by the poll (`agents_session.rs:1095-1103`), cleared on resume (`agents_wake.rs:338, 488`): not session-controlled.
- **Traversal and symlinks**: the guard rejects `/`, `\`, `.` and empty; a NUL fails the stat harmlessly; `is_file` and `modified` follow symlinks but only an mtime comes out, and writing under the claude home needs the user's own rights (no mount of it in `adapters/docker.rs`). Safe for an mtime read; see F-16.
- **Precedence**: rows 1 to 9 are total and ordered; no contradiction (F-18 is a note).

## Findings

### [MAJOR] F-6 : The signal misses sub-agent work, a more frequent false "silent" than the long command
- **Axe**: Edge cases / Cohérence. **Source**: RG-ST70-3.1, A-1; a real home: `<slug>/<id>/subagents/agent-*.jsonl` (592 transcripts in 100 folders on this machine). **Tasks**: T-2, T-3.
- **Description**: a session that delegates writes to the sub-agent transcripts while its own `<id>.jsonl` stays untouched until the sub-agent returns. The C-TDD cycle this product runs launches each phase as a sub-agent; a 30 minute phase is ordinary. Iteration 1's F-2 named only "one long command".
- **Proof**: the specs define the last sign as the mtime of `<id>.jsonl` alone; the filesystem shows a second place the same conversation writes.
- **Fix applied**: last sign = latest mtime over the main transcript and `<id>/subagents/*.jsonl` (RG-ST70-3.1, matrix 11c, T-2 tests and wrong case, A-1). The long-command ceiling stays.

### [MAJOR] F-7 : The wiring would bypass the `Launcher` port for the transcript read
- **Axe**: Cohérence (patterns). **Source**: `launcher.rs:85` (`effective_model` is a port method, scripted in `SimLauncher`, `launcher.rs:369`); `AGENTS.md` (depend on ports); `03_archi.md` rejected `Launcher::last_sign` only because #212 holds the file; `04_plan.md` T-2, T-3. **Tasks**: T-2, T-3.
- **Description**: `last_sign_in` called from `session_list` hard-codes the tool name `claude` in the wiring, makes the T-3 test depend on the process-global `ARBITRE_CLAUDE_HOME` (one other test sets it, in a subprocess, `cli/tests/agents_session.rs:214`) and lets a `SimLauncher` session read the developer's real disk. The stated reason (the file is held) does not hold: PR 1 opens after #212's PR 1 anyway (F-9).
- **Fix applied**: `Launcher::last_sign` with a scripted Sim answer (T-2 now Full+Gen, M 50); no tool-name test in the wiring; arbitration **A-6** asks Quentin (fallback: the direct call, about 20 lines shorter); zones.toml and archi updated.

### [MAJOR] F-8 : `asks()` is a second reader of what `waiting()` already reads
- **Axe**: Over/Under-engineering (DRY). **Source**: `agents.rs:1000-1033` (`RequestFact`, `waiting()`: item active, recipient pilot, `verified`, `session`); `AGENTS.md` (search for an existing helper); `03_archi.md` design. **Tasks**: T-3.
- **Description**: the story's "pending" rule duplicates `waiting()`'s item filter; two copies of "what waits for the pilot" will drift (ST-49 already counts on the first).
- **Fix applied**: `RequestFact` gains `form` and `authorized`; `asks` folds `waiting()`; `agents_shown.rs` holds the pure rule and the fold only (archi, T-3). Cost accepted: `waiting()` also reads `critical_settings` (one extra record read per list).

### [MAJOR] F-9 : The collision picture with #212 is wrong: it is a three-PR stack
- **Axe**: Régressions / Cohérence. **Source**: `gh pr view 212` (files incl. `agents.rs`, `agents_session.rs`, `main.rs`, `launcher.rs`, `CONTRIBUTING.md`); `ST-43/04_plan.md` on that branch (T-6, T-7): PR 3 edits `launcher.rs` (`limit_event`), `claude_code.rs` over ST-38b's tail helper, and adds a `limit` column to `session_list`. **Tasks**: T-2, T-3, T-4, plan "Slicing".
- **Description**: the plan says `claude_code.rs` is "a file #212 does not touch". True for #212's first PR only; PR 3 touches it, `session_list` and `launcher.rs`, and also needs a transcript lookup: two stories about to write the same path helper.
- **Fix applied**: plan and archi say so, name the files to re-read, make "first to merge defines `transcript_file`" the rule; PR 2 (interface) may go first.

### [MAJOR] F-10 : The orchestrator's two words, and A-5's wrong reason
- **Axe**: Cohérence. **Source**: `Sessions.tsx:58, 82` (orchestrator rows are rows of the list), `Orchestrator.tsx:147` (its line uses `STATE[o.state]`), `Project.tsx:51-57` (both on one page); frame 03a (the orchestrator row is counted under Working); `notifications.md` kind 3; A-5 "rarely deposits requests". **Tasks**: T-5.
- **Description**: with `shown` on the panel row and `state` on the line, the same orchestrator reads "working" and "Waiting for your answer" on one page. The orchestrator is the main depositor of decisions and plan reviews, so A-5's premise is false and the mismatch will be common.
- **Fix applied**: A-5 corrected with the facts and the cost; RG-ST70-4.1 states the mismatch; recommendation stays (a) (a Full file otherwise), Quentin to confirm.

### [MINOR] F-11 : AC-4.2 names a component that does not exist
- `Project.tsx` has no `STATE` and no chip strip; sessions go through the shared `SessionRow` (`Project.tsx:56`); T-5 "Project.tsx chips" would edit nothing. **Fix applied**: AC-4.2 reworded, T-5 drops the file; the 01b chip strip stays an undrawn drift.

### [MINOR] F-12 : The reasons for the full cycle were partly wrong
- `CONTRIBUTING.md:130`: ST-50 recorded `orchestrates` on `session list` in the agents table, not under "Frozen contract (ST-04)" (l.239); `light-cycle.md`. Reason (1) fails. **Verdict**: full still stands (in doubt, full): a Full file now (`launcher.rs`), authorization state read, six arbitration questions. **Fix applied**: archi "Cycle" rewritten; the contract line goes in the agents table.

### [MINOR] F-13 : A failed critical run flips back to "waiting for your permission"
- `exec.rs:161-165` (`settle`: critical failure consumes `authorized`, item stays active), `agents_exec.rs:339-350`. The ask rule counts it as `Permission` again while the card says "Outcome unknown". **Fix applied**: stated edge case (RG-ST70-2.1, matrix 9b, T-3 test); the word is accepted: the pilot must look.

### [MINOR] F-14 : Units: clock in ms, age in seconds
- `clock.rs:5` (`now()` ms) against "age seconds, strict `> 1800`": flooring decides the boundary. **Fix applied**: compare in ms (`SILENT_MS`), `silent_secs` floored for display (T-1, matrix 2, PROP-1).

### [MINOR] F-15 : Cost of the lookup, stated loosely
- Archi said "one `read_dir` plus one `stat`". Actual: one `read_dir` of `projects/`, one `is_file` per project folder (135 here), one `read_dir` of `subagents/`, per active session per list, every 10 s. Cheap for a handful of sessions, not "one stat". **Fix applied**: figures in the archi `ponytail:` note; no cache built.

### [MINOR] F-16 : A session can keep itself "not silent"
- It can touch its own transcript. Display only (INV-ST70-3). **Fix applied**: one line in the ceiling of RG-ST70-3.1; mtime-only read stated.

### [MINOR] F-17 : "Activity", not "life": a deviation from the frame, unannounced
- Frame 03a ("No sign of life for 40 min"), `jargon.md:37`, `notifications.md` kind 6. The wireframe is a requirement. **Fix applied**: recorded in A-1 for Quentin (one string to revert).

### [MINOR] F-18 : Precedence across rows 4, 5, 6 is consistent but unexplained
- Tool prompt (4) beats Answer (5), which beats an ask-Permission (6); all three land in one filter. **Fix applied**: note in M3.

## Axes
- **Complétude**: every RG/INV/PROP still has a task and a row; new rows 9b, 11c, 11d.
- **Over-engineering**: nine words are justified (A-4, `State` untouched); `silent_secs` is needed for the frame's "40 min"; `shown` beside `state` is the cheapest route (the cap reads `State`). Cut: the second records reader (F-8) and the Project chips (F-11).
- **Light cycle**: see F-12; kept full.
- **Tests that can fail**: the plan's wrong cases are real (`>=` vs `>`, row order, ignoring `verified`, skipping the id guard). Row 11b asserts a known false positive as a stated ceiling: it documents, it does not guard. Row 11c now guards the sub-agent case.
- **PR self-containment**: PR 2 alone shows two empty tabs until PR 1 (AC-4.3 fallback keeps it correct); PR 1 alone adds fields nobody reads. Each is green by itself.

## New arbitration questions
- **A-6**: port method or direct adapter call (recommended: port).
- **A-1 addendum**: wording "activity" against the frame's "life".
- **A-5 corrected**: the orchestrator mismatch is a stated cost.

## Plan changes
T-2 becomes Full+Gen (port method, Sim answer, sub-agent folders), M 50; T-3 folds `waiting()` (M 50); T-5 drops `Project.tsx` (M 50); sum still 230. PR 1 opens after #212's PR 1 and re-reads four files; shared `transcript_file` with ST-43 T-6.
