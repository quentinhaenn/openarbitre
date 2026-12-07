# Implementation plan: ST-30, multi-provider AI adapter (v2)

v2 folds the devil's advocate review (`05_da_review.md`, F-1 to F-14), marked `[DA F-n]`. Phases 1 to 5 applied by an agent; defaults pending Quentin in `arbitrations.md` (A-1 to A-8).

## Traceability
- Inputs: `01_story.md`, `02_specs.md` (RG-ST30-1 to 10, INV-ST30-1 to 6, cases 1 to 32), `03_archi.md`, `05_da_review.md`; frame `.ctdd/cadre/04_plan.md` v4.3 epic 3 order 10 (Full, about 2.5 h); `AGENTS.md`, `CONTRIBUTING.md`.
- **Start condition**: none beyond `main` (ST-04's port is merged). Independent of ST-26 to ST-29; ST-31 and ST-32 wait for this.
- **Completion**: `scripts/ci.sh` green on each PR (locally only `cargo fmt --check`, `cargo clippy -p <crate> --all-targets --all-features -- -D warnings`, `cargo test -p arbitre-ai --all-features`, `cargo test -p arbitre --all-features --test ai --test conformance --test mcp --test modules`); PR bodies list the wrong cases tried and A-1 to A-8 defaults; the one live test (`#[ignore = "ST-30: needs a real key; run by hand"]`) is run once by Quentin or noted as not run `[DA F-13]`.
- No frozen type, schema or id changes, no new dependency, no path under `.github/`, `scripts/` or `.arbitre/` (the graph already allows `arbitre-ai`): no `ci-change` label. **If A-1 is answered (b) or (c)**: a separate foundation-amendment PR first, with the label set by Quentin alone, then T-3 swaps its runner.

## PR split
| PR | Content | Needs |
|---|---|---|
| **PR 1** | T-1, T-2, T-3: crate `arbitre-ai`, nothing wired | nothing |
| **PR 2** | T-4, T-5, T-6: wiring, `ai` command, tests through the binary, docs | PR 1 merged |
One owner per path. Merge commits, one at a time.

## Tasks (state in `state.json` `tasks`, updated at start and end of each)

### T-1: `provider.rs` and `consent.rs`, the rule (Full, 0.6 h, deps: none)
`Provider` and its table, `parse`, `loopback`, `Settings` with canonical body and decoder, `Consent` with `to_body`/`from_body`, `warning`, `confirmed`, `permitted`; atomic write (temporary file in the same directory, rename, 0600, directory 0700) and read of the two files `[DA F-7]`.
- Completion: cases 1 to 12 and 32 with literal values; a property for `loopback` (a random host label appended to or prefixed on `127.0.0.1`/`localhost` is never accepted unless it is exactly the literal); `permitted` decision table exhaustive over (settings absent/local-loopback/local-other/remote) x (consent absent/same/other) `[DA F-2]`; write then read round-trips; a half-written file (killed between write and rename) leaves the old consent intact; a symlink or directory at the file path reads as absent.
- Wrong case tried: `confirmed` ignoring case (case 11 fails); `loopback` by `starts_with("http://127.0.0.1")` (case 3 fails); `permitted` accepting any consent for a remote provider (case 6 fails); `permitted` skipping the loopback check for a stored `local` endpoint (case 9 fails).

### T-2: `wire.rs`, bodies, answers, config, mapping (Std, 0.5 h, deps: T-1)
`request(system, prompt, max_tokens)`; `body(provider, model, &Value) -> Result<String, AiError>` (cases 13, 14, size limits of RG-ST30-5); `answer(provider, &str) -> Result<Value, AiError>` (cases 15 to 17); `curl_config(url, headers, body) -> Result<String, AiError>` (RG-ST30-7); `status(u16) -> Result<(), AiError>` and `exit(i32) -> AiError` (cases 19, 20).
- Completion: cases 13 to 20 with literal strings; `curl_config` round-trip through a small test parser of the config grammar over adversarial values (quote, backslash, newline, `"\ndata = "x`, a 10 MB-free long value) `[DA F-4]`; a control character in the URL or key refused.
- Wrong case tried: not escaping `"` (case 18 fails); mapping 403 to `Unreachable` (case 19 fails); reading only the first text part (case 15 fails); a 200 with `{}` returning `Ok` (case 17 fails).

### T-3: `adapter.rs`, the `Ai` implementation (Std, 0.5 h, deps: T-1, T-2)
`Adapter { dir: Option<PathBuf>, curl: OsString, endpoint_override: Option<String> }` with `Adapter::new(dir)`; `impl Ai`; `run_curl` with stdin config, stdout capped at 1 MiB, parent deadline (kill at `timeout_ms + 2 s`), exit code and status parse; no `-L`, `--proto`, `--noproxy` for local `[DA F-5]`.
- Completion (tests in `crates/ai/tests/adapter.rs` with a `tiny_http` stub on 127.0.0.1 and `provider = local`, plus a shell shim as `curl` for argv checks): cases 26 (store untouched is a cli test; here: same request, same answer shape for the two wire formats), 27 (stub refuses / 401 / sleeps past the timeout: the three errors, the call returns within `timeout + 3 s`), 29 (shim records argv and stdin: the key is on stdin only), 17, 19, 20 through the real runner; no process started when `permitted` fails or the key is missing (shim counter 0) `[DA F-6]`; a stub that answers 302 to a remote URL is not followed (stub sees one request) `[DA F-5]`; a stdout over 1 MiB is `Unreachable`.
- Wrong case tried: start `curl` before `permitted` (shim counter fails); put the key in an argument (case 29 fails); no parent deadline (the sleeping stub with a shim that ignores `--max-time` hangs: test times out, so it is asserted with a deadline); pass `-L` (the 302 test sees two requests).

### T-4: `wiring/ai.rs`, the `ai` command and the wiring (Std, 0.6 h, deps: PR 1)
`run(args) -> u8` for `use`, `consent`, `revoke` (RG-ST30-8); terminal gate by `IsTerminal` on stdin and stderr; reads the typed line from stdin; `device_dir(env, os)` with `store::data_dir` extracted (behaviour unchanged); `ai::error(AiError)`; `main.rs` first word; `call.rs` `ai: Some(&adapter)`; `ai` kept out of `modules::ids` `[DA F-9]`; the `test-actions` rule "no `ARBITRE_AI_DIR`, no directory" `[DA F-6]`; `ai use` prints `curl` presence and key-variable presence, never a value.
- Completion: cases 21 to 23, 28, 31, 32 through the binary; the terminal path of `consent` through a pseudo-terminal helper in the **test** (a `script`-style harness; if none is portable, the typed-line logic is a function over `BufRead` tested directly and the terminal gate is tested by its refusal with piped stdin, which is the safety-relevant half; the real terminal run is a manual step in the PR body) `[DA F-8]`; `ai use local --endpoint http://evil.example` refused; `ai use claude` (no `--model`) refused.
- Wrong case tried: drop the terminal gate (case 21 writes the file: fails); accept `y` (case 22 fails); let `consent local` write (case 23 fails); `ai use` writing the consent (a test asserts the consent file absent after `use`).

### T-5: the test action and the tests through the surfaces (tests, 0.5 h, deps: T-4)
`fake-a.ask` / `fake-b.ask` (RG-ST30-10); `crates/cli/tests/ai.rs`: cases 24, 25, 26, 28, 30, 31 on CLI, `arbitre mcp` and the serve route (the same code path, asserted on at least CLI and MCP); `ALLOWED` rows in `conformance.rs`; update the tests that list fake actions exactly (`tests/mcp.rs`, `tests/modules.rs`: grep `fake-a.push`) `[DA F-10]`; one `#[ignore = "ST-30: needs a real key; run by hand"]` live test per wire format `[DA F-13]`.
- Completion: observer cut: case 24 zero attempts, case 25 one attempt to the fixed host; observer open with a non-consented provider: zero attempts; conformance (all checks) green with the new action; `ai` absent from every surface's actions.
- Wrong case tried: have `call.rs` pass `None` for MCP only (case 24 vs 25 parity fails); remove the consent check in `permitted` (case 24 records an attempt: fails).

### T-6: docs, glossary, contract lines (doc, 0.3 h, deps: T-4)
`docs/decisions/ST-30-ai.md` (the why: A-1 curl, A-2 device file, A-4 loopback, A-5 consent limit, F-49), a user page (`docs/ai.md`: choosing a provider, consenting, revoking, the limit of the barrier, the key variables, what `ai_not_configured` means), `CONTRIBUTING.md` (first word `ai` reserved with `mcp`, `serve`, `status-line`; the three variables; glossary rows `provider`, `consent`; frozen-contract line: nothing amended), README one line.
- Completion: the docs test (`tests/docs.rs`) green; every command and variable named in the page exists.

## Sizing
T-1 0.6 + T-2 0.5 + T-3 0.5 + T-4 0.6 + T-5 0.5 + T-6 0.3 = **3.0 h** (sheet 2.5 h: the consent and the observer tests are heavier than the sheet counted; recalibrate on the measured). PR 1 about 1.6 h, PR 2 about 1.4 h.

## Mutation (suspended in sprint v4.1)
Catch-up on `crates/ai/src/provider.rs` and `consent.rs` (Full, 85 %), `crates/ai/src/{wire,adapter}.rs` and `crates/cli/src/wiring/ai.rs` (Std, 70 %).
