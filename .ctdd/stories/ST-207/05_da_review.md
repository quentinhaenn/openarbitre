# Devil's advocate review — ST-207 plan v1, wave 1 (confined `Ai` adapter and data policy)

Read: `01_story.md`, `02_specs.md` (DRAFT v1), `03_archi.md`, `04_plan.md`, `state.json`, `zones.toml`, on worktree `story/st-207-interpretation` (HEAD is 41 commits behind `main`; merge-base `0f6bab7c`).
Commands run (no model call, nothing paid): `claude --version` -> `2.1.353 (Claude Code)`; `claude --help`; `strings -n 8` on `~/.local/share/claude/versions/2.1.353` (the installed binary) and a search for names. A name found in the binary shows that it **exists**. It does not show what the name **does**: every such item below still needs the AC-9 measure.

Severity: **blocker** = the plan cannot proceed as written; **major** = predictable defect or false stop, to be fixed in the specs or plan before the skeleton of the affected PR; **minor** = fix in passing or record.

---

## Confinement

### O-1 (major): `--json-schema` works through a tool call, so the `tool_activity` rule rejects valid answers and the "no tool" proof fails
- **Evidence.** The binary contains the tool text `Use this tool to return your final response in the requested structured format. You MUST call this tool exactly once at the end of your response to provide the structured output.` and the names `StructuredOutput`, `MAX_STRUCTURED_OUTPUT_RETRIES`, and the result subtype `error_max_structured_output_retries`. Structured output is therefore a synthetic tool that the model calls. The binary also retries on its own when that call is invalid.
- **Consequences.**
  - (a) RG-ST207-6 and `03_archi.md` step 5 reject on `num_turns > 1`. A tool call followed by its result very likely makes `num_turns >= 2` on **every** valid answer. AC-9 would then stop the story on a rule we can already predict is wrong.
  - (b) RG-ST207-19 step 3 asserts that the `init` message "lists no built-in tool". `StructuredOutput` may be listed there, which causes a second predictable stop.
  - (c) The binary's own structured-output retries are extra **paid turns inside one attempt**. Neither T6 nor the cost table counts them.
- **Fix.**
  - Drop `num_turns` from `tool_activity`, or record its value and set the threshold only after the AC-9 measure.
  - Keep `permission_denials` non-empty as the trigger.
  - State the expected tool set as exactly `{StructuredOutput}`: AC-9 asserts that `init.tools` equals this set, not that it is empty.
  - Map subtype `error_max_structured_output_retries` to `output_invalid`, with no retry.
  - Pin `MAX_STRUCTURED_OUTPUT_RETRIES` to a small fixed value in the child env. Measure its effect in AC-9 and add it to the RG-4 exact set.

### O-2 (major): the pilot's claude.ai connectors are missing from the threat table
- **Evidence.** The binary contains `ENABLE_CLAUDEAI_MCP_SERVERS` and the messages `Automatic loading of claude.ai connectors is disabled in this Claude Code session (disableClaudeAiConnectors setting or ENABLE_CLAUDEAI_MCP_SERVERS env var)`. Under OAuth, these connectors come from the **account**, not from any local config file. This pilot's account has Gmail, Slack and Drive connected, as Claude Code sessions on this machine show.
- **Why it matters.** It is unverified whether `--strict-mcp-config` ("only use **built-in** MCP servers and those from --mcp-config") and `--safe-mode` exclude these connectors. If one loads and any permission layer lets it through, Gmail `send_message` is an exfiltration tool driven by the diff. T3 lists only local MCP, plugins, hooks and settings.
- **Fix.**
  - Add the claude.ai connectors to T3.
  - Add a fixed `ENABLE_CLAUDEAI_MCP_SERVERS` value to the child env (the value that disables them, measured) and to the RG-4 exact set.
  - Run AC-9 step 3 **with the pilot's real OAuth account**. It asserts that `init.mcp_servers` is empty, claude.ai entries included.

