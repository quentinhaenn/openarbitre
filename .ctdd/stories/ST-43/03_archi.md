# Architectural framing: ST-43, Seeing usage limits coming, and work that goes on without me

Sources: `02_specs.md` (RG-ST43-*), frame `.ctdd/cadre/03_archi.md` (port `Launcher`, store layout), ST-38b `03_archi.md` (read from `origin/st-38b/story`; its `role.rs`, `wake.rs`, transcript tail read and push are designed, not merged), ST-38a/ST-39 decision records, S7 `.ctdd/spikes/S7.md`, code at `5ebd796`. Descriptive: the plan decides the how. Phase 3 applied by hand: the `architecte` skill returned instructions only.

## Claude Code facts (each with where it was checked)

Installed: `claude --version` = 2.1.337 (run 2026-12-06). All checks are read-only (`--help`, field names of local files); no session was started. Values read are limit kinds, epoch seconds and counts; no conversation text was read beyond the one-line limit message.

| Question | Verdict | Checked |
|---|---|---|
| Does `agents --json` carry usage or a limit? | **No.** Fields over the 42 entries of `--all`: `id, cwd, kind, startedAt, sessionId, name, state, pid, status` (+ `waitingFor` while waiting). No model, no tokens, no limit. `claude agents --help` offers no usage option | `claude agents --json --all` run today, key set counted; `claude agents --help`; same set as S7 Q2 |
| Is a limit **hit** observable? | **Yes, after the fact, in the transcript.** An assistant line with `error: "rate_limit"`, `apiErrorStatus: 429`, `apiError: "usage_limit_reached"`, `apiErrorParams.rate_limit_info` and `quotaLimits = {status: "rejected", resetsAt: <epoch s>, rateLimitType, overageStatus, overageDisabledReason, unifiedRateLimitFallbackAvailable, isUsingOverage, upgradePaths?, lowPriority*?}`; its text is the human line ("You've hit your 5-hour limit · resets 4:40am (Europe/Paris)"). 12 lines found in `~/.claude/projects/*/*.jsonl` across sessions, field names and values read with a script that prints only keys and these values | local transcripts read read-only on 2026-12-06 (the lines are the 2026-12-05 and 2026-12-06 rejections of the recalibration) |
| Which limit kinds exist? | `rateLimitType` seen: **`five_hour`** (10 lines) and **`seven_day`** (2 lines); every `status` seen is `rejected`. Both are plan-wide: they belong to the account, not to a model. A model-specific kind has **not** been seen; its name is unverified. `overageStatus: "rejected"` with `overageDisabledReason: "out_of_credits"` in all samples | same read |
| Is a **warning** or a consumption percentage exposed? | **Not found.** No `allowed_warning`, no `utilization`, no ceiling in any local line; the only `quotaLimits.status` is `rejected`. Interactive `/usage` and the status line are not scriptable here and were **not verified** | same read; `claude --help` (no usage command or option) |
| Is a reset time given in a machine form? | **Yes**: `resetsAt` epoch seconds (UTC), also `plan_limit_line` text for the weekly one. First sample of each kind: a 5-hour hit at 00:29Z resets at 03:40Z (about 3 h later); a weekly hit at 2026-12-05T16:52Z resets at 2026-12-06T12:00Z (about 19 h later, "weekly limit · resets 1pm"). A weekly reset can thus be a day away, not always days | same read |
| Per-session consumption? | The job file `~/.claude/jobs/<short id>/state.json` has an integer `tokens` (a running count, e.g. 147682 on one job) and `detail`, `inFlight`, `respawnFlags`, `state`. Undocumented. No ceiling next to it. In print mode the `result` event carries `total_cost_usd` and `modelUsage` (S7 Q1), unusable for a `--bg` session | local `~/.claude/jobs/*/state.json` key set read today; S7 Q1, Q4 |
| Tool-side fallback? | `claude --help`: `--fallback-model <model>` "Models to fall back to when the main model is busy or unavailable (comma-separated, in order). The main model is tried again at the start of each turn." The help does not say it covers a usage limit (busy/unavailable reads as overload, not a quota), nor whether `--bg` honours it. `unifiedRateLimitFallbackAvailable: false` in every rejection sample hints at a tool-side fallback concept; its meaning is unverified | `claude --help` today; samples |
| Resume on another model | `claude --bg --resume <id>` **with any flag** starts a copy with a new id and drops the saved options (S7 Q4). So continuing on a fallback is a copy; the saved `respawnFlags` in the job file would have to be re-passed. **Not measured** | S7 Q4; job file key `respawnFlags` |
| Does a background session at a limit end its turn? | **Not measured** with `--bg`. The 12 rejections are persisted as assistant lines, so the turn ended on them in those (mostly interactive) sessions. The tool's own retry (`lowPriorityRetryAfterSeconds` 20, `lowPriorityMaxWaitSeconds` 1200 in some samples) may delay the end | samples; to confirm in the live run (`arbitrations.md` A-5) |
| What `claude agents` shows for such a session | **Not measured**: likely `inactive` (`done`/`blocked`) after the turn | S7 Q2 vocabulary; to confirm |

