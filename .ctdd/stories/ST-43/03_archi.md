# Architectural framing: ST-43, Seeing usage limits coming (v3, reduced scope)

Sources: `02_specs.md` (RG-ST43-*), frame `.ctdd/cadre/03_archi.md` (port `Launcher`, store layout), ST-38a (`write_files`, session identity proof), ST-38b `03_archi.md` (read from `origin/st-38b/story`; transcript tail and `tool_session`, for US-3 only), S7 `.ctdd/spikes/S7.md`, the Claude Code status line documentation, code at `a3f58ba`. Descriptive: the plan decides the how. Phase 3 applied by hand: the `architecte` skill returned instructions only. v2 of this file (commit `a3f58ba`) was written before the status line source was known and is superseded.

## Claude Code facts (each with where it was checked)

Installed: `claude --version` = 2.1.337 (2026-12-06). Documentation fetched 2026-12-07 from `https://code.claude.com/docs/en/statusline` ("Customize your status line"); line references below are to that page as fetched. Local checks are read-only; no session was started.

| Question | Verdict | Source |
|---|---|---|
| Does a program get the usage percentage? | **Yes, through the status line command.** The command declared in settings receives a JSON session object on stdin. `rate_limits.five_hour.used_percentage` and `rate_limits.seven_day.used_percentage`: "percentage of the 5-hour or 7-day rate limit consumed, from 0 to 100". `rate_limits.five_hour.resets_at` and `rate_limits.seven_day.resets_at`: "Unix epoch seconds when the 5-hour or 7-day rate limit window resets". (Also `rate_limits.spend_limit.*` behind a Claude apps gateway: out of scope.) Example in the page: `five_hour {used_percentage: 23.5, resets_at: 1738425600}`, `seven_day {41.2, 1738857600}` | Status line docs, field table ("rate_limits.five_hour.used_percentage …" and "… resets_at" rows) and the JSON example under "Available data" |
| When is `rate_limits` present? | "appears only for claude.ai Pro, Max, and Ultra subscribers, or behind a Claude apps gateway that sets a spend limit for you. Even then, it appears only after the first API response in the session. Each window may be independently absent, and Claude Code drops a window once its `resets_at` time passes." **This machine's account is `subscriptionType: team`** (`claude auth status`, 2026-12-07), a plan the page does not list. The pilot's own status line script `~/.claude/statusline.sh` reads `.rate_limits.five_hour`, so he likely sees it; whether it shows is to confirm (A-2) | Status line docs, notes under "Available data" (`rate_limits` bullet); `claude auth status`; first lines of `~/.claude/statusline.sh` (field names only) |
| When does the command run? | At session start (also on resume), then on a new assistant message, `/compact`, a permission-mode change, vim-mode toggle, a change of the `command`, an optional `refreshInterval` timer (minimum 1 s), and when a rate-limit window "reaches its `resets_at` time". Updates are debounced at 300 ms, and "if a new update triggers while your script is still running, Claude Code cancels the in-flight script". "The event-driven triggers can go quiet when the main session is idle" | Status line docs, "How status lines work" |
| Settings form | `"statusLine": {"type": "command", "command": "…", "padding": …}` in a settings file; optional `refreshInterval`. `--settings <file-or-json>` loads more settings (S7 Q1: `--settings` carries `env`, `hooks`, `sandbox`); with `--setting-sources ""` the user's own settings, including the user's status line, are not loaded in a launched session (S7) | Status line docs, "Manually configure"; `claude --help` (`--settings`, `--setting-sources`); S7 Q1, Q5 |
| Workspace trust | The command runs "under the same workspace trust rule as hooks in settings files"; until the trust dialog is accepted "the status line stays blank". `--bg` already refuses an untrusted workspace (S7 reservation 2) | Status line docs, "Workspace trust required"; S7 |
| **Does a `--bg` session (no terminal) run it?** | **Not known.** The documentation describes an interactive status bar and does not mention background sessions. Not measured; goes to the live run shared with ST-38b (`arbitrations.md` A-1) | Status line docs (silent); not measured |
| Next candidate if it does not | Hook input: S7 Q5 shows every hook payload carries `session_id`, `cwd`, `transcript_path`, `permission_mode`; whether any hook payload carries `rate_limits` is **not verified** (named as the next source to check, not built) | S7 Q5; not verified |
| Does `agents --json` carry usage? | No: fields `id, cwd, kind, startedAt, sessionId, name, state, pid, status` (+ `waitingFor`) over the 42 entries of `--all` | `claude agents --json --all`, key set counted 2026-12-06 |
| Is a limit **hit** observable? | Yes, after the fact, in the transcript: an assistant line with `error: "rate_limit"`, `apiErrorStatus: 429`, `quotaLimits = {status: "rejected", resetsAt: <epoch s>, rateLimitType, …}`. 12 lines in `~/.claude/projects/*/*.jsonl`: `rateLimitType` `five_hour` (10) and `seven_day` (2), every status `rejected`. First weekly sample: hit 2026-12-05T16:52Z, `resetsAt` 2026-12-06T12:00Z. Undocumented format | local transcripts, field names and numbers read (no conversation text) |

