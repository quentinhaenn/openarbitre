# Functional specifications: ST-43, Seeing usage limits coming, and work that goes on without me

## Traceability
- Source: `01_story.md` (this folder); frame `.ctdd/cadre/02_specs.md` SPEC-US-31 (RG-31.1 to 31.6; PROP-42, 43, 44, 56), SPEC-US-30 (RG-30.1 fallbacks, RG-30.5 out of V1), RG-26.1, RG-26.5 (capabilities, watched rules), AMB-34; ST-38b specs (`RG-ST38b-*`, read from `origin/st-38b/story`; ST-43 builds on its merged code: roles, `model_source`, `links`, push, `plan_delivery`).
- Code read at `5ebd796`: `crates/agents/src/{launcher,session}.rs`, `adapters/claude_code.rs`, `crates/cli/src/wiring/agents_session.rs`. `role.rs`, `wake.rs`, `agents_role.rs`, `agents_wake.rs` do not exist yet (ST-38b implementing): rules below name their designed interface (`03_archi.md`, ST-38b).
- Claude Code facts: `03_archi.md` ("Claude Code facts"), each with its source.
- Date: 2026-12-06. Status: DRAFT v2 (folds DA iteration 1: F-1 to F-7; see `05_da_review.md`). Written in English. Phase 2 applied by hand: the `specificateur` skill returned instructions only; its format and the invariant/property rule were followed.
- Rule ids are `RG-ST43-n.m`; each cites the frame rule it refines or **departs from** (a departure is stated and goes to `arbitrations.md`).

## Departures from the frame (stated up front)

| Frame | Here | Why | Arbitration |
|---|---|---|---|
| RG-31.1: consumption **and ceiling** per limit, estimated end | consumption of the module's sessions only; no ceiling, no estimate; the limit is known from its **events** | the tool exposes neither (`03_archi.md`) | A-1 |
| RG-31.2: warn at θ = 80 % of the ceiling | not built; shown as a watched rule; the alert comes at the **event** | no ceiling to compare to | A-1 |
| RG-31.3: on limit, first fallback, "sinon attente" | fallback only for a **model-scoped** limit; account-wide or unknown scope waits | a same-provider fallback does not escape an account-wide limit | A-2 |
| RG-31.3: state `attente de limite` | derived value shown beside the state, not a new `State` | RG-26.1: state is a function of the tool's report; the limit is the session's own last words | A-3 |
| AMB-34: return to the main model at the next task boundary | no automatic return in V1 | no notion of task boundary in a session | A-4 |

## Glossary

| Term | Definition |
|---|---|
| provider | The family of models a launcher reaches. One value today: `claude-code`. |
| limit event | A fact read from a session's transcript: its last conversation line is a usage-limit rejection. Record `agents/limit/<key>`. |
| kind | The tool's limit type word, kept as written (`five_hour`, `seven_day`, others). |
| scope | `account` (every model of the provider shares it) or `model <name>` (one model). Derived from the kind by a table; unknown kinds are `account`. |
| lift time | `resets_at`, epoch seconds the tool gives, converted to ms. |
| wait | An open event (not closed, not cancelled) of a session: shown as `waiting_limit` beside the state. |
| closed | An event whose session produced a later conversation line, or whose wake succeeded. |
| cancelled | An event cleared because the pilot stopped the session (`agents.session.stop`). |
| wake | The ST-38b push route (`plan_delivery`, stop then resume for an idle session, resume for a stopped one). |
| fallbacks | Ordered list, at most three, of model names in `agents/role/<role>` (add-only field, ST-38b record). |
| switch | A resume of the session's conversation on a fallback model. Recorded as an entry of the session's `switches`, and as a link (new tool reference). |
| consumption | `tokens` the tool counts for one session job (`~/.claude/jobs/<tool_ref>/state.json`), a number or unknown. |
| `LIFT_MARGIN` | 60 s after the lift time before a wake. |
| `WAKE_BACKOFF` | 300 s between two wakes of one event whose limit has not lifted. |
| `K_WAKES` | 3, wakes per event before "limit not lifting". |
| `MAX_FALLBACKS` | 3. |

## Specifications by user story

### SPEC-US-1 : A limit is noticed and its end is known
**Ref:** US-1, RG-31.1 (events only), RG-31.4, RG-31.5, RG-31.6, RG-26.1.