**Consequences that shape the design.** (1) Consumption against a ceiling cannot be built: the story reports events and the module's own token counts, marked. (2) The observed limits are account-wide, so a same-provider fallback does not help; the wait with an automatic resume is the main path, the switch is for a model-scoped kind that has not been seen yet. (3) The switch is a copy and unmeasured: it ships behind a capability the adapter does not declare until a live run.

## Codebase scope

| Module | Current role | Impact | Action |
|---|---|---|---|
| `crates/agents/src/launcher.rs` | port `Launcher`, `Capability`, `SimLauncher` | add `limit_event`, `consumption`, `resume_on`; `Capability::{LimitFacts, LimitCeiling, ResumeWithModel}`; `SimLauncher` scripts facts per poll, tokens, a resume on a model | modification |
| `crates/agents/src/limit.rs` (new) | — | `LimitFact`, `parse_limit`, `scope_of`, `event_key`, `decide`, `wake_due`, event status transitions, `limit_alert` | creation (pure, Core) |
| `crates/agents/src/adapters/claude_code.rs` | adapter | `limit_event` (shares the tail read with ST-38b `effective_model`), `consumption` (job file), declares `LimitFacts`; **not** `ResumeWithModel` | modification (Gen zone, as ST-38b) |
| `crates/agents/src/session.rs` | state, alerts, watched rules | `Alert::{LimitReached, LimitNotLifting}`, three watched rows | modification (small) |
| `crates/agents/src/{lib,refusal}.rs` | module list, ids | `mod limit`; `fallbacks_invalid` | one line each |
| `crates/agents/src/role.rs` (ST-38b) | declaration validation | `fallbacks` in `Declaration`, `validate_fallbacks` | modification (after ST-38b merge) |
| `crates/cli/src/wiring/agents_limit.rs` (new child) | — | `agents.limits.show`, the limit scan inside the refresh, event store, wake push creation, switch execution | creation |
| `crates/cli/src/wiring/agents_session.rs` | launch, poll, stop | the poll hands the transcript-facing session list to the limit scan; `session_stop` cancels the open event; list column `limit`, `model_running` | modification (small, field additions; file is 30 KB) |
| `crates/cli/src/wiring/agents_role.rs`, `agents_wake.rs` (ST-38b) | role set/list, push | `fallbacks` in set/list; push kind `Limit` | modification (after ST-38b merge) |
| `crates/cli/src/wiring/agents.rs` | descriptors, dispatch | one descriptor `agents.limits.show` | small |
| `crates/web/ui/src/` | React UI, greyed parts | none here (interface story wires the overview number) | none |
| `crates/core` | frozen contract | none | none |

