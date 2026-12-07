# Functional specifications: ST-70, Session states as the wireframe lists them

## Traceability
- Source: `01_story.md`; wireframe 03a, 01b, `jargon.md`, `notifications.md`; ST-38a specs (state vocabulary, `state_now`, INV-ST38a-5: a failed read changes nothing); ST-33 (gesture deposit, forms, recipient); ST-44 (go, `authorized`).
- Code read at `8b3341d`. Rule ids `RG-ST70-n.m`; code words: session, `chantier` = story.
- Status: DRAFT v2 (phase 5 iterations 1 and 2 in `05_da_review.md`). Phases 1 to 4 written by hand: the skills return instructions only; the ST-50 format was followed.

## Glossary

| Term | Definition |
|---|---|
| server state | `State` of `session.rs`, as `state_now` gives it: `active`, `waiting_permission`, `inactive`, `stopped`, `not_found`, `unknown`. Unchanged; the cap, alerts and the orchestrator read it. |
| shown state | The wireframe word of one session at list time: `working`, `waiting_permission`, `waiting_answer`, `silent`, `idle`, `finished`, `not_found`, `unknown`. Derived, never stored. |
| ask | A request the session deposited that still needs the pilot (RG-ST70-2.1). `Ask::Answer` (decision, by-hand) or `Ask::Permission` (authorize). |
| last sign | Latest write time among the conversation transcript of a session and its sub-agent transcripts, in ms, read through the launcher port; absent when unreadable (RG-ST70-3.1). |
| `SILENT_MS` | 1 800 000 (30 minutes, wireframe); the clock and the file time are both in ms, so no rounding decides the boundary. |

## SPEC-US-1 : One word

**RG-ST70-1.1 : Derivation** `@Invariant`
- **AC:** AC-1.1, 1.3, 2.3, 3.3. **Expression:** `shown(state, ask, age)`, first match wins:

| # | Condition | `shown` |
|---|---|---|
| 1 | `state = stopped` | `finished` |
| 2 | `state = not_found` | `not_found` |
| 3 | `state = unknown` | `unknown` |
| 4 | `state = waiting_permission` | `waiting_permission` |
| 5 | `ask = Answer` | `waiting_answer` |
| 6 | `ask = Permission` | `waiting_permission` |
| 7 | `state = active` and `age_ms > SILENT_MS` | `silent` |
| 8 | `state = active` | `working` |
| 9 | `state = inactive` | `idle` |

  `age` = now minus last sign, in **ms** (`SILENT_MS` = 1 800 000; row 7 is `age_ms > SILENT_MS`, strict); absent last sign: row 7 never matches. Rows 1 to 3 come first: an ended or unknown session shows no wait even when a request is pending (the request stays in Needs you). A request answered as `Answer` wins over a `Permission` one (the agent lacks information only the pilot has).
- **Output:** `agents.session.list` rows gain `shown` (word) and, only when `shown = silent`, `silent_secs` (integer, `age_ms / 1000`, floored). Add-only: no existing field changes, no record changes. `state`, `alert`, `session refresh`, the cap and `live` are untouched.

**RG-ST70-1.2 : Read only** `@Invariant`
- Nothing in this story writes a record, an item or a file, stops a session, or reads `shown` to authorize anything. `shown` is not input of `session stop`, the cap, the phase gate or the gate of the pilot.

## SPEC-US-2 : Ask

**RG-ST70-2.1 : Pending ask** `@Invariant`
- **AC:** AC-2.1, 2.2. **Expression:** a session `s` has an ask when some gesture record has `session = s.id`, its item is `active`, its recipient is `pilot`, and its `authorized` field is empty, and `verified = 1` (the depositor proved the session by its token). Form `decision` or `by_hand` gives `Answer`; form `authorize` gives `Permission`. The `session` field is the id the caller *claimed* (`ctx.caller`), proven or not; only `verified = 1` counts, so a claimed id without the token, or an empty one, counts for no session (the request is still in Needs you). A stale request (`stale` set) still counts: the agent still waits.
- Read through the existing `waiting()` of `agents.rs` (item active, recipient pilot, `verified`, `session`), extended with the two facts it lacks, `form` and `authorized` (DA F-8): no second pass over the records; once per list, not per session.
- **Failed run (DA F-13):** a critical request whose run failed has `authorized` consumed and its item still active (`settle`: consume without done): it counts as an `Permission` ask again, and the screen says so by the state word only; the pilot reads the outcome in the request. A non-critical failed run keeps its `authorized`: no ask.
- **Cases:** nominal: a decision pending; edge: authorized request (go given, running): no ask; edge: request sent back to the agent (recipient `agent`); edge: item done or deleted; edge: two asks, one of each form (`Answer` wins); edge: depositor empty; edge: critical run failed (authorized consumed, item active): `Permission` ask.

## SPEC-US-3 : Silent

