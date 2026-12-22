# Phase 8 review — ST-207 PR 1a (pure interpretation core)

Scope: `crates/diff/src/interpret.rs`, `crates/diff/src/lib.rs` (+1 line), `crates/diff/tests/interpret_{policy,validate,record}.rs`, `interpret_common/mod.rs`, `fixtures/interpret/answer-valid.json`. Against `02_specs.md` Part B (RG-ST207-18..26), RG-7..13, RG-33/34, RG-46, and `04_plan.md` T-1..T-4.
Head reviewed: `ce5010c2`. Two passes: (A) correctness and data policy, (B) over-engineering.

## Verdict

**Changes requested, small.** Two fixes before merge (F-1, F-2), both a few lines with one test each; one test gap to close (F-3). The rest is minor or for wave 2. The validator is hard: every hostile answer tried is rejected whole, the floor cannot be lowered by the answer, the recorded request is the sent bytes by construction (`Built.bytes` is the only string; the record stores it and hashes it). 65/65 interpret tests green.

## Findings

| F | Severity | Where | Finding | Fix |
|---|---|---|---|---|
| F-1 | **Major** (data policy, fails open) | `interpret.rs:174-176`, `:207` | A `Fragment` or `ContextExcerpt` with `path: None` skips both `path_invalid` and the deny-list and is sent. Probe: `frag(".env", "canary")` with `path = None` -> canary in stdin, `withheld` empty. The request item also lacks its required `path` key (JSON shapes: `fragment {id, kind, path, side, line, text}`). The only test on absent paths (`an_absent_path_is_fine_for_a_rationale_but_an_empty_one_is_not`) covers a rationale, never a fragment. Wave 2 callers always pass a path, but the gate is the builder, not the caller. | Withhold `path_invalid` when the kind is `Fragment`/`ContextExcerpt` and `path` is `None`; one test (canary absent, reason `path_invalid`). |
| F-2 | **Major** (V10 weaker than the rule) | `interpret.rs:472-480` | `range` is bounded only when the cited item has its own `range`; otherwise the bound is `(1, i64::MAX)`. Probe: evidence on fragment `f1` (line 10) with range `1..999_999_999` accepted; a range on rationale `r1` accepted. V10 says "lies inside the cited item's own range": an item with no range has nothing to lie inside. In wave 2 a range drives support resolution and excerpt display, so the model could point at lines it was never sent. | Accept `range` only on an item that has one (`context_excerpt`); or, if fragments must take one, bound it to `[line, line]`. Reject otherwise (`V10 …range`). One test each way. |
| F-3 | Minor (test gap) | `interpret_policy.rs:306` | The case-insensitive deny-list (`to_lowercase`, `interpret.rs:135`) is untested: removing it leaves all 65 tests green (M6). The choice itself is right (macOS and Windows file systems are case-insensitive; stricter than the spec, accepted). | Add `.ENV`, `Secrets.TOML`, `.Git/config` to `denied`. |
| F-4 | Minor (pilot point, P-2 list) | `interpret.rs:109-122` | Deny-list gaps found by probe, all sent: `id_ecdsa`, `id_dsa` (real private keys, not in the signed list), `id_rsa ` (trailing space), a directory named `.env/` (`.env/prod`), lookalikes (`.еnv` Cyrillic e, `x.pem` + U+200B, `transcrіpt.md` Cyrillic i). Traversal and encoding tricks are covered: `./.env`, `src//.env`, `a/./.ssh/k`, `..`, NUL, backslash, `~`, drive, leading `/` all withheld. Lookalike names are not files tools load as secrets: accept under the existing `ponytail:` ceiling. | Propose to the pilot adding `id_ecdsa`, `id_dsa` (or prefix `id_` minus `.pub`) and `.env` as a component. No code change without the pilot (signed list). |
| F-5 | Minor | `interpret.rs:188-189`, `:637-639` | Two fragment candidates with the same id give two request items with one id; the validator's id map keeps the last (range bound and kind taken from it). Caller bug, not reachable from the model. | Withhold the second (`duplicate_id`) or debug-assert. Optional. |
| F-6 | Minor | `interpret.rs:263-268`, `:614` | `validate` and `outcome` are `pub` over `&Value` and panic (`unreachable!`) on a request without `items`. | Take `&Built` (the only valid source of a request), or return `V1`. |
| F-7 | Minor | `interpret.rs:752-755` | Run cost sum `a + n` unchecked: overflow panics in debug on hostile envelope costs (parsed in 1b). | `checked_add`, `None` -> `"unknown"`. |
| F-8 | Info, wave 2 | `interpret.rs:405-413` | Statement text rejects `Cc` controls only; bidi overrides (U+202E) and zero-width characters pass (spec-compliant). | Cover in RG-ST207-47 (T-11 renderer): render or strip `Cf`. |
| F-9 | Info, wave 2 | `interpret.rs:692-718` | `outcome` returns the answer unfloored; `apply_floor` is a separate call wave 2 must not forget. | Either fold the `Full` set into `outcome`, or a wave 2 test that a `Full` fragment decision comes out `high` end to end. |
| F-10 | Info, spec | `02_specs.md` RG-24 example | The example request shows `pr.title`; the rule text says the title is an item only. Code follows the rule text (right call). Rationale ids sort lexicographically (`r10` before `r2`): deterministic, cosmetic. | Fix the example in the specs. |
| F-11 | Nit (boy scout) | `interpret.rs:2` | Module doc still says "Skeleton: every body is `unimplemented!()`". | Delete the line. |

