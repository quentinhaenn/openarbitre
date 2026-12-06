# Functional specifications: ST-38b, Sessions: resume, one model per role, sandbox choice, pushed reply

## Traceability
- Source: `01_story.md` (this folder); frame `.ctdd/cadre/02_specs.md` SPEC-US-27 (RG-27.2, RG-27.3; INV-126, 127), SPEC-US-30 (RG-30.1 to 30.4, 30.6; INV-136 to 139, 141; RG-30.5 out of V1), RG-25.14 (INV-165), RG-25.6 (PROP-33), RG-26.5 (capabilities, cap), RG-21.8 (PROP-29: undelivered reply in alert), RG-27.1 (restart), AMB-31; frame `03_archi.md` (A-5: where-were-we on the foundation; store layout `agents/role/<name>`, session fields `parent`, `resumed_from`, `model_effective`); plan v4.2 (ST-50, ST-43 readers).
- Code read at `e8bad62`: `crates/agents/src/{launcher,session,reply,settings,chantier,key,refusal}.rs`, `adapters/claude_code.rs`; `crates/cli/src/wiring/{agents,agents_session,agents_chantier,agents_reply,arbitre_item}.rs`, `serve/refresh.rs`.
- Claude Code facts: each cited in `03_archi.md` ("Claude Code facts"), from `.ctdd/spikes/S7.md` and a local read-only replay on 2026-12-06 (2.1.337). Anything not measured is listed there as to confirm in the contract run (`arbitrations.md` A-6).
- Date: 2026-12-06. Status: DRAFT v2 (folds DA iteration 1: F-1 to F-10; see `05_da_review.md`; v1 in `history/`). Written in English. Phase 2 applied by hand: the `specificateur` skill returned instructions only; its format and the invariant/property rule were followed.
- Rule ids are `RG-ST38b-n.m`; each cites the frame rule it refines. The frame's French words are `session`, `role`, `work item` (code: `chantier`).

## Glossary

| Term | Definition |
|---|---|
| session | A started session record `agents/session/<id>`, id `s-<12 hex>` (ST-38a). The identity gestures and work item name. |
| tool reference (`tool_ref`) | The execution tool's short id of the session's current conversation. May change on resume. |
| tool session (`tool_session`) | The tool's full conversation id, read from the poll when the tool gives it (`sessionId`). Used to find the transcript. Cleared when `tool_ref` changes. |
| role | A word `[a-z0-9-]{1,32}` (the same words as phase roles, ST-39). |
| declaration | `(model, effort)` of a role, record `agents/role/<role>`. |
| assigned model | The declaration's model passed at launch; empty when the role has none. |
| effective model | The model the conversation really ran its last turn with, read from the tool's transcript; `unknown` when not read. |
| link | `{from, to, at, by}`, `by` = `launcher` or `pilot`: the tool reference of a session changed from `from` to `to`. Appended to the session's `links`, never edited. |
| wake | Starting a stopped conversation again with the tool's resume, optionally with a first message. |
| push | Record `agents/push/<key>`: a text to deliver to one session. `state`: `pending`, `delivered`, `failed`, `skipped`. |
| carrier | The started session a gesture's stored `session` names (the verified depositor). |
| answer states | The gesture reading states `authorized`, `answered`, `sent_back` (ST-44 `reading`). |
| unlinked | A tool session whose `cwd` is a session's copy and whose reference no record claims. |
| `D_PUSH` | 600 s, `K_TRIES` = 5, `MSG_MAX` = 1000 characters, `NOTE_MAX` = 500: constants of the push (`arbitrations.md` minor points). |

## Specifications by user story

### SPEC-US-1 : One model per role, declared once
**Ref:** US-1, RG-30.1 to 30.4, 30.6, INV-136 to 139, 141.