### O-3 (major): the recorded request is not everything that is sent, and safe mode is not shown to cover memory
- **Evidence.**
  - The `--safe-mode` help names "CLAUDE.md, skills, installed plugins, hooks, MCP servers, … and more". It does **not** name auto-memory. `--bare` does name it.
  - The binary contains `CLAUDE_CODE_DISABLE_AUTO_MEMORY`, `CLAUDE_CODE_DISABLE_CLAUDE_MDS`, `CLAUDE_CODE_DISABLE_ORG_MEMORY`, `CLAUDE_CODE_DISABLE_CURRENT_DATE` and the strings `Open auto-memory folder` and `Open team memory folder`.
  - `~/.claude/memory/` and `~/.claude/CLAUDE.md` exist on this machine.
- **Why it matters.** Context that the binary adds itself (date, memory, CLAUDE.md if safe mode misses it) travels to the API and is absent from the recorded request. Specs T4 and AC-5 ("what was sent") claim more than the design proves.
- **Fix.**
  - Belt and braces in the fixed env: `CLAUDE_CODE_DISABLE_CLAUDE_MDS=1` and `CLAUDE_CODE_DISABLE_AUTO_MEMORY=1` (names verified in the binary, effect measured).
  - AC-9 step 3 adds `--debug-file <attempt dir>/debug.log` (AC-9 only; it stays forbidden in production). The step asserts that no CLAUDE.md, memory, hook or plugin source is loaded, and the log is attached to the PR.
  - Reword RG-24 and AC-5: the record holds "the stdin bytes". The system prompt and schema are identified by `argv_sha256`. Any context the binary adds is listed from the AC-9 measure.

### O-4 (minor): the specs misquote `--safe-mode` and overstate what `--help` verifies
- **Evidence.**
  - The help reads: "Admin-managed (policy) settings and the hooks of managed plugins still apply. Auth, model selection, built-in tools **and plugins**, and permissions work normally." RG-1's flag table drops both clauses.
  - `dontAsk` appears in `--help` only as a choice name. Its behaviour is not described there, yet RG-1 tags it "verified in `--help`".
  - Managed settings are absent on this machine: `/Library/Application Support/ClaudeCode/` does not exist.
- **Fix.** Quote the help exactly in T3 and T4. Retag `dontAsk` as [unverified behaviour]. Add the absence of managed settings as a precondition that AC-9 checks and records.

## Data policy and recorded request

### O-5 (minor): free text can still exfiltrate through rendering (wave 2)
- **Evidence.** T8 says free text is "displayed only".
- **Why it matters.** A markdown renderer that loads `![x](https://host/?q=...)` from a `rationale` sends private repository content out when the pilot opens the report.
- **Fix.** Write a wave-2 rule now: consumers render model text as plain text, with no auto-linking and no remote fetch. A test asserts that a `![..](http..)` statement is rendered literally.

## Process, retry, cost

### O-6 (major): writing stdin can deadlock and bypass the timeout
- **Evidence.**
  - `03_archi.md` step 4 says "stdin = bytes then close", and T-6 says "write stdin then close" before the timeout loop. The mirrored pattern, `claude_code.rs::run` (l.235-270), uses `Stdio::null()` and has no writer.
  - Requests reach `MAX_REQUEST_BYTES` = 200 000, which is larger than a pipe buffer.
  - The `hang` fake never reads stdin.
- **Why it matters.** A synchronous `write_all` blocks forever, and the timeout loop never starts. The planned tests use small requests, so they pass. A child that exits without reading returns `BrokenPipe`, and that case is not mapped.
- **Fix.**
  - Write stdin from a thread, started before the timeout clock.
  - Add a T-6 red test: `hang` fake plus a 200 000-byte request returns `Timeout` within `timeout_ms + 2 s`.
  - Add a second test: a fake that exits 0 without reading maps to `Unreachable` (unclassified), with no panic.

