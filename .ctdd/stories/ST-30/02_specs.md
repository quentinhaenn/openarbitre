# Specifications: ST-30, multi-provider AI adapter

## Traceability
Cadre: US-4 (AC-4.2 to 4.4), RG-4.2 to 4.5, RG-1.2, INV-16, INV-17, PROP-2, PROP-8, PROP-9, CONFLIT-16, AMB-13, R-13, F-32, F-41, F-49. Frozen inputs: `Ai`, `AiError` (`crates/core/src/ai.rs`, unchanged), `Network::Ai`, `Context.ai`, the observer (`tests/support/network.rs`), `ActionError::tool_error` ids `ai_not_configured`, `ai_unreachable`, `ai_key_refused`, `ai_timeout` (frozen text).

## Glossary
| Term | Meaning |
|---|---|
| provider | `claude`, `gpt`, `mistral`, `local` (INV-16). `local` is the only non-remote one |
| device directory | holds `ai.json` (settings) and `ai-consent.json` (consent); never the Store. The platform data directory of the store, `arbitre/` (same base as `store::location`); **`ARBITRE_AI_DIR` replaces it only in a `test-actions` build** [DA F-17] |
| settings | `{"provider": <name>, "model": <id>, "port": <1..65535, local only>}`; a stored `endpoint` key (older drafts) is ignored [DA F-18] |
| consent | `{"provider": <name>, "at": <unix ms>}`; one provider |
| usable | the adapter may open a connection: see RG-ST30-3 |

## Rules

### RG-ST30-1: providers (pure, Full) `@Invariant` [INV-16, RG-4.2]
- `Provider` = `Claude | Gpt | Mistral | Local`; `parse(name)` accepts exactly `claude`, `gpt`, `mistral`, `local` (lower case); any other string is an error listing the four.
- Table per provider: `remote()` (false for `Local`), `host()` (`api.anthropic.com`, `api.openai.com`, `api.mistral.ai`; none for `Local`), `wire()` (`Anthropic` for `claude`; `OpenAi` for the others), `key_var()` (`ANTHROPIC_API_KEY`, `OPENAI_API_KEY`, `MISTRAL_API_KEY`; none for `Local`), `url()` (fixed `https://<host>/v1/messages` or `/v1/chat/completions`; for `Local` `http://127.0.0.1:<port>/v1/chat/completions`, built in code from the stored **port**).
- **No URL is ever stored or parsed** [DA F-18]: the `local` host is the constant `127.0.0.1` (no `localhost`, no resolver, no IPv6, no userinfo, no parser). `port(n)`: an integer 1 to 65535, else refused; default 11434. So no host that came from a file or a flag can reach `curl`.

### RG-ST30-2: consent record (pure, Full) `@Invariant` [CONFLIT-16, F-32]
- `to_body(provider, at) -> String`, `from_body(&str) -> Option<Consent>`: canonical JSON; a body that is not that shape, names an unknown provider or `local`, or has a missing field decodes to `None`.
- `warning(provider) -> String`: names the provider, its host, says that source code and excerpts of diffs will be sent there, on explicit commands only, and that the consent can be withdrawn with `arbitre ai revoke`. Contains the provider name and host literally.
- `confirmed(typed: &str, provider) -> bool`: true iff `typed.trim_end_matches(['\n', '\r'])` equals the provider name exactly (case-sensitive; no other trimming).
- `may_prompt(stdin_tty: bool, stderr_tty: bool) -> bool`: true only for `(true, true)` [DA F-20]. Truth table: `(f,f)`, `(f,t)`, `(t,f)` false; `(t,t)` true.
- **Read-time trust** [DA F-17]: a file of the device directory is read only if it is a regular file (no symlink), owned by the current uid, with no group or world write bit, in a directory likewise; otherwise it reads as absent. Applies to `ai.json` and `ai-consent.json`.

### RG-ST30-3: usable (pure, Full) `@Invariant` [AC-4.4, AC-4.5, PROP-2]
`permitted(settings: Option<&Settings>, consent: Option<&Consent>) -> Result<Provider, AiError>`:
1. no settings (absent, unreadable, unknown provider, no model): `NotConfigured`;
2. `local`: `Ok` iff the stored port is 1 to 65535, else `NotConfigured` (no consent needed; the destination is the constant `127.0.0.1`);
3. remote: `Ok` iff `consent.provider == settings.provider`, else `NotConfigured`.
Key presence is **not** part of `permitted` (the adapter reads it after: missing key is `NotConfigured`, RG-ST30-6).