**RG-ST43-1.1 : An event is read from the transcript, never inferred** `@Invariant` (refines RG-31.1, RG-31.6)
- **AC:** AC-1.1. **Expression:** `Launcher::limit_event(tool_session) -> Option<LimitFact>` where `LimitFact { kind, resets_at_s, at_ms }`. Pure `parse_limit(line) -> Option<LimitFact>` over the **last conversation line** (type `assistant` or `user`, not `isSidechain`, ignoring `system`, `attachment`, `api-request-*`, `queue-operation` lines) of the last 64 KB of the transcript: it is a fact iff `error == "rate_limit"` ∧ `apiErrorStatus == 429` ∧ `quotaLimits.status == "rejected"` ∧ `quotaLimits.resetsAt` is a positive integer ∧ `quotaLimits.rateLimitType` matches `[a-z0-9_]{1,32}` (the kind goes into a pushed text and a key: nothing else is accepted). Any other shape, any read failure → `None`. `kind` is `rateLimitType`; `resets_at_s` is `quotaLimits.resetsAt`; `at_ms` is the line's `timestamp` (ISO) or the read time when unparsable. Other `quotaLimits` fields (`overageStatus`, `unifiedRateLimitFallbackAvailable`) are not read: nothing here uses them. The text of the message is never parsed (it carries a local-time wall clock).
- **Errors:** `resetsAt` more than 8 days after `at_ms` or before it by more than 1 h → `None` (a corrupt value is not trusted).

**RG-ST43-1.2 : One event record per (session, limit)** `@Invariant` (refines RG-31.4)
- **AC:** AC-1.1, AC-1.4. **Expression:** key `lim-<16 hex of sha256(session id, kind, resets_at_s)>`; the same fact read again at the next polls creates nothing (idempotent). **Same key on a `closed` event:** if the event has at least one wake, it **reopens** (`status = open`, last wake outcome `rejected_again`, RG-ST43-2.2: the wake's own notice is a later conversation line that closes the event, and the renewed rejection is how the module learns the limit had not lifted); with no wake it is ignored (a stale line). The record `agents/limit/<key>`: `session`, `provider`, `kind`, `scope` (RG-ST43-1.3), `resets_at` (ms), `at`, `status` (`open`, `closed`, `cancelled`, `failed`), `wakes` (list of `{at, outcome}`, add-only), `action` (`wait` or `switch:<model>`), `alerted` (stamp). Read by every state of the poll that reads the transcript (ST-38b: `active`, `inactive`, `waiting_permission`); a session in another state keeps its stored event unchanged.

**RG-ST43-1.3 : Scope by table, unknown means account** `@Invariant` (departure from RG-31.3, A-2)
- **AC:** AC-1.5, AC-3.3. **Expression:** pure `scope_of(kind) -> Scope`: `five_hour`, `seven_day`, `overage` and **any unknown kind** → `Account`; a kind of the form `seven_day_<word>` with `<word>` a non-empty `[a-z0-9]+` → `Model(<word>)`. The table is one function and one test: adding a kind is one line. A `Model(w)` event concerns the session whose transcript carries it (it was rejected, whatever model answered); `w` only matters for **exposure** (RG-ST43-1.7: a live session whose model matches `w`, ST-38b `model_matches`) and for `decide`.

**RG-ST43-1.4 : Close when the session moved on** `@Property` (refines RG-26.1)
- **AC:** AC-1.3. **State required:** the transcript. **Simulator:** `SimLauncher` with scripted facts per poll. **Expression:** an `open` event whose session's `limit_event` is now `None` (a later conversation line that is not a rejection, the wake's notice included), or a fact with a different key (a different `resets_at_s` or kind), becomes `closed` at that poll; a stored `open` event is **never** closed on a poll that could not read (`None` from a failed read is not "moved on": the read distinguishes `NoFact` from `Unread`, `Launcher::limit_event -> Read<Option<LimitFact>>`). Closing never writes the session's state.

**RG-ST43-1.5 : Waiting is a derived value beside the state** `@Invariant` (departure, A-3)
- **AC:** AC-1.1. **Expression:** `session list` rows gain `limit` = `{kind, resets_at, action}` of the session's `open` event, else empty. `waiting_limit(s) ⇔ ∃ open event(s)`. `State` gains no variant. A session that is `active` with an `open` event shows both (the tool retried or the model is on the fallback): the pilot sees the event, the module does nothing more until the poll closes it.