### O-7 (major): the `claude --version` spawn breaks the fake tests and the cwd rule
- **Evidence.** RG-35 runs `--version` "once per process". The plan teaches only the `net_connect` fake to answer `--version`. Nothing specifies a cwd, a timeout or its place among the attempts.
- **Why it matters.**
  - The `hang` fake hangs on `--version` itself.
  - `dump` and `flaky` count it as an attempt, which breaks the planned "counter 2" and "counter 1" assertions.
  - The "spawn counter 0" assertions of `confinement_unsafe` and `request_too_large` fail if the version read comes first.
  - The version read runs in Anvil's cwd, which may be the checkout, so RG-5 is broken.
- **Fix.**
  - Read the version from the envelope or `init` if it is present, as measured in AC-9.
  - Otherwise run `--version` inside the attempt dir, after the attempt, with the same group kill and a 5 s cap.
  - Every fake mode answers `--version` first, without touching the counter.
  - Parse only the first token: the real output is `2.1.353 (Claude Code)`, while the record example shows `2.1.353`.

### O-8 (major): the binary retries offline on its own, so a real offline run ends `ai_timeout`, and Anvil's retry doubles cost and wall time
- **Evidence.**
  - The binary contains `CLAUDE_CODE_MAX_RETRIES`, `API_TIMEOUT_MS` and `CLAUDE_CODE_RETRY_WATCHDOG_MAX_WAIT_MS`, so it retries API errors internally.
  - It also contains the result subtypes `error_max_budget_usd` and `error_max_structured_output_retries`.
  - RG-28 classifies failures by **message substrings**. RG-15 retries on `Timeout` and on any unclassified exit.
- **Why it matters.**
  - A real network cut probably spends the whole 120 s on internal backoff, then ends `Timeout`, then gets retried: 240 s, then `ai_timeout`. AC-7 and RG-33 promise `ai_unreachable`, and only the fake proves it.
  - A timeout on a large request is likely deterministic. Retrying it bills the input tokens twice and records the cost `unknown`.
  - Under `serve`, a run holds 1 of the 4 workers (`serve/mod.rs:40`) for up to 4 minutes.
  - A 4xx error is unclassified, so it is retried and billed twice.
- **Fix.**
  - Classify on the envelope's `subtype` and `is_error` first; use substrings only as a fallback.
  - Pin `CLAUDE_CODE_MAX_RETRIES` low in the fixed env (effect measured).
  - Retry only on a connection failure **before any response**, not on `Timeout`, and not on an unclassified exit that has an envelope.
  - Make `timeout_ms` the **total** budget across attempts, matching what a caller of the frozen port expects.
  - Add an AC-9 step "1b", which is free because Cut mode lets nothing reach the API: run the real binary under `Observer` `Cut`, and record its exit, duration and output. This settles AC-7 for the real binary.

### O-9 (minor): orphan processes and pipes that never close
- **Evidence.** The mirrored `run` kills the group only on timeout (l.250-255). It joins the drain threads after the child exits, and those threads read to EOF. `process_group(0)` takes the child out of Anvil's terminal group.
- **Why it matters.**
  - A grandchild that keeps stdout open blocks the join forever after a **normal** exit.
  - If `anvil` is killed during a run, the detached `claude` keeps running and spending.
- **Fix.**
  - Always send SIGKILL to the group after the child exits, before joining the drains.
  - Put the kill and the dir removal in a `Drop` guard, which covers panics.
  - Add a test: a fake that exits 0 but leaves a `sleep` holding stdout returns within 2 s.

### O-10 (minor): the budget is "per run" in the story and "per attempt" in the specs
- **Evidence.**
  - Story Q2: "`--max-budget-usd 1.00` per run". RG-17 and P-3: 1.00 per attempt, 2.00 per run in the worst case.
  - `--max-budget-usd` is checked between turns, so one long turn can go past it.
  - Under OAuth, `total_cost_usd` is an estimate of subscription use, not a charge.