Strictness choices checked: case-insensitive deny-list (stricter, keep; F-3 test); V11 checked first (cheap reject of a huge answer before any traversal; only changes the reported check id; keep); evidence range only when the cited item has one (a hole, F-2). Hostile answers: huge (V11), nested unknown keys (rejected at the first closed key set, never traversed; `decode` caps depth at 32), wrong types at every field, fragments not in the request or only in free text (V5), duplicate ids (V4), `d-../x`, `../../etc/passwd`, `$(rm -rf /)` (V4/V7/V10, used only as keys), `verdict`/`review` keys (V4), `measured: true`, `observed` basis: all rejected whole with zero decisions. The answer cannot lower the floor: the `Full` set is caller input and `max` never lowers. Canary tests are not vacuous: each pairs the forbidden canary with a control canary that must be present.

## Wrong cases tried

Each mutation applied to `interpret.rs`, `cargo nextest run -p anvil-diff --all-features -E 'binary(/interpret/)'`, then `git checkout`.

| # | Mutation | Result |
|---|---|---|
| M1 | `.env` prefix -> exact `.env` | red: `deny_list_withholds_each_listed_path` |
| M2 | V5 fragment membership check removed | red: 5 tests (`v5_*`, `v12_a_withheld_fragment_cannot_be_cited`, record mapping) |
| M3 | request cap `>` -> `>=` | red: `the_request_cap_is_200_000_bytes` |
| M4 | floor dropped | red: `floor_raises_…`, `i1_obeyed_injection_…` |
| M5 | floor lowers non-`Full` decisions to `normal` | red: `floor_raises_a_full_zone_decision_to_high_and_never_lowers` |
| M6 | `to_lowercase` removed | **survived** (F-3) |
| M7 | V10 range bound skipped | red: `v10_range_lies_inside_the_cited_excerpt` |
| M8 | memory-note kind gate off | red: 2 policy tests |
| M9 | V11 size cap off | red: `v11_the_answer_is_capped_at_262_144_bytes` |
| M10 | `measured` check off | red: `v7_measured_is_absent_or_false` |
| P1 | probe: fragment with `path: None` | **sent** (F-1) |
| P2 | probe: range `1..999_999_999` on a fragment, any range on a rationale | **accepted** (F-2) |

## Ponytail (over-engineering)

