# Devil's Advocate review: ST-38b, Sessions: resume, one model per role, sandbox choice, pushed reply

Phase 5 applied by hand: the `devil-advocate` skill returned instructions only; its 7 axes and severities were followed. Code read to check the claims: `crates/agents/src/{reply,session,launcher,chantier}.rs`, `adapters/claude_code.rs`, `crates/cli/src/wiring/{agents_session,agents_reply,agents_chantier}.rs`, `crates/core/src/catalog.rs` (extra input properties), and the S7 record. Versions of the specs and plan reviewed in iteration 1 are kept in `history/`.

## Iteration 1 (specs v1, plan v1): BLOCKED

### [BLOCKING] F-1 : The scan never queues "option chosen", the headline case of US-3
- **Axis**: Cohérence, Cas d'erreur. **Source**: specs RG-ST38b-3.1 ("every **active** gesture … reading state `authorized`, `answered`, `sent_back`"); `reply.rs` `reading`: `Answered` is returned only when `item.stored == StoredStatus::Done` (and `chosen` is set). **Tasks**: T-6.
- **Description**: a decision gesture the pilot answers is closed (`Done`) by the choice. The scan as specified looks only at active gestures, so an answered gesture is never queued; only `authorized` and `sent_back` would be. Widening the scan to all `Done` gestures instead grows forever (every answered gesture of every past session is re-read each 10 s tick).
- **Proof**: matrix row 40 ("option chosen, stopped carrier") cannot pass against `reading` as written; no row checks the scan against a `Done` item.

### [MAJOR] F-2 : `push list` is open and carries the text, so a session reads another session's notices
- **Axis**: Sécurité & intégrité. **Source**: specs RG-ST38b-3.3 (`agents.push.list {session?}` open, rows with the pushed content through `error`; `push_text` content is not in the rows but the record has `text`), frame RG-25.6 ("livrée à session(g) seule … lisible par cette session seule"), INV-ST44 identity rule (`reply::allowed`). **Tasks**: T-6.
- **Description**: any session may call an open read action. If it returns every push, session A learns the go, the option or the pilot's private note meant for session B, which is exactly what RG-25.6 forbids for the read route. The pilot's free messages (`send`) are worse: they are addressed to one session.
- **Proof**: matrix row 45 tests delivery only; no row has a session reading `push list`.

### [MAJOR] F-3 : A resumed copy or an attached conversation may lose the identity, silently
- **Axis**: Cohérence. **Source**: specs RG-ST38b-2.1 ("nothing else is rewritten … by construction"); S7 Q4 (a flag on `--bg --resume` starts a copy and drops the saved options; the saved options carry `--settings`, whose `env` holds `ARBITRE_SESSION` and the token); a conversation resumed by the pilot with a plain `claude --resume` in a terminal has no such environment. **Tasks**: T-3, T-5.
- **Description**: the claim "the gestures follow the id" is about what OpenArbitre stores. What the resumed conversation sends is another matter: if the copy or the attached conversation lacks the identity, its deposits are "unverified depositor", the read route (`agents reply`, keyed on session, tool, copy) refuses it, and the memory scope is lost. Nothing in the specs says so, and the session list would look normal.
- **Proof**: no matrix row checks what a resumed copy deposits; `INV-ST38b-6` is stated only on stored records.

### [MAJOR] F-4 : The resume reservation races the poll
- **Axis**: Cas d'erreur, Régressions. **Source**: specs RG-ST38b-2.2 (cap reservation by stored state `unknown`); `session.rs` `plan_poll` (rewrites the state from the tool on every poll, including `stopped`). **Tasks**: T-5.
- **Description**: between the reservation and the end of the tool call (up to 60 s) a poll sees the old conversation `stopped`, writes `stopped` over `unknown`, and the live count drops: a second resume passes the cap check. ST-38a closed this class with record-first plus lock (DA F-2); resume reopens it. Also the failure restore would overwrite a newer poll.
- **Proof**: matrix row 26 races two resumes but not a resume against a poll.

### [MAJOR] F-5 : The effective model can come from a subagent line
- **Axis**: Edge cases. **Source**: specs RG-ST38b-1.5 ("last assistant line's `message.model`"); the local transcript check showed lines carry `isSidechain`, `agentId`; a session that delegates to a cheaper subagent writes lines with another model. **Tasks**: T-3.
- **Description**: reading the last assistant line may return the subagent's model and raise a false `model gap` on a session that runs exactly what its role says. Synthetic lines (model `<synthetic>`) have the same effect.
- **Proof**: the T-3 completion list has no fixture with a sidechain or synthetic line.

### [MAJOR] F-6 : The push can wake a session the cycle would not let launch, and the plan says so only for resume
- **Axis**: Complétude. **Source**: specs RG-ST38b-3.5 (wake obeys 2.2 steps 5 to 7), `01_story.md` business rule, ST-50 note in `03_archi.md`. **Tasks**: T-6.
- **Description**: the wording is right but one hole remains: RG-ST38b-3.5 treats `Wake` and `StopThenWake` alike, yet for `StopThenWake` the **stop happens before** the checks of 2.2 (5 to 7). A cap or phase refusal after the stop leaves the session stopped for nothing, and its reply pending.
- **Proof**: row 58 asserts "pending with the refusal id" but not that the session was not stopped.