- **Fix.**
  - State the difference explicitly in P-3, or use 0.50 per attempt.
  - Cap output with `CLAUDE_CODE_MAX_OUTPUT_TOKENS` (the name is in the binary), set near `MAX_ANSWER_BYTES` / 4 tokens.
  - Write in the PR body that the cost is an estimate under OAuth.

### O-11 (major): AC-9 step 3 asserts something that is predictably false, and every run leaves residue
- **Evidence.**
  - Step 3 asserts that "a listing of `~/.claude` [is] unchanged".
  - Today `~/.claude` holds `telemetry/`, `debug/`, `statsig`-like caches, `session-env/` and `shell-snapshots/`, and `~/.claude.json` keeps per-cwd project entries.
- **Why it matters.**
  - A `-p` run very likely writes some of these, which makes a manufactured stop.
  - Each attempt uses a new random cwd, so every attempt may add one project entry to `~/.claude.json`. The file grows without bound.
- **Fix.**
  - Replace "unchanged" with two checks: no file under `~/.claude` or `~/.claude.json` contains a request canary, and the residue (new or changed paths) is listed in the PR.
  - Pin `CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1` (in the binary) in the fixed env. It also reduces the T10 host list.
  - Measure whether the per-cwd entry appears. If it does, record the growth as a known ceiling and note the upgrade path (one stable parent dir with a fresh child dir per attempt).

## Fake-binary tests and the live check

### O-12 (minor): commit a recorded envelope so the parser is not checked only against guessed shapes
- **Evidence.**
  - All T-7 fakes print envelopes written from the specs' guesses.
  - The names `structured_output`, `total_cost_usd`, `num_turns`, `permission_denials` and `is_error` do occur in the binary, which lowers the risk. Their nesting, types and the `subtype` values are not checked.
- **Fix.**
  - AC-9 step 2 saves the real stdout, with nothing but costs and ids in it, as `crates/cli/src/wiring/fixtures/interpret/envelope-2.1.353.json`.
  - A normal (not ignored) parser test runs on it, so future fakes cannot drift.
  - Record the actual model id from the envelope (`modelUsage` or equivalent) next to `model: "sonnet"`, because the alias moves.

### O-13 (minor): the probe's guard relies on an inherited variable
- **Evidence.** `crates/cli/tests/support/mod.rs:60-66` `cmd()` removes `XDG_DATA_HOME` and `ANVIL_STORE` only. A developer or agent shell with `ANVIL_CLAUDE` set therefore lets `anvil.test.ai-probe` spawn a real binary from tests. RG-37's protection is then an accident of the environment.
- **Fix.**
  - `cmd()`, or every `ai_adapter.rs` command, sets `ANVIL_CLAUDE` explicitly to the fake or removes it.
  - Add a test: with the inherited variable pointing to a fake that counts calls, the conformance and `ai_adapter` runs spawn 0 times unless a test sets it.

## Code facts checked against the repository

### O-14 (minor): the `ALLOWED` row is never exercised by conformance, and RG-37's conformance check is vacuous
- **Evidence.** `conformance.rs` `check_6_network_open` (l.242-262) iterates `toggleable(&c)`, which returns **module** actions only. `anvil.test.ai-probe` is a foundation action (`03_archi.md` conflict 1).
- **Why it matters.**
  - RG-30's "the conformance run reaches it like every network action" is false.
  - RG-37's "conformance makes 0 real calls" is true only because nothing calls the probe.
  - In wave 2, `diff.interpret` is `pilot_only`. Conformance runs as an agent (`ANVIL_SESSION=conformance`), so the action is refused before any network.
- **Fix.**
  - Say so in RG-30: the row is proven only by `ai_adapter.rs`.
  - Keep the row, which CONTRIBUTING "Network clients" requires, and drop the vacuous claim.