### Targeted tree
```
crates/agents/src/limit.rs                                              new
crates/agents/src/{launcher.rs, session.rs, lib.rs, refusal.rs}         edits
crates/agents/src/{role.rs}                                             fallbacks (after ST-38b)
crates/agents/src/adapters/claude_code.rs                               limit_event, consumption
crates/agents/tests/limit.rs                                            new
crates/agents/tests/fixtures/{rejected_five_hour.jsonl, rejected_seven_day.jsonl,
                              rejected_sidechain_last.jsonl, not_rejected_tail.jsonl,
                              job_state_tokens.json}                    new (from the 12 real lines, values reduced)
crates/cli/src/wiring/agents_limit.rs                                   new
crates/cli/src/wiring/{agents, agents_session, agents_role, agents_wake}.rs   edits
crates/cli/tests/agents_limit.rs                                        new (store level, SimLauncher, fake claude home)
crates/cli/tests/agents_session_live.rs                                 `#[ignore]` cases (A-5)
docs/decisions/ST-43-limits.md                                          the why (with the code)
CONTRIBUTING.md                                                         glossary, ids, records, actions
```

## Existing patterns to follow

| Pattern | Where | Follow? | Notes |
|---|---|---|---|
| Pure rules in `arbitre-agents`, wiring reads facts and writes | `session.rs`, `chantier.rs`, ST-38b `role.rs`, `wake.rs` | Yes | `limit.rs` takes plain values |
| Alert on entry into a state, re-armed on leaving | `session.rs` `alert_transition` | Yes | `alerted` stamp on the event |
| Poll loop is the only timer | ST-38a M1, ST-38b 3.7 | Yes | the scan and the wake creation run inside `agents.session.refresh`; no new thread |
| Record first, tool second, restore on failure; launch lock | `agents_session.rs` `reserve`/`undo`/`lock` | Yes | the switch uses ST-38b's resume reservation |
| Delivery by the push route | ST-38b `plan_delivery`, `agents/push/*` | Yes | the wake is a push of kind `Limit`; no second delivery path |
| Add-only record fields, canonical-JSON list in a text field | `links`, `alerts_of` | Yes | `wakes`, `switches`, `fallbacks` |
| Fail-soft undocumented-format read | ST-38b transcript tail | Yes | one tail read helper in the adapter returns the last 64 KB; `effective_model` and `limit_event` both parse it. `ponytail:` two parses per session per poll; one cached tail if it shows in a profile |
| Watched rules for absent capabilities | `watched_rules` | Yes | three new rows |
| `pilot_only` actions absent from sessions' catalogue | `agents_pilot.rs` | Yes | `role.set` (already), nothing new; `limits.show` is open and read-only |
| Fake claude home for tests | ST-38b `ARBITRE_CLAUDE_HOME` | Yes | transcripts and job files |

## Interfaces to define

### New
```
// launcher.rs
Capability + LimitFacts        // the tool writes rejections we can read   (claude-code: yes)
           + LimitCeiling      // the tool exposes ceiling and consumption (claude-code: no)
           + ResumeWithModel   // continue a conversation on another model  (claude-code: not until the live run)
trait Launcher + {
    fn limit_event(&self, tool_session: &str) -> Read<Option<LimitFact>>;   // Read = Ok(value) | Unread
    fn consumption(&self, tool_ref: &str) -> Option<u64>;
    fn resume_on(&self, reference: &str, model: &str, message: Option<&str>) -> Result<Resumed, LaunchError>;
}
// limit.rs
LimitFact { kind: String, resets_at_s: u64, at_ms: u64 }
Scope { Account, Model(String) }
parse_limit(line: &str) -> Option<LimitFact>
scope_of(kind: &str) -> Scope
event_key(session: &str, kind: &str, resets_at_s: u64) -> String        // lim-<16 hex>
Decision { Wait, Switch(String) }
decide(scope: &Scope, model_in_use: &str, fallbacks: &[String], tried: &[String], caps: &[Capability]) -> Decision
wake_due(now_ms, resets_at_ms, wakes: &[Wake]) -> WakeVerdict           // Due | NotYet | Exhausted
EventStatus { Open, Closed, Cancelled, Failed }
```

### Existing, extended
- ST-38b `Declaration` gains `fallbacks: Vec<String>`; `agents.role.set/list` carry it; `PushKind` gains `Limit { kind }`; `Rec` gains `switches`.
- `plan_poll`/`Update` carry `limit: Read<Option<LimitFact>>` per session so one apply writes it with the state.

## Store layout (the contract the overview and ST-50 read)

| Record | Id | Fields |
|---|---|---|
| `agents/limit/<key>` | `lim-<16 hex>` | `session`, `provider`, `kind`, `scope`, `resets_at` (ms), `at`, `status`, `wakes` (list `{at, outcome}`), `action`, `alerted` |
| `agents/role/<role>` (ST-38b, add-only) | role word | `fallbacks` (canonical JSON list; empty = none) |
| `agents/session/<id>` (add-only) | `s-…` | `switches` (list `{at, from, to, event, until}`) |
| `agents/push/<key>` (ST-38b) | | `origin = limit`, `kind = Limit` |

Readers go through `agents.limits.show`, `agents.session.list`, `agents.role.list`, `agents.push.list`, never the raw fields.

## For the next readers (designed for, not built)

- **Overview screen.** `waiting` of `agents.limits.show` is the "sessions running out of the limit" number of the wireframe (`01a`, stub); `GREYED.overview` keeps naming the screen story. Secondary info as AC-3.4 of ST-45: the view is one list, no main-screen weight.
- **Roles form (interface story).** Reads `fallbacks` through `agents.role.list`, writes through `agents.role.set`.
- **A second launcher.** The union `ceiling: unknown | {…}` and `Capability::LimitCeiling` are where a forecast and the 80 % warning would plug in; nothing else changes.

## Constraints and limits

- **Frozen contract**: no change to `arbitre-core`. New records, ids (`fallbacks_invalid`), alerts and one action are add-only and go to CONTRIBUTING.
- **No new dependency.** `serde_json` and `sha2` are already used; the epoch is plain integer arithmetic.
- **Transcript read**: the same 64 KB tail as ST-38b; undocumented, any failure is `Unread`/`None`. The rejection must be the last conversation line, so the cost is one tail parse.
- **Time**: all comparisons in ms from the module's clock; the tool's `resetsAt` is seconds and is converted once. The message text (wall clock in Europe/Paris) is never parsed.
- **Concurrency**: event writes, push creation and the switch run under the launch lock, never across a tool call (as ST-38b).
- **Wake rides ST-38b's delivery**: idle-only, stop then resume; a human attached in a terminal to an idle session would be disconnected (ST-38b stated ceiling). The wake adds one more cause for that stop; a session in a terminal that hit a limit is the likeliest case. `ponytail:` accepted (ST-38b A-2).
- **Backward compatibility**: sessions and roles without the new fields read as before.

## Decisions

1. **Events, not forecasts.** The tool gives no ceiling; the module reports what it can prove (a rejection, its lift time) and marks the rest. The alternative (a pilot-declared budget, or a ceiling learned from the hits) invents a number the tool does not stand behind.
2. **Wait is the main path; the switch only for a model-scoped kind.** The two observed kinds are account-wide; a same-provider fallback would loop on the same wall. Unknown kinds wait.
3. **Waiting is derived, `State` unchanged.** RG-26.1 makes state a function of the tool's report; adding a variant touches every `match` in two crates for a value that the tool never reports.
4. **The wake is a push.** ST-38b already has idle-only delivery, the cap and phase checks, retries and alerts; a second route would duplicate them.
5. **The pilot's stop cancels.** Without it an intentional stop would be undone at the lift; with it, a restart (no stop action) is still healed.
6. **Switch behind a capability.** The adapter does not claim what was not measured; the decision function and the wiring are tested on the simulator and the day the live run shows the settings survive, one line turns it on.
7. **Consumption from the job file, marked partial.** The only per-session counter the tool keeps; it covers the module's sessions only, which the label says.

## Anti-patterns detected (existing debt that touches the story)

| Anti-pattern | Where | Impact | Recommendation |
|---|---|---|---|
| `agents_session.rs` 30 KB, `agents.rs` 38 KB | wiring | more edits grow them | all new logic in `agents_limit.rs`; edits are field additions and one call |
| The adapter parses undocumented files twice per poll (tail for model, tail for limit) | `claude_code.rs` (ST-38b) | double read | one tail helper; cache only if measured (`ponytail:`) |
| ST-38a/38b live contract run never done | `docs/decisions/ST-38a-launcher.md` | `limit_event` and the wake are fixture-proven only | A-5: the same live run as ST-38b A-6, three more cases |
| ST-38b not merged | branch `st-38b/story` | this plan names files that do not exist yet | start condition; T-tasks re-read ST-38b's merged code |
