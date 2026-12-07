# Arbitrations for Quentin: ST-30

Defaults below are taken (recorded in `state.json` as "default (pending Quentin)") and the work continues. Read **A-1** (the only one that can change the plan's shape) and **A-5** (how much the consent protects) first; the others are reversible by one constant or one file.

## A-1 : How a request leaves the machine (no HTTP client exists; a new one is a foundation amendment)
- **Question**: `Cargo.lock` has no HTTP client (`reqwest` was declared by ST-01 then removed unused on 2026-11-05; sources call `gh` and `git`). The sheet is silent.
- **Options**: (a) the system `curl`, run as a subprocess, key and body on its standard input; no dependency, no amendment. (b) `ureq` (blocking, TLS stack): a foundation amendment (a decision record plus `ci-change`-style label by you), one new shared dependency; ST-01 listed it as the rejected alternative. (c) `reqwest` + rustls as in ST-01's table: an amendment, `tokio`, and `aws-lc-rs` which compiles C.
- **Recommendation**: (a) now. The first consumer is two stories away; the relay (ST-19) will need a real client anyway (port `Transport`) and that story should choose it once, for both. The wire layer (bodies, answers, mapping) is independent of the runner, so replacing `adapter.rs`'s `curl` call is a small, later change. Cost of (a): `curl` must be on the PATH (macOS and Linux ship it; Windows 10 and up too); the process model is blocking per call (fine: one request, one answer). It also honours `HTTPS_PROXY`, so the PROP-2 observer sees the calls.
- **Default taken**: (a). **Reversible**: yes; with (b) or (c) a prior amendment PR opens and T-3 swaps its runner.

## A-2 : Where the provider setting lives
- **Question**: RG-4.3 asks for "un seul réglage". A catalogue action would be on the MCP surface; cadre F-41 warned that an assistant able to set the provider can open the consent exemption.
- **Options**: (a) a device file `ai.json` written only by the terminal command `arbitre ai use`; (b) a record in the Store, set by an action (synced to your other devices, reachable by assistants); (c) environment variables only.
- **Recommendation**: (a). One file, same directory and same protection as the consent, never synced (a provider and a local endpoint are per device), no assistant path. (c) is not a "setting" you can inspect; (b) is F-41.
- **Default taken**: (a). **Reversible**: moving to (b) later is additive; the other direction is not (assistants would have written it).

## A-3 : Names (the sheet writes `Ia`, `NonConfiguré`, `arbitre ia consentir`)
- **Question**: in English, and what is the command family.
- **Options**: (a) the port is already `arbitre_core::Ai`, error `AiError::NotConfigured`; commands `arbitre ai use <provider> --model <id>`, `arbitre ai consent <provider>`, `arbitre ai revoke`, plus the bare `arbitre ai` / `ai use` to show the state; providers `claude`, `gpt`, `mistral`, `local` (AC-4.2's names); (b) `arbitre ai consent` only, the setting by an environment variable; (c) `arbitre ai provider set`, `consent grant`, ...
- **Recommendation**: (a): fewest words, same verbs as the rest of the CLI, and the setting needs a home (A-2). Reserved first word `ai` (like `mcp`, `serve`, `status-line`).
- **Default taken**: (a). **Reversible**: yes, until ST-31 documents it.

## A-4 : What makes a provider "local" (cadre F-41)
- **Question**: "a local model needs no consent": local by label, by stored flag, or by destination.
- **Options**: (a) by destination: `local` is the only provider with a configurable value, a **port**; the host is the constant `127.0.0.1` in the code (no URL stored, no parser, no `localhost` resolution; v3 of the plan, after the second review: the first draft stored an endpoint URL checked by a hand-written parser, F-18); remote endpoints are constants too; (b) by label only; (c) an allow-list of hosts you maintain.
- **Recommendation**: (a) with the port: (b) is an exemption anyone with write access to the file can open; (c) is a setting that grows. Cost of (a): a self-hosted model on another machine of yours (a server at home) is "remote" and needs the consent flow, which names a provider and host; a custom remote endpoint is out of scope (follow-up).
- **Default taken**: (a). **Reversible**: yes.

## A-5 : The consent gesture, and what it does not stop (cadre F-49)
- **Question**: how strongly "only the maintainer" is enforced.
- **Options**: (a) terminal: refuses unless stdin and stderr are terminals, prints the CONFLIT-16 warning, requires typing the **provider name** (not `y`); consent per provider, replaced by the next, revocable by `ai revoke` (no terminal needed, it only restricts). Not on any surface. Limit written in the doc: an agent with a shell can run it under a pseudo-terminal, or just read the code and `curl` itself. (b) consent through the pilot route behind the presence window (ST-36's WebAuthn gesture), which an agent cannot satisfy; needs a pilot-only action and a panel, so it ships with the interface, later. (c) (a) plus a one-time code shown only on the terminal and also typed (does not stop a pty either).
- **Recommendation**: (a) now, as the sheet says, with the limit documented and the typed provider name as the cheap strengthening; (b) as a follow-up if you want the barrier to hold against agents with a shell. Honest framing: the barrier is aimed at the MCP surface, which has no shell.
- **Default taken**: (a). **Reversible**: (b) is additive.

## A-6 : Where the API key comes from
- **Question**: keyring, a file, or the environment.
- **Options**: (a) the vendor's usual variables, read at call time: `ANTHROPIC_API_KEY`, `OPENAI_API_KEY`, `MISTRAL_API_KEY`; never stored, never on a command line; (b) the system keychain (`keyring`: a dependency, not in the lock, needs a feature flag per ST-01 notes); (c) a 0600 file.
- **Recommendation**: (a): no dependency, what the vendors' own tools use, nothing for the tool to leak. A missing key is `NotConfigured` with the variable named. (b) when a story wants it (S6 proved the keychain is unreliable from background tasks anyway).
- **Default taken**: (a). **Reversible**: yes.

## A-7 : The delay (AMB-13, "too slow")
- **Question**: what is the delay past which a model is too slow.
- **Options**: (a) the caller passes `timeout_ms` (the port's parameter); the adapter caps it at 300 000 ms and the consumers default to 60 000 ms, the same for local and remote; (b) per provider (remote 30 s, local 120 s); (c) one global setting.
- **Recommendation**: (a): the port already carries the delay, the caller knows what it asks (a one-line summary and an invariant proposal differ); a local model on a laptop is slow on first load, so no shorter default for it. The consumers (ST-31, ST-32) own their numbers. AMB-13 is resolved as "the caller's, capped at 5 minutes".
- **Default taken**: (a). **Reversible**: yes.

## A-8 : Request, answer, and model names
- **Question**: the shape the port carries (`Value` in, `Value` out) and the models.
- **Options**: (a) request `{prompt, system?, max_tokens?}`, answer `{text}`; extra keys ignored so ST-31 can grow it; no model default: `--model` is required at `ai use`; a malformed request or an unusable provider answer is `Unreachable` (the port is frozen and has no "bad request"); (b) several messages and roles now; (c) default model ids baked in.
- **Recommendation**: (a): two consumers will say what they need; model ids age faster than the code (c); (b) is speculative. Cost of the `Unreachable` for a malformed answer: the message from `ai::error` cannot tell it from a network failure.
- **Default taken**: (a). **Reversible**: yes (add-only).

---

## Second pass (independent devil's advocate review, `05_da_review.md` F-15 to F-25)

### A-1, second pass
Default (a) stays, **on conditions**: `-q` first, a rebuilt child environment, `/usr/bin/curl` before `PATH` (F-16, F-23); no attacker text in the config, the body in a 0600 temporary file read with `data-binary = "@file"` and the key charset-restricted (F-15). Verified on curl 8.7.1: `~/.curlrc` is loaded with `--config -`; `data = "@path"` sends a file; an unknown `\c` drops the backslash. `ureq` is the stronger answer for secrets and parsing, and costs an amendment and ST-19's decision; if you would rather decide the client once for ST-30 and ST-19, pick (b) now. The `ureq` dependency count is unmeasured.

### A-4, second pass
Recommendation changed: store a **port**, not an endpoint URL; the host `127.0.0.1` is a constant in the code. This removes the URL parser, the `localhost` resolution and the IPv6 and backslash cases (F-18). Cost: no non-default loopback host. Answer (a) "by destination" still holds; only its mechanism changes.

### A-5, second pass
(a) still the default, but its stated limit is incomplete: a same-user process that can only write files (no shell, no pty) can forge `ai.json` and `ai-consent.json`, and `ARBITRE_AI_DIR` honoured in production lets the MCP client's own config redirect the directory (F-17). Recommended: `ARBITRE_AI_DIR` only under `test-actions`; owner and mode checks on read; the third limit written in AC-4.8 and the docs. Decide whether option (b) (pilot-route consent) must land **before ST-31**, because ST-31 is the first story where a forged consent sends code out; this story alone does not make the barrier hold against an agent in an editor with a write-file tool.

### A-6, second pass
(a) stays. The other vendors' keys must stay out of the child's environment and curl's own stderr must be discarded (F-16); key charset `[A-Za-z0-9._-]+` (F-15).

### Questions that changed in v3 (planner, after the second pass)
- **A-1**: default unchanged (curl), now **conditional** on F-15, F-16 and F-18, all applied in plan v3 (T-1 to T-3). `ponytail:` ceiling in `adapter.rs`: "secret transport through a child process; ureq via a foundation amendment if ST-19 needs a client". Hours went from 3.0 to 3.5.
- **A-4**: mechanism changed to a stored port on the constant host `127.0.0.1`; the question is the same (a destination rule, not a label), with the cost that a loopback server on another host, or IPv6-only, is out of scope.
- **A-5, now two questions**: (1) is the terminal consent enough, with its three written limits (shell, pty, same-user file write)? Default yes. (2) **must the pilot-route consent (option b) land before ST-31?** Default taken: **no**, ST-31 may open without it, because ST-31 sends code only on an explicit local command and the limits are documented. But ST-31 is the first story where a forged consent sends code out, so this is the last cheap moment to say yes. Yes adds a pilot-only action and a panel control (the interface part is yours, as in ST-27's A-5) and about 1 to 1.5 h before ST-31. Reversible both ways until ST-31 ships.
- **A-6**: unchanged, plus the key charset and the allow-listed child environment as conditions of the default.
- **New defaults without a question** (folded as specs): `ARBITRE_AI_DIR` is test-only; owner and mode checks on read; a catalogue-wide test that no action changes the device directory.
