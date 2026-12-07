# Functional specifications: ST-43, Seeing usage limits coming (v3, reduced scope)

## Traceability
- Source: `01_story.md` (this folder, v2); frame `.ctdd/cadre/02_specs.md` SPEC-US-31 (RG-31.1, 31.2, 31.4, 31.5, 31.6; PROP-42, 43, 44; RG-31.3 and PROP-56 moved to `backlog.md` BL-6), RG-26.5 (capabilities, watched rules), ST-38a (`write_files`, session identity proof), ST-38b specs (read from `origin/st-38b/story`; only US-3 needs its `tool_session` and transcript tail).
- Code read at `a3f58ba`: `crates/agents/src/{launcher,session,settings}.rs`, `crates/cli/src/wiring/agents_session.rs` (`write_files`), `crates/cli/src/main.rs` (the `mcp` first-word entry), `crates/web/ui/src/{App.tsx,store.tsx,greyed.ts,screens/Overview.tsx}`.
- Claude Code facts: `03_archi.md`, each with its source (status line documentation, local transcripts, `--help`).
- Date: 2026-12-07. Status: DRAFT v4 (folds DA iteration 1: F-1 to F-6; reduced scope after Quentin's answers; v2 of the specs, commit `a3f58ba`, was the wake and fallback design, now BL-6). Written in English. Phase 2 applied by hand: the `specificateur` skill returned instructions only; its format and the invariant/property rule were followed.
- Rule ids are `RG-ST43-n.m`; each cites the frame rule it refines.

## Glossary

| Term | Definition |
|---|---|
| provider | The family of models a launcher reaches. One value today: `claude-code`. |
| window | One of the two usage periods the tool reports: `five_hour`, `seven_day`. |
| reading | `{pct, resets_at}` of a window as the tool gave it, with the time it was stored. |
| status line command | The command a session's settings declare; the tool runs it with its JSON on stdin (`03_archi.md`). OpenArbitre's own: `<exe> status-line --store <path>`. |
| report | One run of that command: the JSON of the tool, validated and merged into the stored readings. |
| gauge | What the interface shows for a window: `value`, `old`, `reset` or `unavailable`. |
| limit event | A fact read from a session's transcript: its last conversation line is a usage-limit rejection. Record `agents/limit/<key>`. |
| `THETA` | 80 (percent), the alert threshold of the 5-hour window. |
| `A_USAGE` | 15 minutes: a reading older than this is marked old. |

## Specifications by user story

### SPEC-US-1 : The usage gauges
**Ref:** US-1, RG-31.1 (percentage and reset time as the tool gives them; no estimate), RG-31.6; PROP-42.

**RG-ST43-1.1 : A report is validated, window by window** `@Invariant` (refines RG-31.1)
- **AC:** AC-1.1, AC-1.5. **Expression:** pure `parse_usage(json, now_ms) -> Report` where `Report { five_hour: Option<Reading>, seven_day: Option<Reading> }`. The input is a JSON object of at most 262 144 bytes; otherwise (not JSON, not an object, too long) → refusal `usage_invalid`, nothing written. For each window `w` in `{five_hour, seven_day}` the value `rate_limits.<w>` gives a `Reading` iff `used_percentage` is a JSON number with `0 ≤ v ≤ 100` and `resets_at` is a JSON integer (seconds) with `now < resets_at ≤ now + 8 days` (a window already past its reset carries no value and is ignored); otherwise that window is `None` and the other window is judged on its own. All other fields (`spend_limit`, `context_window`, `model`, …) are ignored. A JSON `NaN` cannot occur; a percentage written as a string is `None`.

**RG-ST43-1.2 : Stored readings, newest report wins per window** `@Property` (refines RG-31.1; PROP-42)
- **AC:** AC-1.1, AC-1.3. **State required:** the store. **Simulator:** the store with several sessions reporting in turn, plus the clock. **Expression:** record `agents/usage/<provider>`: for each window `<w>_pct` (text of the number), `<w>_resets` (ms), `<w>_at` (ms, the time of the report), plus `session` (the reporting session id) and `at`. A report replaces a window's three fields iff it gives that window **and** its `resets_at` is not earlier than the stored one for that window (a later window, or the same window read again; a late report from a session still on the previous window never overwrites a newer window); a window it does not give keeps its stored value (the tool may omit either window independently, `03_archi.md`). A report that changes no stored value and arrives less than 60 s after the stored `at` writes nothing (the interface re-reads on every store change; a message-rate stream of identical readings would churn it). The write is under the store's own atomicity (one transaction per report); two reports at the same instant leave one of the two, never a mix of two windows' fields. Reading after a restart returns what was written.

**RG-ST43-1.3 : What a gauge says** `@Invariant` (refines RG-31.1, RG-31.6; PROP-42)
- **AC:** AC-1.3, AC-1.4. **Expression:** pure `gauge(stored_window, now_ms) -> Gauge`: no stored reading → `Unavailable(NoReading)`; `resets_at ≤ now` → `Reset { resets_at }` (the percentage is not given); else `Value { pct, resets_at, read_at, old }` with `old ⇔ now - read_at > A_USAGE` (15 min, strict). A gauge is never a number without a reading: `Unavailable` and `Reset` carry no percentage field. The view adds the reason text for `Unavailable`: "no session has reported yet; the tool may not run the status line of a background session, or the account may have no such limit".

**RG-ST43-1.4 : The report action** `@Invariant` (refines RG-26.5)
- **AC:** AC-1.2. **Expression:** `agents.usage.ingest {json}` is in the catalogue of a **proven** session and of the pilot (identity as `caller`, ST-38a: no `ARBITRE_SESSION` is the pilot's call; a session claim with a wrong token is `identity_mismatch`, nothing written). The reporting session id is stored when proven, empty otherwise. A report from a process that lost the session's environment is therefore still accepted, as a pilot-origin report: the gauge is the account's, not the session's. It applies RG-ST43-1.1 and 1.2 and returns `{five_hour: stored|none, seven_day: stored|none}`. It writes no other record than `agents/usage/<provider>` and, per RG-ST43-2.1, an alert.

**RG-ST43-1.5 : OpenArbitre's own status line command** `@Invariant` (refines RG-26.5)
- **AC:** AC-1.2. **Expression:** (a) the settings file OpenArbitre writes for each launched session (`write_files`) gains `statusLine = {"type": "command", "command": "<exe> status-line --store <store>"}` with `<exe>` and `<store>` shell-quoted, next to its `env` (identity and token); no other settings key changes, no file outside the session's private directory is written, the user's settings and script are not read. (b) `<exe> status-line --store <p>`, handled before argument parsing like `mcp`: reads at most 262 144 bytes of stdin, calls `agents.usage.ingest` as the session of the environment, prints **one empty line** on stdout (the session's status line shows nothing), and **always exits 0**: a failure writes one line to stderr and nothing else (a failing status line must not disturb the session). It takes under 1 s on a store of ordinary size; the tool cancels a still-running command on a new update, so a cancelled run leaves the store unchanged or fully updated, never half.
- **Unverified delivery:** that the tool runs the command with the session's `env` (identity) and outside the session's sandbox is not documented (S7 Q5 verified `env` for hooks only); both go to the live run (A-1). If not delivered the report arrives as a pilot-origin call; if the sandbox blocks the store write the command exits 0 with one stderr line and the gauge stays `Unavailable`.
- **Stated limit:** a session launched by any other means (the pilot's terminal) runs the pilot's own status line, which OpenArbitre never touches.

**RG-ST43-1.6 : The source is watched until proven for background sessions** `@Invariant` (refines RG-26.5)
- **AC:** AC-1.4. **Expression:** `Capability::UsageReport` ("the tool runs OpenArbitre's status line command in a launched session") is declared by the Claude Code adapter only after the live run shows a `--bg` session runs it (`arbitrations.md` A-1). Without it `watched_rules` shows "usage readings" with the reason "not shown to run for a background session yet: the usage gauge may stay unavailable; limit hits are still read from the transcript". The settings of 1.5(a) are written either way.

#### Case matrix: US-1

| # | Case | Type | Input | State | Expected | Rule |
|---|------|------|-------|-------|----------|------|
| 1 | Both windows | Nominal | `five_hour 23.5 / resets_at now+3h`, `seven_day 41.2 / now+3d` | empty | stored; gauges `Value` | 1.1, 1.2, 1.3 |
| 2 | Only five_hour | Edge | no `seven_day` | seven_day stored | five_hour replaced, seven_day kept | 1.1, 1.2 |
| 3 | pct 0, pct 100 | Edge | boundaries | — | accepted | 1.1 |
| 4 | pct 100.01, -0.1, `"23"`, null | Error | four reports | — | that window ignored | 1.1 |
| 5 | resets_at now+8 d / now+8 d+1 s / now+1 s / now / now-1 s | Edge | boundaries | — | first and third accepted, the others ignored | 1.1 |
| 6 | resets_at as float or string | Error | `1.5e9`-style float, `"123"` | — | ignored | 1.1 |
| 7 | One window bad, the other good | Edge | five_hour 140, seven_day 10 | — | seven_day stored only | 1.1 |
| 8 | Not JSON, an array, 262 145 bytes | Error | three inputs | — | `usage_invalid`, nothing written | 1.1 |
| 9 | Spend limit and other fields | Edge | `spend_limit`, `context_window` | — | ignored, no error | 1.1 |
| 10 | No reading | Nominal | empty store | — | both `Unavailable(NoReading)`, reason text, no percentage field | 1.3 |
| 11 | Window passed its reset | Edge | resets_at ≤ now | stored | `Reset`, no percentage | 1.3 |
| 12 | Age 15 min exactly / +1 ms | Edge | read_at | stored | not old / old | 1.3 |
| 13 | Two sessions report in turn | Nominal | A then B | — | the later report's windows stored, `session` = B | 1.2 |
| 14 | A window absent in the later report | Edge | B lacks seven_day | A had it | A's seven_day kept | 1.2 |
| 15 | Restart | Property | process rebuilt | stored | same readings | 1.2 |
| 16 | No identity (the environment was lost) | Edge | ingest from a bare process | — | accepted as a pilot call, `session` empty | 1.4 |
| 16b | Later report from the previous window | Edge | `resets_at` earlier than stored | newer window stored | ignored, stored window kept | 1.2 |
| 16c | Identical report 10 s after, then 61 s after | Edge | same values | stored | first writes nothing, second refreshes `at` | 1.2 |
| 17 | A session claims another's id | Error | wrong token | — | `identity_mismatch` | 1.4 |
| 18 | Launch settings | Nominal | `write_files` | — | `statusLine` command with quoted exe and store, env unchanged, no other key | 1.5 |
| 19 | Path with a space and a quote | Edge | exe `/a b/it's/arbitre` | — | the command line parses back to the same two arguments | 1.5 |
| 20 | status-line on a good report | Nominal | stdin JSON | — | one empty line on stdout, exit 0, readings stored | 1.5 |
| 21 | status-line on garbage, on an unreachable store | Error | stdin | — | stdout one empty line, one stderr line, exit 0 | 1.5 |
| 22 | Capability absent | Edge | adapter before live run | — | watched row "usage readings" with reason | 1.6 |

### SPEC-US-2 : A warning at 80 % of the 5-hour window
**Ref:** US-2, RG-31.2 (θ = 80 %, once per limit and period), RG-31.5; PROP-43.

**RG-ST43-2.1 : One alert per window** `@Property` (refines RG-31.2; PROP-43)
- **AC:** AC-2.1, AC-2.2. **Simulator:** store + clock; reports of increasing and decreasing percentages. **Expression:** after a report is stored, if the stored `five_hour` reading has `pct ≥ THETA` (80, inclusive) and `resets_at > now`, the record `agents/usage-alert/<provider>-five_hour-<resets_at in s>` is **created if absent** (fields `pct` at creation, `resets_at`, `at`); never updated or recreated for that key. The alert is raised by the creation. A later window (a different `resets_at`) has its own key. The seven-day window raises none.

**RG-ST43-2.2 : An alert lives until its window resets** `@Invariant` (refines RG-31.2)
- **AC:** AC-2.3. **Expression:** `agents.limits.show` lists the alerts whose `resets_at > now`, each as `{window, pct, resets_at, at}`; one whose `resets_at ≤ now` is no longer listed (the record stays, add-only). The alert is read-only for the interface: no acknowledge action.

#### Case matrix: US-2

| # | Case | Type | Input | State | Expected | Rule |
|---|------|------|-------|-------|----------|------|
| 23 | 79.9 then 80.0 | Edge | two reports | — | alert at 80.0 only | 2.1 |
| 24 | 85 at the first reading | Edge | one report | empty | one alert | 2.1 |
| 25 | 90, 70, 90 in one window | Edge | three reports | — | one alert | 2.1 |
| 26 | Next window, 82 | Nominal | resets_at later | previous alerted | a second alert | 2.1 |
| 27 | Same percentage re-reported 100 times | Property | repeated | — | one record | 2.1 |
| 28 | Seven-day at 95 | Edge | seven_day only | — | no alert | 2.1 |
| 29 | Alert after its window reset | Edge | now ≥ resets_at | alerted | not listed | 2.2 |
| 30 | A window whose `resets_at` is already past, at 90 % | Edge | report | — | ignored (RG-ST43-1.1): nothing stored, **no alert**; a stored window that later passes its reset reads as `Reset` | 1.1, 2.1 |

### SPEC-US-3 : A limit that was hit
**Ref:** US-3, RG-31.4, RG-31.5, RG-31.6, RG-26.1; PROP-44. Needs ST-38b (`tool_session`, transcript tail).

**RG-ST43-3.1 : An event is read from the transcript, never inferred** `@Invariant`
- **AC:** AC-3.1. **Expression:** `Launcher::limit_event(tool_session) -> Read<Option<LimitFact>>`, `LimitFact { kind, resets_at_s, at_ms }`. Pure `parse_limit(line)` over the **last conversation line** (type `assistant` or `user`, not `isSidechain`; `system`, `attachment`, `api-request-*`, `queue-operation` lines skipped) of the last 64 KB of the transcript: a fact iff `error == "rate_limit"` ∧ `apiErrorStatus == 429` ∧ `quotaLimits.status == "rejected"` ∧ `quotaLimits.resetsAt` a positive integer within `at - 1 h … at + 8 days` ∧ `quotaLimits.rateLimitType` matching `[a-z0-9_]{1,32}`. Anything else, or a failed read → `None` / `Unread` (distinct). The message text is never parsed.

**RG-ST43-3.2 : One record and one alert per event** `@Invariant` (refines RG-31.4; PROP-44)
- **AC:** AC-3.2, AC-3.4. **Expression:** key `lim-<16 hex of FNV-1a (`key::id`) of (session id, kind, resets_at_s)>` (A-4: no SHA-256 helper in the foundation; a dedupe key, not a security boundary); record `agents/limit/<key>`: `session`, `provider`, `kind`, `resets_at` (ms), `at`, `status` (`open`, `closed`), `alerted`. Created once; a known key creates nothing. On creation, if `resets_at > now`, the session gets one alert `limit hit until <UTC time>` (`Alert::LimitHit`, entry only). Whatever the wait (minutes or days) there is one alert.

**RG-ST43-3.3 : Closed when the session moved on** `@Property` (refines RG-26.1)
- **AC:** AC-3.3. **Simulator:** scripted `Read` per poll. **Expression:** an `open` event becomes `closed` at a poll that read `None` (a later non-rejection line) or a fact with a different key; **never** on an `Unread` poll. A `closed` event is never reopened (a new rejection with a new key is a new event; the same key again is ignored).

**RG-ST43-3.4 : Shown beside the state, no new state** `@Invariant` (refines RG-26.1)
- **AC:** AC-3.1. **Expression:** `session list` rows gain `limit = {kind, resets_at}` of the session's `open` event, else empty; `State` gains no variant (the tool never reports a limit state). `blocked` = number of live sessions with an `open` event.

**RG-ST43-3.5 : The fallback source** `@Invariant` (refines RG-31.6)
- **AC:** AC-3.5. **Expression:** events and gauges are independent: no reading leaves the gauges `Unavailable` and the events unchanged; no events leave the gauges unchanged.

#### Case matrix: US-3

| # | Case | Type | Input | State | Expected | Rule |
|---|------|------|-------|-------|----------|------|
| 31 | Rejection in the last line | Nominal | five fields, lift in 1 h | session `inactive` | event open, one alert | 3.1, 3.2 |
| 32 | Same fact at 5 polls | Nominal | same | — | one record, one alert | 3.2 |
| 33 | A later assistant line | Edge | no `error` | event open | event closed | 3.3 |
| 34 | Unread poll | Edge | read fails | event open | stays open | 3.3 |
| 35 | `status: allowed`, `error: server_error`, text only | Error | three lines | — | no event | 3.1 |
| 36 | `resetsAt` string, 0, > 8 days, past by > 1 h; kind `Five Hour`, newline, 33 chars | Error | eight lines | — | no event | 3.1 |
| 37 | Sidechain line last | Edge | `isSidechain` | — | ignored; the previous main line decides | 3.1 |
| 38 | Weekly, lift tomorrow | Edge | `seven_day` | — | one alert naming the time | 3.2 |
| 39 | Lift already passed at detection | Edge | `resets_at` 10 s ago | — | event open, no alert | 3.2 |
| 40 | Same key after close | Edge | fact again | closed | ignored | 3.3 |
| 41 | New `resets_at` | Edge | new key | closed | new event, new alert | 3.2, 3.3 |
| 42 | Gauges unavailable, event present | Nominal | no report, one fact | — | gauges `Unavailable`, event shown | 3.5 |
| 43 | Restart | Property | process rebuilt | event open | event read back, no second alert | 3.2 |
| 44 | Blocked count | Nominal | two open events on live sessions, one on a stopped session | — | `blocked = 2` | 3.4 |

### SPEC-US-4 : Always in view in the interface
**Ref:** US-4, RG-31.1, RG-31.4; wireframe `01a`; `greyed.ts` rule (a part is real only if the catalogue offers its actions).

**RG-ST43-4.1 : One read for the interface** `@Invariant` (refines RG-31.1, RG-31.4)
- **AC:** AC-4.1, AC-4.2, AC-4.4. **Expression:** `agents.limits.show` (open, read-only) returns `{provider, gauges: {five_hour, seven_day}, alerts, events, blocked, watched}`. `gauges` are RG-ST43-1.3 values with `read_at`, `resets_at` in ms; `alerts` RG-ST43-2.2; `events` the last 10 (newest first: session, kind, at, resets_at, status); `blocked` RG-ST43-3.4; `watched` the provider's watched rules (incl. "usage readings"). A part that cannot be read is `unavailable` with its reason, never absent and never 0.

**RG-ST43-4.2 : The block, pure view logic** `@Invariant` (refines RG-31.1, RG-31.6)
- **AC:** AC-4.1, AC-4.3. **Expression:** in `crates/web/ui/src/usage.ts` (pure, tested with `node --test` like `projects.ts`): `usageView(data, nowMs)` maps the action's output to per-window `{kind: value|old|reset|unavailable, text, pct?, level}`: `level = high` iff `pct ≥ 80`; age and reset are recomputed from `read_at` and `resets_at` and `nowMs` (the page may sit open past a reset); a value is never given a bar when `kind` is not `value` or `old`; text always carries the percentage or the reason in words (colour is never the only signal); reset time shown as local `HH:MM`, with the weekday when not today.

**RG-ST43-4.3 : Always on screen, real or greyed** `@Invariant`
- **AC:** AC-4.1, AC-4.2, AC-4.3. **Expression:** the block sits in the sidebar of every screen (`App.tsx`), above Settings; it reads `agents.limits.show` through the existing read hook (re-read when the store changes, as other reads). Each alert of `alerts` is shown as an `role="alert"` banner like the enrolment banner of the shell; the pilot can hide a banner in the page (kept in memory, back after a reload, the alert itself is unchanged and still listed). If the catalogue lacks `agents.limits.show` the block is greyed with an entry of `GREYED` naming `ST-43`. A failed read shows "cannot read the usage" (never 0 %).

**RG-ST43-4.4 : The overview number is real** `@Invariant`
- **AC:** AC-4.4. **Expression:** the overview's `Sessions running` card gains the sub-line "`n` blocked by the usage limit" from `blocked` when `n > 0`; the wireframe's "sessions running out of the limit" stub is no longer a stub. The grid keeps its four cards.

#### Case matrix: US-4

| # | Case | Type | Input | State | Expected | Rule |
|---|------|------|-------|-------|----------|------|
| 45 | 23.5 % in 3 h | Nominal | `Value` | now | text "23.5 % · resets 14:20", `level` normal, bar | 4.2 |
| 46 | 80 % exactly, 79.9 % | Edge | pct | — | `high` for 80, normal for 79.9 | 4.2 |
| 47 | Reading 20 min old | Edge | `old` | — | text names the age, `old` | 4.2 |
| 48 | Page open past the reset | Edge | `nowMs ≥ resets_at` | value on screen | becomes `reset` without a new read | 4.2 |
| 49 | Unavailable | Nominal | `Unavailable` | — | reason in words, no bar, no "0 %" | 4.2 |
| 50 | Reset tomorrow | Edge | other day | — | weekday shown | 4.2 |
| 51 | Alert | Nominal | one alert | — | `role="alert"` banner with percentage and time | 4.3 |
| 52 | Catalogue lacks the action | Edge | catalogue | — | block greyed, `ST-43` named | 4.3 |
| 53 | Read fails | Error | server down | — | "cannot read the usage" | 4.3 |
| 54 | Blocked = 2 | Nominal | `blocked` | — | overview sub-line "2 blocked by the usage limit"; 0 → none | 4.4 |

## Dependencies identified

| Dependency | Type | Description | Impact |
|---|---|---|---|
| The tool runs the declared status line command in a `--bg` session | External, **unknown** | the only source of the gauges | Non-blocking: gauges `Unavailable`, US-3 still works; settled by the live run |
| The account returns `rate_limits` (docs: Pro, Max, Ultra, or a gateway; this machine: `team`) | External, unverified | same | Non-blocking: `Unavailable` |
| Status line documentation (fields, cadence) | External, documented | field names and units | cited in `03_archi.md` |
| ST-38b merged (`tool_session`, transcript tail) | Internal | US-3 only | Blocking for US-3 (PR 3), not for US-1, 2, 4 |
| Session identity proof (ST-38a) | Internal | the report action | Blocking, present |
| Clock | Internal | resets, ages | Non-blocking |

## Conflicts and ambiguities

| # | Rules | Description | Resolution |
|---|---|---|---|
| [CONFLIT-1] | frame RG-31.2 (θ per limit) vs the request | only the 5-hour window alerts | decided by Quentin, 2026-12-07 (`arbitrations.md`) |
| [CONFLIT-2] | RG-ST43-1.2 (newest wins) vs a lagging session | an older report from an idle-then-active session may overwrite a fresher one by seconds | accepted: a report comes at each message of an active session; `ponytail:` newest wins, a max-per-window rule if sessions are seen to lag |

## Invariants candidates (synthesis C-TDD)

### @Invariant (stateless, blocking)
- `INV-ST43-1` : `parse_usage` gives a window only for `0 ≤ pct ≤ 100` and `now < resets_at ≤ now+8 d`, windows judged independently — RG-ST43-1.1
- `INV-ST43-2` : `gauge` carries a percentage only in `Value` — RG-ST43-1.3 (PROP-42)
- `INV-ST43-3` : `old ⇔ now - read_at > 15 min`; `Reset ⇔ resets_at ≤ now` — RG-ST43-1.3
- `INV-ST43-4` : the settings written for a session add `statusLine` and change no other key, and the command parses back to the exe and store — RG-ST43-1.5
- `INV-ST43-5` : `status-line` always exits 0 and prints exactly one empty line on stdout — RG-ST43-1.5
- `INV-ST43-6` : `parse_limit` is `Some` only with the five fields valid and a kind of `[a-z0-9_]{1,32}` — RG-ST43-3.1
- `INV-ST43-7` : `State` has no limit variant — RG-ST43-3.4
- `INV-ST43-8` : `usageView` gives no bar and no percentage for `unavailable` and `reset` — RG-ST43-4.2

### @Property (stateful, needs simulator)
- `PROP-ST43-1` : one alert per (5-hour window, `resets_at`), whatever the number and order of reports — simulator: store + clock — RG-ST43-2.1 (PROP-43)
- `PROP-ST43-2` : readings read back identical after a restart, and a window absent in a report keeps its stored value — simulator: store rebuilt — RG-ST43-1.2 (PROP-42)
- `PROP-ST43-3` : no report can write outside `agents/usage/*` and `agents/usage-alert/*` — simulator: store diff after random reports — RG-ST43-1.4
- `PROP-ST43-4` : one alert per limit event, however many polls; a `Unread` poll never closes an event — simulator: clock + scripted reads — RG-ST43-3.2, 3.3 (PROP-44)
- `PROP-ST43-5` : gauges and events are independent sources — simulator: store — RG-ST43-3.5
