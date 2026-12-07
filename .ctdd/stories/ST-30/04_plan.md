# Implementation plan: ST-30, multi-provider AI adapter (v3)

v2 folded the first devil's advocate review (F-1 to F-14); **v3 folds the independent second pass (F-15 to F-25, `05_da_review.md`)**. Marked `[DA F-n]`. Phases 1 to 5 applied by an agent; defaults pending Quentin in `arbitrations.md` (A-1 to A-8, with the second-pass notes).

## Traceability
- Inputs: `01_story.md`, `02_specs.md` (RG-ST30-1 to 10, INV-ST30-1 to 6, cases 1 to 34), `03_archi.md`, `05_da_review.md`; frame `.ctdd/cadre/04_plan.md` v4.3 epic 3 order 10 (Full, about 2.5 h); `AGENTS.md`, `CONTRIBUTING.md`.
- **Start condition**: none beyond `main`. Independent of ST-26 to ST-29; ST-31 and ST-32 wait for this, and **ST-31 does not start its cycle before the live wire-format note is in `state.json` and A-5 is answered** `[DA F-13, F-17]`.
- **Completion**: `scripts/ci.sh` green on each PR (locally only `cargo fmt --check`, `cargo clippy -p <crate> --all-targets --all-features -- -D warnings`, `cargo test -p arbitre-ai --all-features`, `cargo test -p arbitre --all-features --test ai --test conformance --test mcp --test modules`); PR bodies list the wrong cases tried and A-1 to A-8 defaults; the live test (`#[ignore = "ST-30: needs a real key; run by hand"]`) is run once or noted as not run.
- No frozen type, schema or id changes, no new dependency, no path under `.github/`, `scripts/` or `.arbitre/`: no `ci-change` label. **If A-1 is answered (b) or (c)**: a foundation-amendment PR first (label by Quentin alone), then T-3 swaps its runner and T-2's `curl` parts, T-3's body file and env rules drop.
- **A-1's default holds only if** F-15 (constants-only config, body in a file, charset-restricted key), F-16 (`-q` first, allow-listed environment, stderr null, `--proto-redir`) and F-18 (port, not URL) are applied: they are in T-2, T-3 and T-1 below. `ponytail:` comment in `adapter.rs`: "secret transport through a child process; ureq via a foundation amendment if ST-19 needs a client".

## PR split
| PR | Content | Needs |
|---|---|---|
| **PR 1** | T-1, T-2, T-3: crate `arbitre-ai`, nothing wired | nothing |
| **PR 2** | T-4, T-5, T-6: wiring, `ai` command, tests through the binary, docs | PR 1 merged |
One owner per path. Merge commits, one at a time.

## Tasks (state in `state.json` `tasks`, updated at start and end of each)

### T-1: `provider.rs` and `consent.rs`, the rule (Full, 0.7 h, deps: none)
`Provider` and its table, `parse`, `port`, `Settings` with canonical body and decoder (a stored `endpoint` ignored) `[DA F-18]`, `Consent` with `to_body`/`from_body`, `warning`, `confirmed`, **`may_prompt(stdin_tty, stderr_tty)`** `[DA F-20]`, `permitted`; atomic write (temporary file in the same directory, rename, 0600, directory 0700) and **read with trust checks** (regular file, owner uid, no group or world write bit, parent likewise; else absent) `[DA F-17]`.
- Completion: cases 1, 2, 4 to 8 (with the port), 9 to 12, 21 (truth table), 32 with literal values; `permitted` decision table exhaustive over (settings absent / local good port / local bad port / remote) x (consent absent / same / other) `[DA F-2]`; write then read round-trips; a half-written file leaves the old consent intact; a symlink, a group-writable file, a file owned by another uid (the test makes one with `chown` only when root, else tests the mode and symlink checks) read as absent.
- Wrong case tried: `confirmed` ignoring case (case 11 fails); `may_prompt` as `||` (truth table fails) `[DA F-20]`; `permitted` accepting any consent for a remote provider (case 6 fails); a local port 0 accepted (case 9 fails); skipping the mode check (case 32 fails).