**RG-ST38b-1.1 : A declaration per role, by the pilot** `@Invariant` (refines RG-30.1; INV-136)
- **AC:** AC-1.1, AC-1.6. **Expression:** `agents.role.set {role, model, effort?}` is `pilot_only`: it writes `agents/role/<role>` (`model`, `effort`, `set_at`); a second call replaces it. `role` matches `[a-z0-9-]{1,32}`; `model` matches `[A-Za-z0-9][A-Za-z0-9._:-]{0,63}` (never a leading `-`: it cannot be read as a flag); `effort` is absent or one of `low, medium, high, xhigh, max` (the tool's own list, `claude --help`). Otherwise refusal `role_invalid`, `model_invalid` or `effort_invalid` naming the field, nothing written. `agents.role.list` is open and returns `{role, model, effort, set_at}` rows, oldest first. There is no way to delete a declaration (an undeclared role is a normal case, RG-ST38b-1.4).
- **Errors:** a stored declaration that no longer satisfies the above is treated as absent and listed with `problem: invalid`.

**RG-ST38b-1.2 : The model is the role's, chosen at launch** `@Invariant` (refines RG-30.2; INV-137)
- **AC:** AC-1.2. **Expression:** `launch(…, role)` passes `assigned = declaration(role).model` to the launcher as `LaunchSpec.model` and stores it as `model` with `model_source = role`. The launch input has no `model` property (the input schema forbids extra properties, so a call with `model` fails validation). `role` must match the role word pattern, else `role_invalid` (ST-38a took free text; ST-39 phases already use words).

**RG-ST38b-1.3 : Effort adjusted per task, declaration untouched** `@Invariant` (refines RG-30.4; INV-139)
- **AC:** AC-1.3. **Expression:** `effort(launch) = input.effort` if given, else `declaration.effort`, else none. The input is one of the five words (`effort_invalid` otherwise; ST-38a took a free word). No launch writes `agents/role/*`.

**RG-ST38b-1.4 : A role without declaration** `@Invariant` (refines RG-30.6; INV-141)
- **AC:** AC-1.4. **Expression:** `declaration(role)` absent → `LaunchSpec.model = None` (no `--model`), stored `model = ""`, `model_source = tool_default`; `session list` shows `model_assigned = "tool default"`; the launch output carries `model` = `tool default (role <role> has no declaration)`; the session gets the alert `role undeclared` (one, at launch). The launch is accepted.

**RG-ST38b-1.5 : A gap is flagged** `@Invariant` (refines RG-30.3; INV-138)
- **AC:** AC-1.5. **Expression:** `model_matches(assigned, effective)` is true iff, after removing a trailing `[…]` suffix from both, `effective == assigned`, or `effective == "claude-" + assigned`, or `effective` starts with `"claude-" + assigned + "-"`. `gap(s) ⇔ model_source(s) ≠ tool_default ∧ assigned(s) ≠ "" ∧ effective(s) known ∧ ¬model_matches`. A session started before this story has no `model_source`: it is compared when its stored `model` is not empty. The poll reads the effective model of each session whose state is `active`, `inactive` or `waiting_permission` and whose `tool_session` is known (`Launcher::effective_model`); the read ignores transcript lines marked `isSidechain: true` (a subagent) and the model `<synthetic>`, so only the session's own turns count; a value read replaces the stored `model_effective`; no value keeps the last one (never erased). The alert `model gap` is raised on entry into `gap` (one per entry; leaving re-arms, as `alert_transition`). `session list` shows `model_effective` (or `unknown`) and `model_gap` (`yes`/`no`).
- **Stated limits:** a launcher that cannot read the effective model leaves the watched rule "model in use" (RG-26.5). A session not started by OpenArbitre is not tracked, so RG-30.2 stays watched for it (frame RG-30.2, last sentence).

#### Case matrix: US-1

| # | Case | Type | Input | State | Expected | Rule |
|---|------|------|-------|-------|----------|------|
| 1 | Declare | Nominal | role.set reviewer sonnet high | none | stored; list shows it | 1.1 |
| 2 | Replace | Nominal | role.set reviewer opus | declared | replaced, one record | 1.1 |
| 3 | Bad role / model / effort | Error | `Reviewer`, `-x`, `huge` | — | `role_invalid`, `model_invalid`, `effort_invalid`, nothing written | 1.1 |
| 4 | Model with 65 characters, 64 characters | Edge | role.set | — | 65 refused, 64 accepted | 1.1 |
| 5 | A session calls role.set | Error | session catalogue | — | action not offered (`pilot_only`) | 1.1 |
| 6 | Launch passes the role's model | Nominal | launch reviewer | declared sonnet/high | spec `model = sonnet`, `effort = high`, stored `model_source = role` | 1.2, 1.3 |
| 7 | Launch with `model` | Error | input has `model` | — | input refused by the schema | 1.2 |
| 8 | Effort adjusted | Edge | launch effort `max` | declared `high` | spec `max`; declaration still `high` | 1.3 |
| 9 | Effort not a word | Error | `effort = fast` | — | `effort_invalid` | 1.3 |
| 10 | Undeclared role | Edge | launch planner | no declaration | no `--model`, `tool default` shown, alert `role undeclared`, accepted | 1.4 |
| 11 | Role not a word | Error | launch `Plan Writer` | — | `role_invalid`, nothing created | 1.2 |
| 12 | Alias and full name | Nominal | `sonnet` / `claude-sonnet-5-5` | — | match; `haiku` vs `claude-sonnet-5-5` mismatch | 1.5 |
| 13 | Boundary of the name | Edge | `sonnet` vs `claude-sonnetx-1`, vs `claude-sonnet`, vs `claude-sonnet-5-5[1m]` | — | no, yes, yes | 1.5 |
| 14 | Gap, once | Error | poll reads `claude-opus-5-1` for assigned `sonnet` | polls repeat | flagged, one alert; again the same value: no new alert | 1.5 |
| 15 | Gap clears and returns | Edge | effective matches, then differs | — | second alert | 1.5 |
| 16 | Effective unknown | Edge | transcript unreadable | — | `unknown`, no flag, last value kept | 1.5 |
| 17 | Old session, no source | Edge | stored `model = haiku`, effective `claude-sonnet-5-5` | — | flagged | 1.5 |
| 18 | Phase gate still first | Error | launch coder in `plan` | record exists | `phase_role_refused` (ST-39), no session, no model lookup written | 1.2 |

### SPEC-US-2 : A resumed session is the same session
**Ref:** US-2, RG-27.2, INV-126, AMB-31, RG-26.5 (capabilities, cap).

**RG-ST38b-2.1 : The identity is OpenArbitre's** `@Invariant` (refines RG-27.2; INV-126)
- **AC:** AC-2.1. **Expression:** gestures (`session`), work item (`chantier`), copy and branch name the session id `s-…`, never the tool reference. When `tool_ref` changes, nothing else is rewritten: the gestures and the work item of the old conversation are the new one's by construction (`gestes(s_ancienne) ∪ chantier(s_ancienne)` attached to the resumed conversation). The change is recorded as a link in `links` (`by launcher` or `pilot`); `tool_ref` is the current reference.
- **Stated limit (identity of the resumed conversation):** the stored side follows by construction; what the conversation *sends* does not. A plain wake keeps the saved options, so the token environment (S7 Q4). A copy started by the tool, or a conversation the pilot resumed in a terminal, deposits as verified only if it carries `ARBITRE_SESSION` and the token; otherwise its deposits are "unverified depositor" and `agents reply` refuses them. A session with at least one link therefore shows the watched rule "identity after a resume" (`watched_rules` takes `linked`). The contract run checks whether a copy keeps the settings (`arbitrations.md` A-6).

**RG-ST38b-2.2 : Resume** `@Invariant` (refines RG-26.5 `reprendre`, RG-27.2)
- **AC:** AC-2.1, AC-2.2, AC-2.3. **Expression:** `agents.session.resume {id, prompt?}` is open to the pilot and to a proven session of the same chantier (the rule of `stop`, `resume_not_allowed` otherwise). Checks, first failure wins, all under the launch lock: (1) the session exists (`session_unknown`); (2) the launcher has `Resume` (`launcher_cannot_resume`); (3) `state_now ∈ {stopped, not_found}`, else `session_running` naming the state and, for a live one, "stop it first with `agents.session.stop`" (`unknown` is refused too: it may be running, and the tool would start a copy beside it, S7); (4) the session has a `tool_session` or a `tool_ref` (`session_no_reference`); (5) its copy directory exists (`copy_missing`); (6) for a chantier with a stored record, `launch_allowed(role)` of the current phase (ST-39, `phase_role_refused`; a chantier without record is not gated); (7) the cap: the live sessions of the chantier, this one excluded, are fewer than `N_sessions` (`session_cap_reached`). `prompt` is 1 to `MSG_MAX` characters after control stripping and must not start with `-` (`prompt_invalid`).
- **Cap reservation (like a launch):** under the lock, before the tool is called, the stored state becomes `unknown` (live) and `resuming` = now (ms) is written. `plan_poll` skips a session whose `resuming` is under 120 s old, so a poll cannot write the old `stopped` over the reservation. Success and failure both clear `resuming`; a tool failure restores the previous stored state (`stopped` or `not_found`) before the error is returned. A crash leaves `resuming` and `unknown`: the stamp expires by itself and the next poll corrects the state.

**RG-ST38b-2.3 : What the tool answered** `@Invariant` (refines RG-27.2)
- **AC:** AC-2.1. **Expression:** `Launcher::resume(reference, message?)` returns `Resumed {tool_ref, copy: bool}`. `copy` is true when the tool says it started a copy; the new `tool_ref` is then the copy's. On success: `tool_ref := resumed.tool_ref`; if it differs from the old one, a link `(old, new, now, launcher)` is appended; `tool_session` is cleared (the poll fills it); the stored state stays `unknown` until the poll. Tool refusals map to `repo_not_trusted` (the tool's own text, as launch), `resume_refused`, `resume_failed`. The adapter passes no flag besides `--bg --resume <reference>` and the message as a positional argument (S7: any flag on `--bg --resume` starts a copy and drops the saved options).