**RG-ST43-1.6 : One alert per event, whatever the wait** `@Property` (refines RG-31.5; PROP-44)
- **AC:** AC-1.2. **Simulator:** clock + scripted facts. **Expression:** on creation of an event whose lift time is in the future, the session gets one alert `limit reached until <UTC time>` (`Alert::LimitReached`, entry only, like ST-38a's alert transitions: `alerted` stamped on the record). No alert at later polls, at the wake, or while the wait stands. A weekly limit (lift in days) is the same one alert.

**RG-ST43-1.7 : Exposure of the provider** `@Invariant` (refines RG-31.1)
- **AC:** AC-1.5. **Expression:** `agents.limits.show` (RG-ST43-4.1) lists, per provider, the `open` events with `scope == Account` once (grouped by `(kind, resets_at)`), and `exposed` = the live sessions of that launcher that have no open event of their own and, for a `Model(w)` event, whose model matches `w`.

#### Case matrix: US-1

| # | Case | Type | Input | State | Expected | Rule |
|---|------|------|-------|-------|----------|------|
| 1 | Rejection in the last line | Nominal | line with the five fields | session `inactive` | event `open`, kind `five_hour`, one alert | 1.1, 1.2, 1.6 |
| 2 | Same fact at the next 5 polls | Nominal | same | — | one record, one alert | 1.2, 1.6 |
| 3 | A line after the rejection | Edge | assistant line, `error` absent | event open | event `closed`, no alert | 1.4 |
| 4 | Poll cannot read the transcript | Edge | `Unread` | event open | stays `open` | 1.4 |
| 5 | Status `allowed` (not `rejected`) | Edge | `quotaLimits.status = allowed` | — | no event | 1.1 |
| 6 | `error` is `server_error` | Error | 500-style line | — | no event | 1.1 |
| 7 | `resetsAt` as a string, 0, negative, > 8 days out, absent; kind `Five Hour`, one with a newline, 33 characters | Error | eight lines | — | no event each | 1.1 |
| 7b | Lift already passed at detection | Edge | `resets_at` 10 s ago | — | event open, no alert, wake due at once | 1.6, 2.1 |
| 7c | Rejected again after a wake | Edge | same key after a delivered wake | event closed, wakes = 1 | event reopens, outcome `rejected_again` | 1.2, 2.2 |
| 8 | Message text says "limit" but fields absent | Error | text only | — | no event | 1.1 |
| 9 | Rejection in a subagent line (`isSidechain`) | Edge | sidechain last | — | ignored; the previous main line decides | 1.1 |
| 10 | Weekly limit, lift in 4 days | Edge | `seven_day` | — | event, one alert naming the time | 1.6 |
| 11 | Same limit, two sessions | Edge | two facts, same kind and `resets_at` | — | two events, provider shows one limit, both listed | 1.7 |
| 12 | Unknown kind `monthly` | Edge | kind `monthly` | — | `scope = Account` | 1.3 |
| 13 | `seven_day_opus` | Edge | kind | session on `claude-opus-5-1` | scope `Model(opus)`, applies | 1.3 |
| 14 | `seven_day_opus` in a session whose model in use is sonnet (a subagent hit it) | Edge | kind | session on sonnet | event open as the session was rejected; `decide` = `Wait` (model does not match); sessions on sonnet not listed as exposed | 1.3, 1.7, 3.2 |
| 15 | Active session with an open event | Edge | event open, state `active` | — | both shown | 1.5 |
| 16 | Restart | Property | store kept, process rebuilt | event open | event read back, no second alert | 1.2, 1.6 |

### SPEC-US-2 : The session goes on when the limit lifts
**Ref:** US-2, RG-31.3 ("reprise à la levée"), RG-26.5 (`reprendre`), ST-38b RG-ST38b-3.5.

**RG-ST43-2.1 : Wake at the lift** `@Property` (refines RG-31.3; PROP-56 wait branch)
- **AC:** AC-2.1, AC-2.4. **Simulator:** clock + `SimLauncher` with ST-38b's resume/stop. **Expression:** for an `open` event with `action = wait` and `now ≥ resets_at + LIFT_MARGIN` and `wakes` shorter than `K_WAKES` and the last wake older than `WAKE_BACKOFF`, the tick creates **one** push (ST-38b record `agents/push/<key>`, key `push-<16 hex of sha256(event key, wakes count)>`, origin `limit`, kind `Limit`) whose text is `OpenArbitre: the usage limit lifted (<kind>). Continue where you stopped. [<key>]` (ST-38b `push_text` rules: starts with `OpenArbitre:`, one line, ends with the key). Delivery is ST-38b's `plan_delivery`: `stopped` → wake, `inactive` → stop then wake, `active`/`waiting_permission`/`unknown`/`not_found` → wait, with its resume checks (copy present, phase, cap) first. This story adds no delivery code. `wakes` gains `{at, outcome: pending}`; ST-38b's outcome (`delivered`, `failed`) is copied at the next poll.

**RG-ST43-2.2 : Limit not lifted at the wake** `@Property` (refines RG-31.5)
- **AC:** AC-2.2. **Expression:** a fact with the **same key** read after a delivered wake (RG-ST43-1.2 reopen) means the limit had not lifted: the event is `open`, the wake outcome `rejected_again`; the next wake is not before `max(resets_at, now) + LIFT_MARGIN` and `WAKE_BACKOFF` after this one. After `K_WAKES` wakes for one event the event becomes `failed` and the session gets one alert `limit not lifting`; the module wakes it no more. A fact with a new key (a later `resets_at`) is a **new** event: its own alert, its own wakes.

**RG-ST43-2.3 : Pilot's stop cancels** `@Invariant` (refines RG-31.3)
- **AC:** AC-2.3. **Expression:** `agents.session.stop` (ST-38a) on a session with an `open` event sets it `cancelled` and its pending limit push `skipped`, under the launch lock. A session `stopped` without that call (restart, crash, the tool's own stop) keeps its event `open` and is woken. A push created by the module for a gesture answer is unaffected.

**RG-ST43-2.4 : Wake obeys everything a launch obeys** `@Invariant` (refines RG-ST38b-2.2, 3.5)
- **AC:** AC-2.1. **Expression:** a refused check (copy missing, phase refuses the role, cap reached) leaves the push `pending` (ST-38b alert `reply not delivered` after `D_PUSH` applies) and the event `open`; the session is never stopped by a refused check (ST-38b F-6). A chantier **ended or released** (ST-39) → event `cancelled` at the next scan.

#### Case matrix: US-2

| # | Case | Type | Input | State | Expected | Rule |
|---|------|------|-------|-------|----------|------|
| 17 | Lift passed, session idle | Nominal | clock = lift + 61 s | `inactive`, event wait | one push, stop then wake, event closed at next poll | 2.1 |
| 18 | One second before the margin | Edge | lift + 59 s | — | no push | 2.1 |
| 19 | Exactly at the margin | Edge | lift + 60 s | — | push created | 2.1 |
| 20 | Machine restarted during wait | Nominal | session `stopped`, event open | — | woken (resume without stop) | 2.1, 2.3 |
| 21 | Pilot stopped it | Error | stop action | event open | event `cancelled`, no push | 2.3 |
| 22 | Session busy at the lift | Edge | `active` | — | push waits, delivered when idle | 2.1 |
| 23 | Rejected again after the wake | Error | same fact at next poll | wakes = 1 | outcome `rejected_again`, next wake after backoff | 2.2 |
| 24 | Third failed wake | Error | wakes = 3 | — | event `failed`, one alert, no 4th wake | 2.2 |
| 25 | Later `resets_at` after a wake | Edge | new fact | — | new event, own alert | 2.2 |
| 26 | Phase refuses the role | Error | chantier in another phase | — | push pending, session not stopped | 2.4 |
| 27 | Cap reached | Error | `N_sessions` live | — | push pending | 2.4 |
| 28 | Chantier ended | Edge | released | — | event `cancelled` | 2.4 |
| 29 | Launcher without Resume | Edge | capability absent | — | event shown, no push, watched rule "wake after a limit" | 2.1 |

### SPEC-US-3 : A fallback model per role
**Ref:** US-3, RG-30.1, RG-31.3, RG-31.4, RG-30.3, AMB-34; PROP-56.

**RG-ST43-3.1 : Fallbacks are part of the role declaration** `@Invariant` (refines RG-30.1)
- **AC:** AC-3.1. **Expression:** `agents.role.set {role, model, effort?, fallbacks?}` (ST-38b, `pilot_only`): `fallbacks` is absent or a list of 0 to `MAX_FALLBACKS` names, each valid as a model (ST-38b `validate_model`: no leading `-`, 64 characters), without duplicates and without the role's own `model`; otherwise `fallbacks_invalid` naming the problem, nothing written. The record field is add-only; a replace without `fallbacks` clears them (a role declaration is replaced whole, as ST-38b 1.1). `agents.role.list` rows gain `fallbacks`. A stored value that fails the check is treated as empty.

**RG-ST43-3.2 : The decision, pure** `@Property` (refines RG-31.3; PROP-56)
- **AC:** AC-3.2, AC-3.3. **Expression:** `decide(event, role_fallbacks, model_in_use, tried, caps) -> Decision` with `Decision ∈ {Wait, Switch(model)}`: `Switch(m)` iff `scope(event) = Model(w)` ∧ `model_matches(w, model_in_use)` ∧ `m` = the first element of `role_fallbacks` not in `tried` ∧ `caps ∋ ResumeWithModel`; else `Wait`. `tried` = the models the session already ran for this event (the model in use at the event, and the fallbacks already switched to). Never a model outside `role_fallbacks`; never a switch on an `Account` or unknown scope; the function reads no clock and no store.

**RG-ST43-3.3 : The switch** `@Invariant` (refines RG-31.3, RG-31.4)
- **AC:** AC-3.2, AC-3.4, AC-3.5. **Expression:** `Launcher::resume_on(reference, model, message) -> Resumed` (declared by `Capability::ResumeWithModel`): continues the conversation on `model` and returns the new reference (a copy: S7 Q4) with ST-38b's `Resumed {tool_ref, copy}`. Under the launch lock, with the ST-38b reservation (state `unknown`, `resuming` stamp), checks as a resume (copy, phase, cap; the session must be `inactive` or `stopped`, never busy). On success: `tool_ref := new` and the link `(old, new, now, launcher)` (ST-38b), `model := model` with `model_source = fallback`, `switches` gains `{at, from, to, event, until}`, the event `action = switch:<model>` and `status = closed`. The role's declaration is untouched. A tool failure restores the stored state and leaves the event `open` with `action = wait`. `gap` (ST-38b) is computed against the session's current `model`, so a fallback is not a gap.
- **Stated limit:** the new conversation reference is a copy; its deposits are verified only if it kept the session's settings (ST-38b RG-ST38b-2.1: the watched rule "identity after a resume" shows).

**RG-ST43-3.4 : A fallback that is limited too** `@Property` (refines RG-31.3)
- **AC:** AC-3.2. **Expression:** after a switch, a new fact on the new reference is a **new** event for the same session; `tried` for it holds the previous models of that session since the first event of the series (the series ends when a session shows a conversation line that is not a rejection). When `tried ⊇ fallbacks` → `Wait` on that event.

**RG-ST43-3.5 : No automatic return in V1** `@Invariant` (departure from AMB-34, A-4)
- **AC:** AC-3.5. **Expression:** a switched session keeps `model` = the fallback; `session list` shows `model_assigned` (the role's primary) and `model_running` (the fallback) both. The next launch for the role uses the primary.

**RG-ST43-3.6 : Switch capability watched** `@Invariant` (refines RG-26.5)
- **AC:** AC-3.3. **Expression:** `Capability::ResumeWithModel` lacking → the watched rule "fallback model after a limit" is shown with the reason, and every decision is `Wait`. The Claude Code adapter does **not** declare it until the live run (`arbitrations.md` A-5) shows the call keeps the saved settings.

#### Case matrix: US-3

| # | Case | Type | Input | State | Expected | Rule |
|---|------|------|-------|-------|----------|------|
| 30 | Declare 2 fallbacks | Nominal | role.set coder sonnet, fallbacks [haiku, opus] | — | stored, listed | 3.1 |
| 31 | 4 fallbacks, 3 fallbacks | Edge | role.set | — | 4 refused, 3 accepted | 3.1 |
| 32 | Duplicate; equals the model; `-x`; 65 chars | Error | role.set | — | `fallbacks_invalid` each, nothing written | 3.1 |
| 33 | Replace without fallbacks | Edge | role.set | had 2 | cleared | 3.1 |
| 34 | Model-scoped limit, fallback, capability | Nominal | `Model(opus)`, in use opus, [sonnet] | — | `Switch(sonnet)` | 3.2 |
| 35 | Account-wide limit, fallbacks declared | Error | `Account` | — | `Wait` | 3.2 |
| 36 | No fallback declared | Edge | `Model(opus)`, [] | — | `Wait` | 3.2 |
| 37 | First fallback tried | Edge | tried [opus, sonnet], [sonnet, haiku] | — | `Switch(haiku)` | 3.2, 3.4 |
| 38 | All tried | Edge | tried ⊇ list | — | `Wait` | 3.4 |
| 39 | No capability | Edge | caps without it | — | `Wait` | 3.2, 3.6 |
| 40 | Model in use does not match the limited model | Edge | `Model(opus)`, in use sonnet | — | `Wait` | 3.2 |
| 41 | Switch recorded | Nominal | switch done | — | link, `switches` entry, `model_source = fallback`, event closed, no gap alert | 3.3 |
| 42 | Switch of a busy session | Error | `active` | — | refused, event stays open | 3.3 |
| 43 | Tool refuses | Error | resume_on fails | — | state restored, event `open`/`wait` | 3.3 |
| 44 | A session calls role.set | Error | session catalogue | — | action not offered | 3.1 |
| 45 | Model outside the list never chosen | Property | any inputs | — | `Switch(m)` ⇒ `m ∈ fallbacks` | 3.2 |

### SPEC-US-4 : Consumption known, and what is not
**Ref:** US-4, RG-31.1 (degraded), RG-31.2 (watched), RG-31.6; PROP-42, 43.

**RG-ST43-4.1 : The limits view** `@Invariant` (refines RG-31.1, RG-31.4)
- **AC:** AC-1.4, AC-4.1, AC-4.2, AC-4.4. **Expression:** `agents.limits.show` (open, read-only; every caller) returns, per provider: `provider`, `ceiling: "not exposed by the tool"` (a launcher that exposes ceilings would give numbers: the field is a union `unknown | {limit, used, resets_at}`), `estimate: none` while the ceiling is unknown, `events` (the last 10, newest first: key, session, kind, scope, resets_at, at, status, action, wakes, switches), `waiting` (count of sessions with an open event, the overview number), `exposed` (RG-ST43-1.7), `consumption` (RG-ST43-4.2), and `watched` (the provider's watched rules). A refusal of the read of one part leaves that part `unknown`, never absent.

**RG-ST43-4.2 : Consumption as the tool counts it, marked** `@Property` (refines RG-31.1, RG-31.6; PROP-42 degraded)
- **AC:** AC-4.1. **State required:** the tool's job file. **Simulator:** a fake claude home. **Expression:** `Launcher::consumption(tool_ref) -> Option<u64>`: the integer `tokens` of `<claude home>/jobs/<tool_ref>/state.json` (`ARBITRE_CLAUDE_HOME` as ST-38b), `None` when the file or field is absent or not a non-negative integer. The view lists `{session, role, model, tokens | unknown}` per live session and the sum per role, labelled `scope: "OpenArbitre sessions only"`. A sum with any `unknown` member is labelled `partial`. The number is never turned into a percentage, a rate or an end time.

**RG-ST43-4.3 : Forecast rules are watched** `@Invariant` (refines RG-31.2; PROP-43 departure, A-1)
- **AC:** AC-4.3. **Expression:** `watched_rules` (ST-38a) gains rows for `Capability::LimitCeiling` ("warning before a limit", "the tool exposes no ceiling: you are told when a limit is hit and when it lifts") and `Capability::ResumeWithModel` (RG-ST43-3.6) and `Capability::LimitFacts` ("limit events", "not read for this tool"). The Claude Code adapter declares `LimitFacts` only.

#### Case matrix: US-4

| # | Case | Type | Input | State | Expected | Rule |
|---|------|------|-------|-------|----------|------|
| 46 | Two sessions with tokens | Nominal | jobs files 120000, 30000 | one role | rows plus sum 150000, labelled | 4.1, 4.2 |
| 47 | Tokens field missing | Edge | file without it | — | `unknown`; sum `partial` | 4.2 |
| 48 | Tokens `-5`, `"12"`, `1.5` | Error | three files | — | `unknown` each | 4.2 |
| 49 | No jobs file | Edge | absent | — | `unknown`, not 0 | 4.2 |
| 50 | Ceiling unknown | Nominal | claude-code | — | `estimate: none`, text "ceiling not exposed by the tool" | 4.1 |
| 51 | Watched rows | Nominal | claude-code caps | — | "warning before a limit" and "fallback model after a limit" listed | 4.3 |
| 52 | Overview number | Nominal | 2 open events | — | `waiting = 2` | 4.1 |
| 53 | A launcher with a ceiling | Edge | simulated | — | numbers shown, estimate allowed | 4.1 |

## Dependencies identified

| Dependency | Type | Description | Impact |
|---|---|---|---|
| ST-38b merged (roles, `model_matches`, `links`, push, `plan_delivery`, `tool_session`, transcript tail read) | Internal | all four stories build on it | Blocking (start condition) |
| The tool's transcript line for a rejection | External, undocumented | the only source of a limit | Non-blocking: fail-soft to no event; fixtures from 12 real samples |
| The tool's job file `tokens` | External, undocumented | consumption | Non-blocking: `unknown` |
| `claude --bg --resume <id> --model <m> …` keeping saved settings | External, **unmeasured** | the switch | Non-blocking: capability off until the live run |
| Clock | Internal | lift time, margins | Non-blocking |

## Conflicts and ambiguities

| # | Rules | Description | Resolution proposed |
|---|---|---|---|
| [CONFLIT-1] | frame RG-31.1, 31.2 vs the tool | the frame needs a ceiling the tool does not give | RG-ST43-4.x, A-1 |
| [CONFLIT-2] | frame RG-31.3 vs the two observed limit kinds | the frame switches on any limit; the observed limits are account-wide | RG-ST43-1.3, 3.2, A-2 |
| [CONFLIT-3] | ST-38b "no session pushes text" vs RG-ST43-2.1 (a module-origin push) | ST-38b limits pushes to pilot answers and pilot text | the wake is the module's own act (RG-31.3 "reprise à la levée"), origin `limit`, text fixed; A-6 |
| [CONFLIT-4] | ST-38b gap alert vs a fallback | a fallback model differs from the role's | RG-ST43-3.3: the gap compares to the session's current `model` |

## Invariants candidates (synthesis C-TDD)

### @Invariant (stateless, blocking)
- `INV-ST43-1` : `parse_limit(line)` is `Some` only with the five fields valid and a kind of `[a-z0-9_]{1,32}`; any other shape is `None` — RG-ST43-1.1
- `INV-ST43-2` : the event key is a pure function of (session, kind, resets_at_s) — RG-ST43-1.2
- `INV-ST43-3` : `scope_of` maps `five_hour`, `seven_day`, `overage`, every unknown kind to `Account` — RG-ST43-1.3
- `INV-ST43-4` : `State` has no limit variant; the wait is derived from an open event — RG-ST43-1.5
- `INV-ST43-5` : `fallbacks` of a stored declaration are at most 3, distinct, none equal to `model`, each a valid model name — RG-ST43-3.1
- `INV-ST43-6` : a switch writes link, `switches` entry and `model_source = fallback`, never the role record — RG-ST43-3.3
- `INV-ST43-7` : a pilot stop sets the session's open event `cancelled` — RG-ST43-2.3
- `INV-ST43-8` : consumption is an integer or `unknown`, never a ratio — RG-ST43-4.2

### @Property (stateful, needs simulator)
- `PROP-ST43-1` : one alert per event, however many polls and whatever the lift time — simulator: clock + scripted facts — RG-ST43-1.6 (PROP-44)
- `PROP-ST43-2` : an open event is closed only when a poll read a later non-rejection line, never on an unread poll — simulator: scripted `Read` — RG-ST43-1.4
- `PROP-ST43-3` : at most `K_WAKES` pushes per event, none before `resets_at + LIFT_MARGIN`, spaced by `WAKE_BACKOFF` — simulator: clock + SimLauncher — RG-ST43-2.1, 2.2 (PROP-56 wait branch)
- `PROP-ST43-4` : `decide` returns `Switch(m)` only for `m ∈ fallbacks`, `m ∉ tried`, scope `Model` matching the model in use, capability present; never otherwise — pure with generated inputs — RG-ST43-3.2 (PROP-56)
- `PROP-ST43-5` : a session with a pilot stop is never woken by the module — simulator: SimLauncher — RG-ST43-2.3
- `PROP-ST43-6` : the view never shows an estimate while the ceiling is unknown — simulator: fake claude home — RG-ST43-4.1 (PROP-42 degraded)
- `PROP-ST43-7` : events, switches and wakes read back identical after a process restart on the same store — simulator: store rebuilt — RG-ST43-1.2