**Consequences.** (1) The gauges have a documented source and an undocumented-for-background one: the story ships the source and the display, and says "unavailable" until the live run proves it. (2) The same JSON arrives at every run; only two windows are used. (3) A run is cheap and may be cancelled: the entry point must be fast and its write atomic. (4) The hit event is the independent fallback and the only thing that works if background sessions do not run the command.

## Codebase scope

| Module | Current role | Impact | Action |
|---|---|---|---|
| `crates/agents/src/limit.rs` (new) | — | `parse_usage`, `Reading`, `Gauge`/`gauge`, `high_usage`, `alert_key`; `parse_limit`, `event_key` (US-3) | creation (pure, Core) |
| `crates/agents/src/launcher.rs` | port `Launcher`, `Capability` | `Capability::UsageReport`; `limit_event` (US-3); `SimLauncher` scripts facts | modification |
| `crates/agents/src/session.rs` | state, alerts, watched rules | `Alert::LimitHit`; watched row for `UsageReport` | modification (small) |
| `crates/agents/src/adapters/claude_code.rs` | adapter | `limit_event` over ST-38b's tail helper (US-3); `UsageReport` **not** declared until the live run | modification (Gen zone) |
| `crates/agents/src/{lib,refusal}.rs` | module list, ids | `mod limit`; `usage_invalid` | one line each |
| `crates/cli/src/wiring/agents_limit.rs` (new child) | — | `agents.usage.ingest`, `agents.limits.show`, the alert creation, the event scan (US-3) | creation |
| `crates/cli/src/wiring/agents_session.rs` | launch, poll, stop | `write_files` adds `statusLine`; list column `limit`; the poll hands facts to the scan (US-3) | modification (small) |
| `crates/cli/src/status_line.rs` (new), `crates/cli/src/main.rs` | entry points | the `status-line` first word, like `mcp` | creation + 3 lines |
| `crates/cli/src/wiring/agents.rs` | descriptors, dispatch | two descriptors | small |
| `crates/web/ui/src/usage.ts` (new), `usage.test.ts` (new) | — | `usageView`, time formatting | creation (pure) |
| `crates/web/ui/src/App.tsx` | shell, sidebar, banners | usage block in the sidebar, alert banners | modification |
| `crates/web/ui/src/{greyed.ts, screens/Overview.tsx, greyed.test.ts}` | greyed rule, overview | `GREYED.usage`; sub-line on `Sessions running` | small |
| `crates/core` | frozen contract | none | none |

