# Devil's Advocate review: ST-50, Orchestrator per project and its chat

Phase 5 applied by an independent reader (not the author of the specs); the `devil-advocate` skill returned instructions only, its 7 axes and severities were followed. Code read to check the claims, at `368db29` plus the unmerged ST-38b branches (`origin/st-38b/pr1`, `pr2`, `pr3`): `crates/cli/src/wiring/{agents,agents_session,agents_chantier,agents_end}.rs`, `agents_wake.rs` and `agents_role.rs` (pr3), `crates/agents/src/{session,chantier,key,report}.rs`, `wake.rs` and `role.rs` (pr3), `crates/cli/src/serve/{gate,routes}.rs`, `crates/web/ui/src/{store,model,projects,greyed}.ts(x)`, `screens/{Project,Sessions,Overview,Panel,Placeholder}.tsx`, `docs/decisions/{ST-39-chantier,ST-49-project}.md`.

## Iteration 1 (plan v1, specs v1): BLOCKED

### [BLOCKING] F-1 : The pseudo work item name is forgeable, which defeats INV-ST50-3
- **Axis**: Sécurité & intégrité. **Source**: RG-ST50-1.3 ("not prevented: a pilot error, not a threat"); `agents_session.rs` `session_launch` (`start_of(input)` takes `chantier` from the input; `by` is used for `parent` and the sandbox only, no comparison with the caller's work item); ST-39 decision ("creation is open to every session"); `agents_wake.rs` `reserve_resume` (`launch_allowed(&rec.role)` when a record exists, cap over the work item's sessions). **Tasks**: T-2.
- **Description**: `chantier_of` is a public hash of the project name. Any session, or the pilot's own "Start a session" form, can launch a story role under `orch-<hash>`: `launch_gate` then creates an `agents/chantier` record for it (or live sessions fill its cap). The next push to the orchestrator is refused with `phase_role_refused`, or capped, at wake.
- **Proof**: INV-ST50-3 and matrix row 10 assume the pseudo work item has no record; nothing prevents a record. The claim "not a threat" is wrong for a session caller, and the "wrong case" tests only the start, not this path.

### [BLOCKING] F-2 : An orchestrator can never be released, so rows 4, 41 and PROP-ST50-1's restart are unreachable
- **Axis**: Cohérence, Complétude. **Source**: RG-ST50-1.2 ("a `released` one does not count"), rows 4, 21, 41, PROP-ST50-1, T-5 ("a release then a second start"); `agents_end.rs` `end_run`/`settle`/`resources` (`load(...).ok_or_else(unknown)`), `release` only inside the end pass. **Tasks**: T-2, T-4, T-5.
- **Description**: `end`, `abandon`, `resources` and `settle` need a work item record; the pseudo work item has none, so they answer `unknown_chantier`, and a session is marked `released` only inside them. No action in the story or in ST-39 releases an orchestrator.
- **Proof**: T-5 drives "a release then a second start" through actions that do not exist for this work item. Beyond the tests, a lost orchestrator (tool conversation gone, copy missing) blocks the project for good and its copy and private files are never returned; the specs never say so.

### [MAJOR] F-3 : The orchestrator's merge gesture is not gated by the cycle
- **Axis**: Sécurité & intégrité. **Source**: story business rule ("no authority beyond any session"); ST-39 decision ("only the depositor's work item is unforgeable"); `agents_chantier.rs` `tied` and `merge_gate` (`if let Some(st) = load(...)`: no record, no gate); `agents.rs` `deposit` (`copy`, `chantier` free text). **Tasks**: T-2.
- **Description**: a merge gesture deposited by the proven orchestrator without a declared story is tied to its own work item (no record) and to a copy under the pseudo path: nothing gated. A story session's merge is tied to a recorded work item and gated.
- **Proof**: INV-ST39-4 (a merge go needs every phase validated) fails for exactly the deposit the orchestrator can make; no matrix row.