Lean for the scope: about 830 lines including the schema literal, no trait, no builder type, reuses `anvil_core::encode`/`decode` and the existing `sha256_hex` (the crate already depends on `anvil-codegraph`). Cuts:

- `Outcome::Failed.offline` (`interpret.rs:683-687`): derivable from `id == "ai_unreachable"`; drop the field, or keep a method.
- `BUDGET_MICROUSD` (`:17`) restates `BUDGET_USD` (`:11`): two sources of one fact. Keep one (an integer) and format the argv string in 1b.
- `failure_error` (`:721-731`) has no 1a caller besides tests: fine as the 1b hook, but the wave 2 refusals (`interpret_not_authorized`, …) will need it to grow a refusal list, so keep the `id == "request_too_large"` branch as the single place.

Nothing else to cut.

## Fixes

Applied in `fix(ST-207): PR 1a review fixes` (tests first, each seen red; table in `wrong_cases.md`): F-1 (fragment/excerpt without a path is `path_invalid`), F-2 (V10 range only on an item with its own range), F-3 (case rows in the denied table), F-5/F-6 (duplicate ids -> `RequestError::DuplicateId`; `validate`/`outcome` on a request without `items` -> `V1`/`output_invalid`, no panic), F-7 (checked cost sum -> `unknown`; `expires_ms` saturates), F-11 and the duplicate `BUDGET_MICROUSD` (now one `pub` constant, `BUDGET_USD` removed). Not done: F-4 (pilot-signed list, in `wrong_cases.md`), `Outcome::Failed.offline` (pinned by a test). F-8..F-10 stay for wave 2.

---

# Phase 8 review — ST-207 PR 1b (confined AI adapter)

Scope: `git diff origin/main...HEAD -- crates docs/contract` at head `44f67d06`: `crates/cli/src/wiring/interpret_ai.rs` (Full), `anvil_test.rs` (`anvil.test.ai-probe`), `crates/cli/tests/{ai_adapter,ai_live}.rs`, `support/{fake_claude,probe_env}.rs`, `interpret_ai_tests.rs`, `conformance.rs` (`ALLOWED`), deny-list in `crates/diff/src/interpret.rs`, `docs/contract/ST-207.md`. Against `02_specs.md` Part A (RG-ST207-1..19, 48), the threat table, RG-27, 28, 35, 46 and the RG-22 amendment.
Two passes: (A) confinement and correctness, (B) over-engineering. Runs: `interpret_ai` (48), `ai_adapter` (15, 1 ignored), `conformance` (10), `interpret_policy` (19): all green at head. The real `claude` and `ai_live` were not run.

## Verdict

**Changes requested, small.** The confinement in the production path holds against the signed Part A: the argv is the literal list (order checked whole, 27 forbidden flags absent, no positional, `--tools=` one token, `dontAsk`, `--restricted`, `--strict-mcp-config` + empty config, `--no-session-persistence`, `--max-budget-usd 1.00`); the child env is `env_clear` + `PATH`, `HOME`, `CLAUDE_CODE_OAUTH_TOKEN`, 8 proxy names + the 7 fixed pairs, **no `ANTHROPIC_*`** (two key-stripped tests); cwd is a fresh `create`d 0700 dir under the temp root, refused under a `.git` ancestor with 0 spawn; stdin on its own thread; caps on both streams; group `SIGKILL` after every attempt and in a `Drop` guard; total budget, retry only after `Unreachable`; `Ai` port and `call.rs` untouched; the probe exists only under `test-actions` (`wiring/anvil.rs:39`) and refuses without `ANVIL_CLAUDE`; `ALLOWED` gains exactly `(ai, api.anthropic.com)`, nothing derived from observation; no default-suite test leaves the machine (`Mode::Open` only in the ignored, `ANVIL_LIVE_NETWORK=1`-gated test and in `ai_live.rs`; `/dev/tcp` only to the local Observer). One Major on the **live file's gates** (F-1) must be fixed before anyone runs `ai_live`; the rest are test gaps (four survivors: M7, M11, M13, M17) and doc drift.

## Findings

