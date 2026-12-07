# Architectural framing: ST-38b, Sessions: resume, one model per role, sandbox choice, pushed reply

Sources: `02_specs.md` (RG-ST38b-*), frame `.ctdd/cadre/03_archi.md` (port `Launcher`, A-5, store layout), ST-38a `docs/decisions/ST-38a-launcher.md`, ST-39 `docs/decisions/ST-39-chantier.md`, S7 `.ctdd/spikes/S7.md`, code at `e8bad62`. Descriptive: the plan decides the how. Phase 3 applied by hand: the `architecte` skill returned instructions only.

## Claude Code facts (each with where it was checked)

Installed: `claude --version` = 2.1.337 (run 2026-12-06), the version S7 measured on 2026-12-05. Checks below are read-only (`claude --help`, `claude agents --help`, a field-name read of local files); no session was started.

| Capability | Verdict | Checked |
|---|---|---|
| `resume` with a link | Stopped session: `claude --bg --resume <id>` without other flag wakes it under the same id with its saved options. Any flag, a `--fork-session`, or an already running session: a copy with a new id, and the CLI says "started a copy as <short>". The old id is in no documented field | S7 Q4 (measured, 2.1.337); `claude --help` today: "`--bg` with `--resume <session-id>`, continues that session in the background under the same ID, or starts a copy and says so when the session is already running" |
| `send_reply` to a running session | **No path.** No command injects text. `claude --help` and `claude agents --help` show none; `attach` and `logs` are interactive/read. A reply reaches an idle or stopped session by `claude stop <id>` then `--bg --resume <id> <text>` | S7 verdict row "send_reply" and reservation 3; `claude --help` command list today (accept-program, agents, attach, auth, doctor, import, install, logs, mcp, plugin, purge, respawn, rm, setup-token, stop, ultrareview, update): no send; `respawn` only restarts a session on the current binary |
| answering a permission prompt | Not available for a background session: `--permission-prompts` and `--permission-prompt-tool` are documented "with `--print`" only; S7 did not exercise a `PermissionRequest` hook answering | `claude --help` today (`--permission-prompts <target>`: "Who answers permission prompts with --print"); S7 Q5 "Not exercised". Out of scope here (`01_story.md`) |
| model per session | `--model <alias or full name>` and `--effort <low\|medium\|high\|xhigh\|max>` at launch; saved in the job's `respawnFlags` and re-applied on a plain resume | `claude --help` today (`--model`, `--effort` lines); S7 Q1 and Q4 ("woke session with its saved options (--effort, --name, --setting-sources, --settings, --permission-mode, --tools, --model)") |
| effective model | `agents --json` entries carry no model. The conversation's transcript `~/.claude/projects/<cwd slug>/<sessionId>.jsonl` carries `message.model` on assistant lines (a full name, for example `claude-sonnet-5-5`) and `requestedModel` | S7 replay (no model field, `.ctdd/stories/ST-38a/s7_replay.md`); field names of one local transcript read on 2026-12-06 (top-level `requestedModel`, `effort`, `perTurnEffort`, `sessionId`; `message.model`). Undocumented format: read fail-soft |
| sandbox per session | `--settings '{"sandbox":{"enabled":true}}'` (what `write_files` already does), `/tmp` stays writable. Measured in print mode (`init.sandbox_enabled`); **not measured with `--bg`** | S7 Q3; to confirm in the contract run |
| `agents --json` fields used | `id`, `sessionId`, `name`, `cwd`, `status`, `state`, `waitingFor` | S7 Q2 sample; replay today |

**Not verified, listed for the local contract run (`arbitrations.md` A-6):** the exact stdout of `--bg --resume <id> <text>` for a woken session and for a copy (S7 pasted the note text; the adapter parses it from fixtures built from S7); that a positional message after `--resume <id>` with no flag is accepted (S7 used exactly that form: `claude --bg --resume 977a93cc-… "Do not run any command. Reply only: resumed."`); whether a copy started by `--bg --resume` keeps `--name` and the saved `--settings` (so its deposits stay verified); whether `--bg` honours the sandbox settings; the effect of `claude stop` on an idle session's pid.

## Codebase scope