### T-2: `wire.rs`, bodies, answers, mapping (Std, 0.4 h, deps: T-1)
`request(system, prompt, max_tokens)`; `body(provider, model, &Value) -> Result<String, AiError>` (cases 13, 14, size limits of RG-ST30-5); `answer(provider, &str)` (cases 15 to 17); `config(url, headers, body_path) -> Result<String, AiError>` (constants only; key charset `[A-Za-z0-9._-]+`, path charset; **no escaper**) `[DA F-15, F-24]`; `status(u16)`, `exit(i32)` (cases 19, 20).
- Completion: cases 13 to 17, 19, 20 with literal strings; vendor bodies and headers compared with the vendors' documented examples **copied verbatim into the test with their URLs**, not derived from the code `[DA F-21]`; `config` refuses a key with a space, quote, newline or `@`, and a path outside its charset.
- Wrong case tried: accept a key containing `"` (case 29 fails); mapping 403 to `Unreachable` (case 19 fails); reading only the first text part (case 15 fails); a 200 with `{}` returning `Ok` (case 17 fails).

### T-3: `adapter.rs`, the `Ai` implementation (Std, 0.8 h, deps: T-1, T-2)
`Adapter { dir: Option<PathBuf>, curl: OsString, base_override: Option<String> }`; `impl Ai`; `run_curl`: program `/usr/bin/curl` then `PATH`; argv `-q` first (RG-ST30-7); environment rebuilt from the allow-list; stderr null; body file (random name, `O_EXCL`, 0600, removed on every exit path including kill); config written to stdin in its own thread; `t = clamp(timeout_ms, 1, 300_000)` before arithmetic; parent deadline `t + 2 s` from spawn; stdout read stops and kills at 1 MiB; `ponytail:` ceiling comment `[DA F-15, F-16, F-22, F-23]`.
- Completion (tests in `crates/ai/tests/adapter.rs`; **skip loudly, never silently, when `curl` is absent** `[DA F-19]`):
  - **real `curl` against a `tiny_http` loopback stub** (provider `local`): case 18 (hostile prompts, hostile `.curlrc` in a temporary `HOME`): the stub receives exactly the body bytes in one request, no extra header, no `@file` content; the body file is gone afterwards. The hand-written config parser test of v2 is **not written** `[DA F-19]`;
  - case 27 (stub refuses / 401 / sleeps past the timeout: `Unreachable`, `KeyRefused`, `Timeout`, returned within `t + 3 s`); a stub answering 302 is not followed (stub sees one request; says it runs on the local path) `[DA F-21]`; a `.curlrc` with `fail` still gives `KeyRefused` for a 401 `[DA F-16]`;
  - **shim `curl`** (`ARBITRE_CURL`): case 29 (first argv `-q`, remote argv with `--proto =https --proto-redir =https`, no `-L`; the key only on stdin; environment equals the allow-list, another vendor's key absent); no process started when `permitted` fails, the key is invalid or missing (counter 0); case 34 (`timeout_ms` 0 and `u64::MAX`; a shim exiting without reading stdin: `Unreachable`, no panic; a shim sleeping without reading: `Timeout` by the deadline) `[DA F-22]`; stdout over 1 MiB is `Unreachable`.
- Wrong case tried: start `curl` before `permitted` (counter fails); put the key in an argument (case 29 fails); drop `-q` (the hostile `.curlrc` header appears in the stub: fails); keep the inherited environment (case 29 fails); leave the body file after a timeout (the cleanup assertion fails); no parent deadline (the sleeping shim hangs: asserted with a deadline); pass `-L` (302 test sees two requests).

### T-4: `wiring/ai.rs`, the `ai` command and the wiring (Std, 0.6 h, deps: PR 1)
`run(args) -> u8` for `use`, `consent`, `revoke` (RG-ST30-8, `--port`, no `--endpoint`); terminal gate `may_prompt(stdin.is_terminal(), stderr.is_terminal())`; bounded typed-line reader over `BufRead` (256 bytes, EOF without newline) `[DA F-20]`; `device_dir`: platform directory only, `ARBITRE_AI_DIR` only under `test-actions` `[DA F-17]`; `store::data_dir` extracted (behaviour unchanged); `ai::error(AiError)` `[DA F-10]`; `main.rs` first word; `call.rs` `ai: Some(&adapter)`; `ai` kept out of `modules::ids` `[DA F-9]`; `ai use` prints the `curl` path and key-variable presence, never a value.
- Completion: cases 3, 21 to 23, 28, 31, 32 through the binary; the typed-line reader over `BufRead` (empty line, EOF, oversized line, `claude\n`); the real terminal run of `consent` is a manual step in the PR body (CI cannot give a terminal) `[DA F-8]`; `ai use claude` without `--model` refused; `ai use local --port 0` refused.
- Wrong case tried: drop the terminal gate (case 21 writes the file: fails); accept `y` (case 22 fails); let `consent local` write (case 23 fails); `ai use` writing the consent (a test asserts the consent file absent after `use`); honour `ARBITRE_AI_DIR` in a shipped build (a non-`test-actions` unit test on `device_dir` fails).

### T-5: the test action and the tests through the surfaces (tests, 0.7 h, deps: T-4)
`fake-a.ask` / `fake-b.ask` (RG-ST30-10); `crates/cli/tests/ai.rs`: cases 24, 25, 26, 28, 30, 31 on CLI and `arbitre mcp` (and the serve route); **case 33: a test over the whole catalogue (every action of every module, CLI and MCP, with settings and consent present) that the device directory is byte-identical before and after** `[DA F-17]`; `ALLOWED` rows in `conformance.rs`; update tests that list fake actions exactly (`tests/mcp.rs`, `tests/modules.rs`) `[DA F-11]`; observer tests set `HOME` to an empty directory and case 24 is paired with case 25 in the same harness as a positive control `[DA F-25]`; one `#[ignore = "ST-30: needs a real key; run by hand"]` live test per wire format `[DA F-13]`. **The hand-run live test must cover `gpt`, `claude` and `mistral` before PR 2 merges, and the body is fixed per provider if one is refused (`max_tokens` vs `max_completion_tokens`, `system` vs `developer` role, `anthropic-version`; `ponytail:` note in `wire.rs`)** `[independent review of PR 1]`.
- Completion: observer cut: case 24 zero attempts, case 25 one attempt to the fixed host; observer open with a non-consented provider: zero attempts; conformance green with the new action; `ai` absent from every surface.
- Wrong case tried: `call.rs` passing `None` for MCP only (case 24 vs 25 parity fails); remove the consent check in `permitted` (case 24 records an attempt: fails); make `ai.use` reachable as a catalogue action (case 33 and 31 fail).

### T-6: docs, glossary, contract lines (doc, 0.3 h, deps: T-4)
`docs/decisions/ST-30-ai.md` (the why: A-1 curl and its conditions, A-2 device file, A-4 port, A-5 and the three limits `[DA F-17]`, the second-pass comparison curl vs `ureq`), a user page (`docs/ai.md`: choosing a provider, consenting, revoking, the three limits with "the consent file protects against the MCP surface and against a mistaken call, not against a process of your own account", key variables, `ai_not_configured`), `CONTRIBUTING.md` (first word `ai` reserved with `mcp`, `serve`, `status-line`; the key variables; test-only variables `ARBITRE_CURL`, `ARBITRE_AI_DIR`, `ARBITRE_TEST_AI_ENDPOINT`; glossary rows `provider`, `consent`; frozen contract: nothing amended), README one line.
- Completion: the docs test (`tests/docs.rs`) green; every command and variable named in the page exists.

## Sizing (re-estimated after the second pass)
| Task | v2 | v3 | Why it moved |
|---|---|---|---|
| T-1 | 0.6 | 0.7 | read-time trust checks, `may_prompt` |
| T-2 | 0.5 | 0.4 | no escaper, no parser test |
| T-3 | 0.5 | 0.8 | body file and cleanup, environment, plumbing and deadline, real-curl tests with a hostile `.curlrc` |
| T-4 | 0.6 | 0.6 | `--port`, bounded reader, test-only directory |
| T-5 | 0.5 | 0.7 | catalogue-wide directory test, verbatim vendor examples, positive control |
| T-6 | 0.3 | 0.3 | |
| **Total** | **3.0** | **3.5** | sheet 2.5 h |
PR 1 about 1.9 h, PR 2 about 1.6 h.

## Mutation (suspended in sprint v4.1)
Catch-up on `crates/ai/src/provider.rs` and `consent.rs` (Full, 85 %), `crates/ai/src/{wire,adapter}.rs` and `crates/cli/src/wiring/ai.rs` (Std, 70 %).
