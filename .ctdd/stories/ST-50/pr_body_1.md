## Orchestrator per project and its chat: the server (1/2)

PR 1 of 2 of ST-50 (T-1 to T-5b). PR 2 (the screens, `crates/web`) follows and is green without this one: every action is greyed while the catalogue lacks it. Plan: `.ctdd/stories/ST-50/04_plan.md` (v3); the why is in `docs/decisions/ST-50-orchestrator.md`.

### Stacking on ST-38b PR 2
ST-38b PR 2 (#184) is on `main`; this branch is rebased onto it (and onto ST-52 PR 1). It reads `session_send`, the `agents/push/<key>` layout, `can_push` and the delivery tick. Touches to ST-38b's files, all visibility, nothing else:
- `crates/cli/src/wiring/agents_wake.rs`: `pub(super)` on `struct Push`, its eight fields read here (`id`, `session`, `origin`, `state`, `text`, `attempts`, `error`, `created_at`), on `fn pushes` and on `fn can_push`.
`agents_session.rs` and `agents.rs` are shared with ST-38b and ST-52; the story adds to them, see below.

### What it does
- `agents.orchestrator.start {project, repo}` (`pilot_only`): a launch of the role `orchestrator` in the pseudo work item `orch-<12 hex>` of the project, with the new session field `orchestrates`. No work item record, no phase gate, no cap; at most one non-released per project (a stopped one counts).
- `agents.orchestrator.retire {project}` (`pilot_only`, A-6 (b)): stops a live session (the core of `session stop`), releases the record (the code `end` uses), keeps the copy and the thread; a new start then works.
- `agents.orchestrator.say {text?, doing?}`: the orchestrator's words (record `agents/chat/<id>`) and its one-line activity (session fields `doing`, `doing_at`). Only a proven orchestrator, only its own project.
- `agents.orchestrator.list`: one row per non-released orchestrator (state, activity while live, age, pending messages, alert, role gap).
- `agents.orchestrator.thread {project}`: the last 200 messages: the pilot's pushes (text unwrapped) merged with the orchestrator's words by `(at, side, id)`; refused to a proven session.
- The plain `agents.session.launch` refuses the role `orchestrator` and any work item name starting `orch-`; a merge deposit by a proven orchestrator is refused (`orchestrator_no_merge`).
- Eight refusal ids, one tool error (`release_failed`), glossary and error list in `CONTRIBUTING.md` (add-only).

### Trade-offs and where they are
- No record for the pseudo work item (exemption from gate and cap), hence the reserved prefix and the merge refusal: `agents_session.rs` `reserve` (the orchestrator branch) and `session_launch`, `agents.rs` `deposit`; re-check condition in the decision file.
- `chantier_of` is FNV-1a (`key::id`, 12 hex), not sha256 as the specs wrote: `arbitre-agents` has no hashing dependency and a new one is a foundation amendment (`orchestrator.rs`).
- The copy of a retired orchestrator is kept (`ponytail:` in `agents_orchestrator.rs` `orchestrator_retire`).
- The thread scans all push and chat records and keeps 200 (`ponytail:` in `orchestrator_thread`; figure in the decision file).
- `pilot_text` is derived from `push_text` itself, so the unwrapping cannot drift from ST-38b's wrapper (`orchestrator.rs`); a line that does not match is shown whole.
- `agents_session.rs`: `session_stop` split into the checks and `stop_live`; `agents_end.rs`: the session release extracted as `release_session` (both reused by `retire`, no behaviour change); `Agents::store_file` lets the in-process tests launch (the data directory's own store file under test, the process's otherwise).
- A refused merge deposit is recorded in `agents.refusal.list` like any refused deposit (no gesture, no item); the specs said "nothing stored" meaning no gesture.
- `start` and `retire` have no runtime caller check, as ST-38b's `send` and `attach`: they are absent from the CLI and the tool server (`pilot_only`), tested on the descriptors and on the command line.
- Tests live where the code can be reached: the in-process end to end (start, send, tick, say, list, thread, rebuild, stop and wake, retire and restart) is `agents_orchestrator_tests.rs` (the binary crate has no library for `crates/cli/tests/`); the binary test covers the proven caller by the environment, the catalogue and the deposit.

### Wrong cases tried
Each broken once, a named test fails, then restored. Pure (`crates/agents/tests/orchestrator.rs`): project bound at 64 (`>=`), hash cut at 11, text bound at 4000 (`>=`), doing bound at 141, activity shown for a stopped session, order of equal times, thread kept at 201, reserved prefix `orch` instead of `orch-`, doing whitespace not collapsed, text lines not kept, side order swapped, `pilot_text` prefix ignored. Wiring and binary: no check for one orchestrator per project (rows 2, 3, 6); reserved prefix refusal dropped (rows 63, 64); plain-launch role refusal dropped (row 8); merge refusal dropped (row 65, binary); activity shown for a stopped session (row 18); thread open to a proven session (row 42, binary); pilot text left wrapped (rows 41, 40); retire without the stop (rows 70, 74); retire removing the copy (row 70, 76); retire not skipping released records (row 72); `say` open to any proven session (row 33, binary); gate applied to the orchestrator start (rows 2, 21, 41); pending count including delivered pushes (row 20); thread not filtered by project (row 40); list including released (rows 17, 21); `waiting_on` always empty (rows 37, 46); project not validated (row 9); stopped session not counted for uniqueness (rows 2, 3); `doing_at` not written (rows 17, 26); thread not filtered to pilot origin (row 40).

### Review (phase 8, `07_review.md`)
- Fix: a retired (released) orchestrator still proved itself by token and could `say` into its project's thread, beside a new orchestrator. `say` now refuses a released caller (`not_orchestrator`). Wrong case tried: removing the filter fails `a_retired_orchestrator_with_its_token_no_longer_says_review_r1`. The merge refusal still applies to a released one (unchanged check).
- Checked, no change: reserved name and role refusal close the plain launch; resume has no gate for a record-less item; `start` and `retire` are `pilot_only` through the generic `check_pilot` (hidden from CLI and tool server); the extra refactors are behaviour-preserving.

### Mutation catch-up (suspended this sprint)
`crates/agents/src/orchestrator.rs`, `crates/cli/src/wiring/agents_orchestrator.rs`, and in `agents_session.rs` the orchestrator branch of `reserve`, `launch_orchestrator`, `stop_live`, `alert_word`; in `agents_end.rs` `release_session`; in `agents.rs` the merge refusal of `deposit`.

### Checks
`scripts/ci.sh` green on this head (mutation suspended).