| Module | Current role | Impact | Action |
|---|---|---|---|
| `crates/agents/src/launcher.rs` | port `Launcher` (`capabilities`, `launch`, `read`, `stop`), `SimLauncher`, `Observation` | add `resume`, `effective_model`; `Observation` gains `session_id`, `cwd`; `Capability::ReplyToBusy`; the simulator learns `resume` (same, copy, refuse) and scripted effective models | modification |
| `crates/agents/src/adapters/claude_code.rs` | adapter: `launch_args`, `parse_agents`, `run` | `resume` (argv, parse of `backgrounded` and of the copy note), `effective_model` (transcript tail read), capabilities `SendReply`, `Resume`, `ModelEffective`; `parse_agents` reads `sessionId`, `cwd` | modification |
| `crates/agents/src/role.rs` (new) | — | declaration validation, `assigned`, `effort_of`, `model_matches`, gap alert transition | creation (pure, Core) |
| `crates/agents/src/wake.rs` (new) | — | resume checks (`check_resume`), `plan_delivery`, push key, `push_text`, link codec, retry and alert rules | creation (pure, Core) |
| `crates/agents/src/session.rs` | state, alerts, caps, watched rules | `Alert::{RoleUndeclared, ModelGap, ReplyUndelivered, ReplyFailed}`; watched table rows for `SendReply` and `ReplyToBusy` | modification (small) |
| `crates/agents/src/{lib,refusal}.rs` | module list, ids | two `mod` lines, the new ids | one line each |
| `crates/cli/src/wiring/agents_session.rs` | launch, list, stop, refresh | launch: role to model and effort, role word, `parent`, inherited sandbox; list: new columns; refresh: effective model, `tool_session`, then the scan and delivery call; `Rec` gains fields | modification (moderate; 916 lines already) |
| `crates/cli/src/wiring/agents_role.rs` (new child) | — | `role set`, `role list`, declaration reader used by launch | creation (small) |
| `crates/cli/src/wiring/agents_wake.rs` (new child) | — | `resume`, `unlinked`, `attach`, `send`, `push list`, the answer scan, the delivery tick | creation |
| `crates/cli/src/wiring/agents.rs` | descriptors, dispatch | `mod` lines, descriptors, dispatch of the new actions | modification (small) |
| `crates/cli/src/wiring/arbitre_item.rs` | foundation item actions | one read-only action `arbitre.item.where` over the existing reading | modification (small) |
| `crates/cli/src/serve/refresh.rs` | loops | none (scan and delivery run inside `agents.session.refresh`) | none |
| `crates/core` | frozen contract | none | none |

