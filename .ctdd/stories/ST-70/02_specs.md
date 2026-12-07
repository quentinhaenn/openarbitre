# Functional specifications: ST-70, Session states as the wireframe lists them

## Traceability
- Source: `01_story.md`; wireframe 03a, 01b, `jargon.md`, `notifications.md`; ST-38a specs (state vocabulary, `state_now`, INV-ST38a-5: a failed read changes nothing); ST-33 (gesture deposit, forms, recipient); ST-44 (go, `authorized`).
- Code read at `8b3341d`. Rule ids `RG-ST70-n.m`; code words: session, `chantier` = story.
- Status: DRAFT v1 (phase 5 in `05_da_review.md`). Phases 1 to 4 written by hand: the skills return instructions only; the ST-50 format was followed.

## Glossary

| Term | Definition |
|---|---|
| server state | `State` of `session.rs`, as `state_now` gives it: `active`, `waiting_permission`, `inactive`, `stopped`, `not_found`, `unknown`. Unchanged; the cap, alerts and the orchestrator read it. |
| shown state | The wireframe word of one session at list time: `working`, `waiting_permission`, `waiting_answer`, `silent`, `idle`, `finished`, `not_found`, `unknown`. Derived, never stored. |
| ask | A request the session deposited that still needs the pilot (RG-ST70-2.1). `Ask::Answer` (decision, by-hand) or `Ask::Permission` (authorize). |
| last sign | Last write time of the conversation transcript of a session of the tool `claude`, in ms; absent when unreadable (RG-ST70-3.1). |
| `SILENT_SECS` | 1800 (30 minutes, wireframe). |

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
| 7 | `state = active` and `age > SILENT_SECS` | `silent` |
| 8 | `state = active` | `working` |
| 9 | `state = inactive` | `idle` |

  `age` = now minus last sign, seconds; absent last sign: row 7 never matches. Rows 1 to 3 come first: an ended or unknown session shows no wait even when a request is pending (the request stays in Needs you). A request answered as `Answer` wins over a `Permission` one (the agent lacks information only the pilot has).
- **Output:** `agents.session.list` rows gain `shown` (word) and, only when `shown = silent`, `silent_secs` (integer). Add-only: no existing field changes, no record changes. `state`, `alert`, `session refresh`, the cap and `live` are untouched.

**RG-ST70-1.2 : Read only** `@Invariant`
- Nothing in this story writes a record, an item or a file, stops a session, or reads `shown` to authorize anything. `shown` is not input of `session stop`, the cap, the phase gate or the gate of the pilot.

## SPEC-US-2 : Ask

**RG-ST70-2.1 : Pending ask** `@Invariant`
- **AC:** AC-2.1, 2.2. **Expression:** a session `s` has an ask when some gesture record has `session = s.id`, its item is `active`, its recipient is `pilot`, and its `authorized` field is empty, and `verified = 1` (the depositor proved the session by its token). Form `decision` or `by_hand` gives `Answer`; form `authorize` gives `Permission`. The `session` field is the id the caller *claimed* (`ctx.caller`), proven or not; only `verified = 1` counts, so a claimed id without the token, or an empty one, counts for no session (the request is still in Needs you). A stale request (`stale` set) still counts: the agent still waits.
- Read from the `gesture` records and the items in one pass over each, once per list, not per session.
- **Cases:** nominal: a decision pending; edge: authorized request (go given, running): no ask; edge: request sent back to the agent (recipient `agent`); edge: item done or deleted; edge: two asks, one of each form (`Answer` wins); edge: depositor empty.

## SPEC-US-3 : Silent