### O-15 (minor): the `call.rs` change does nothing in wave 1
- **Evidence.**
  - `AI_ACTIONS = ["diff.interpret"]` names an action that does not exist until T-13. The `Some(&ClaudeAi)` branch of `execute` (`call.rs` l.80-140; `ai: None` confirmed at l.128) cannot be reached in wave 1.
  - `03_archi.md` "Dead code" calls it a production caller.
  - `call.rs` is Full (ST-167 `zones.toml`) and authorization-adjacent.
- **Fix (ponytail).** Move `AI_ACTIONS`, `ai_for_in` and the `execute` change to T-13, together with the action that needs them. PR 1b loses a Full-zone, stop-1 edit and one red test. The probe already builds `ClaudeAi` itself.

### O-16 (minor): the frozen port gains a return-shape convention
- **Evidence.** `Ai::complete -> Ok(Value)` is now required to be `{answer, meta{attempts, cost, claude_version, failure}}` (RG-27/28), and `anvil-diff::outcome` depends on that shape. The Rust types are unchanged. The meaning of a frozen port (CONTRIBUTING "Frozen contract", `Ai`) is still extended.
- **Fix.** Add a section to `docs/contract/ST-207.md` that states the shape as the `Ai` return convention. Name it in the stop-1 list, so the pilot signs it knowingly.

### Facts confirmed, no objection
- `AiError` has four variants and is frozen (`core/ai.rs`).
- `Context.ai: Option<&dyn Ai>` (`core/module.rs:66`).
- `Network::Ai` -> `"ai"` (`catalog.rs:53,62`).
- `ALLOWED` has two calendar rows (`conformance.rs:23-26`).
- `lease::signal` is `pub(crate)` (`lease.rs:178`); `libc::kill(-pid, ..)` is at `serve/terminal.rs:~222`.
- `inherited_to_remove` and `BIN_VAR` are `pub`.
- `anvil-diff` has `sha2` and no `serde_json`; `anvil` (cli) has `serde_json`, `sha2`, `libc` and `getrandom`. No new dependency is needed.
- `crates/diff/src/lib.rs` is in `full-paths.toml`; `crates/cli/src/**` is Gen (ST-01), so the explicit Full for `interpret_ai.rs` is right.
- `anvil_test.rs` and `fake.rs` are Gen (ST-04).

### O-17 (minor): copies of the process helper, and a shared variable
- **Evidence.**
  - `process_group(0)` spawn and kill code already exists 3 times: `agents/adapters/claude_code.rs`, `agents/lease.rs` and `cli/wiring/agents_exec.rs`. `interpret_ai.rs` would be the 4th. AGENTS.md: "three copies call for a shared helper".
  - `ANVIL_CLAUDE` also points agent sessions to their binary, so a wrapper set for sessions silently becomes the interpretation binary.
- **Fix.**
  - Keep the local copy if the pilot accepts it, but open the follow-up PR that extracts a capped `run_group(cmd, stdin, caps, timeout)` right away (boy-scout rule).
  - Write in RG-27 that `ANVIL_CLAUDE` is shared, on purpose.

## Plan

### O-18 (minor): sizes, base and dependencies
- **T-8 is not M.** It changes the `execute` signature (or adds a test hook) for an injected list, adds the probe and a fake action, edits `Cargo.toml` (`make graph`) and adds four Observer tests. That is L, or M if O-15 is applied.
- **T-9 is not S.** It holds the three-step live test body (Observer, stream-json parsing, tree hash), written untested: M.
- **The story estimate is stale.** Wave 1 alone is now 1 500-1 900 lines against the story's 1 800-2 600 for **everything**. Re-estimate the whole story so the stop-5 forecast holds for wave 2.
- **The bases disagree.** The specs read `main` at `0f6bab7c`; `03_archi.md` says `556e0bf6`; the worktree is 41 commits behind `main`, with ST-199 canon-2, ST-201 and ST-202 merged since. Rebase before T-1.
- **One wave-1 input is unmerged.** The fragment id shape `path#n:side:line` comes from ST-206 (RG-ST206-26), which is not merged. If B.1 changes the shape, the V5 fixtures and the RG-24 examples change.
- **Mandatory stops: none missing.** No new dependency, no frozen type change, network row present. The fixed env entries proposed in O-1/O-2/O-3/O-8/O-11 are an RG-4 change. They belong to the Part A signature, not to a new stop.