### [MAJOR] F-4 : The pilot's side of the thread shows ST-38b's wrapper, not the pilot's text
- **Axis**: Cohérence. **Source**: RG-ST50-3.1, 3.3 ("the push record is the message (`text`)"); `agents_wake.rs` `session_send` (`push_text(&PushKind::Pilot{text}, &key)` is what is stored) and `wake.rs` `push_text` (`OpenArbitre: message from the pilot: <text> [<key>]`). **Tasks**: T-1, T-4.
- **Description**: `push list` and the stored `text` return the wrapped line; the chat would show `OpenArbitre: message from the pilot: where are we? [push-1a2b…]`. Rows 36 to 48 never check the text.
- **Proof**: reading the real code, not the specs, as asked; the plan's "one small reader" would copy the wrapper.

### [MAJOR] F-5 : `alert` is not what `session list` shows
- **Axis**: Cohérence. **Source**: RG-ST50-2.1 ("the last alert text of the session record (as `session list`)"); `agents_session.rs` `session_list` (`alert` from the state now: `waiting for permission`, `session introuvable`, else empty; the stored alerts are only a count `alerts`). **Tasks**: T-3.
- **Description**: there is no "last alert text" in `session list`; copying it would invent a field and show stale history (`role undeclared` for ever).
- **Proof**: matrix row 17 to 25 never assert `alert`.

### [MAJOR] F-6 : Start and Send need the Touch ID window; specs and plan ignore it
- **Axis**: Complétude, Edge cases. **Source**: RG-ST50-4.1, 4.2 (calls `agents.session.send`, `agents.orchestrator.start` directly); `serve/gate.rs` `go` (`window(ctx)?`), `serve/routes.rs:273` (`presence_required` on the open route), `store.tsx` `setting` (`ensureWindow` then `pilot(...)`); ST-38b `send` is `pilot_only`. **Tasks**: T-7.
- **Description**: every chat message and the Start need an open window or a prompt that opens it. No rule, no row, no words for a closed window or a declined prompt; the "Send keeps its text" rule covers only refusals.
- **Proof**: a spec-faithful screen would call the open route and get `presence_required` on every send.

### [MAJOR] F-7 : Over-engineering of the error ids and the thread input
- **Axis**: Over/Under-engineering. **Source**: specs "Error ids added" (nine), RG-ST50-3.2 (`say_empty`, `say_invalid`, `doing_invalid`), RG-ST50-3.3 (`limit` 1 to 200, default 50, `limit_invalid`), rows 29 to 31, 39; the UI never passes `limit` (RG-ST50-4.2). **Tasks**: T-1, T-3, T-4.
- **Description**: three ids for one validation (the message already names the field), and an input plus two constants plus an id that nothing calls.
- **Proof**: AGENTS.md (YAGNI, "no option for a value that never changes"); ST-38b used one id per family (`text_invalid`).

### [MINOR] F-8 : Smaller points
- **Order of the thread**: "sorted by `(at, id)`" and "the push first when the ids tie" contradict each other (`m-…` sorts before `push-…`); row 44 does not pin it. Fixed: sort key `(at, source, id)`.
- **`skipped` pilot rows**: RG-ST50-4.2 says "never a pilot row", but ST-38b writes `skipped` for a push to a released session; unreachable by action (F-2), reachable in a seeded store. Fixed: one sentence and one case.
- **`greyed.ts`**: the `messages` entry is also used by `Panel.tsx:211` and the `orchestrator` entry by `Project.tsx:20`; renaming or removing breaks the build and T-6/T-7 name neither file. Fixed: keep the key, reword it; the placeholder of `Project.tsx` uses `projects`.
- **INV-ST50-5 "no session reads the thread"** overclaims: only a *proven* session is refused (an unproven CLI caller reads, as with `push list`). Reworded.
- **Control stripping**: `key.rs` `strip_control` removes newlines; `say` keeps them. The specs now say "per line".
- **Visibility**: `pushes`, `Push` and `PUSH` are private to `agents_wake.rs`; T-4 did not list the edit, nor the `deposit` edit in `agents.rs`. Added.
- **Name clash**: pure `check_start` against `session::check_start`. Renamed `check_unique`.
- **Race test (row 6)** kills a missing check, not a missing lock; stated in T-2 so the review reads the lock.
- **A-1 framing (PL-17)**: PL-17 already says "its own story, after ST-50; fold in only if the cycle shows the terminal is the chat's transport"; the question read as open. Now cites PL-17 and the evidence.