### RG-ST30-4: the adapter `Ai` (Std) `@Property` [PROP-8, PROP-9, RG-4.5]
`Adapter` implements `Ai::complete(request, timeout_ms)`; the future is already complete when first polled (a blocking body inside `async`), as `Forge` is, so `store::block_on` runs it.
1. read settings and consent from the device directory **now** (no cache);
2. `permitted` fails: return its error, **no process started, no connection**;
3. the request is validated (RG-ST30-5) before any process starts;
4. the key (remote only): RG-ST30-6, else `NotConfigured`; `timeout_ms` is clamped to 1..300000 first (F-22);
5. one `curl` process (RG-ST30-7), the body built by the wire layer, the answer decoded by it;
6. mapping: process cannot start, exit codes 5, 6, 7, 35, 52, 56, 60 or any other non-zero except 28: `Unreachable`; exit 28 or our own deadline: `Timeout`; HTTP 401 or 403: `KeyRefused`; any other HTTP status than 200: `Unreachable`; a 200 whose body is not the expected shape: `Unreachable`.
No body text, header or key ever appears in an error, a log or standard error (INV-ST30-4).

### RG-ST30-5: request and answer shapes (Std) [A-6]
- Request `Value::Object` with `prompt` (`Str`, 1 to 200 000 bytes, required), `system` (`Str`, up to 20 000 bytes, optional), `max_tokens` (`Int`, 1 to 8 192, optional, default 1 024); other keys ignored. `arbitre_ai::request(system, prompt, max_tokens)` builds it.
- Answer `Value::Object {"text": Str}`: the concatenation of the provider's text parts; at most 1 MiB read from the process, else `Unreachable`.
- A request that does not fit: `Unreachable` without starting anything (the port has no "bad request" error and is frozen).

### RG-ST30-6: key (Std) [DA F-15]
Read from the provider's variable at call time; never from the settings file, never written. Missing, empty, or not matching `[A-Za-z0-9._-]+` (every vendor key does): `NotConfigured`. `local` sends no key.