---

## Verdict

**Go with amendments.** No blocker. The confinement layers overlap, and AC-9 is written as a stop that cannot be bypassed: a surprise halts the story rather than leaking.

Several objections would trigger that stop predictably and waste a signed round, or ship a defect the fakes cannot see. Apply these to `02_specs.md` Part A **before** it is signed and before T-5:
- O-1: tool set `{StructuredOutput}`; no `num_turns` rule.
- O-2 and O-3: fixed env switches for connectors, CLAUDE.md, memory and retries; AC-9 run with the real account and `--debug-file`.
- O-6 and O-7: stdin written from a thread; the version read handled.
- O-8: classification by subtype; no retry on timeout; Cut-mode live step.
- O-11: residue check replaces "unchanged".

The minor objections can be folded into the T-tasks. Part B (PR 1a) can proceed now.

---

## Disposition (plan v2, after this review)

Base aligned: `origin/main` `f80e63cf` merged into the branch (the specs cited `0f6bab7c`, the architecture `556e0bf6`; both now say `f80e63cf`). Facts re-checked on the installed `claude` 2.1.353 with `strings` and `claude --help`, no model call: `StructuredOutput` and its tool text, `MAX_STRUCTURED_OUTPUT_RETRIES`, `error_max_structured_output_retries`, `error_max_budget_usd`, `error_during_execution`, `error_max_turns`, `ENABLE_CLAUDEAI_MCP_SERVERS` (with the message naming it as the switch), `CLAUDE_CODE_DISABLE_CLAUDE_MDS`, `CLAUDE_CODE_DISABLE_AUTO_MEMORY`, `CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC`, `CLAUDE_CODE_MAX_RETRIES`, `CLAUDE_CODE_MAX_OUTPUT_TOKENS` all **exist**; `--safe-mode` help does not name auto-memory; `/Library/Application Support/ClaudeCode/` is absent. What each does stays [unverified] until the paid AC-9 check.

All 18 accepted; none rejected. Rule ids 1-45 keep their number; **RG-ST207-46** (`Ai` return convention, Part C) and **RG-ST207-47** (plain-text rendering, Part D) are appended: 47 rules (A 19, B 7, C 12, D 9).