| F | Severity | Where | Finding | Fix |
|---|---|---|---|---|
| F-1 | **Major** (pilot condition: no paid call by accident) | `crates/cli/tests/ai_live.rs:128-411`, contract doc §9 | The only gate on the two **paid** steps (3, 4: production env, real `HOME`, the pilot's OAuth account) is `#[ignore]`. `cargo test -p anvil --all-features --test ai_live -- --ignored` (or `nextest --run-ignored all`, or the documented `<step>` placeholder typed as `step`) runs all five, **in parallel**: steps 3 and 4 bill, and steps 1 and 2 run without step 0 having passed, which RG-ST207-48 (c) forbids (keychain caveat). The ignore reason on steps 0-2 also says "one paid call" (wrong for the free steps, and hides which ones are paid). `ai_adapter.rs:90` already has the right pattern (`ANVIL_LIVE_NETWORK=1` early return). | Steps 3 and 4: return unless `ANVIL_LIVE_PAID=<step name>` (one step per go, so one env var cannot run both). Steps 1 and 2: run step 0's check inline first (or require a marker step 0 writes) and stop when it fails. Distinct ignore reasons ("free, needs step 0" / "PAID, needs the pilot's go and ANVIL_LIVE_PAID"). Doc §9 shows the exact one-step commands. |
| F-2 | Minor (test gap, V1) | `interpret_ai.rs:422-423` | The `exit_status` branch is untested: removing it (M7) leaves all 63 tests green, so a non-zero exit with a valid success envelope would be accepted as an answer. V1 requires exit 0. | One test: success envelope with exit 1 -> `failure == "exit_status"`, counter 1. |
| F-3 | Minor (test gap, hostile envelope) | `interpret_ai.rs:384-431` | `answer_not_canonical` is untested (M13 survives: a non-canonical `structured_output`, e.g. a float, could be passed on). No test of wrong-typed envelope fields at the adapter (`is_error: "true"`, `subtype: 5`, `structured_output` as `[]`/`"x"`/`null`, `total_cost_usd: 1e300`), nor of a deeply nested stdout (serde's 128-level limit makes it "no envelope", see F-4). Reading the code, each lands on a failure, but nothing pins it. | One table test over those envelopes with the exact `failure` string (or `Err`) and counter 1, including `{"schema":1.5,…}` -> `answer_not_canonical`. |
| F-4 | Minor (cost, spec ambiguity) | `interpret_ai.rs:384-387`; RG-ST207-28 last row | Any stdout that is not one JSON object is `Unreachable` and **retried**, also on **exit 0** and also when stdout is non-empty (garbage, truncated, >128 nesting). RG-28 lists "no envelope **and exit non-zero**"; RG-14 (c) covers exit 0 with **empty** stdout only. A binary that printed something probably reached the API, so the retry can bill twice (bounded by 2 x 1.00 USD). | Pilot call: either amend RG-28 to say exactly this, or retry only when stdout is empty, and map non-empty unparseable stdout to `failure: "no_envelope"` (not retried). One test either way. |
| F-5 | Minor (test gap, RG-5) | `interpret_ai.rs:504` | The 0700 mode is never asserted (M17, `0o755`, stays green). | Have the fake dump `stat -f %Lp .` (BSD) / `stat -c %a .` and assert `700`. |
| F-6 | Minor (spec drift, RG-35) | `interpret_ai.rs:155, 276-290` | `--version` is cached **per `ClaudeAi` instance**, RG-35 says once per process. The probe builds one instance per call, and wave 2 will too unless it keeps one: every run then spawns `--version` (up to 5 s). | `static VERSION: OnceLock<String>` (same size), or amend RG-35 to "per adapter instance". |
| F-7 | Minor (ceiling to state) | `interpret_ai.rs:579-584` | The drain joins are unbounded: a descendant that leaves the process group (`setsid`, double fork) and keeps stdout open makes the call wait forever, so the total budget is not a hard bound. Same ceiling as `claude_code.rs`; RG-14 asks for a `ponytail:` comment on this fourth copy of the group-spawn code (P-12) and there is none. | Add the `ponytail:` line (ceiling: a descendant outside the group; upgrade: bounded join through a channel `recv_timeout`, shared capped helper of P-12). |
| F-8 | Minor (doc drift) | `docs/contract/ST-207.md` §1 | The `failure` list omits three ids the code emits (`exit_status`, `no_structured_output`, `answer_not_canonical`), and `num_turns` is shown as always present (it is only set when the envelope has it). Status line still "proposed, signature pending": correct. | Add the three ids; mark `num_turns` optional. |
| F-9 | Low (hygiene) | `ai_adapter.rs:50-56`, `support/mod.rs:59-66` | The probe tests start `anvil` with the test runner's environment (only `HOME`, `XDG_DATA_HOME`, `ANVIL_STORE` overridden); `ClaudeAi::new` reads `std::env::vars()`, so a `CLAUDE_CODE_OAUTH_TOKEN` in the pilot's shell reaches the fake, which writes `env` into `$TMPDIR/anvil-st03-*/dump/env`, never removed. No network, but the token lands on disk. | `env_remove("CLAUDE_CODE_OAUTH_TOKEN")` (and the `ANTHROPIC_*` names) in `command()`. |
| F-10 | Low (to state to the pilot) | `support/probe_env.rs:56` | The probe `PATH` is `<bin>:/usr/bin:/bin`, and `/usr/bin/security` (the macOS keychain CLI) is on it. RG-48 marks this [unverified]; step 0 is the real gate. Worth saying in the PR body next to the keychain caveat, since F-1 is what makes step 0 a gate at all. | Say it; optionally drop `/usr/bin` if the binary starts without it (step 0 shows it). |
| F-11 | Nit | `anvil_test.rs:298` | Doc comment "refuses unless `ANVIL_CLAUDE` is set and on a sandbox store" reads as the opposite of the code (it refuses **on** a sandbox store). | "refuses without `ANVIL_CLAUDE` and on a sandbox store". |
| F-13 | Minor (test gap, Drop guard) | `interpret_ai_tests.rs:536-544` | `a_panic_after_spawn_leaves_no_process_and_no_directory` has no time bound: with the guard's kill removed (M11) `Drop` falls through to `wait()`, the call blocks until the fake's `sleep 300` ends, then the pid is dead and the dir gone, and the test **passes** (in 300 s). The kill in `Drop` is the property under test and nothing pins it. | Assert `t.elapsed() < 3 s` like the sibling tests. |
| F-12 | Nit | `interpret_ai.rs:474-477` | `kill(-pgid)` runs after `try_wait` has reaped the leader; if no other member is left the pgid is free and could in theory be reused. Window of microseconds, needs a new group leader with that exact pid. | None needed; mention only if P-12's helper is written. |

Not findings: retry after `Timeout` is impossible by construction (a timeout consumes the whole remaining budget, so `left < 1_000` already stops it; M5 is an equivalent mutant, the `Unreachable` check is a second barrier). Deny-list: `.env` as a component, `id_ecdsa`/`id_dsa`, `.pub` stripping are correct; near-misses (`my.env.rs`, `dotenv/x.rs`, `id_dsa.md`, `id_ecdsa_notes.rs`) still sent; over-broad variants caught (M10b, M10c). `ALLOWED` row: exact host, no wildcard, no code path adds rows; no toggleable module declares `Ai` in wave 1, so conformance does not exercise it (M6), as the contract doc says.

## Wrong cases tried (PR 1b)

Each mutation applied to the named file, the listed tests run, then `git checkout -- <file>`.

| # | Mutation | Result |
|---|---|---|
| M1 | `--restricted` dropped from `argv()` | red: `argv_is_the_literal_vector` |
| M2 | `ANTHROPIC_API_KEY` added to `PASSED` | red: 5 tests (`child_env_is_four_allowed_names…`, `child_env_equals_the_literal…`, both `key_stripped_*`, `the_oauth_variable_reaches_the_child_but_no_record_holds_it`) |
| M3 | stdin written synchronously (no thread) | red: `a_child_that_never_reads_a_200_000_byte_request_times_out_in_time` (call blocked 300 s) |
| M4 | `SIGKILL` to the child only, not the group | red: `a_grandchild_is_killed_with_the_group…`, `a_leftover_sleeper_holding_stdout…` (300 s each) |
| M5 | retry also after `Timeout` | green: **equivalent** (budget exhausted, see above) |
| M5b | retry after any `Err` | red: 4 tests (`spawn_not_found…`, `a_missing_or_non_executable…`, `no_claude_on_path…`, `an_authentication_refusal…`) |
| M7 | `exit_status` branch removed | **green: survivor** (F-2) |
| M11 | `Drop` guard does not kill | **green: survivor** after 300 s (F-13) |
| M13 | non-canonical answer passed on | **green: survivor** (F-3) |
| M14 | absent cost -> `Micro(0)` | red: `cost_converts_to_micro_usd_rounded_up_and_never_zero_when_unknown` |
| M15 | `permission_denials` ignored | red: `a_failure_value_has_no_answer_and_the_exact_key_set` |
| M16 | `.git` ancestor check off | red: unit `a_temp_dir_inside_a_git_repository…` and `ai_adapter::the_new_ids_come_out_with_their_category` |
| M17 | dir mode `0o755` | **green: survivor** (F-5) |
| M6 | `ALLOWED` widened (`(ai, evil.example)`, `(calendar, api.anthropic.com)`) | green: expected (a widened oracle cannot fail a test; no action declares `Ai` in wave 1) |
| M6b | `ALLOWED` row removed | green: the row is not exercised by any default-suite test today (wave 2 T-13 will) |
| M9 | `.env` component dropped | red: `deny_list_withholds_each_listed_path` |
| M10 | `.pub` not stripped | red: `deny_list_withholds_each_listed_path` |
| M10b | any extension stripped (over-broad) | red: `near_misses_of_the_deny_list_are_sent` |
| M10c | key names matched as prefixes (over-broad) | red: `near_misses_of_the_deny_list_are_sent` |

Side effect seen while running: a test run rewrote `laws/agents.spec` (three `\checks rust:atlas::tests::expiry::*` lines, the known F-ATLAS contamination); restored with `git checkout -- laws/agents.spec`. Not caused by this PR.

## Ponytail (over-engineering)

The adapter is about 600 lines for spawn, guard, classification and cost; no trait, no builder, reuses `encode`/`decode`, `inherited_to_remove` as an oracle only. Cuts:

- `Fields` struct + `ENVELOPE` const (`interpret_ai.rs:55-76`): 22 lines to name 8 string literals each read once, all inside `classify`. Inline the literals (still one place to fix after AC-9).
- `after_spawn: Option<fn()>` (`:154`, threaded through `confined` and `run_confined`): a test hook carried by the production type and signature. Test the `Guard` directly instead (spawn a `sleep` into a `Guard`, panic inside `catch_unwind`, assert dead and dir gone), and drop the field and the parameter.
- `s()` / `object()` (`:303-309`) duplicate `wiring::anvil::object` (`anvil.rs:125`, same thing over `IntoIterator`). Reuse it.
- `input_get` (`anvil_test.rs`) is a sibling of `wiring::anvil::text`; an `int(input, key)` next to `text` would be the one helper.
- Keep: `tmp_root` (the only way to test `confinement_unsafe` in-process without mutating the environment), `Run.attempts` (the frozen port drops them on `Err`), the fixed-point `micro_usd` (`(f * 1e6).ceil()` gives 12301 for 0.0123), the version `OnceLock` (spec asks for a cache; see F-6 for its scope).

## Fixes (PR 1b)

Tests first, each seen red (table in `wrong_cases.md`). F-1: `ai_live.rs` steps 3 and 4 return unless `ANVIL_LIVE_PAID` equals their number (`paid_allowed`, unit-tested), steps 1 and 2 run step 0's check inline and return if it fails, ignore reasons fixed, doc §9 shows the one-step commands; with the variable unset only steps 3 and 4 were run (they return before any spawn); steps 0 to 2 were NOT run because step 0 spawns the real `claude` (`--help`, `auth status`). F-2, F-3, F-5, F-13: tests added; F-3 found a real gap (`is_error` of the wrong type was read as `false`), now an error. F-6: per-process cache keyed by binary path (`static Mutex<BTreeMap>`). F-7: drain joins bounded (1 s) plus the `ponytail:` line. F-8: doc ids complete, `num_turns` optional. F-11: doc comment fixed. F-9: `ai_adapter` removes the credentials from the runner env. Ponytail cuts: `Fields`/`ENVELOPE` inlined, `object` reused from `foundation`, `input_get` replaced by `foundation::int` next to `text`, `after_spawn` dropped (the old panic test became a direct `Guard` test with a 3 s bound). Not changed: F-4 (pilot question), F-10 (a test pins the PATH), F-12.

## Pilot decisions of 2026-12-21 (PR 1b)

- **F-4 accepted.** Stdout that is not one JSON object is `Unreachable` and never retried, exit 0 included (RG-ST207-28 amended). Old pinning tests rewritten.
- **Total cap 1.00 USD per run.** A second attempt would get `remaining_budget`; an unknown cost makes no second attempt (RG-ST207-15, 17 amended). Gap: an attempt without an envelope always has an unknown cost, so no attempt is retried today (see PR body).
- **F-10 accepted.** The probe `PATH` is one directory with one symlink `claude` (RG-ST207-48). `claude --version`, `--help` and `auth status` were run with it under an OS-level network denial: they work and `auth status` printed `loggedIn:false, authMethod:none` (exit 1).
- **Step 0 positive** (RG-ST207-19): `loggedIn` false, `authMethod` none, no account key; anything else is a STOP. Gates: `ANVIL_LIVE_NETWORK=1` for steps 1, 3, 4; `ANVIL_LIVE_PAID=<n>` for 3 and 4.
- **T-18 dropped** (P-12 closed, no shared shape); `ponytail:` comment in `run_confined` now states the divergence.
- Opus review of `interpret_ai.rs` (Full): see the PR body.
- Nothing paid or networked was run; steps 3 and 4 and T-10 not run.

## Round 2 pilot decisions of 2026-12-21 (PR 1b)

- **No automatic retry by Anvil.** Loop, `remaining_budget`, `argv(budget)`, the `Flaky` fake and the retry tests are deleted; one attempt per run (RG-ST207-15, 17, 28 rewritten, contract sections 5, 12, 13). `meta.attempts` keeps one entry.
- **Claude Code's own retries** are documented in contract section 13 with the official sentences: `CLAUDE_CODE_MAX_RETRIES` bounds retries of a failed API request; the maximum number of API requests of one adapter run is not established; other retry paths (non-streaming re-sends, 400/422 probe, non-streaming fallback) are not documented as bounded by it.
- **Soft budget** of 1 USD (RG-ST207-17): local estimate, can be exceeded, no cap and no overshoot figure guaranteed.
- **F-10 closed list** for `claude auth status`: the eight fields measured on 2026-12-21 (claude 2.1.353, isolated `HOME`, symlink-only `PATH`, `sandbox-exec` network denied, no account visible); any other field is a STOP.
- **SKIPPED is not passed**: `step N: PASSED | SKIPPED (reason) | STOPPED (why)` plus a summary; a failed step 0 inside step 1 or 2 fails the test.
- **ST-212**: the observer of steps 1, 3 and 4 is built in `live_observer()`; `start_live.patch` swaps it to `Observer::start_live()` once ST-212 merges (`git apply`).
- Opus review of `interpret_ai.rs` and ponytail pass: see the PR body.

---

# Phase 8 review — ST-207 PR 2a (wave 2 engine, 2026-12-22)

Independent reviewer (Opus), read only, two passes, skills `reviewer` and `ponytail-review`. It read and reasoned; it ran no test. Pass 1 on `d9f464f9`: approve after fixes, 4 blocking, 6 major, 7 minor. Pass 2 on `59eb687d`: approve after fixes, 1 blocking, 4 major, 7 minor; it asked for a red test per item and no third pass. The corrections of pass 2 were therefore not read again by the reviewer.

| Finding | Outcome |
|---|---|
| F1 edited comment published without its "never" | whole comment quoted (A5) |
| F2 facts of the analyzer replaced by "Changed: ..." | read again at each head (C7) |
| F3 decision kept although its quoted source changed | C8 |
| F4, N5 role inherited under "Non-goals", "Before and after", "State before" | A2 |
| F5 addresses published | A4; a trailer folded on two lines stays a known limit |
| F6, F17 one git read per block, quadratic lookups | one read per file, lookups by line; not measured |
| F7 a sentence taken without its exception | whole passage only (B3, row W-2) |
| F8, N4 ids swapped, or given to a decision on other lines | same lines first, then same block with a common line (C3) |
| F9 "3 times" read as speed | B9 |
| F10 review state lost | kept with the id |
| F11, F12, F13, F14, F16 | fixed |
| F15 the title has no `source` | PR 2b, with the action that sends it |
| N1 a stripped decision passed for a kept one at the next read | stays to reinterpret until a run explains it (C3) |
| N2 a fact made a decision on its block ambiguous | facts are not rivals |
| N3 a quote moved under another role stayed `declared` | C8 |
| Two facts with one name, told apart by order | known limit; B.3 marks a changed content `stale` |

Each fixed behaviour has a test that failed before its fix, except F6 and F17 (speed) and the range check of a truncated commit in C8.
Deletions proposed by ponytail-review: applied (test helpers shared, one constructor for a line range, one for a limit, `floor_high`).

## PR 2b (2026-12-22, T-13, T-16, W2-E)

Independent Opus reviewer on `8b83bd2f..554512b0`, by reading only: **approve after fixes**, 0 blocking, 7 major, 9 minor. No path to the model without an act of the pilot. The fixes below were not read again by the reviewer; each has a test that failed first unless said otherwise.

| Id | Finding | Outcome |
|---|---|---|
| R-1 | a slow report of an old head replaced a newer one | fixed (S6) |
| R-2 | a reset undone lost paid decisions (withdrawn, or kept without their text) | fixed (S5) |
| R-3 | a transient analyzer failure stayed in the current report | fixed (S5) |
| R-4 | one unreadable record blocked `diff.report` | fixed (S8); no repair action: known limit |
| R-5 | `origin/main` and `main` gave two analyses, so a second payment without notice | fixed (S3) |
| R-6 | production wiring and critical rules without a failing test | tests added, one through the real dispatch with a counted fake binary |
| R-7 | a purge does not erase the quoted sources | text corrected: P2, L-3, X-1, X-5 |
| R-8, R-9, R-13 | cost lost when storing fails; retargeted pull request; display | fixed; the screen itself was type-checked, not rendered |
| R-10, R-16 | orphan request file; lock error named as a running run | fixed, no test |
| R-11 | cost grows with every pull request | `ponytail:` note |
| R-12 | read-only data directory | left: the store itself needs to write there |
| R-14, R-15 | wording, state | fixed |

Over-engineering: `unsent`, double comparison load and `int` done. Not done: sharing `private_write` and `lock` with `agents_session.rs`, because modules do not depend on each other.

Known and left: the `base_key` of an `unavailable` report keeps `origin/` (at worst one duplicate record); when several earlier reports of one analysis hold the same decision with different texts, the first by record key is given back.

Lot 2 (pilot, 2026-12-22): conditions L-2 and L-3 applied to the action texts, the Review page (`runWords`) and the contract. Text only; tested, not read again by an independent reviewer.