### RG-ST30-7: the `curl` call (Std) [DA F-3, F-5, F-15, F-16, F-22, F-23]
- Program: `/usr/bin/curl` if it exists, else `curl` from `PATH` (`ARBITRE_CURL` honoured only in a `test-actions` build, as `ARBITRE_CLAUDE`); `ai use` prints the path that will be used. `ponytail:` secret transport through a child process and `PATH` lookup are the ceiling; upgrade: `ureq` via a foundation amendment if ST-19 needs an in-process client.
- **Arguments, fixed, first element `-q`** (no `~/.curlrc`): `-q --silent --write-out "\n%{http_code}" --max-time <t> --proto =https --proto-redir =https --config -` for a remote provider; `--proto =http` instead and `--noproxy '*'` added for `local`. Never `-L`, never `-v`. `t = clamp(timeout_ms, 1, 300_000)` applied **before** any arithmetic, in whole seconds rounded up, so `t >= 1` (curl's `--max-time 0` means no limit).
- **Environment rebuilt from an allow-list**: `PATH`, `HOME`, `LANG`, `HTTP_PROXY`, `HTTPS_PROXY`, `ALL_PROXY`, `NO_PROXY` (both cases), `SSL_CERT_FILE`, `SSL_CERT_DIR`, `CURL_CA_BUNDLE`. Nothing else is passed (the other vendors' keys are not). Curl's standard error is discarded (null).
- **The config on standard input holds constants only**: the fixed URL, the fixed header names, the `x-api-key` or `authorization: Bearer` value (the validated key, RG-ST30-6), `anthropic-version`, and `data-binary = "@<path>"`. No byte of the request ever enters the config grammar, so there is **no escaping to get wrong**; the control-character rule of the first draft is gone.
- **The body is a file**: created by the adapter in the device directory (mode 0700) with a random name, `O_EXCL`, mode 0600, removed after the call (success, error, timeout and kill alike). If the device directory does not exist or the file cannot be created: `Unreachable`, no process. The path contains no character outside `[A-Za-z0-9._/-]` (else `Unreachable`).
- Process plumbing: the config is written to stdin in its own thread (a broken pipe is `Unreachable`, not a panic); the parent measures the deadline from spawn and kills at `t + 2 s`, so a process that ignores `--max-time` or stops reading still ends with `Timeout`; reading stdout stops and kills at 1 MiB (`Unreachable`).

### RG-ST30-8: the out-of-catalogue command `ai` (Std wiring, consent gate Full) [F-32]
First word `ai`, handled in `main.rs` before the catalogue, like `mcp`, `serve`, `status-line`. Subcommands, each ending with exit 0 or 1 and one line on standard error for a refusal:
- `ai` or `ai use`: prints provider, model, port (local), the `curl` path that will be used, consent state (`granted for <p>` / `none`), key variable set or not (**never its value**), `curl` found or not. Writes nothing.
- `ai use <provider> --model <id> [--port <n>]`: validates (RG-ST30-1: provider known, model non-empty without control characters and at most 100 bytes, `--port` only for `local`, default 11434; there is no `--endpoint`), writes `ai.json` atomically (temporary file, rename), mode 0600 in a directory 0700. Does **not** touch the consent. Prints the new state.
- `ai consent <provider>`: provider must be remote (`local` is refused: "needs no consent"). **If `may_prompt(stdin is a terminal, stderr is a terminal)` is false: exit 1, nothing written, nothing printed but the refusal.** Otherwise prints `warning`, reads one line from the terminal (bounded at 256 bytes; EOF without a newline is an empty answer), and if `confirmed` writes `ai-consent.json` atomically, 0600, replacing any previous consent; prints the consent state. Else exit 1, nothing written.
- `ai revoke`: removes `ai-consent.json` (absent is success).
- Anything else: usage error (exit 2 as the other commands).
The command never reads or writes the Store.

### RG-ST30-9: wiring into the surfaces (Std)
`call::call` builds `Adapter` and passes `Some(&adapter)` in `Context.ai` for module actions (today `None`). One adapter value, no state, nothing happens until `complete`. The same code serves the CLI, `arbitre mcp` and `arbitre serve` (they all go through `call::call`). A helper `ai::error(AiError) -> ActionError` keeps the frozen id and gives the message of the current reason (no settings, no consent for `<p>`, no key in `<VAR>`) plus the command to run.
Production: the device directory is the platform one, `ARBITRE_AI_DIR` is ignored (F-17). Under the `test-actions` build, `ARBITRE_AI_DIR` is the directory and, if unset, the adapter finds **no device directory** and every call is `NotConfigured` (a developer's real consent is never read by a test); the remote endpoint can be replaced by `ARBITRE_TEST_AI_ENDPOINT` (tests only).

### RG-ST30-10: test action (feature `test-actions`) 
`fake-a.ask` and `fake-b.ask`: read-only, declared `requires_network: {ai}`, input `prompt` (string), output `text`; calls `ctx.ai` with `arbitre_ai::request(None, prompt, None)`; `None` or an `AiError` goes through `ai::error`. Never shipped.

## Invariants
- **INV-ST30-1**: `ai` is a first word of the binary, not a catalogue name: not in any surface's tool list, not in `module list`, not a module id (`modules::ids` has no `ai`).
- **INV-ST30-2**: no connection is attempted by a remote provider unless a consent naming it exists at that moment; a local provider connects to the constant `127.0.0.1` only (no host from a file or a flag reaches `curl`).
- **INV-ST30-3**: no action of the catalogue, no MCP call, no route writes the settings or the consent (nothing under the device directory is written by `call::call`). Tested over the whole catalogue (case 33).
- **INV-ST30-4**: neither the key, the prompt, nor a provider body is printed, logged or put in an error.
- **INV-ST30-5**: the Store, the catalogue and every non-AI action's output are identical across providers and with no provider (PROP-8, INV-17).
- **INV-ST30-6**: `arbitre-core` is unchanged (no frozen type, schema or id changes); the crate depends on `arbitre-core`, `serde_json` and `libc` (euid, `O_NOFOLLOW`) only.

## Case matrix (literal)
| # | Case | Input | Expected |
|---|---|---|---|
| 1 | provider names | `claude`, `gpt`, `mistral`, `local`, `Claude`, `openai`, `` | first four parse; the rest error naming the four |
| 2 | port | `11434`, `1`, `65535`, `0`, `65536`, `-1`, `80x`, empty | first three accepted; the rest refused |
| 3 | no URL | `ai use local --endpoint http://evil.example` | usage error; an `endpoint` key in `ai.json` is ignored and the call goes to `127.0.0.1:<port>` |
| 4 | permitted, no settings | `None`, any consent | `NotConfigured` |
| 5 | permitted, remote no consent | `claude`, `None` | `NotConfigured` |
| 6 | permitted, consent for another | settings `gpt`, consent `claude` | `NotConfigured` |
| 7 | permitted, remote consented | `claude`, consent `claude` | `Ok(Claude)` |
| 8 | permitted, local | `local`, port 11434, no consent | `Ok(Local)` |
| 9 | permitted, local bad port stored | `local`, port `0` | `NotConfigured` |
| 10 | consent body | `{"at":1,"provider":"local"}`, `{"provider":"claude"}`, `[]`, `{"at":"x","provider":"claude"}` | `None` each |
| 11 | confirmed | `claude\n`, `claude`, `Claude`, ` claude`, `claude x`, `y`, `` for provider `claude` | true, true, false x5 |
| 12 | warning | provider `claude` | contains `claude`, `api.anthropic.com`, `source code`, `arbitre ai revoke` |
| 13 | claude body | request `{prompt:"hi", system:"s", max_tokens:5}`, model `m` | `{"max_tokens":5,"messages":[{"content":"hi","role":"user"}],"model":"m","system":"s"}` |
| 14 | openai body | same, provider `gpt` | `{"max_tokens":5,"messages":[{"content":"s","role":"system"},{"content":"hi","role":"user"}],"model":"m"}` |
| 15 | claude answer | `{"content":[{"type":"text","text":"a"},{"type":"text","text":"b"}]}` | `{"text":"ab"}` |
| 16 | openai answer | `{"choices":[{"message":{"content":"a"}}]}` | `{"text":"a"}` |
| 17 | unusable answer | `{}`, `not json`, `{"choices":[]}` | `Unreachable` |
| 18 | hostile prompts through the real `curl` (F-19) | prompts: `a"b\c`, `\q`, `x"\ndata = "evil`, `@/path/to/secret`, a DEL byte, 200 000 bytes; `HOME` holds a hostile `.curlrc` (`header`, `location`, `fail`, `proxy`) | the loopback stub receives **exactly** the body bytes in one request, no extra header; the body file is gone afterwards |
| 19 | status mapping | 200, 401, 403, 429, 500, 302 | ok, `KeyRefused`, `KeyRefused`, `Unreachable`, `Unreachable`, `Unreachable` |
| 20 | exit mapping | curl exit 28, 7, 6, 56 | `Timeout`, `Unreachable` x3 |
| 21 | terminal gate | `may_prompt` over the four rows; `arbitre ai consent claude` with piped stdin | only `(true,true)` passes; the command exits 1, no `ai-consent.json`, nothing on standard output |
| 22 | consent typed wrong | terminal answer `yes` | exit 1, no file |
| 23 | consent for local | `ai consent local` | exit 1, "needs no consent" |
| 24 | no consent, MCP | `tools/call fake-a_ask` with settings `claude`, key set, observer cut | error `ai_not_configured`, observer saw **zero** attempts |
| 25 | with consent, observer cut | same plus consent file | observer recorded `api.anthropic.com:443`; error `ai_unreachable` |
| 26 | switch provider | settings `claude` then `local` (stub) | Store snapshot and `module list` identical (PROP-8) |
| 27 | stub failures | stub: refuses, 401, sleeps past the timeout | `Unreachable`, `KeyRefused`, `Timeout` (PROP-9); a non-AI action in the same run succeeds |
| 28 | revoke | consent then `ai revoke` | next call `ai_not_configured` |
| 29 | argv and environment | shim `ARBITRE_CURL` records argv, environment and stdin | argv first element `-q`, then the fixed list (remote: `--proto =https --proto-redir =https`, no `-L`); key absent from argv, present on stdin; environment holds only the allow-list (another vendor's key absent); a key with a space or `"` is `NotConfigured` with zero runs |
| 30 | no automatic call | settings and consent present; `module list`, `tools/list`, `fake-a.get` | zero attempts, zero shim runs |
| 31 | `ai` is not catalogue | `tools/list`, `module list --json` | no tool or action named `ai*` |
| 32 | untrusted file | `ai.json` with `"provider":"x"`; a consent file that is group-writable, a symlink, or owned by another uid | `NotConfigured`; `ai use` shows "unreadable" |
| 33 | catalogue never writes the device directory | every action of every module, on CLI and MCP | device directory byte-identical before and after (INV-ST30-3) |
| 34 | timeouts and plumbing | `timeout_ms` 0 and `u64::MAX`; a shim exiting at once without reading stdin; a shim sleeping without reading | no panic; `Unreachable`, then `Timeout` by the deadline |

## Decisions within the specs' latitude
- Model names are never defaulted (they age): `--model` is required (A-8).
- `ai use` for a remote provider does not need the consent; the consent is checked at call time only, so the order of the two commands does not matter.
- The device directory is not under `--store`: consent is per device, not per Store file.