**RG-ST38b-2.4 : Without a link: attach** `@Invariant` (refines RG-27.2, AMB-31)
- **AC:** AC-2.4. **Expression:** a session whose conversation the tool resumed without OpenArbitre is `stopped` or `not_found` here; its gestures are kept and the existing alert `session introuvable` (RG-21.8) stands. `agents.session.unlinked {id}` (open, read-only) returns `{tool_ref, name, state}` for each session of one fresh read of the tool whose `cwd` equals the copy of `id` and which no session record claims as its current `tool_ref`. `agents.session.attach {id, tool_ref}` is `pilot_only`: the session exists (`session_unknown`), `state_now ∈ {stopped, not_found}` (`session_running`), a fresh read contains `tool_ref` (`tool_ref_unknown`; a failed read is `session_read_failed`), no other record has it as current reference (`tool_ref_claimed`). It writes `tool_ref := tool_ref`, appends the link `(old, new, now, pilot)`, clears `tool_session` and the stored state. Under the launch lock.
- **Stated limit:** no automatic linking by name or by directory (`arbitrations.md` A-5): the tool keeps no documented field naming the old session (S7, Q4).

**RG-ST38b-2.5 : Nothing lost at a restart** `@Property` (refines RG-27.1)
- **AC:** AC-5.2. **State required:** the store file. **Simulator:** the process dropped and rebuilt on the same store. **Expression:** after a restart, the session records (state, `tool_ref`, `links`, `model_*`), the push records and the role declarations read back the same; the displayed state is `state_now` (it ages to `unknown` until the first poll, ST-38a).