### Targeted tree
```
crates/agents/src/limit.rs                                     new
crates/agents/src/{launcher.rs, session.rs, lib.rs, refusal.rs}   edits
crates/agents/src/adapters/claude_code.rs                      limit_event (US-3)
crates/agents/tests/limit.rs                                   new
crates/agents/tests/fixtures/{status_line_both.json, status_line_five_only.json,
    status_line_bad_values.json, rejected_five_hour.jsonl, rejected_seven_day.jsonl,
    rejected_sidechain_last.jsonl, not_rejected_tail.jsonl}    new (structure of the doc example and of the real lines; values reduced)
crates/cli/src/status_line.rs                                  new
crates/cli/src/{main.rs}                                       one first-word branch
crates/cli/src/wiring/agents_limit.rs                          new
crates/cli/src/wiring/{agents, agents_session}.rs              edits
crates/cli/tests/{status_line.rs, agents_limit.rs}             new
crates/cli/tests/agents_session_live.rs                        `#[ignore]` live cases (A-1)
crates/web/ui/src/{usage.ts, usage.test.ts, UsageBlock.tsx}      new
crates/web/ui/src/{App.tsx, greyed.ts, greyed.test.ts, screens/Overview.tsx}   edits
docs/decisions/ST-43-usage.md                                  the why (with the code)
CONTRIBUTING.md                                                glossary, ids, records, actions, entry point
```

## Existing patterns to follow

| Pattern | Where | Follow? | Notes |
|---|---|---|---|
| Pure rules in `arbitre-agents`, wiring reads facts and writes | `session.rs`, `chantier.rs` | Yes | `limit.rs` takes plain values |
| A first-word entry point handled before argument parsing | `main.rs` `mcp` | Yes | `status-line` the same way, with `--store` |
| Per-session settings and env written in a private directory | `agents_session.rs` `write_files` | Yes | one key added; `private_write` as today |
| Session identity by `ARBITRE_SESSION` and token env | ST-38a, `call.rs` `caller` | Yes | the settings' `env` reaches the status line command (it runs in the session's environment) |
| Alert once on entry | `session.rs` `alert_transition` | Yes | US-3 per session; US-2 by create-if-absent record |
| The refresh loop is the only timer | ST-38a M1 | Yes | no timer; reports arrive by the tool's own runs |
| Read hook with re-read on store change | `store.tsx` `useRead` | Yes | the block uses it |
| Real-or-greyed from the catalogue | `greyed.ts` | Yes | one entry |
| Pure view logic tested with `node --test` | `projects.ts`, `model.ts` | Yes | `usage.ts` |
| Add-only record fields, fail-soft undocumented read | ST-38b | Yes | `agents/usage/*`, `agents/limit/*` |

## Interfaces to define

### New
```
// limit.rs
Reading { pct: f64, resets_at_s: u64 }
Report { five_hour: Option<Reading>, seven_day: Option<Reading> }
parse_usage(json: &str, now_ms: u64) -> Result<Report, Refused>      // usage_invalid on non-object / > 256 KiB
Gauge { Value{pct, resets_at, read_at, old} | Reset{resets_at} | Unavailable(Reason) }
gauge(stored: Option<Stored>, now_ms: u64) -> Gauge
high_usage(pct: f64) -> bool                                          // >= 80.0
alert_key(provider, window, resets_at_s) -> String
LimitFact { kind: String, resets_at_s: u64, at_ms: u64 }              // US-3
parse_limit(line: &str) -> Option<LimitFact>
event_key(session: &str, kind: &str, resets_at_s: u64) -> String      // lim-<16 hex>
// launcher.rs
Capability + UsageReport
trait Launcher + fn limit_event(&self, tool_session: &str) -> Read<Option<LimitFact>>   // Read = Ok | Unread; US-3
// status_line.rs
run(args: &[&str]) -> ExitCode                                        // reads stdin, calls agents.usage.ingest, prints one empty line
// actions
agents.usage.ingest {json}     proven session or pilot
agents.limits.show             open, read-only
```
```
// usage.ts
usageView(data: unknown, nowMs: number): { gauges: GaugeView[]; alerts: AlertView[]; blocked: number; events: EventView[] }
```

### Existing, extended
- `write_files` returns the same two paths; the settings JSON gains `statusLine`.
- Session list rows gain `limit` (US-3); no `State` change.

## Store layout (the contract the interface and later stories read)

| Record | Id | Fields |
|---|---|---|
| `agents/usage/<provider>` | `claude-code` | `five_hour_pct`, `five_hour_resets` (ms), `five_hour_at` (ms), `seven_day_pct`, `seven_day_resets`, `seven_day_at`, `session`, `at` |
| `agents/usage-alert/<key>` | `claude-code-five_hour-<resets_at s>` | `pct`, `resets_at`, `at` (created once) |
| `agents/limit/<key>` | `lim-<16 hex>` | `session`, `provider`, `kind`, `resets_at` (ms), `at`, `status`, `alerted` (US-3) |

Readers go through `agents.limits.show` and `agents.session.list`, never the raw fields.

## For the next readers (designed for, not built)

- **BL-6** (wake at lift, fallback models per role, several providers): reads `agents/limit/*` and the gauges; the event record is the hook. The v1 design is in commit `a3f58ba` (`.ctdd/stories/ST-43/` at that commit).
- **Notifications (no story yet):** the alert records are the source of a bell.
- **A second launcher:** `provider` is a key everywhere; `Capability::UsageReport` is per launcher.

## Constraints and limits

- **Frozen contract**: no change to `arbitre-core`; new records, ids, one action pair and one entry point are add-only and go to CONTRIBUTING.
- **No new dependency**: `serde_json` and `sha2` are used already; the UI adds no package.
- **Shell quoting**: the command line is parsed by a shell run by the tool; `<exe>` and `<store>` are quoted for it (single quotes, embedded quote escaped); a test parses the line back.
- **Speed and cancellation**: the tool may cancel a run on the next update; one store transaction per report, no partial state. `ponytail:` a process start per message; upgrade path: none needed unless the store write shows in a profile.
- **Trust of the report**: a launched session can report any numbers (semi-trusted). The guard is validation (range, window plausibility, size) and the proof of identity; the worst case is a wrong gauge for the pilot, who can compare with the tool's own display. Nothing acts on the number except one alert.
- **Backward compatibility**: sessions launched before this story have no `statusLine` in their saved settings and report nothing; the gauges say "unavailable" until a new session reports.
- **Rolling window**: the newest report wins per window; a stale session's late report could briefly show a lower or higher value (CONFLIT-2).

## Decisions

1. **The tool's own status line mechanism is the gauge source.** It is documented, gives both windows and reset times, and needs no estimate from the module. The alternative (the user's script, a transcript scan) was refused: a user script is the user's, and a scan only sees hits.
2. **OpenArbitre owns the command.** Declared in the settings it already writes per session, so it exists only where OpenArbitre launched the session and never touches the user's configuration.
3. **The gauge is "unavailable", not zero, when nothing was reported.** The `--bg` behaviour is unknown, so absence is a normal state that the display must carry honestly; the live run turns the capability on.
4. **Newest report wins per window.** Simple and order-free enough; a max rule would assume the usage never falls inside a window, which the documentation does not state.
5. **One alert per 5-hour window by record creation.** An insert-if-absent keyed on the window's reset time makes "once" a property of the store, not of a poll's memory.
6. **Hits stay as the fallback source and the cause of idle sessions.** They are the only information when the command does not run, and the thing that actually stops work.
7. **The interface block lives in the shell.** "Always visible" means every screen: the sidebar, not a page.

## Anti-patterns detected (existing debt that touches the story)

| Anti-pattern | Where | Impact | Recommendation |
|---|---|---|---|
| `agents_session.rs` 30 KB, `agents.rs` 38 KB | wiring | more edits grow them | all new logic in `agents_limit.rs`; edits are one settings key and a column |
| ST-38a/38b live contract run never done | `docs/decisions/ST-38a-launcher.md` | the status line in `--bg` and the transcript read are fixture-proven only | A-1: one run for ST-38b and ST-43 |
| ST-38b not merged | branch `st-38b/story` | US-3 names files that do not exist yet | US-3 is the last PR; re-read ST-38b's merged code first |
| `App.tsx` 11.7 KB holds sidebar and banners | web | the block adds to it | a `UsageBlock` component in its own file, one line in `App.tsx` |