### [MINOR] F-7 : `session_running` is a dead end for the human-resumed case
- **Axis**: UX. **Source**: RG-ST38b-2.4 (attach needs `stopped` or `not_found`). **Description**: if the human resumed an idle (not stopped) conversation, the tool started a copy beside it; the old one is `inactive`, not attachable, and the refusal does not say to stop it first. **Tasks**: T-5.

### [MINOR] F-8 : An answer changed back to an earlier value is not pushed again
- **Axis**: Edge cases. **Source**: RG-ST38b-3.1 (stamp = chosen option key). **Description**: choose A, reopen, choose B, reopen, choose A: the third key equals the first. The read route is right; the push is skipped. Acceptable, but unstated. **Tasks**: T-6.

### [MINOR] F-9 : The baseline and the scan run under no stated lock
- **Axis**: Cohérence. **Source**: RG-ST38b-3.2, archi "Concurrency". **Description**: `serve` and a manual `agents session refresh` may both do the first scan. Insert by key is idempotent but the baseline marker and the `skipped` rows must not race a `pending` insert for the same key. **Tasks**: T-6.

### [MINOR] F-10 : R-3 in the plan contradicts itself
- **Axis**: Cohérence. **Source**: `04_plan.md` R-3 mitigation ("A-7 lets the pilot turn pushes off … no: see A-7"). **Description**: leftover text. State the real mitigation: the stated ceiling, and pushes only exist when the pilot answers a gesture. **Tasks**: none.

## Verdict iteration 1: BLOCKED (F-1)

Required changes: F-1 (scan scope: carrier-bounded, `Done` included), F-2 (`push list` filtered by identity, text only for the pilot), F-3 (identity limit stated and watched, contract check), F-4 (`resuming` stamp skipped by the poll), F-5 (skip sidechain and synthetic lines), F-6 (checks before the stop), F-7 to F-10 (notes and text).

## Iteration 2 (specs v2, plan v2)

Changes applied (specs `RG-ST38b-1.5`, `2.1`, `2.2`, `2.4`, `3.1`, `3.3`, `3.5`, new rows 72 to 77; plan T-3, T-5, T-6, R-3; archi unchanged):

- **F-1** resolved: the scan covers gestures (`Active` or `Done`, never `Deleted`) whose carrier is an **unreleased** started session. The set is bounded by living sessions (a released session leaves it, ST-39); the push records are read once as a key set. Row 40 now runs against a `Done` gesture with `chosen` set (row 72 asserts the scan size is zero for a released carrier).
- **F-2** resolved: `push list` called by a proven session returns only its own pushes and no `text` field; called by the pilot (no proven caller) returns all, with `text`. Row 73.
- **F-3** resolved as a stated limit with a visible mark: a session with a link shows the watched rule "identity after a resume": a copy or an attached conversation deposits verified only if it carries the session's environment; the first verified deposit after a link clears nothing (it is a watched rule, not a state). The contract run checks whether a copy keeps `--settings` (A-6). Rows 74, 75.
- **F-4** resolved: the reservation also writes `resuming` (ms); `plan_poll` skips a session whose `resuming` is under 120 s old; the failure restore and the success write clear it. A crash leaves a stamp that expires by itself. Row 76 races a poll against a resume.
- **F-5** resolved: the transcript read ignores lines with `isSidechain: true` and models equal to `<synthetic>`; fixture and test added in T-3 (row 77).
- **F-6** resolved: RG-ST38b-3.5 order is now checks (copy, phase, cap), then the fresh read, then stop, then wake. Row 58 asserts the session is not stopped.
- **F-7** resolved: the `session_running` message for attach says "stop it first (`agents.session.stop`)". **F-8** stated in RG-ST38b-3.1. **F-9** the scan's inserts run under the launch lock, the baseline first. **F-10** R-3 rewritten.

### Findings of iteration 2

### [MINOR] F-11 : The scan reads the tool-free store only, so a `serve` that is not running pushes nothing
- **Axis**: Complétude. **Source**: RG-ST38b-3.7 (the scan runs in `agents.session.refresh`). **Description**: the push exists while `serve` (or a manual refresh) runs. Same property as ST-38a's alerts; not new, but a pilot who answers with `serve` stopped gets the read route only. Accepted; documented in the decision file. **Tasks**: T-8.

### [MINOR] F-12 : `where` does not show sessions or pending pushes
- **Axis**: Complétude. **Source**: RG-ST38b-5.1. **Description**: after a restart "where were we" lists items; the pending replies and stopped sessions need two more calls. Accepted: the frame formula is items only (RG-27.3); the interface story can compose the three reads. **Tasks**: none.

### [MINOR] F-13 : The ST-38a contract run was never done
- **Axis**: Over/Under-engineering. **Source**: `docs/decisions/ST-38a-launcher.md` ("Contract run (A6): Not done"). **Description**: this story depends on three tool behaviours known only from S7 and fixtures. Not a defect of the specification: A-6 asks for one live run before PR 2 merges, and the live cases are written in T-8. **Tasks**: T-8.

## Verdict iteration 2: PASSED WITH RESERVATIONS

Reservations accepted: F-11, F-12, F-13 (minor, documented). No iteration 3. Standing conditions: the contract run (A-6) before PR 2 merges, and the PR bodies say which wrong cases were tried (the busy-at-the-fresh-read simulator for PROP-ST38b-2, a scan restricted to `Active`, `push list` unfiltered).