#### Case matrix: US-2

| # | Case | Type | Input | State | Expected | Rule |
|---|------|------|-------|-------|----------|------|
| 19 | Resume after restart | Nominal | resume s | stopped, 2 gestures | woken with same reference; gestures and chantier untouched; no link | 2.1, 2.2, 2.3 |
| 20 | The tool answers a copy | Nominal | resume | stopped | `tool_ref` = the copy, one link `launcher`, gestures still on the same id | 2.1, 2.3 |
| 21 | Resume of a running session | Error | resume | `active` / `inactive` / `waiting_permission` / `unknown` | `session_running`, tool not called | 2.2 |
| 22 | Resume of a lost session | Nominal | resume | `not_found`, conversation known to the tool | woken | 2.2 |
| 23 | Tool refuses | Error | resume | stopped | `resume_refused`, stored state back to `stopped`, no link | 2.2, 2.3 |
| 24 | Untrusted repository | Error | resume | stopped | `repo_not_trusted` with the instruction | 2.3 |
| 25 | Cap | Error | resume | chantier at `N_sessions` live | `session_cap_reached`, tool not called | 2.2 |
| 26 | Cap, two resumes at once | Edge | two resumes | `N - 1` live | one wins, one `session_cap_reached` | 2.2 |
| 27 | Phase | Error | resume a planner | chantier in `code` | `phase_role_refused` | 2.2 |
| 28 | Chantier without record | Edge | resume | no record | not gated | 2.2 |
| 29 | Copy removed | Error | resume | copy released (ST-39) | `copy_missing` | 2.2 |
| 30 | Not the pilot, other chantier | Error | resume by a proven session of another chantier | — | `resume_not_allowed` | 2.2 |
| 31 | Prompt starts with `-` | Error | prompt `--x` | — | `prompt_invalid` | 2.2 |
| 32 | Tool resumed elsewhere | Edge | none | old `stopped`, a tool session in its copy | list shows it unlinked; gestures kept | 2.4 |
| 33 | Attach | Nominal | attach s tool_ref | old `not_found`, candidate present | link `pilot`; state cleared; poll then shows the new state | 2.4 |
| 34 | Attach a claimed reference | Error | attach | another record has it | `tool_ref_claimed` | 2.4 |
| 35 | Attach a reference the tool does not list | Error | attach | read has no such | `tool_ref_unknown` | 2.4 |
| 36 | Attach while it runs | Error | attach | `active` | `session_running` | 2.4 |
| 37 | Attach by a session | Error | session catalogue | — | action not offered | 2.4 |
| 38 | Restart | Property | drop and rebuild the process | sessions, links, pushes, roles stored | all read back | 2.5 |