| O | Verdict | Where applied |
|---|---|---|
| O-1 | accepted (verified in the binary) | specs RG-1 (flag table), RG-6 (tool set `{StructuredOutput}`, `num_turns` rule dropped, recorded only), V1, RG-28 (`error_max_structured_output_retries` -> `output_invalid`, no retry), RG-4 (`MAX_STRUCTURED_OUTPUT_RETRIES=1`); plan T-5, T-7, T-10 |
| O-2 | accepted | specs T3, RG-4 (`ENABLE_CLAUDEAI_MCP_SERVERS=false`), RG-19 step 4 (real OAuth account, `mcp_servers` empty); plan T-5, T-10; P-1, P-9 |
| O-3 | accepted | specs T4, RG-4 (`DISABLE_CLAUDE_MDS`, `DISABLE_AUTO_MEMORY`), RG-24 reworded (stdin bytes only), RG-19 step 4 (`--debug-file`, AC-9 only), contract plan; story amendments (AC-5) |
| O-4 | accepted | specs RG-1 table (exact `--safe-mode` quote, `dontAsk` retagged [unverified behaviour]), RG-19 precondition (no managed settings) |
| O-5 | accepted | new RG-ST207-47 (wave 2, T-11, literal-render test) |
| O-6 | accepted | specs RG-14 (stdin thread before the clock, `BrokenPipe` handled); plan T-6 (two red tests added) |
| O-7 | accepted | specs RG-35 (after the last attempt, 5 s, own empty dir, outside counters, first token); fakes answer `--version` first; plan T-7, cross-PR rules |
| O-8 | accepted | specs RG-15 (no retry on `Timeout`, connection failure with no envelope only, total budget), RG-28 (envelope first), RG-4 (`CLAUDE_CODE_MAX_RETRIES=1`), RG-19 step 2 (free real-binary `Cut` run), RG-33; plan T-7, T-10; **P-11 (amends AC-6)** |
| O-9 | accepted | specs RG-14 (SIGKILL group after every exit, `Drop` guard, `leave_sleep` test); plan T-6; local copy kept, follow-up PR (O-17) |
| O-10 | accepted, budget kept at 1.00 per run | specs RG-17 (per run vs per attempt stated, estimate under OAuth, `CLAUDE_CODE_MAX_OUTPUT_TOKENS`), T6, Q2 row; P-3 |
| O-11 | accepted | specs RG-19 step 4 (canary scan and residue list replace "unchanged"), RG-5 (per-cwd ceiling), RG-4 (`DISABLE_NONESSENTIAL_TRAFFIC=1`); plan T-10 |
| O-12 | accepted | specs RG-19 step 3 (saved `envelope-2.1.353.json`, normal parser test, model id), RG-25 (`model_id`); plan T-4, T-10; `zones.toml` (Gen fixture path) |
| O-13 | accepted | specs RG-30, RG-37 (explicit `ANVIL_CLAUDE` in every `ai_adapter.rs` command, inherited-variable test); plan T-8 |
| O-14 | accepted | specs RG-30 (conformance does not reach the probe; row proven by `ai_adapter.rs`; row kept for CONTRIBUTING); plan T-8 (vacuous claim dropped) |
| O-15 | accepted: the reasoning holds (`diff.interpret` does not exist until T-13, `ai: None` is still correct in wave 1) | specs RG-29, RG-31 (probe refuses on a sandbox store itself, so `call.rs` stays untouched), RG-43; archi (impacted files, tree, dead code, zones); plan T-8 (no `call.rs`), T-13 (receives it), PR 1b header. **Leaves PR 1b's Full-zone stop 1**: the `call.rs` edit (`ai_for_in`, `AI_ACTIONS`, per-action `ai` field, sandbox-list entry), the `fake.rs` fake module action, and one red test (the `ai_for_in` over every descriptor) |
| O-16 | accepted | new RG-ST207-46, contract plan section 1, plan stop list (named in stop 1), P-4 |
| O-17 | accepted | specs RG-14 (`ponytail:`), RG-27 (`ANVIL_CLAUDE` shared on purpose), contract plan; plan T-9 (follow-up PR opened as a draft), stop 3; **P-12** |
| O-18 | accepted | plan: T-8 stays M (L if `call.rs` had stayed), T-9 S -> M, T-7 L -> XL, PR 1b 900-1 200 lines, whole story about 3 500-4 800 (story updated); base aligned; ST-206 fragment-id dependency noted in the plan header; no mandatory stop was missing |

Rules added or changed: added 46, 47; changed 1, 4, 5, 6, 12 (V1), 14, 15, 17, 19, 24, 25, 27, 28, 29 (moved to wave 2), 30, 31, 33, 34, 35, 37, 43. Plan tasks changed: T-4, T-5, T-6, T-7, T-8, T-9, T-10, T-11, T-13 and both PR 1b stop lists. New pilot points: **P-11** (retry policy amends AC-6) and **P-12** (local process-helper copy plus follow-up PR); P-1, P-3, P-4, P-9 reworded.


# Wave 2 review (2026-12-22, Opus, on the first draft of `02b_wave2.md`)

