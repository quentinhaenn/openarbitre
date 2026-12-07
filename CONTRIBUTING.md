# Contributing to arbitre

The rules below come from ST-01 (`.ctdd/stories/ST-01/`). Changing them is a **foundation amendment**.

## AI-assisted contributions

This project was developed with generative AI, and AI-assisted contributions are welcome on three conditions:

1. The change passes every quality gate: `ci` (tests, mutation testing) and `judge`.
2. You can explain the code you submit and the main trade-offs it makes, as if you had written it yourself.
3. For critical components (zone `Full`: the merge engine, cryptography, security), you can also explain the implementation details.

You remain responsible for the code you submit, whoever or whatever wrote it.

## Branches and PRs

- `main` is protected: every change goes through a PR, `.ctdd/` included.
- A PR is verified by two checks: `ci` (`scripts/ci.sh`) and `judge` (`scripts/lib/judge.py`).

## Language

Everything public in this repository is written in English: code, comments, messages, docs. The ST-01 cycle documents in `.ctdd/` are kept in French as history; they are not translated. The glossary below maps their terms to the names used in the code.

| Spec term (French, `.ctdd/stories/ST-01/`) | Code name |
|---|---|
| journal | `Log` |
| écriture | `Write` (fields `record`, `change`, `stamp`, `seen`, `author`) |
| donnée / `IdDonnee` | record / `RecordId` (`module`, `category`, `id`) |
| quoi | `Change` (`Field { name, value }` or `Delete`) |
| visée | `TargetKind` (`Delete` or `Field(Field)`) |
| cible | `Target` (`record`, `kind`) |
| vu | `Seen` (table), field `seen` |
| marque | `Stamp` `(l, c, a)` |
| horloge (hybride) | `HybridClock` (`new`, `issue`, `receive`) |
| horloge épuisée | `ClockExhausted` |
| horloge simulée | `SimClock` (feature `sim`; `set`, `advance`, `rewind`, `freeze`) |
| appareil / `IdAppareil` | device / `DeviceId` |
| auteur | `Author` (`CliUser`, `UiUser`, `Assistant`, `System`) |
| lot | batch; `BatchError`, `validate` |
| fusion / fusionner | merge / `Log::merge`, returns a `Report` |
| écrire (écriture locale) | `Log::write` |
| projection, état projeté | `Log::projection`, `RecordState`, `Status` (`Present`, `Deleted`) |
| retenue / gagnante | retained / winner |
| écartée (version écartée) | discarded (superseded version), `Log::discarded` |
| conflit | `Conflict` (`retained`, `discarded`), `Log::conflicts` |
| anomalie | `Anomaly`, `Log::anomalies` |
| rapport | `Report` (`new_discarded`, `new_conflicts`, `new_anomalies`) |
| avance, seuil σ | `Lead`, `Threshold`, `leads()`, `DEFAULT_THRESHOLD` |
| liste navigateur | browser list |
| juge | judge |
| rouge / vert | red / green |
| magasin, port `Store` | store, `Store` |
| appliquer (écriture locale) | `Store::apply_local` |
| `Store::appliquer` (lot reçu) | `Store::apply` |
| `ecritures_depuis`, position | `Store::writes_since`, `Position` |
| filigrane (par pair) | `Watermark`, `Store::watermark`, `Store::advance_watermark` |
| état d'horloge | `ClockState` |
| `StockagePlein` / `Corrompu` / `Indisponible` | `StoreError::StorageFull` / `Corrupted` / `Unavailable` |
| action | `ActionDescriptor` (name, summary, input and output schema, `mutating`, `logged_as`, `requires_network`); one operation of a module, exposed by every surface |
| action name, command path | dot-separated name, first segment = module id; command path = its words after `arbitre` (the reserved `arbitre` segment dropped) |
| group | a command path that is a strict prefix of an action's path |
| catalogue | `Catalog`: the validated descriptors of every wired module, built once per process |
| schema, property | `Schema` (JSON Schema subset, RG-ST03-4.3), `Property` (one command-line option in an input) |
| valeur structurée | `Value` (`Bool`, `Int`, `Str`, `List`, `Object`; no null, no float), `arbitre_core::Value` (re-exported from `value`); the ST-01 raw field value is `FieldValue` |
| JSON canonique | `encode`: sorted keys, no whitespace, fixed escaping |
| sortie | `Output` (= `Value`), human text from `render` |
| catégorie | `Category` (`Success`, `Refusal`, `Usage`, `ToolError`, `ModuleNotEnabled`), `exit_code`, `json_name` |
| erreur d'action | `ActionError` (`category`, `id`, `message`, optional `data`) |
| identifiant d'erreur | error id: stable `snake_case` string (`unknown_option`, `storage_busy`) |
| document résultat | result document: the one JSON object of `--json`, built by `document` |
| mode JSON | JSON mode: a command run with `--json` |
| emplacement du magasin | store location: `--store`, `ARBITRE_STORE`, platform default |
| module de test | test actions: foundation actions `arbitre.test.*` (command `arbitre test …`), feature `test-actions`, never shipped |
| module (ST-04) | `Module<S: Store>`: `id`, `actions`, `execute`, `revalidate`; registered in `crates/cli/src/modules.rs` |
| foundation module | the actions under id `arbitre` (`arbitre.module.*`, signals); always on, not a `Module` impl, not listed in `modules.rs` |
| toggleable module | every module of the build other than the foundation |
| enabled state | the toggleable modules enabled on this device: record `arbitre/module-state/<device hex>`, one field per module id, `1` on, `0` off |
| namespace | the `module` part of a `RecordId`; a module's namespace is its id |
| module store view | `ModuleStore`: the store as one module sees it, `(category, id)` only |
| context | `Context` (`author`, `clock`, `store`: the view, `ai`) |
| problem | `Problem` (`record`, `id`, `message`): one finding of `revalidate` |
| signal | dated note for the next command on this device: record `arbitre/signal/<device hex>-<ms>-<source>`, fields `at`, `source`, `message`, `read`; `signals::deposit` |
| fake module | `wiring/fake.rs`, instances `fake-a` and `fake-b`, feature `test-actions`, never shipped |
| surface | a way to reach actions (CLI now, MCP, GUI); `Surface` in `crates/cli/tests/support/surfaces/` |
| tool name | MCP name of an action: its name with `.` written `_` (`crates/cli/src/mcp/tools.rs`) |
| `arbitre mcp` | the MCP server on standard input and output (`crates/cli/src/mcp/`); not an action, not in the catalogue |
| author `assistant` | `Author::Assistant`: what the MCP surface writes under |
| caller by MCP | `ARBITRE_SESSION` of the server's environment; never taken from tool arguments |
| network observer, cut mode | `Observer`, `Mode::{Open, Cut}` (see "Network clients") |
| `Ai` port | `Ai::complete`, `AiError` (`NotConfigured`, `Unreachable`, `KeyRefused`, `Timeout`) |
| conformance test | `crates/cli/tests/conformance.rs`: replayed on every toggleable module and every surface |
| item (ST-A1) | `Item`, record `arbitre/item/<id>`; fields `title`, `type`, `status`, `creator`, `via`, `origin_object`, `recipient`, `parent`, `due`, `options`, `chosen`, each a canonical-JSON value (an empty text means none) |
| stored status, derived status | `StoredStatus` (`Active`, `Done`, `Deleted`), the only one written; `ItemStatus` (`Stored`, `Unknown`) from `status()`, never written (`Status` is the merge projection's) |
| creator, actor | `Creator` (`Module`, `User`, `Foundation`, `Source`; text `<module id>`, `user`, `arbitre`, `source:<id>`); `Actor` (`Module`, `Source`, `Pilot`, `Foundation`), who asks for an op, never stored |
| edge | `Edge`, record `arbitre/edge/<encode([name, from, to])>`; fields `name`, `from`, `to`, `retired` (`0`/`1`), `retired_by`; name `blocks` |
| item op | `ItemOp` (`Create`, `SetStatus`, `Update`, `SetRecipient`, `SetParent`, `AddEdge`, `RetireEdge`, `RestoreEdge`, `Choose`), validated by `plan_ops`, written by `apply_items` in one `apply_local` with the module's own changes |
| bad record | `BadRecord`: a stored item or edge that does not decode; listed, never fatal |
| work item, loop | `is_work` (`type ≠ knowledge`); loop = `cycles` (group of 2+ items or a self-edge); `playable`, `unblocks`, `unblocks_direct`, `would_loop`, `parents_to_confirm` in `graph.rs` |
| caller | `Context.caller`: non-empty `ARBITRE_SESSION`, opaque, or none |
| `Repo` port | `Repo` (`head`, `tracked_clean`, `is_ancestor`, `on_protected_branch`, `fingerprints`, `worktree_*`, `default_branch`), `PortError`, `Place`; simulator `SimRepo` (feature `sim`) |
| plan item, extension | `arbitre-plan`: a work item created by module `plan`; its record `plan/item/<item id>` (`priority` 0 to 2, `duration` minutes, `duration_origin` `proposed`/`fixed`, `urgent`), written with the item in one `apply_items`; surface words `high`/`normal`/`low`, `gesture`/`decision`/`commitment`, `you` for `fixed` |
| stack rank, weights, view (ST-06) | `plan/item/<item id>.rank` (JSON string of `a`-`z`, never ending in `a`; stack order is `(rank, item id)`); `plan/settings/weights` (`w_<factor>`, whole 0 to 100); `plan/view/<device hex>` (`shown`, the gesture last shown by `plan now`); stack, `Weights`, `Breakdown`, `first_sight` |
| time zone | `Clock::timezone` (`jiff::tz::TimeZone`) |
| gesture (ST-33) | item of type `gesture` or `pending_decision` created by module `agents`, with extension record `agents/gesture/<id>`; ids `g-<16 hex>` (deposit) and `p-<16 hex>` (report point, framing batch) |
| form | `Form`: `authorize` (a command), `by_hand` (2 to 4 steps), `decision` (lettered options); the extension also stores `point` for a report point |
| depositor | who deposits: `tool`, `Context.caller` (stored as `session`), `chantier`, `repo`, `copy`; `verified` is `1` only when `ARBITRE_SESSION` names a started session and `ARBITRE_SESSION_TOKEN` matches its digest (ST-38a), else `0` ("unverified depositor") |
| source fact, reading (ST-34) | `arbitre/source/o:<kind:locator>` (`at`, `state`, `passed`, `version`, `error`), `arbitre/source/g:<item id>` (`flags`, `closed_by`, `noted`, `suspected`); `Reading`, `GestureFact`, `reconcile_source` |
| suspected done (ST-34) | gesture the pilot flagged with `source suspect` (pilot-only): the only candidates of the grouped question `source-already-done-<n>` |
| refusal record | `agents/refusal/<id>`: a refused deposit, kept with title and reason, listed by `arbitre agents refusal list` (no signal) |
| pilot action (ST-44) | `agents.gesture.grant`, `.revoke`, `.send-back`, `.done`, `.defer` (ST-58: `minutes` 0 to 10080 writes `deferred_until`, the request sits lower in the pilot's list; 0 clears), `agents.settings.set`, `agents.settings.exec-limit` (ST-37b: writes `d_exec_secs`, 1 to 86400), `agents.epic.drop` (ST-63): `pilot_only`, offered by the interface only. For a gesture the interface declares it done through `agents.gesture.done` (refuses blocked and executing gestures), never `arbitre.item.done` |
| authorization, stale, sent back | extension fields (canonical JSON, empty = absent): `authorized` `{fingerprint, at}`, `stale` `{reason, seen_head, at}` (`head_moved`, `tracked_modified`, `copy_missing`), `sent_back` `{note, at}`, `modified_at` (last content change: deposit or fingerprint-changing redeposit); written by the pilot actions, cleared by a redeposit |
| executing, outcome (ST-37 contract) | fields read by ST-44, written by ST-37: `executing` `{started}`; `last_outcome` `{result: success\|failure\|unknown, at, copy_changed}` (add keys, never rename). **Taker rule**: a take is valid only if `authorized.fingerprint` equals the stored `fingerprint`, the recipient is the pilot and `stale` is empty. ST-37 reuses `pilot::conform` and `Stale`, and edits the `authorized` and `executing` `next` sentences in `reply.rs` |
| reading, carrier identity | `agents.reply`: one state word (`waiting`, `authorized`, `stale`, `executing`, `answered`, `done`, `sent_back`, `withdrawn`) and one `next` line, for the session whose `(session, tool, copy)` equals the one stored at deposit; `agents.gesture.show`: open read-only card facts (`modified_at`, `critical`, `objects`, `state`, `playable`, `blockers`); `agents.gesture.resolve` closes a gesture sent back to it (`--as withdrawn` retires its own). A stranger and an unknown id get the same `gesture_unknown`. Delivery, not secrecy: `item show`, `gesture list` and `gesture show` stay open (a session declaring the same identity reads the answer: accepted risk) |
| executor, envelope (ST-37) | `agents.gesture.run` spawns the hidden process `arbitre exec-envelope <gesture> --store <path>` (never in a catalogue), which takes the lease, runs the command, writes the outcome and exits; the requester reads its first line (`taken` or the refusal) |
| lease | advisory lock on `<data>/exec/<gesture>.log`, inherited by the command's process group; `lease::take`, `probe` (`Held`, `Free`), `stop_group` |
| take, outcome (ST-37) | take: `Authorized -> Running`, checks of RG-ST37-1.1 in order; outcome: field `last_outcome` (`result`, `at`, `copy_changed`, `cause` `exited`/`timeout`/`interrupted`/`lost`, `code`) |
| `D_exec` | `agents/settings/pilot.d_exec_secs`, default 1800; the longest a run may last |
| executor fields (ST-37) | on `agents/gesture/<id>`: `executing` (`started`, `pgid`), `interrupt` (`at`), `taken_at` (never cleared; read by ST-34), `pending_source_read` (owned by ST-34, cleared after the outcome) |
| executor actions (ST-37) | `agents.gesture.run`, `agents.exec.recover`, `agents.gesture.interrupt` (`pilot_only`) |
| session (ST-38a) | record `agents/session/<id>` (`chantier`, `role`, `repo`, `base`, `branch`, `copy`, `model`, `effort`, `tool`, `tool_ref`, `digest`, `sandbox`, `state`, `vocabulary`, `alerts`, `started_at`); id `s-<12 hex>`; copy `<data>/worktrees/<chantier>/<id>`, branch `oa/<chantier>/<id>`; private files `<data>/sessions/<id>/{mcp,settings}.json` (0600); lock `<data>/sessions.lock`; time of the last good tool read `<data>/sessions/read-at` |
| launcher, state, report (ST-38a) | `Launcher` (port in `arbitre-agents`: `capabilities`, `launch`, `read`, `stop`), `SimLauncher`, `ClaudeCode` (adapter); `State` (`active`, `waiting_permission`, `inactive`, `stopped`, `not_found`, `unknown`); `state_of`, `state_now`, `plan_poll`; watched rule = a rule the tool cannot hold, shown with its reason |
| session actions (ST-38a) | `agents.session.launch`, `.list`, `.stop`, `.refresh` (the `serve` loop calls it every 10 s), `agents.settings.session-limit` (`pilot_only`) |
| role declaration (ST-38b) | record `agents/role/<role>` (`model`, `effort`, `set_at`); the role is a word `[a-z0-9-]{1,32}`; the model passed at launch is the declaration's, the launch input has no `model`; `effort` is one of `low`, `medium`, `high`, `xhigh`, `max` (declared, adjustable per launch, the declaration never changes); an undeclared role launches with the tool default and the alert `role undeclared` |
| session fields (ST-38b, add-only) | on `agents/session/<id>`: `model_source` (`role`, `tool_default`; absent on sessions of ST-38a), `model_effective` (read from the tool's transcript, kept when a read fails), `gap` (`1` when the model in use is not the role's), `tool_session` (the tool's conversation id), `parent` (the proven caller of the launch, empty for the pilot); the alerts `role undeclared` and `model gap` |
| role actions (ST-38b) | open: `agents.role.list`; `pilot_only`: `agents.role.set`. `agents.session.launch` loses `model`, takes the role word and inherits the sandbox of a proven caller (input, else the caller's, else the setting) |
| resume, link, attach (ST-38b) | `Launcher::resume(reference, message)` answers `Resumed {tool_ref, copy}` (the tool starts a copy when the session runs); a changed reference is recorded in `links` (`{from, to, at, by}`, `by` = `launcher` or `pilot`), never edited; the session id stays the identity (gestures and work item name it, never the tool reference); `resuming` (ms stamp) reserves a session for 120 s: the poll skips it, the stored state is `unknown` (live) meanwhile; a resume refuses unless the session is `stopped` or `not_found` (`session_running` otherwise, `unknown` included), the copy exists, the work item's phase allows the role and the cap holds |
| push (ST-38b) | record `agents/push/<key>` (`session`, `origin` = `gesture:<id>` or `pilot`, `kind`, `text`, `state` = `pending`, `delivered`, `failed`, `skipped`, `attempts`, `error`, `created_at`, `delivered_at`, `via`, `alerted`); key `push-<16 hex of sha256(gesture, state, stamp)>` for an answer (`authorized`, `answered`, `sent_back`), `push-<random>` for a message; baseline record `agents/push-since/device` (the first scan marks existing answers `skipped`); text always `OpenArbitre: ... [key]`, one line, 1000 characters at most; delivered by stop then resume, to an idle or stopped session only (`D_PUSH` 600 s alert `reply not delivered`, `K_TRIES` 5 then `failed` and alert `reply failed`); runs inside `agents.session.refresh` and only when the launcher has `SendReply`, `Resume` and `Stop` |
| resume and push actions (ST-38b) | open: `agents.session.resume` (the pilot or a proven session of the same work item), `.unlinked`, `agents.push.list` (a proven session sees its own rows, without the text); `pilot_only`: `agents.session.attach`, `agents.session.send` |
| orchestrator, say, doing, pseudo work item (ST-50) | orchestrator = a session whose record has `orchestrates = <project>` (role word `orchestrator`, set by `agents.orchestrator.start` only; the project is a label of 1 to 64 characters passed by the caller); at most one non-released per project, stopped included; its pseudo work item is `orch-<12 hex of the FNV-1a hash of the project>`, with **no** `agents/chantier` record (never gated, never counted, never ended by `end`; the prefix `orch-` is reserved: the plain launch refuses any work item name starting with it); `say` = its one write, a message (1 to 4000 characters, lines kept) and/or its `doing` line (1 to 140 characters, one line); `thread` = the pilot's pushes (origin `pilot`, text unwrapped) and its messages, merged by `(at, side, id)`, last 200 |
| orchestrator records and fields (ST-50, add-only) | record `agents/chat/m-<13-digit ms>-<6 hex>` (`project`, `session`, `text`, `at`), never edited or deleted; on `agents/session/<id>`: `orchestrates`, `doing`, `doing_at` (ms); `agents.session.list` rows gain `orchestrates` |
| orchestrator actions (ST-50) | open: `agents.orchestrator.say` (effective for a proven orchestrator only), `.list`, `.thread {project}` (refused to a proven session); `pilot_only`: `.start {project, repo}`, `.retire {project}` (stops a live session, releases the record, keeps the copy and the thread), `.pass {message}` (ST-71: queues the relay of a message of my agent as a pilot push, once); `agents.session.launch` refuses the role `orchestrator`; a deposit of scope `merge` by a proven orchestrator is refused |
| shown state, ask, last sign (ST-70) | shown state = the word of a session in the list, derived at list time and never stored: `working`, `waiting_permission`, `waiting_answer`, `silent`, `idle`, `finished`, `not_found`, `unknown`; ask = a pending request (item active, recipient pilot, `authorized` empty, depositor `verified`) of a session, `decision` and `by_hand` give an answer, `authorize` a permission; last sign = latest write time (ms) of the tool's conversation transcript and its sub-agent transcripts, silent = an `active` session whose last sign is more than 1 800 000 ms old (no readable sign never silences); `State` is unchanged |
| session list fields (ST-70, add-only) | `agents.session.list` rows gain `shown` (word) and, only when `shown` is `silent`, `silent_secs` (integer, floored); `Launcher::last_sign(tool_session) -> Option<u64>` (default `None`; the `claude` adapter reads file times only; `SimLauncher::set_last_sign` scripts it) |
| where were we (ST-38b) | `arbitre.item.where` (foundation, open, read only): `{items, counts}` over the same reading as `arbitre.item.list`, only the items shown `active` or `unknown` (never `done` or `deleted`), each row with `waiting_pilot` (active and addressed to the pilot), the pilot's first then the order of the pile; `counts` = `waiting_pilot`, `active`, `unknown`. Terms: **role declaration** (`agents/role/<role>`), **link** (a change of tool reference), **push** (a text queued for one session), **carrier** (the started session a gesture names), **wake** (starting a stopped conversation again with a message). Why and the live facts: `docs/decisions/ST-38b-resume-push.md` |
| usage reading (ST-43) | record `agents/usage/<provider>` (`provider` = `claude-code`): per window `five_hour`, `seven_day` the fields `<w>_pct` (text of the number the tool gave), `<w>_resets` (ms), `<w>_at` (ms, time stored), plus `session` (the proven reporter, empty for the pilot) and `at`; a report replaces a window only if it gives it validly (`0 <= pct <= 100`, integer `resets_at` in `(now, now + 8 d]`) and its reset is not earlier than the stored one, and an unchanged reading is not rewritten under 60 s; a window the report lacks keeps its value |
| usage alert (ST-43) | record `agents/usage-alert/<provider>-five_hour-<resets_at in s>` (`pct`, `resets_at` ms, `at`), created once when the stored 5-hour reading reaches 80 % (inclusive) before its reset, never updated; the 7-day window raises none; listed by `agents.limits.show` until `resets_at` |
| usage actions (ST-43) | open: `agents.usage.ingest` (input `report`, the tool's status line JSON, at most 262144 bytes; a proven session or the pilot, an identity-less call is the pilot's), `agents.limits.show` (read only: `gauges` `{five_hour, seven_day}` each `value` / `reset` / `unavailable`, `alerts`, `events`, `blocked`, `watched`). Term: **gauge** (what is shown for a window; a percentage exists only in `value`). Capability `UsageReport`, declared by no adapter until a background session is shown to run the command |
| limit hit event (ST-43) | record `agents/limit/lim-<16 hex>` (the hex = FNV-1a 64 of session id, window and `resets_at` in s: one id per event): `session`, `provider`, `kind` (`[a-z0-9_]{1,32}`), `resets_at` (ms), `at` (ms, the transcript line's time), `status` (`open`, `closed`), `alerted`. Read from the last conversation line of the last 64 KB of a session's transcript (`error = rate_limit`, `apiErrorStatus = 429`, `quotaLimits.status = rejected`, `resetsAt` within an hour behind and 8 days ahead of the line), by `Launcher::limit_event`; an unreadable transcript is `Unread`, never "no event". Created once per key; `closed` when a later poll reads another conversation line or another key, never on `Unread`, never reopened. One session alert `limit hit until <UTC time>` on creation when the lift is ahead. `agents.session.list` rows gain `limit` (`{kind, resets_at}` of the open event, else `{}`); `agents.limits.show` fills `events` (the last 10, newest first) and `blocked` (live sessions with an open event). No `State` variant |
| status line command (ST-43) | the first word `status-line [--store PATH]` of the binary (like `mcp`): reads at most 262144 bytes of stdin, calls `agents.usage.ingest`, prints one empty line, always exits 0; declared as `statusLine` in the settings written for each launched session |
| work item, phase, cycle (ST-39) | `chantier` = a name `[a-z0-9-]+` grouping sessions; record `agents/chantier/<name>` (`phases` = list of `{name, roles, pilot, state, round}`, `history`, `review`, `end`, `alert`, `decision`, `question`, `freed`, `repo`, `cycle_source`, `created_at`, `ended_at`), read through `agents.chantier.show` or `Chantier::decode`, fields add-only (the store ST-52 reads); record `agents/cycle/<default or r-digest of the repository>` (`phases` as a template); phase state `closed`, `in_progress`, `to_validate`, `validated`; built-in cycle `story`, `specs`, `plan`, `da`, `code`, `review`; decision item `ph-<16 hex>` (options `validate`, `resume`, `back-<phase>`) and end question `cl-<name>-<n>` (options `release`, `keep`), both closed by their own actions only |
| marker, resource, verdict (ST-39) | marker = what attributes a resource to a work item at its creation (a copy under `<data>/worktrees/<name>/`, a session record naming it, a Compose project named after one of its copies); resource kinds `copy`, `session`, `compose` behind the `Kind` port; verdict `recoverable` or `kept(reason)`, reason one of `not_proven`, `unreadable`, `changes`, `go_authorized`, `go_running`, `session_live`, `shared`, `no_rule`; the pilot's accord covers `not_proven`, `go_authorized`, `no_rule` only |
| work item actions (ST-39) | open: `agents.chantier.show`, `.list`, `.resources`, `.end`, `.submit` (a proven session of the work item), `.review`; `pilot_only`: `.decide`, `.reopen`, `.amend`, `.cycle-set`, `.settle`, `.abandon` |
| note of a phase decision (ST-52) | `agents.chantier.decide` input `note` (optional, cleaned to one line, at most 500 characters, `resume` only, else `phase_invalid`); optional input `project` (lookup key of the recipient); history entry `note` (written when non-empty, add-only); output `push` (id of the ST-38b push queued for the project's live orchestrator, else for the session that handed the phase over, empty when none) and `sent_to` (`orchestrator`, `submitter` or empty); `show` history rows carry `note` |
| epic, story entry (ST-63) | epic = a declared grouping of stories with a milestone, record `agents/epic/<name>` (`title`, `milestone`, `repo`, `stories` = list of `[id, title]` in order, `created_at`, `updated_at`), fields add-only; not an item (no `ItemType`, no stack, no `blocks`); story entry = `{id, title}`, linked to its progress by naming convention (work item `lower(id)`, files `<repo>/.ctdd/stories/<id>/`), nothing stored for the link |
| epic actions (ST-63) | open: `agents.epic.open` (last declaration wins; another `repo` is `epic_repo_mismatch`), `agents.epic.list`; `pilot_only`: `agents.epic.drop` (interface only: deletes the record, work items and story files stay) |
| roadmap (ST-63) | the epics of `agents.epic.list` grouped by project on the Progress page (PR 3); the project of an epic is derived in the interface from `arbitre.project.list`, never stored |
| knowledge, attestation (ST-41) | item of type `knowledge` (title = statement, stored status `active`) with extension `arbitre/knowledge/<id>` (`scope`, `kinds`, `key`, `withdrawn` = `[withdrawn\|restored, by, at]`); one record `arbitre/attestation/<id>` per assertion (`author`, `verified`, `tool`, `revision`, `fingerprints`, `at`), never rewritten; `verified` true for author `user` and, since ST-42, for a launched session proven by its token |
| typed memory edge (ST-41) | `arbitre/knowledge-edge/<edge id>` (`name`, `from`, `to`, `retired`, `retired_by`, `attestation`); `blocks` and `part_of` never join knowledge |
| scope, project (ST-41) | scope = `(project, environment)`, the environment copied at creation; project = `arbitre/project/<name>` (`environment`, `repos`), declared by the pilot only (`arbitre.memory.project.set`, `pilot_only`), repositories disjoint across projects |
| keyed individual, locator | knowledge standing for `<repo>:<path>` (empty path = the repository) or `session:<id>`; id `k` + 32 hex of sha256 over the canonical `[partition, locator]`; classes added by `kind_of` edges (`memory classify`) |
| base vocabulary (ST-41) | `arbitre_memory::vocab` version 1: classes `finding`, `decision`, `trap`, `convention`, `file/component`, `session`; relations `kind_of`, `concerns`, `contradicts`, `confirms`, `derived_from`, `provenance`; `untyped` is derived, never stored, never blocking |
| text index (ST-41) | port `TextIndex::search(&TextQuery) -> Vec<Hit>` (partition, words, `include_withdrawn`, limit, `after`); SQLite adapter: FTS5 `trigram remove_diacritics 1`, table `index_knowledge_v1` kept in the write transaction; tables named `index_*` are outside the store layout |
| memory actions (ST-41) | `arbitre.memory.assert`, `classify`, `search`, `read`, `vocabulary`, `withdraw`, `restore`, `withdraw-edge`, `project.list`, and `project.set` (`pilot_only`); results carry `freshness`, `contradicted`, `confirmed`, `alert` since ST-42 |
| vocabulary version (ST-42) | `Tbox` folded from the built-in version 1 and the records `arbitre/tbox-version/<n>` (`at`, `by`, `change`: add, modify, remove, refuse); `Tbox::at(versions, n)`; entries of version 1 are frozen (`is_frozen`) |
| memory question (ST-42) | `Question`, record `arbitre/memory-question/mq-<hash>` only, no item: kind `promotion` (key = name) or `contradiction` (key = motif and pair), state `open`, `answered`, `lifted` (by a session) or `moot`, `generation`; opened and closed by `reconcile::commit` inside every memory write; answered by `arbitre.memory.answer` (`pilot_only`) |
| grouped item (ST-42) | one `pending_decision` `mg-<generation>` titled `Knowledge to arbitrate (N)`, `N` = open questions + alerts; record `arbitre/memory-question/group`; closed by the memory only (`use_memory_answer` for `item.choose`, `.done`, `.reopen`) |
| counting author, `N` (ST-42) | a distinct verified author (the pilot or a launched session proven by its token) of an active attestation using a name; threshold setting `arbitre.memory-n-promo`, whole number from 2, default 3 |
| freshness, reader (ST-42) | `to_recheck` over `Repo::fingerprints` at the reader's place: a proven session reads its own copy of its repository, anyone else the default branch; `up_to_date`, `to_recheck` (with a reason) or `no_path`, derived at read, never stored |
| alert seen (ST-42) | record `arbitre/alert-seen/<knowledge or edge id>` (`at` = time of the withdrawal acknowledged, 0 for an edge), written by the pilot only (`arbitre.memory.seen`); the alert leaves `N`, nothing else changes, a later withdrawal is a new alert |
| session binding (ST-42) | a proven session acts in the project whose repository contains its own (canonical path); `Proven { repo, copy }`; its attestations take revision and fingerprints from its copy |
| `reconcile: pending` (ST-42) | a write whose question ops could not be written: the write stands, `arbitre.memory.reconcile` repairs |
| owner, basis, bucket, `unassigned` (ST-49) | owner of a repository text = the one project with a `repos` entry that is the same repository (canonical path, else equal text), none when zero or two match; basis = `proven` (request of a verified session: its session's repository) or `declared` (named session, else the `repo` it wrote); bucket = a project or `unassigned`; derived at reading, no field stored on requests, sessions or items; attribution is display only, never an input of authorization |
| `PullForge` port (ST-53) | `arbitre_prs::PullForge` (`token`, `list`, `get`, `merge`), every call with one account's `Token`; `decide` is the merge guard (`Checked`, `Refusal`); simulator `SimPullForge` |
| account binding (ST-53) | record `prs/account/<environment>` (`login`), environment `employer` or `personal`; the token is the child's `GH_TOKEN`, never ambient, never in argv |
| Merge anyway (ST-53) | `override_reason` of `prs.merge`: derogates a failed or unreadable decision summary only; traced as `Decision-Override` and `Decision-Check` trailers of the merge commit and in the merge record |
| case, set (ST-25) | case = one merged pull request as `eval/extractor/cases/<id>.toml` (`repo`, `pr`, `base` = first parent, `head`, `split`, `changed`, `labelled`, `cosmetic`, `[[violation]]`, `[[decision]]`); set = the directory of cases; `diff-eval` is the dev binary of `arbitre-diff` (`status`, `score`, `add`, `prelabel`), exit 0 done, 1 gate failed, 2 usage or refused files, 3 tool error |
| label, gold, prediction, unit (ST-25) | label = the `[[decision]]` tables a human wrote (`category`, `files`), gold = the labels of a `labelled` case; prediction = the extractor's decisions for a case (same shape, no `other`); unit = a distinct `(category, file)` pair, the object scored: `hit` = a unit in both, `recall` = hit / gold, `precision` = hit / predicted, integer tenths, `n/a` when the denominator is 0 |
| category, split, cosmetic (ST-25) | category = `dependency`, `public_api`, `migration`, `module`, `config` (scored) and `other` (gold only); split = `dev` or `test` (`test` iff the last hex digit of `head` is 0 to 3; `score --split`); cosmetic = a case that decides nothing (`cosmetic = true`, no decision), a false alarm when the extractor predicts anything for it |
| decision, structural, baseline (ST-26) | decision = `extract::Decision` (`id` `<category>:<subject key>`, an opaque string stable under line shifts; `category`, `summary`, `origin` `structural`, `files`, `locations`, `coverage`, `risk`); structural = read from facts of both snapshots (`Reader::structure`: dependencies, bare-`pub` items of library crates, file modules, manifests); baseline = the path-only extractor the structural one must beat (`diff-eval run --extractor baseline`) |
| base, union, weakened, changed files (ST-24) | `arbitre diff check --base <rev>`: base = merge-base of `<rev>` and `HEAD`; union = the head's invariants plus every base invariant without an identical head copy; `weakened[]` = `{invariant, kind, detail, violations}` with `kind` one of `bypass_added`, `loosened`, `removed`, `scope_empty` (add-only; alerts, never a verdict); `changed_files` = tracked paths from the merge-base to the working tree; error ids `base_invalid`, `base_unreadable` (tool errors, exit 3); the composite Action `action.yml` + `action/annotate.jq` |
| summary, record, clone entry, default base, data-only checkout (ST-64) | summary = `{verdict, head, base, rules[{name, state, violations}], zones}` of one head (`arbitre diff summarize`, `diff summary`); record = `diff/summary/<head sha>`, one field `body`, written only for the default base; clone entry = `diff/clone/<owner>/<repo>` (path of the main working tree, re-checked at use); default base = `origin/main`, else `main`; data-only checkout = a throwaway `git worktree` of one sha, hooks off, removed after the check; `diff hook install` writes the non-blocking `pre-push`; error ids `pr_input_invalid`, `pr_not_local`, `head_unavailable`, `check_failed_unreadable`, `summarize_input_invalid`, `hook_foreign`, `hook_not_at_root` (refusals) |

## Presence (ST-36)

Error ids added (refusals, add-only): `presence_required`, `proof_required`, `proof_invalid`, `proof_expired`, `confirmation_required`, `production_too_recent`, `nothing_to_name`, `object_changed`, `not_verifiable`, `gesture_changed`, `last_authenticator`, `authenticator_limit`, `not_enrolled`, `not_pilot_action`, `lock_unreadable`, `settings_invalid` (the pilot route, for `arbitre.presence_minutes`). Routes: `GET /api/presence`, `POST /api/presence/{challenge,open,close,enrol,remove}`, `POST /api/pilot/<action>`. Records: `arbitre/authenticator/<id>` (fields `credential_id`, `spki`, `alg`, `label`, `created_at`), setting `arbitre.presence_minutes`.

| Term | Code name |
|---|---|
| presence window | `PresenceWindow` (`open`, `observe`, `close`, `status`); in memory only, `serve/presence.rs` `Presence` |
| proof | a WebAuthn assertion over a challenge of the machine; `verify_assertion`, `Purpose` (`Open`, `Enrol`, `Go`) |
| authenticator | `Authenticator`, record `arbitre/authenticator/<id>` |
| pilot route | `POST /api/pilot/<action>`, `serve/gate.rs` `go` |
| gate | the ordered checks of `gate::go` (window, fingerprint, proof, confirmation, fresh read, window again) |
| lock | `Lock` (`Locked`, `Unlocked`, `Unreadable`), read by `serve/lock.rs` |

## Shared memory (ST-42)

Error ids added (refusals, add-only): `memory_entry_frozen`, `memory_entry_exists`, `memory_entry_unknown`, `memory_vocab_unknown_end`, `memory_question_unknown`, `memory_question_closed`, `memory_option_invalid`, `memory_withdrawn`, `memory_path_absent`, `memory_no_copy`, `memory_scope_forbidden`, `memory_no_project`, `memory_no_alert`, `use_memory_answer`. Actions: `arbitre.memory.vocabulary` (`at_version`), `.confirm`, `.correct`, `.reconcile`, and `pilot_only` `arbitre.memory.vocabulary.set`, `.vocabulary.remove`, `.answer`, `.question.list`, `.question.show` (the last two read only; the contract makes `pilot_only` imply `mutating`), `.seen`. Records: `arbitre/tbox-version`, `arbitre/compatible`, `arbitre/memory-question`, `arbitre/alert-seen`. A launched session is bound to the project of its repository (`memory_scope_forbidden`, `memory_no_project`); the launcher capability `Capability::Memory` gives its launch message one line about the memory tools.

## `Cargo.lock`

On a `Cargo.lock` conflict, never merge it by hand: take `main`'s (`git checkout origin/main -- Cargo.lock`), then run `cargo check --workspace` to regenerate it.

## Dependencies

- Shared dependencies and their declaration are in `docs/decisions/ST-01-dependencies.md`. A component inherits them with `workspace = true`, without repeating the version.
- A new shared dependency, or a tool version bump (`scripts/tools.env`, `rust-toolchain.toml`), is a foundation amendment.

## Verification: `scripts/ci.sh`

- Single entry point, locally and in CI. It runs every `scripts/ci.d/*.sh`, sorted bytewise (`LC_COLLATE=C`). A failing check makes the verdict `red`.
- **Adding a check**: a file `scripts/ci.d/NN-stxx-<subject>.sh`, with `NN ≥ 60`. Its helper code goes in `scripts/lib/`, never in `ci.d/`. The `*-st01-*` files and `ci.sh` do not change.
- Such an addition goes through **a dedicated PR with the `ci-change` label** (accepted deviation from AC-6.6, see the judge).
- **Lint (`60-st02-lint.sh`)**: `cargo fmt --check`, `clippy -D warnings` on every target, and a cognitive-complexity gate (threshold in `clippy.toml`) on production code only. There is deliberately no function-length limit: a clean 80-line function beats three unreadable 20-line ones.
- **Interface build (`63-st46-web-build.sh`)**: when `crates/web/ui` or `crates/web/dist` changes, CI runs `npm ci --ignore-scripts`, the client tests and the build, and fails if `crates/web/dist` differs from what is committed. After changing the interface: `(cd crates/web/ui && npm ci && npm run build)` and commit `dist`. Node's major version is pinned in `scripts/tools.env`.
- **Interface build on merge (ST-73)**: `crates/web/dist` has fixed file names (no hash), and `.gitattributes` gives it a merge driver, `tools/dist-merge-driver.sh`. Once per clone, run `tools/setup-dist-merge.sh` (it sets `merge.arbitre-dist.*` in that clone's config), and keep `crates/web/ui/node_modules` installed (`npm ci --ignore-scripts`). Then `git merge main` rebuilds `dist` from the merged `crates/web/ui` instead of conflicting. The driver answers "conflict" when it cannot build (no `node_modules`, `package-lock.json` changed by the merge, build failure, `ui` itself conflicting) and for anything but `git merge`/`git pull` (rebase, cherry-pick): then rebuild by hand as above. Git keeps merge drivers in config, which is never versioned, so each clone opts in; CI and clones without the config merge as before. Hand-run test: `tools/test-dist-merge.sh` (throwaway repos under `target/`; it never touches this clone's config). Design: `.ctdd/stories/ST-73/01_story.md`.
- **Mutation** runs 3 mutants in parallel (`--jobs 3`, the CI runner has 4 cores).

## The judge (`judge.yml`)

- It runs on `pull_request_target`, from `main`'s code. It reads the PR as data (`git diff`, `git show`) and executes none of it. **`judge.yml` never checks out the PR head** into the working tree: otherwise PR code would run with the base's privileges.
- It returns `red` if the PR:
  - touches a path under `.github/`, `scripts/` or `.arbitre/` (the import-boundary invariants), whether added, modified or deleted;
  - lowers the effective zone of an existing `.rs` file (see "Zones").
- One exception, data only: the judge builds `arbitre` from `main`, adds a worktree of the head in `$RUNNER_TEMP/head` (hooks off, LFS smudge off) and runs `arbitre diff check` there with a throwaway store. Nothing is built or run from the head; a boundary violation fails the job, label or not. The binary comes from `judge-binary.yml` (push on `main`, cache keyed by the base sha; on a miss the judge waits up to 30 min for that build, never builds itself). `labeled`/`unlabeled` events skip the build and the check.
- With the `ci-change` label, these lists are only displayed, but the PR must not touch any path under `crates/`.
- **The `ci-change` label is set by Quentin alone, never by an agent.**

## Zones: `.ctdd/stories/ST-xx/zones.toml`

```toml
Full = ["crates/core/src/hlc.rs"]   # mutation threshold 85%
Std  = ["crates/core/src/clock.rs"] # threshold 70%
Gen  = ["crates/cli/src/**"]        # not mutated in CI, no threshold
```

- Top-level keys: `Full`, `Std`, `Gen`, each a list of patterns. Any other key, another type or unreadable TOML ⇒ `red`.
- Patterns are relative to the root, with `PurePosixPath.full_match` semantics (Python ≥ 3.13): `*` stays within a segment, `**` covers zero or more segments.
- All declarations of all stories are read. A file's zone is the strictest that covers it (`Full > Std > Gen`); an uncovered file gets `Full`.
- A file of `crates/core/` or `crates/plan/` in `Gen` ⇒ `red`.
- `Gen` files are not mutated in CI: `50-st01-mutation.sh` excludes them (same resolution as the judge). Local run: `cargo mutants --all-features --copy-vcs=true -f 'crates/sqlite/src/**'`.

## Equivalent mutants: `.ctdd/stories/ST-xx/mutants_equivalents.toml`

```toml
[[equivalent]]
mutant = "crates/core/src/hlc.rs:42:9: replace < with <= in HybridClock::issue"
justification = "why no observable behaviour changes"
```

- `mutant` is the exact name given by cargo-mutants, copied from `mutants.out`. If the mutant moves to another line, the entry no longer matches and CI goes red: update it.
- Empty or missing justification, or unknown key ⇒ `red`.
- **This is the only exclusion channel**, besides the automatic exclusion of `Gen` files (see "Zones"). Forbidden, and making `50-st01-mutation.sh` red: the `mutants::skip` attribute in `crates/**/*.rs`, any `mutants.toml` file in the repository (hence `exclude_re` and `exclude_globs`), and `--exclude` outside the command line of `50-st01-mutation.sh`.

## Secret false positives: `.gitleaksignore`

Native gitleaks format, one fingerprint per line, **each preceded by a `# justification` line**. A fingerprint without justification ⇒ `red`.

## Merge engine (`arbitre-core`)

- `arbitre-core` is `#![no_std]` + `alloc`: no system time, no I/O.
- A local write goes **only** through `Log::write`, which computes `seen` and stamps the write. `Log::merge` is reserved for received batches.
- **Deserialization contract (ST-02 onwards)**: the round trip of a `Write` is exact, `seen` included. Otherwise a re-emitted copy is an identity with two contents, hence an anomaly.

## Frozen contract (ST-04)

Since ST-04 (RG-ST04-G.2), changing any of the following is a **foundation amendment**:

- Rust types: `ActionDescriptor`, `Schema`, `Property`, `Value`, `Output`, `Category`, `ActionError`, `Module`, `Context`, `ModuleStore`, `Problem`, `Ai`, `AiError`, `Store`, `StoreError`, `Clock`; since ST-A1 also `Item`, `Edge`, `ItemOp`, `ItemType`, `StoredStatus`, `ItemStatus`, `Recipient`, `Creator`, `Actor`, `SourceFreshness`, `BadRecord`, `ItemApplyError`, `Repo`, `PortError`, `Place`, `Context.caller` and the `ModuleStore` methods `item`, `items`, `edges`, `apply_items`. `Clock::timezone` returns a `jiff::tz::TimeZone`, so `jiff` 0.2 is part of the contract: a major `jiff` upgrade is an amendment.
- Record layouts: the enabled state `arbitre/module-state/<device hex>`, the signal `arbitre/signal/<device hex>-<ms>-<source>`, and since ST-A1 `arbitre/item/<id>` and `arbitre/edge/<id>` (see the glossary).
- Test tooling under `crates/cli/tests/support/` and `crates/cli/tests/conformance.rs`: the observer API (`Observer::start(Mode::{Open, Cut})`, `env()`, `take()` returning the `Attempt { host, port }` seen since the last call), the surface contract (`Env`, `Called`, `Surface`), the conformance helpers and checks, and the fake module. They change only as described in "Adding a surface" and "Network clients".
- ST-44 adds `gesture_unknown`, `gesture_not_authorizable`, `gesture_not_playable`, `gesture_changed`, `gesture_revision_stale`, `gesture_executing`, `gesture_not_sent_back`, `gesture_note_invalid`, `settings_invalid`, and the problem id `gesture_field_unreadable`.
- ST-65 adds the pilot-only foundation action `arbitre.module.switch` (`{module, enabled}`, GUI only; `enable` and `disable` unchanged) and amends `DEFAULT_ON` to `plan`, `agents` (`inbox` joins when its crate lands).
- Error ids may be added, never removed. ST-A1 adds `item_invalid`, `item_not_found`, `creator_invalid`, `edge_invalid`, `edge_loop`, `edge_not_found`, `parent_invalid`, `actor_forbidden`, `status_final`, `option_invalid` (refusals).
- ST-A1 PR 2 adds: `ActionDescriptor.pilot_only` (`pilot_only ⇒ mutating`), `check_pilot`, error ids `pilot_only` and `setting_invalid`, record `arbitre/settings/pilot` (fields `<owner>.<name>`), `Forge`, `SimForge`, `Surface::pilot()` and conformance check 7 as `GUI \ pilot_only ⊆ CLI ⊆ MCP`, item transition `done → deleted`, generated item ids `<8 hex>-<device>-<time>-<index>`.
- ST-34 amendment: `ForgeObject.passed` (a finished CI run succeeded), so a failed run is not done (Q2 (b)); also a foundation command word `source` (actions `source refresh`, `status`, `suspect`, `answer`) and the disposition `arbitre/source` (readings `o:<kind:locator>`, gesture facts `g:<item id>`; see the glossary).
- ST-37 adds error ids `gesture_not_authorized`, `gesture_not_yours`, `gesture_running`, `gesture_not_running`, `gesture_starting`, `gesture_copy_unreadable`, `gesture_exec_unavailable`, `gesture_outcome_recovered` (refusals), `exec_unavailable` (tool error), the actions listed in the glossary, and the hidden `exec-envelope` first word of the binary.
- ST-72 adds the error id `gesture_outcome_unknown` (refusal of `agents.gesture.run` while a go is held and the last outcome is unknown and not older than it).
- ST-38a adds error ids `launcher_cannot_launch`, `sandbox_unsupported`, `sandbox_downgrade`, `session_cap_reached`, `chantier_invalid`, `base_unsupported`, `copy_failed`, `launch_refused`, `repo_not_trusted`, `identity_mismatch`, `session_not_live`, `stop_not_allowed`, `copy_in_use` (refusals), `launch_failed`, `stop_failed`, `session_read_failed`, `session_lock_failed`, `random_unavailable` (tool errors); the actions listed in the glossary; records `agents/session/<id>` and the settings fields `n_sessions`, `a_session_secs`, `default_sandbox` of `agents/settings/pilot`; the variables `ARBITRE_SESSION_TOKEN` (read by the agents wiring only), `ARBITRE_CLAUDE` and `ARBITRE_CLAUDE_BUDGET_USD` (the adapter); a normal dependency of `arbitre-agents` on `serde_json` (already shared). The ignored local test `agents_session_live` starts one real Claude Code session: run it by hand (`cargo test -p arbitre --all-features --test agents_session_live -- --ignored --nocapture`), never in CI.
- ST-58 adds the action `agents.gesture.defer` (`pilot_only`, added to the pilot action list), the field `deferred_until` of `agents/gesture/<id>` and the optional field `deferred_until` of `agents.gesture.show`. No error id (`gesture_not_authorizable` is reused), no Rust type, record or state word changed.
- ST-60 and ST-56 add the optional input `why` and the repeatable flag `sub` of the three gesture deposits, the fields `why`, `subs` and `subs_done` of `agents/gesture/<id>`, the optional outputs `why` and `subs` of `agents.gesture.show` (and `subs` of `agents.reply`), and the actions `agents.gesture.tick` and `agents.gesture.sub-add` (`pilot_only`, added to the pilot action list). Errors reuse `gesture_form_invalid`, `gesture_unknown` and `gesture_not_authorizable`; no Rust type, record layout or state word changed.
- ST-39 adds error ids `phase_role_refused`, `phase_not_validated`, `phase_invalid`, `phase_transition_refused`, `chantier_unknown`, `chantier_ended`, `chantier_not_ended`, `review_set`, `use_chantier_decide` (refusals), `chantier_record_invalid` (tool error), `phase_cycle_invalid` (problem id of a stored cycle that no longer satisfies RG-ST39-1.2); the actions listed in the glossary; records `agents/chantier/<name>` and `agents/cycle/<id>`; the field `released` of `agents/session/<id>`; `scope` and `verified` read from `agents/gesture/<id>` by the gate; the port `Docker` (`CliDocker`, `SimDocker`) and the real `Git::is_ancestor`; `Agents::new(repo, forge)`. The ignored local tests `down_by_name_removes_a_project_started_from_a_file_it_no_longer_has` (needs Docker) and `timing_of_resources_on_a_copy_with_a_build_directory` run by hand, never in CI.
- ST-38b (roles, models, sandbox) adds error ids `role_invalid`, `model_invalid`, `effort_invalid` (refusals); the actions listed in the glossary; the record `agents/role/<role>`; the variable `ARBITRE_CLAUDE_HOME` (the adapter's transcript read, tests only). The effective model is read from the last 64 KB of `<claude home>/projects/*/<conversation id>.jsonl` (undocumented format, fail-soft: no value keeps the last one).
- ST-38b (resume, attach, push) adds error ids `launcher_cannot_resume`, `session_unknown`, `session_running`, `session_no_reference`, `copy_missing`, `resume_not_allowed`, `resume_refused`, `prompt_invalid`, `tool_ref_unknown`, `tool_ref_claimed`, `launcher_cannot_push`, `text_invalid` (refusals), `resume_failed` (tool error); the actions listed in the glossary; the records `agents/push/<key>`, `agents/push-since/device` and the session fields `links`, `resuming`; the launcher capability `ReplyToBusy` (declared by no launcher). The ignored local test `agents_wake_live` starts at most three real Claude Code sessions: run it by hand (`cargo test -p arbitre --all-features --test agents_wake_live -- --ignored --nocapture`), never in CI.
- ST-50 (orchestrator per project) adds error ids `project_invalid`, `orchestrator_exists`, `use_orchestrator_start`, `not_orchestrator`, `say_invalid`, `thread_forbidden`, `orchestrator_no_merge`, `orchestrator_unknown` (refusals), `release_failed` (tool error); `chantier_invalid` also refuses a name starting `orch-`; the actions and records listed in the glossary. The ignored test `timing_of_a_thread_of_1000_messages` runs by hand (`cargo test -p arbitre --all-features --bin arbitre -- --ignored --nocapture timing_of_a_thread`).
- ST-71 (my agent) adds error ids `relay_unknown`, `relay_done`, `my_agent_no_launch` (refusals); the reserved label `my:agent` of `orchestrates`; `agents.orchestrator.say` inputs `cites` (list), `relay_project`, `relay_text` and `.thread` rows `cites`, `relay_project`, `relay_text`, `relay_push`, `relay_state`, `relay_waiting_on`; the chat record fields `cites`, `relay_project`, `relay_text`; the push key `push-relay-<message id>`. The session whose `orchestrates` is `my:agent` reads every memory scope (one per call) and writes none (`docs/decisions/ST-71-my-agent.md`).
- ST-43 adds the error id `usage_invalid` (refusal); the actions listed in the glossary; the records `agents/usage/<provider>` and `agents/usage-alert/<key>`; the record `agents/limit/<key>` and its `limit` column on `agents.session.list` (limit hits, read from the transcript); the launcher capability `UsageReport`; the first word `status-line` of the binary (reserved with `mcp`, `serve`).
- ST-41 adds error ids `memory_invalid`, `memory_scope_required`, `memory_project_unknown`, `memory_target_unknown`, `memory_scope_mismatch`, `memory_edge_forbidden`, `memory_repo_outside_project`, `memory_repo_taken`, `memory_locator_invalid`, `memory_not_found`, `memory_state_unchanged`, `memory_state_unavailable`, `memory_page_invalid` (refusals), the dispositions `arbitre/knowledge`, `arbitre/knowledge-edge`, `arbitre/attestation`, `arbitre/project`, the port `TextIndex` (frozen with this story: partition filtered inside the query) and the foundation actions `arbitre.memory.*` (the word `memory` was already reserved).
- ST-49 adds the foundation command word `project` and the read-only action `arbitre.project.list` (add-only result; no error id, no stored record, no frozen type changed).
- ST-53 adds the module `prs` and the crate `arbitre-prs` (port `PullForge`, simulator `SimPullForge`; adapter `GhPulls` in `crates/cli/src/wiring/pulls.rs`; `arbitre` now depends on it): actions `prs.list`, `prs.account.list` (read), `prs.merge`, `prs.account.set` (`pilot_only`); records `prs/account/<environment>` (`login`) and `prs/merge/<environment>/<locator>@<head>` (`environment`, `locator`, `head`, `method`, `title`, `merge_sha`, `at`, and `override_reason`, `override_check` when overridden); error ids `pr_input_invalid`, `pr_not_found`, `pr_not_open`, `pr_head_moved`, `pr_draft`, `pr_conflict`, `pr_mergeability_unknown`, `pr_checks_failed`, `pr_checks_pending`, `pr_checks_missing`, `pr_blocked`, `pr_behind`, `pr_merge_refused`, `pr_forbidden`, `pr_merge_unconfirmed`, `pr_account_unset`, `pr_account_unavailable`, `pr_decision_failed`, `pr_decision_unreadable`, `pr_override_reason_invalid` (refusals), `forge_unreachable`, `forge_failed` (tool errors); the gate reads `diff.summary` when the catalogue has it. `prs.list` makes a `gh` call without a declared network (`Network` has no forge member; outcome of the conformance run in `docs/decisions/ST-53-pull-requests.md`).
- ST-63 adds error ids `epic_invalid`, `epic_repo_mismatch`, `epic_unknown` (refusals); the actions `agents.epic.open`, `agents.epic.list` and `agents.epic.drop` (`pilot_only`, added to the pilot action list); the record `agents/epic/<name>` in the `agents` namespace. No Rust type, port, `ItemType` or `Item` field changes; `crates/agents/` and `crates/core/` are untouched.
- ST-70 adds no error id, no record and no frozen type: two add-only fields on `agents.session.list` rows, the port method `Launcher::last_sign` (default body, so no other launcher changes), and the terms in the glossary.
- ST-13 (questions of the day) adds error ids `not_a_question`, `question_closed`, `question_stale`, `use_item_answer` (refusals; `option_invalid`, `proposal_changed`, `pilot_only` exist); the actions `plan.arbitrate`, `plan.arbitrate.apply` (open) and `arbitre.item.answer` (`pilot_only`, added to the pilot action list; under `item` because a first word `plan` would reserve the module id). A question = an existing `pending_decision` item created by `plan` (id `plan-q-<urgent|overflow>-<YYYY-MM-DD>-<item id>`, `origin_object` = the item, options `plan:<date>`); no new record, field, type or port; `crates/core/` untouched.
- ST-11 (recalculate overnight) adds the action `plan.recompute` (open, mutating, no input; output `{agenda, asked, day, retired, skipped}`): it stores the derived questions, as `plan.arbitrate.apply` does, and plans no day; no error id, no record, no frozen type changed.
- Reserved module ids: the foundation's command words (now including `settings`) and `memory`, `item`, `serve`, `mcp`.
- Conformance check 4 admits writes to `arbitre/item` and `arbitre/edge` besides the module's namespace; check 5 compares them too.

- Amendment (first-use comfort): `plan` is on by default in the enabled state: a module id in `DEFAULT_ON` with no field in `arbitre/module-state/<device hex>` counts as enabled; an explicit `0` still disables. The derived CLI (ST-03) accepts the title of `plan.add` as first positional argument as well as `--title` (`POSITIONAL` in `crates/cli/src/cli/mod.rs`; no schema change).

Other public items of `arbitre-core` (`pre_scan`, `enabled_from`, `state_change`, `state_record`, `unread`, `line`) are not frozen.

## Adding a module

1. One file `crates/cli/src/wiring/<id>.rs` that implements `Module<SqliteStore>` (`wiring/fake.rs` is the example).
2. One line in `all()` of `crates/cli/src/modules.rs` that adds it, plus its `mod` declaration.
3. A module in its own crate (`arbitre-diff`) also adds one dependency line to `crates/cli/Cargo.toml`.

A module may instead be a crate `crates/<id>` that implements `Module<S: Store>` for any store (`arbitre-plan` is the example): then there is no wiring file, only the dependency in `crates/cli/Cargo.toml` and the line in `all()`.

Nothing else: the help, `module enable`'s choices, `module list` and the conformance test pick it up. The id has the name-segment form and must not be `arbitre`, `module` or `test` (the foundation's id and command words); the whole build is checked at every start and a bad id exits 3 `catalog_invalid`. A module reaches only its own namespace, through `ctx.store`.

## Adding a surface

One file `crates/cli/tests/support/surfaces/<name>.rs` that implements `Surface`, and one line in `all()` of `surfaces/mod.rs`. `actions()` must read what the user sees (CLI: `--help`; MCP: `tools/list`), not the catalogue. No other test file changes.

A surface that is the GUI overrides `pilot()` to `true`: it alone may offer the pilot-only actions (names from `arbitre.test.pilot-actions`); every other surface must not.

The conformance test then runs, per surface, checks 1 and 2 (actions visible when enabled, gone when disabled) and 7 (same actions and same result document as the other surfaces). Checks 3 to 6 and the explicit call of a disabled module (exit 4) run on the CLI only.

## Pinned time: `ARBITRE_TEST_NOW`

In a build with `test-actions`, `ARBITRE_TEST_NOW=<ms since the epoch>` replaces the system time of the binary's clock; the time zone still comes from the system (`TZ`). The conformance test sets it in `Env.vars` so that comparisons between runs and surfaces are byte-exact. Shipped builds ignore it.

## Network clients

- Tests observe the network through `Observer` (`crates/cli/tests/support/network.rs`): a local proxy that every spawned process reaches through `HTTP_PROXY`, `HTTPS_PROXY` and `ALL_PROXY` (both cases), with `NO_PROXY` empty. It records each attempt (host, port); call `take()` after each command to get that command's attempts.
- **Cut mode refuses connections at the proxy; it does not cut the network.** A client that ignores the proxy variables (raw TCP, its own DNS, some WebSocket stacks) goes around the observer and is neither recorded nor refused. Such a client needs its own observation support before its story can pass.
- So no network client may disable the proxy settings, and each adapter story asserts in its own `tests/<adapter>.rs`, through `Observer`, that its traffic **is** recorded.
- In open mode, the conformance test accepts only hosts listed in `ALLOWED` (`crates/cli/tests/conformance.rs`) for a network kind the action declares. An adapter story adds its `(kind, host)` rows there; that is the only change it makes to the file.