### SPEC-US-3 : The answer reaches the session that asked
**Ref:** US-3, RG-25.6, PROP-33, RG-21.8, PROP-29, RG-26.5 (`envoyer_réponse`).

**RG-ST38b-3.1 : What is queued, and for whom** `@Property` (refines RG-25.6; PROP-33)
- **AC:** AC-3.1, AC-3.5. **Simulator:** several simulated sessions, launchers with and without the capability. **Expression:** only when the launcher has `SendReply`, `Resume` and `Stop`. On each session poll, for every gesture (stored status `active` or `done`, never `deleted`: a decision the pilot answered is `done` with `chosen` set) whose stored `session` names a started, **unreleased** session (the carrier), take its reading (`reply::reading`, copy not checked). The set is bounded by living sessions: a released carrier (ST-39) leaves it. The existing push keys are read once as a set; the keys of the readings are computed in memory. If the state is an answer state, the push key is `push-<16 hex of sha256(gesture id, state, stamp)>`, `stamp` = `authorized.at` (authorized), the chosen option key (answered), `sent_back.at` (sent_back). A push record absent for that key is created `pending` for the carrier, under the launch lock (the baseline of RG-ST38b-3.2 first). The same state seen again creates nothing. **Stated limit:** an answer changed back to a value already pushed (A, then B, then A) is not pushed again; the read route shows the current one. **No other session receives anything** about that gesture; a gesture with no carrier is left to the read route.

**RG-ST38b-3.2 : Baseline** `@Invariant`
- **AC:** AC-3.1. **Expression:** the first scan after this story (no record `agents/push-since/device`) writes that record and creates, for each answer state already present, a push in state `skipped`, so history is never replayed to sessions. Later scans create `pending` only.

**RG-ST38b-3.3 : A free message from the pilot** `@Invariant` (refines RG-25.12 by amendment, `arbitrations.md` A-1)
- **AC:** AC-3.6. **Expression:** `agents.session.send {id, text}` is `pilot_only`: the session exists and is unreleased (`session_unknown`), the launcher has the three capabilities (`launcher_cannot_push`), `text` is 1 to `MSG_MAX` characters after control stripping (`text_invalid`). It creates a `pending` push with origin `pilot` and returns `{push, state: pending}`. `agents.push.list {session?}` is open: rows `{id, session, origin, state, attempts, created_at, delivered_at, via, error}`, oldest first, with the pushed `text` added **only** when the caller is not a proven session (the pilot, the interface). A proven session gets only its own pushes and never the text (RG-25.6: addressed to one session; identity proof as `caller`). A wrong token claim is `identity_mismatch` (existing).

**RG-ST38b-3.4 : The text** `@Invariant` (refines RG-25.6)
- **AC:** AC-3.3. **Expression:** pure `push_text`. It always starts with `OpenArbitre:` (so it never starts with `-`), is one line, ends with `[<key>]`, is at most `MSG_MAX` characters, control characters stripped. Gesture answers carry the reading's own `next` line (the read route stays the single source): authorized → `OpenArbitre: the pilot gave the go on gesture <id>. <next> [key]`; answered → `... chose option <K> (<label>) on gesture <id>. [key]`; sent_back → `... sent gesture <id> back: <note up to NOTE_MAX>. [key]`. Free message: `OpenArbitre: message from the pilot: <text> [key]`.