### Targeted tree
```
crates/agents/src/{role.rs, wake.rs}                                  new
crates/agents/src/{launcher.rs, session.rs, lib.rs, refusal.rs}       edits
crates/agents/src/adapters/claude_code.rs                              resume, effective_model, parse
crates/agents/tests/{role.rs, wake.rs}                                 new
crates/agents/tests/fixtures/{resume_same.txt, resume_copy.txt, agents_resumed.json, transcript_tail.jsonl}   new (from S7 text)
crates/cli/src/wiring/{agents_role.rs, agents_wake.rs}                 new
crates/cli/src/wiring/{agents, agents_session, arbitre_item}.rs        edits
crates/cli/tests/agents_wake.rs                                        new (store level, SimLauncher)
crates/cli/tests/agents_session_live.rs                                `#[ignore]` cases added (A-6)
docs/decisions/ST-38b-resume-push.md                                   the why (written with the code)
CONTRIBUTING.md                                                        glossary, ids, records, actions
```

## Existing patterns to follow

| Pattern | Where | Follow? | Notes |
|---|---|---|---|
| Pure rules in `arbitre-agents`, wiring reads facts, sequences and writes | `session.rs`, `chantier.rs` | Yes | `role.rs` and `wake.rs` take plain values |
| Record first, tool second, restore on failure | `agents_session.rs` `reserve`/`undo` | Yes | resume reserves the cap by setting the stored state `unknown` |
| Launch lock around read, check, write | `agents_session.rs` `lock` | Yes | resume, attach, scan write and push state writes; not held across the tool call |
| Phase check reused, not redone | `agents_chantier.rs` `launch_gate`, `Chantier::launch_allowed` | Yes | resume and wake call `launch_allowed(role)` of the stored record; no new phase code |
| Reading of a gesture | `reply::reading`, `Facts`, `CopyCheck::Skipped` (`agents_reply.rs` `show`) | Yes | the scan builds `Facts` the same way; one more caller, not a copy of the logic |
| Fake binary for adapter tests, recorded fixtures | `ClaudeCode::new(bin)`, `tests/fixtures/` | Yes | S7 stdout texts as fixtures |
| Canonical-JSON list in a text field, `Err` on unreadable | `alerts_of`, `Chantier::decode` | Yes | `links` |
| `pilot_only` actions absent from sessions' catalogue | `agents_pilot.rs`, ST-39 | Yes | `role.set`, `attach`, `send` |
| Add-only error ids listed in CONTRIBUTING | `refusal.rs` | Yes | ids in `02_specs.md` |
| Signal and idle bench: no timer shorter than `A_source` | ST-35 | Yes | no new timer: ST-38a's 10 s session loop is reused (ST-38a arbitration M1) |

## Interfaces to define

### New
```
// launcher.rs
trait Launcher + {
    fn resume(&self, reference: &str, message: Option<&str>) -> Result<Resumed, LaunchError>;
    fn effective_model(&self, tool_session: &str) -> Option<String>;   // None = not read
}
Resumed { tool_ref: String, copy: bool }
Capability + ReplyToBusy      // declared by no launcher in V1: keeps the watched row
Observation + session_id: Option<String>, cwd: Option<String>
// role.rs
Declaration { model: String, effort: Option<String> }
validate_role(&str) / validate_model(&str) / validate_effort(&str) -> Result<_, Refused>
assigned(Option<&Declaration>) -> Assigned { model: Option<String>, source: ModelSource }
effort_of(input: Option<&str>, Option<&Declaration>) -> Option<String>
model_matches(assigned: &str, effective: &str) -> bool
gap(source, assigned, effective: Option<&str>) -> bool
// wake.rs
check_resume(state: State, has_ref: bool, caps: &[Capability]) -> Result<(), Refused>      // steps 2 to 4
Link { from, to, at, by }  + encode/decode (list of objects, add-only)
PushKey::of(gesture, state, stamp) -> String
push_text(PushKind, key) -> String     // PushKind: Authorized{gesture,next} | Answered{..} | SentBack{..} | Pilot{text}
plan_delivery(State) -> Delivery       // Wake | StopThenWake | Wait(State)
Retry { attempts, created_at } -> RetryVerdict   // Keep | Alert(ReplyUndelivered) | Fail
```

### Existing, extended
- `Rec` (session record, private in `agents_session.rs`): new fields `tool_session`, `parent`, `model_source`, `model_effective`, `gap`, `links`; `recs` reads them (empty = absent; sessions of ST-38a read unchanged).
- `plan_poll`/`Update`: carry `session_id` and `effective` so one apply writes state, `tool_session`, `model_effective`, `gap` and the alerts together.
- `Agents`: no new field (launcher, repo, forge, docker as ST-39).

## Store layout (the contract ST-43, ST-50 read)

| Record | Id | Fields |
|---|---|---|
| `agents/role/<role>` | role word | `model`, `effort` (empty = none), `set_at` |
| `agents/session/<id>` (ST-38a, add-only) | `s-…` | `tool_session`, `parent`, `model_source` (`role`, `tool_default`; absent on old sessions), `model_effective`, `gap` (`1` or empty), `links` (list of `{from, to, at, by}`), `resuming` (ms stamp while a resume or wake runs; `plan_poll` skips the session for 120 s after it) |
| `agents/push/<key>` | `push-<16 hex>` (answer) or `push-<random 16 hex>` (message) | `session`, `origin` (`gesture:<id>` or `pilot`), `kind`, `text`, `state` (`pending`, `delivered`, `failed`, `skipped`), `attempts`, `error`, `created_at`, `delivered_at`, `via`, `alerted` |
| `agents/push-since/device` | fixed | `at` (the baseline marker, RG-ST38b-3.2) |

ST-50 reads rows through `agents.role.list`, `agents.session.list` (links, gap) and `agents.push.list`; never the raw fields. Fields add-only.

## For the next readers (designed for, not built)

- **ST-50 (orchestrator and chat).** Sends the pilot's chat message with `agents.session.send {id, text}` and shows its state from `agents.push.list` (`pending`, `delivered`, `failed`, `via`). Reads what the session writes back by a different route (ST-50's own: the tool's session report, `claude logs`). The orchestrator is a role: it is declared like any other (`agents.role.set orchestrator …`) and launched by the same `launch`. Two things ST-50 owns: its exemption from `N_sessions` (the cap counts a chantier's live sessions; the orchestrator should live under a chantier name with no stored record, or ST-50 adds the exemption) and its phase check (a chantier with no record is not gated, so a per-project pseudo-chantier is free of ST-39's phases). `send` and the answer push never wake a role the phase check refuses: the orchestrator's pseudo-chantier must therefore have no record. The idle-only rule means a chat message to a session that is working waits: ST-50 shows `pending` with the reason.
- **ST-43 (limits).** Reads `agents.role.list` and the stored `model`, `effort` per session. Fallback models per role will be fields of the same record (add-only); the effective-model read (`gap`) is how a switch is seen.
- **ST-52, interface.** The actions are the surface; a screen for roles, attach and the resume button is an interface story.

## Constraints and limits

- **Frozen contract**: no change to `arbitre-core`. New records, ids and actions are add-only and go to CONTRIBUTING; `arbitre.item.where` is a read-only addition to the foundation's `arbitre.item.*`, like ST-49's `arbitre.project.list` (no stored record, no frozen type changed).
- **No new dependency.** The transcript is read with `std::fs`; the digest of the push key uses `sha2` (already used by `agents_session.rs`).
- **Transcript read**: `<claude home>/projects/*/<tool_session>.jsonl`, last 64 KB, last assistant line with `message.model`. `<claude home>` is `~/.claude` (`ARBITRE_CLAUDE_HOME` overrides it in tests). Undocumented: any failure is `None`. `ponytail:` one tail read per live session per 10 s poll (at most `N_sessions` × the chantiers); upgrade path: read only when the state changes, if the poll ever shows in a profile.
- **Concurrency**: the pilot's process (`serve`) writes pushes (`send`, answers scanned in the loop) and sessions' processes call `resume`; every read-modify-write of a session record or a push state runs under the launch lock, never across a tool call (reservation first, as launch).
- **Delivery in the poll loop**: a delivery can block the tick up to 75 s (stop 15 s, wake 60 s); the tick renews `read_at` afterwards. `ponytail:` its own thread if deliveries become frequent.
- **Backward compatibility**: a session record with none of the new fields reads as before (`model_source` absent: compared when `model` is not empty; `links` empty). The launch input loses `model`: a caller passing it gets a schema error (`additionalProperties: false`); the callers in the repository's tests are updated in T-4.
- **Idle-only push**: a working session is never woken or stopped; a reply to it waits, the read route serves it at once.

## Decisions

1. **The session id is the identity, the tool reference is a mutable field.** Re-pointing gestures on resume would touch every gesture record and break on a crash half way; keeping them on `s-…` makes the "attachment" of RG-27.2 a property, and the link only a record of what the tool did.
2. **Push is a notice, the read route stays the truth.** The pushed text carries the reading's own `next` line; no answer exists only in a pushed message. This keeps ST-44 unchanged and makes a lost push harmless.
3. **Queue by scan, not by hook.** The scan of answer states in the existing tick needs no edit to `grant`, `send-back`, `item.choose` (three files, one of them the foundation); the cost is a read of the active gestures every 10 s, paid only when a launcher can push. A baseline record keeps old answers from being replayed.
4. **Stop then resume is the only way and it is idle-only.** S7 found no path to a running session; a resume of a running one forks the conversation (pain point 18). A fresh read before the stop is the guard.
5. **`copy_in_use` does not apply to the push's stop** (it protects a copy from being returned, and the stop of a push is followed at once by the wake of the same conversation).
6. **Roles are records read at launch, no cache.** One store read per launch; the declaration changes take effect on the next launch, running sessions keep what they started with (the tool saves the flags).
7. **Effective model from the transcript, fail-soft.** The alternative (never knowing) leaves RG-30.3 unenforceable; the cost is an adapter-only read of an undocumented file, replaced as soon as `agents --json` carries a model.
8. **`where` on the foundation, items only.** The frame placed it there (A-5); sessions already have a list.

## Anti-patterns detected (existing debt that touches the story)

| Anti-pattern | Where | Impact | Recommendation |
|---|---|---|---|
| `agents_session.rs` at 916 lines, `agents.rs` at 1046 | wiring | more edits grow them | all new logic in `agents_role.rs`, `agents_wake.rs`; launch edits are field additions |
| `session_stop` applies `copy_in_use` inline | `agents_session.rs` | the push needs a stop without it | the push calls `launcher.stop` directly (decision 5), no refactor of `session_stop` |
| `Rec` private to `agents_session.rs`, `Rec` fields grow | wiring | the new child needs them | `pub(super)` fields as ST-39 did; no accessor layer |
| ST-38a contract run never done (no trusted scratch repo) | `docs/decisions/ST-38a-launcher.md` | the adapter is proven only by fixtures; this story adds more fixture-only behaviour | A-6: one live run for both stories before PR 2 merges |
| `Observation` has no `cwd`, `sessionId` | `launcher.rs` | needed for the link and the model | two optional fields, parsed by the adapter |