## Claims checked and found right
- ST-38b `send` (pilot only, pending push, `launcher_cannot_push`, `session_unknown`), `push list` (text for non-proven callers only), the delivery tick (`push_round` hooked in `session_refresh`, one delivery per tick, 75 s ceiling), `plan_delivery` (stopped: wake; idle: stop then wake; others wait), `gap`/`parent`/role declarations on PR 1, the phase gate and cap at wake (`reserve_resume`: gated only with a record, cap over the work item's other live sessions: 0 for the orchestrator). Dependency split per task (PR 1: T-2, T-3; PR 2: T-4, T-5, T-8; PR 3: none) is correct.
- Start under the launch lock: check and insert share one `reserve`; a stopped orchestrator counts (state is not read by the rule); a start undone leaves no record (no work item record to forget).
- `say` forgery: `orchestrates` is written only by `start`; the plain launch refuses the role; `say` takes the project from the caller's own record; a wrong token claim is `identity_mismatch`. A story session cannot post for another project.
- Plan sum 540 min as stated; PR 1 is the only PR of the story touching `crates/agents/`.

## Axes without flaw detected
- Complétude (rules to tasks): every RG and INV/PROP has a task, after the additions above.
- Régressions on gestures and launches: the changes are add-only fields and two refusals; existing launch rows stay.
- Over/Under-engineering (beyond F-7): the separate `agents/chat` record is justified (a push is a delivery machine, `agents.report` carries items); `doing` with its age is needed by AC-2.1, AC-2.2 and the wireframe line. T-8 stays: with the message box built once in T-7 it costs 45 min and is already the named cut.

## Recommendation
Back to the Planner for F-1 to F-7 (specs, archi, plan and arbitrations amended together); F-8 folded.

---

## Iteration 2 (plan v2, specs v2): PASSES WITH RESERVATIONS

Changes checked against the documents and the code above:
- F-1: RG-ST50-1.3 reserves the prefix `orch-` (plain launch refuses it with the existing `chantier_invalid`); T-2 deliverable, rows 63 and 64, a wrong case, INV-ST50-3 reworded. No new error id.
- F-2: RG-ST50-1.2 states the limit (no exit), rows 4, 21, 41 and PROP-ST50-1 use a seeded `released` record, T-5 drops the action-driven release, R-8, and `arbitrations.md` A-6 (options: nothing, `retire`, a record for the pseudo work item) with a recommendation.
- F-3: new RG-ST50-1.5 and INV-ST50-8, error id `orchestrator_no_merge`, rows 65 and 66, T-2 (`agents.rs` `deposit`), a wrong case.
- F-4: RG-ST50-3.3 `pilot_text` (fail-soft), row 68, T-1 and T-4 tests, `agents_wake.rs` visibility edit, R-9.
- F-5: RG-ST50-2.1 `alert` by the rule `session list` uses, row 67, T-3.
- F-6: RG-ST50-4.1 and 4.2 window-first path, row 69, T-7, `arbitrations.md` A-7.
- F-7: ids nine to seven (one new), thread without `limit`, rows 29 to 31 and 39 updated, T-1, T-3, T-4.
- Sizes: T-1 60, T-2 90 to 105, T-3 70 to 65, T-4 80 to 75, T-5 60, T-6 40, T-7 80 to 90, T-8 60 to 45; sum still 540 min. PRs and task order unchanged.

Remaining reservations (not blocking): A-6 (no exit for an orchestrator) and A-7 (the window for each message) await Quentin; PR 1 opens only when ST-38b PR 1 and PR 2 are on `main`, and `pilot_text` pins a format that ST-38b may still change (R-9); the contract run of ST-38b (live wake, token kept after a resume) still decides whether `say` works after a delivery.

Verdict: no blocking finding remains. Skeleton may start from specs v2 and plan v2.