**RG-ST38b-3.5 : When to deliver** `@Property` (refines RG-25.6, S7 `send_reply`)
- **AC:** AC-3.2. **Expression:** one tick delivers at most one push, the oldest `pending` (then oldest first). Pure `plan_delivery(state_now)`: `stopped` → `Wake`; `inactive` → `StopThenWake`; `active`, `waiting_permission`, `unknown`, `not_found` → `Wait(state)`. Order for a wake: first the checks of RG-ST38b-2.2 steps (5) to (7) (copy present, phase, cap; for a `StopThenWake` the session is already live, so the cap counts the others), then, for `StopThenWake`, one fresh `read` of the tool that must map the session's entry to `inactive` (otherwise `Wait`), then `stop`, then `resume(reference, text)`. A refused check never stops the session. The stop of a push does **not** apply `copy_in_use` (ST-38a `session_stop`): the answer being pushed is often the go that makes the gesture `authorized` in that very copy, and the stop is immediately followed by the wake of the same conversation. A failed check leaves the push `pending` with `error` = the refusal id and does not count as a try. The wake uses the same `resuming` stamp as RG-ST38b-2.2. **Delivery never interrupts a turn:** `stop` is called only after that fresh read says `inactive`.
- **Stated ceiling:** a human attached to the session in a terminal looks idle to the tool and would be disconnected by the stop. The tool shows no documented marker of an attached terminal.

**RG-ST38b-3.6 : Outcome, retries, alerts** `@Invariant` (refines RG-21.8; PROP-29)
- **AC:** AC-3.4. **Expression:** success → `delivered`, `delivered_at`, `via` = `same` or `copy`; a copy appends the link (RG-ST38b-2.3). A tool failure → `attempts + 1`, `error` = the tool's message; at `K_TRIES` the push is `failed` and the session gets the alert `reply failed` (the read route stays). A `pending` push older than `D_PUSH` (from `created_at`) raises once the alert `reply not delivered` on its session (`alerted` stamped on the push). Alerts reuse the session's `alerts` list (kept 50).
- **Stated ceiling:** a crash after the tool woke the session and before `delivered` is written leaves the push `pending`: it is delivered again when the session is next idle. The key at the end of the text lets the session recognise it.

**RG-ST38b-3.7 : Bounded work in the loop** `@Invariant` (refines ST-38a M1)
- **Expression:** the scan and the delivery run inside `agents.session.refresh` (no new timer), after the poll's write. A delivery is bounded by the adapter's timeouts (stop 15 s, wake 60 s). After a delivery attempt the tick reads the tool once more and renews the time of the last good read, so the other sessions' states do not age to `unknown` because of it. With no pending push the tick adds no tool call.

**RG-ST38b-3.8 : Capability watched** `@Invariant` (refines RG-26.5)
- **AC:** AC-3.5. **Expression:** `Capability::SendReply` lacking → nothing is queued, `session list` shows the watched rule "push of a reply" and the read route (ST-44) is the only one, unchanged. `Capability::ReplyToBusy` is declared by no launcher in V1 → the rule "reply to a busy session" is always shown watched, reason: delivered when the session is idle or stopped, never while it works.

#### Case matrix: US-3