**RG-ST70-3.1 : Last sign** `@Invariant`
- **AC:** AC-3.1, 3.2. **Expression:** for a session of the tool `claude` with a stored `tool_session`, the last sign is the modification time of `<claude home>/projects/*/<tool_session>.jsonl` (the file `effective_model_in` already finds: same home, same id guard against `/`, `\` and `.`), in ms since the epoch. Read only when `state = active` (the only state row 7 can use). Unreadable (no home, no file, no time) gives absent; absent never makes a session silent. A time in the future counts as age 0.
- **Why the transcript:** it is the one record of the tool's own activity that needs no cooperation from the session; see `arbitrations.md` A-1 for the alternatives.
- **Known ceiling (DA F-2):** the transcript is written per message. A session running one long command writes nothing until it returns, so it can be shown `silent` while it works. The screen says "No sign of activity for N min", not "of life". The age is computed from the context clock and the file time; a test dates its fixture from the same clock.
- **Cases:** nominal: age 1801 s silent; boundary: age 1800 s still working (strict `>`); edge: no file; edge: tool other than claude; edge: transcript touched now; edge: future mtime.

## SPEC-US-4 : Screen

**RG-ST70-4.1 : Words and filters** `@Invariant`
- **AC:** AC-4.1, 4.2, 4.3. **Expression:** labels: `working` "Working", `waiting_permission` "Waiting for your permission", `waiting_answer` "Waiting for your answer", `silent` "Silent" (with "No sign of activity for N min" when `silent_secs` is present), `idle` "Idle", `finished` "Finished", `not_found` "Not found", `unknown` "Unknown: no recent report". Filters, in order: All (every row), Waiting for you (`waiting_permission`, `waiting_answer`), Working (`working`), Silent (`silent`), Idle or finished (`idle`, `finished`, `not_found`, `unknown`); each tab shows its count over the rows of the selected project. A row without `shown` takes the word of its `state` (map of ST-45: `active` to `working`, `inactive` to `idle`, `stopped` to `finished`, the others to themselves). The `STATE` map for server words stays for the orchestrator line.
- **Cases:** nominal: five tabs with counts; edge: old server without `shown`; edge: unknown `shown` word: shown as `unknown`, in "Idle or finished"; edge: empty tab: its empty message.

## Invariants and properties

| Id | Statement |
|---|---|
| INV-ST70-1 | `shown` is a pure function of `(state, ask, age)`: same inputs, same word; every `state` maps to exactly one of the nine rows. |
| INV-ST70-2 | `stopped`, `not_found`, `unknown` never show a wait or silence (rows 1 to 3 first). |
| INV-ST70-3 | No write: the store generation, records, items and files are the same before and after a list. |
| INV-ST70-4 | `silent` implies `state = active` and a readable last sign. |
| PROP-ST70-1 | For any `(state, ask, age)`, the result is in the closed list; `silent_secs` is present iff `shown = silent`, and equals `age`. |
| PROP-ST70-2 | Clearing the ask of a session (authorizing, refusing, sending back) never changes a `stopped`, `not_found` or `unknown` session's word. |

## Test matrix (literal values)

| # | Case | Expected |
|---|---|---|
| 1 | each of the nine rows, one input each | the word in the table |
| 2 | `active`, age 1800 / 1801, last sign present | `working` / `silent`, `silent_secs` 1801 |
| 3 | `active`, no last sign, any age | `working` |
| 4 | `inactive`, age 99999 | `idle` |
| 5 | `stopped` + `Answer` | `finished` |
| 6 | `waiting_permission` tool state + `Answer` | `waiting_permission` |
| 7 | `Answer` and `Permission` both | `waiting_answer` |
| 8 | store: decision active, recipient pilot, `session = a` | `a` has `Answer`; `b` none |
| 9 | store: same item after `authorize`, after `send back`, after done | no ask |
| 10 | store: decision with `session = a` claimed, `verified` 0; and one with empty `session` | no session has an ask |
| 11 | transcript fixture touched 31 min ago, 29 min ago, absent, tool `codex` | silent, working, working, working |
| 11b | `active` session on a long command (transcript 40 min old, process alive) | `silent` (stated ceiling, not a defect) |
| 12 | `session list` twice | rows equal, store generation unchanged |
| 13 | UI: five filters with counts on a fixture of 5 sessions | All 5, Waiting 3, Working 1, Silent 1, Idle or finished 0 (the wireframe's numbers) |
| 14 | UI: row without `shown`, `state = inactive` | label "Idle" |