15 objections (7 blocking, 7 major, 1 minor), all accepted. Found sound: A7, A8, B8, B12, C5, D2, and the #478, DA-AB01 and 1000 to 5000 to 50000 cases under C1.

| Id | Objection | Folded into |
|---|---|---|
| DA-1 | cut negation or wrong slot published as declared | B3, A5 |
| DA-2 | kept text no longer supported | C2, C3 |
| DA-3 | decision lost on a failed run or a two-step withdrawal | B11, C4, C6 |
| DA-4 | ignored observation read as addressed | B7 |
| DA-5 | new decision takes a withdrawn id | B2 |
| DA-6 | unexplained line shown as support | B5 |
| DA-7 | cycle document sent without permission | B1 |
| DA-8 | verbatim performance claim | B9 |
| DA-9 | model claims not checked | B10 |
| DA-10 | run missing from the key | D3 |
| DA-11 | revision inputs | D1, B2 |
| DA-12 | role word list, `Need` | A2 |
| DA-13 | unrelated additions matched | C1, C3, W-6 |
| DA-14 | display contradicts the principle | W2-E, in PR 2b |
| DA-15 | id mapping; two cuts | B1, B6, A4 |

## PR 2b, rules S1 to P4 (2026-12-22, Opus)

On `02c_wave2b.md` v1, before any code. Verdict: do not start coding. 4 blocking, 7 major, 6 minor, all accepted; v2 was not reviewed again. The reviewer read code and specs and ran nothing.

| Id | Objection | Folded into |
|---|---|---|
| B1 | ancestry cannot say which head is current (reset, moved base, any caller) | S1, S2 |
| B2 | one key for two contents; an interpreted report lost | S3, S5 |
| B3 | purge and retention did not erase | P2, L-3 |
| B4 | ways to pay twice | I1, I4 |
| M1 | a crash left a paid call without a trace | I6, S4, known limit |
| M2 | "nothing left to explain" undefined | I5 |
| M3 | the predecessor's comparison may be missing | S3 |
| M4 | case of the repository name | S1 |
| M5 | attempts lost on an error | I8 |
| M6 | a failure without a call replaced a good report | I7 |
| M7 | "cycle documents off" is not fully off | P1, L-2 |
| Minor | unreadable report, words of I1 and I2, lock directory, `interpret_not_found`, server workers | S8, I1, I2, S6, P2, I3 |
| L-1 | cost understated; other departures unnamed | L-1 to L-5 |

## PR 2c, scoring definitions (2026-12-22)

Independent Opus reviewer on `02d_scoring.md` v1, by reading only, corpus not opened: **freeze after changes**, 5 blocking, 7 major, 1 minor. All accepted; v2 was not read again by the reviewer.

| Id | Finding | Outcome in v2 |
|---|---|---|
| DA-1 | a merged case cannot be interpreted: the snapshot lists open pull requests only | "How a case is run". The product's own actions in a separate store, instead of the proposed second path through the library |
| DA-2 | a zero count passed when nothing was measured | every metric has a total; M1 |
| DA-3 | one vague decision matched everything | definition of a match |
| DA-4 | nothing said which report and group decide, nor how failed runs count | M3, M4, M6 |
| DA-5 | held-out results could reach agents, by the store or by subtraction | M11, Q-5 |
| DA-6 | "shown as established" was nearly true by construction | metric reworded, unmatched `high` decisions included |
| DA-7 | the accounting check could not fail; deleted lines and quotes checked wrongly | both script metrics reworded |
| DA-8 | mechanical blocks: false failures, and unseen ones | all listed, the pilot decides |
| DA-9 | reading order biased the judgement and doubled the work | M5, M8 |
| DA-10 | fixing the tool could use up cases or leak a sheet | M9, M10, M11 |
| DA-11 | `sufficient_excerpts` had two readings | counted per published decision |
| DA-12 | signing before the label format is known | Q-1, Q-2 |
| DA-13 | correct silence was invisible | M7 |