| # | Case | Type | Input | State | Expected | Rule |
|---|------|------|-------|-------|----------|------|
| 39 | Go on an idle session's gesture | Nominal | go | carrier `inactive` | queued; tick: read says inactive, stop, wake with text containing the `next` line; `delivered`, `via same` | 3.1, 3.4, 3.5 |
| 40 | Stopped carrier | Nominal | option chosen on a decision gesture (stored `done`, `chosen` set) | carrier `stopped` | queued by the scan, wake without stop | 3.1, 3.5 |
| 41 | Busy carrier | Edge | note sent back | `active` | stays pending, tool not stopped; later idle: delivered | 3.5 |
| 42 | Waits for permission | Edge | answer | `waiting_permission` | pending, no stop | 3.5 |
| 43 | Unknown, not found | Edge | answer | `unknown` / `not_found` | pending | 3.5 |
| 44 | Idle at plan, busy at the fresh read | Edge | answer | stored `inactive`, tool says busy | no stop, pending | 3.5 |
| 45 | Two sessions | Error | answer to A's gesture | A, B alive | only A's push; B has none | 3.1 |
| 46 | Gesture without carrier | Edge | deposit by unstarted identity | — | nothing queued | 3.1 |
| 47 | Same answer twice | Edge | scans repeat | — | one record | 3.1 |
| 48 | New go after revoke | Edge | grant, revoke, grant | different `authorized.at` | two pushes | 3.1 |
| 49 | Baseline | Edge | first scan, 3 answered gestures exist | — | 3 `skipped`, nothing delivered; a later answer is `pending` | 3.2 |
| 50 | No capability | Edge | answer | launcher without `SendReply` | nothing queued; watched row shown | 3.1, 3.8 |
| 51 | Free message | Nominal | send s "hello" | carrier `stopped` | pending push origin pilot, delivered | 3.3 |
| 52 | Message too long, empty, control characters | Error | 1001, 0, `a\u0007b` | — | `text_invalid` for the first two; third accepted, character stripped | 3.3 |
| 53 | Not the pilot | Error | a session calls send | — | action not offered | 3.3 |
| 54 | Text of each state | Nominal | the four texts | — | literal strings; ≤ 1000 characters; note cut at 500; starts with `OpenArbitre:` | 3.4 |
| 55 | The tool answers a copy to the wake | Edge | wake | stopped | `via copy`, link recorded | 3.6, 2.3 |
| 56 | Tool failure | Error | wake fails | — | attempts 1, error stored, pending; fifth failure: `failed` and alert | 3.6 |
| 57 | Ten minutes pending | Edge | clock +600 s | busy | one alert; none again | 3.6 |
| 58 | Cap or phase refuses the wake | Edge | answer | chantier full / role out of phase, carrier `inactive` | pending with the refusal id, not a try, **session not stopped** (simulator stop log empty) | 3.5 |
| 59 | The answer's gesture is the go | Edge | go | carrier idle with the gesture authorized in its copy | stop is not refused by `copy_in_use` | 3.5 |
| 60 | Attach then deliver | Nominal | pending push, carrier `not_found`, attach | — | next tick delivers | 3.5, 2.4 |
| 61 | Loop budget | Edge | slow wake | other sessions | `read_at` renewed after; no session turns `unknown` | 3.7 |
| 62 | Restart with pending pushes | Property | rebuild | pending | still pending, delivered later | 2.5 |
| 72 | Scan scope | Edge | 200 answered gestures of a released session, 1 of a live one | — | only the live carrier's is read; no record for the released | 3.1 |
| 73 | A session reads `push list` | Error | proven session A calls it | pushes for A, B and the pilot | only A's rows, no `text`; the pilot sees all rows with `text` | 3.3 |
| 74 | Resumed copy without the environment | Edge | resume answers a copy | copy deposits with no token | deposit "unverified"; the session shows the watched rule "identity after a resume" | 2.1 |
| 75 | No link, no rule | Nominal | plain wake, same reference | — | rule not shown | 2.1 |
| 76 | Poll during a resume | Edge | poll runs while the tool call is pending | old conversation `stopped` | state stays `unknown`; second resume refused by the cap; after 120 s the stamp is ignored | 2.2 |
| 77 | Sidechain and synthetic lines | Edge | transcript tail ends with a subagent line (`haiku`) and a `<synthetic>` line after the session's own `sonnet` line | assigned `sonnet` | effective `sonnet`, no gap | 1.5 |

### SPEC-US-4 : Sandbox follows the parent
**Ref:** US-4, RG-25.14, INV-165, RG-26.5.

**RG-ST38b-4.1 : Inherited sandbox** `@Invariant` (refines RG-25.14; INV-165)
- **AC:** AC-4.1, AC-4.2. **Expression:** `sandbox(launch) = input` if given; else `sandbox(caller)` when the caller is a proven session; else the pilot's default setting. The session record stores `parent` (the caller's id, empty for the pilot). The existing guards stay: a sandboxed caller cannot start an unsandboxed session (`sandbox_downgrade`), a sandbox asked of a launcher without `Restrict` is refused (`sandbox_unsupported`). `session list` shows `parent`.