**RG-ST70-3.1 : Last sign** `@Invariant`
- **AC:** AC-3.1, 3.2. **Expression:** `Launcher::last_sign(tool_session) -> Option<u64>` (ms since the epoch; the port, next to `effective_model`, DA F-7, arbitration A-6). The `claude` adapter returns the latest modification time among `<claude home>/projects/<slug>/<tool_session>.jsonl` and the `*.jsonl` files of `<claude home>/projects/<slug>/<tool_session>/subagents/` (layout checked on a real home: one `<id>.jsonl` per conversation, unique across slugs; sub-agent transcripts under `<id>/subagents/agent-*.jsonl`, DA F-6). Same home resolution and same id guard (`/`, `\`, `.`, empty) as `effective_model_in`; the id comes from the tool's own list (`sessionId`), never from the session. Only the modification time is read: no content, nothing but an age leaves the function. Called only when `state = active` and the id is stored. Unreadable (no home, no file, no time, tool without the method) gives absent; absent never makes a session silent. A time in the future counts as age 0.
- **Why the transcript:** it is the one record of the tool's own activity that needs no cooperation from the session; see `arbitrations.md` A-1 for the alternatives.
- **Sub-agents (DA F-6):** a session that delegates (the C-TDD orchestrator runs its phases as sub-agents) writes to the sub-agent transcripts while its own stays still; reading the main file alone would call it silent mid-phase. Hence the maximum over both.
- **Known ceiling (DA F-2):** a session running one long command writes nothing until it returns, so it can be shown `silent` while it works. The screen says "No sign of activity for N min", not "of life" (a deliberate deviation from the frame's wording, arbitration A-1). A session can also touch its own transcript to look active: display only, nothing is authorized from `shown`.
- **Cases:** nominal: age 1 800 001 ms silent; boundary: age 1 800 000 ms still working (strict `>`); edge: no file; edge: tool other than claude; edge: transcript touched now; edge: future mtime; edge: main transcript 40 min old, a sub-agent transcript 2 min old: working; edge: id with `/` or `.`: absent.

## SPEC-US-4 : Screen

**RG-ST70-4.1 : Words and filters** `@Invariant`
- **AC:** AC-4.1, 4.2, 4.3. **Expression:** labels: `working` "Working", `waiting_permission` "Waiting for your permission", `waiting_answer` "Waiting for your answer", `silent` "Silent" (with "No sign of activity for N min" when `silent_secs` is present), `idle` "Idle", `finished` "Finished", `not_found` "Not found", `unknown` "Unknown: no recent report". Filters, in order: All (every row), Waiting for you (`waiting_permission`, `waiting_answer`), Working (`working`), Silent (`silent`), Idle or finished (`idle`, `finished`, `not_found`, `unknown`); each tab shows its count over the rows of the selected project (the orchestrator's row is one of them: the frame counts it under Working). The orchestrator's own line and card keep the server words (A-5): the same orchestrator can read "working" there and "Waiting for your answer" in the panel, a stated cost. A row without `shown` takes the word of its `state` (map of ST-45: `active` to `working`, `inactive` to `idle`, `stopped` to `finished`, the others to themselves). The `STATE` map for server words stays for the orchestrator line.
- **Cases:** nominal: five tabs with counts; edge: old server without `shown`; edge: unknown `shown` word: shown as `unknown`, in "Idle or finished"; edge: empty tab: its empty message.

## Invariants and properties

| Id | Statement |
|---|---|
| INV-ST70-1 | `shown` is a pure function of `(state, ask, age_ms)`: same inputs, same word; every `state` maps to exactly one of the nine rows. |
| INV-ST70-2 | `stopped`, `not_found`, `unknown` never show a wait or silence (rows 1 to 3 first). |
| INV-ST70-3 | No write: the store generation, records, items and files are the same before and after a list. |
| INV-ST70-4 | `silent` implies `state = active` and a readable last sign. |
| PROP-ST70-1 | For any `(state, ask, age_ms)`, the result is in the closed list; `silent_secs` is present iff `shown = silent`, and equals `age_ms / 1000`. |
| PROP-ST70-2 | Clearing the ask of a session (authorizing, refusing, sending back) never changes a `stopped`, `not_found` or `unknown` session's word. |

## Test matrix (literal values)

| # | Case | Expected |
|---|---|---|
| 1 | each of the nine rows, one input each | the word in the table |
| 2 | `active`, age 1 800 000 / 1 800 001 ms, last sign present | `working` / `silent`; at 1 860 000 ms `silent_secs` 1860 |
| 3 | `active`, no last sign, any age | `working` |
| 4 | `inactive`, age 99999 | `idle` |
| 5 | `stopped` + `Answer` | `finished` |
| 6 | `waiting_permission` tool state + `Answer` | `waiting_permission` |
| 7 | `Answer` and `Permission` both | `waiting_answer` |
| 8 | store: decision active, recipient pilot, `session = a` | `a` has `Answer`; `b` none |
| 9 | store: same item after `authorize`, after `send back`, after done | no ask |
| 10 | store: decision with `session = a` claimed, `verified` 0; and one with empty `session` | no session has an ask |
| 11 | transcript fixture touched 31 min ago, 29 min ago, absent, tool `codex` | silent, working, working, working |
| 11c | main transcript 40 min old, a `subagents/agent-x.jsonl` 2 min old / 40 min old | `working` / `silent` |
| 11d | id `../x` or empty | absent, never silent |
| 11b | `active` session on a long command (transcripts 40 min old, process alive) | `silent` (stated ceiling, not a defect) |
| 9b | critical request, run failed (authorized consumed, item active) | `Permission` ask |
| 12 | `session list` twice | rows equal, store generation unchanged |
| 13 | UI: five filters with counts on a fixture of 5 sessions | All 5, Waiting 3, Working 1, Silent 1, Idle or finished 0 (the wireframe's numbers) |
| 14 | UI: row without `shown`, `state = inactive` | label "Idle" |