| # | Case | Type | Input | State | Expected | Rule |
|---|------|------|-------|-------|----------|------|
| 63 | Omitted, sandboxed parent | Nominal | launch by session, no sandbox | parent sandbox on | child sandbox on, `parent` stored | 4.1 |
| 64 | Omitted, unsandboxed parent, default on | Edge | launch by session | parent off, default on | child off (the parent's choice wins over the default) | 4.1 |
| 65 | Omitted by the pilot | Nominal | launch | default on | on, `parent` empty | 4.1 |
| 66 | Sandboxed parent asks `no` | Error | sandbox = no | — | `sandbox_downgrade` (existing) | 4.1 |
| 67 | Launcher cannot restrict | Error | sandbox yes | no `Restrict` | `sandbox_unsupported`, nothing created (existing) | 4.1 |

### SPEC-US-5 : Where were we
**Ref:** US-5, RG-27.3, INV-127, RG-27.1; frame archi A-5 (an action of the foundation).

**RG-ST38b-5.1 : The question** `@Invariant` (refines RG-27.3; INV-127)
- **AC:** AC-5.1. **Expression:** `arbitre.item.where` (foundation, open, read-only) returns `{items: [...], counts}`: every item whose `status ∈ {active, unknown}` (`unknown` = a source not read in time, as `arbitre.item.list`), with `waiting_pilot = recipient is pilot ∧ status = active`; no `done` or `deleted` item ever; the waiting ones first, then oldest first. Rows have the fields of `arbitre.item.list`. It is derived from the same reading as `arbitre.item.list` and never writes. Sessions, links and pushes are read by `session list` and `push list` (RG-ST38b-2.5).

| # | Case | Type | Input | State | Expected | Rule |
|---|------|------|-------|-------|----------|------|
| 68 | Mixed piles | Nominal | where | 5 done, 3 active (1 for an agent), 1 unknown | 4 rows, the pilot's first, no done | 5.1 |
| 69 | Nothing alive | Edge | where | only done / deleted | empty list, counts 0 | 5.1 |
| 70 | After restart | Property | rebuild | as 68 | same answer | 5.1, 2.5 |
| 71 | All surfaces | Nominal | CLI and tool server | — | same rows (catalogue parity) | 5.1 |

## Invariants and properties

| Id | Statement | Source |
|---|---|---|
| INV-ST38b-1 | One declaration per role; only the pilot sets it (`pilot_only`, absent from sessions' catalogue) | RG-ST38b-1.1, INV-136 |
| INV-ST38b-2 | The model passed at launch is the role's declaration; the launch input has no model | RG-ST38b-1.2, INV-137 |
| INV-ST38b-3 | `gap` needs a role-assigned model, a known effective model and a mismatch; unknown is never flagged | RG-ST38b-1.5, INV-138 |
| INV-ST38b-4 | No launch changes a declaration | RG-ST38b-1.3, INV-139 |
| INV-ST38b-5 | An undeclared role launches with the tool default, shows it, alerts | RG-ST38b-1.4, INV-141 |
| INV-ST38b-6 | Gestures and work item follow the session id; a changed tool reference is recorded as a link; without a link the session is `introuvable` and the pilot attaches | RG-ST38b-2.1, 2.4, INV-126 |
| INV-ST38b-7 | A session whose state is not `stopped` or `not_found` is never resumed or attached; a poll cannot undo a resume's reservation | RG-ST38b-2.2, 2.4 |
| INV-ST38b-8 | A resume and a wake obey the cap, the phase and the existence of the copy | RG-ST38b-2.2, 3.5 |
| INV-ST38b-9 | Sandbox: input, else the proven caller's, else the default; never weaker than the caller's | RG-ST38b-4.1, INV-165 |
| INV-ST38b-10 | `where` has every active or unknown item and no done or deleted one | RG-ST38b-5.1, INV-127 |
| PROP-ST38b-1 | A pushed answer reaches the carrier and no other session, with or without the capability; a session never reads another's push | RG-ST38b-3.1, 3.3, PROP-33 |
| PROP-ST38b-2 | `stop` is called only after a fresh read of the tool says `inactive`; a busy, waiting or unknown session is never stopped by a push | RG-ST38b-3.5 |
| PROP-ST38b-3 | Each answer state is queued once (same key, one record); history before the baseline is never pushed; a queued push is delivered at least once and survives a restart | RG-ST38b-3.1, 3.2, 3.6, 2.5 |
| PROP-ST38b-4 | A reply not delivered after `D_PUSH` is in alert; a failing delivery stops at `K_TRIES` | RG-ST38b-3.6, PROP-29 |

## Error ids added (refusals, add-only)
`role_invalid`, `model_invalid`, `effort_invalid`, `session_unknown`, `launcher_cannot_resume`, `session_running`, `session_no_reference`, `copy_missing`, `resume_not_allowed`, `resume_refused`, `resume_failed`, `prompt_invalid`, `tool_ref_unknown`, `tool_ref_claimed`, `launcher_cannot_push`, `text_invalid`. Reused: `repo_not_trusted`, `session_cap_reached`, `phase_role_refused`, `sandbox_downgrade`, `sandbox_unsupported`, `session_read_failed`.

## Actions added
Open: `agents.role.list`, `agents.session.resume`, `agents.session.unlinked`, `agents.push.list`, foundation `arbitre.item.where`. `pilot_only`: `agents.role.set`, `agents.session.attach`, `agents.session.send`. Changed: `agents.session.launch` loses `model`, gains the enum on `effort`, the role word, the inherited sandbox; `agents.session.list` gains `model_source`, `model_gap`, `parent`, `links`, `pending_replies`.
