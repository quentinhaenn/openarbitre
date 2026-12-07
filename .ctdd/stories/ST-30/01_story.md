# Requirements: ST-30, multi-provider AI adapter

Epic 3, story 10 (`.ctdd/cadre/04_plan.md`, "Plan v4.3: by epics", Full, about 2.5 h). Sources: `.ctdd/cadre/history/04_plan_v3.md` § ST-30 (zone Gen for the contract, Supporting / Std for the degradation, **consent Supporting / Full**; size M; AMB-13 left to the cycle); `.ctdd/cadre/01_story.md` US-4 (AC-4.2 to 4.4); `.ctdd/cadre/02_specs.md` RG-4.2 to RG-4.5, INV-16, INV-17, PROP-8, PROP-9, PROP-2, CONFLIT-16, AMB-13; `.ctdd/cadre/05_da_review.md` F-41 and F-49 (the local exemption and the pseudo-terminal limit, both addressed here); `.ctdd/stories/ST-04/` (the frozen `Ai` port, RG-ST04-3.5; `requires_network` kind `ai`; the observer).

Names follow the `CONTRIBUTING.md` glossary. The sheet writes `Ia`, `NonConfiguré`, `ia consentir`: the code has `arbitre_core::Ai`, `AiError::NotConfigured`; the subcommand is named in English (arbitrations A-3). New terms: **provider** (one of `claude`, `gpt`, `mistral`, `local`), **remote provider** (any but `local`), **consent** (the maintainer's recorded agreement that code leaves for one named remote provider, kept on the device), **device settings** (which provider and model this device uses, kept next to the consent).

## Context

The `Ai` port exists since ST-04 (`crates/core/src/ai.rs`): one structured request, one structured answer, four errors; `Context.ai` is `None` on every surface today (`crates/cli/src/call.rs`). Nothing consumes it before ST-31 (AI-proposed decisions) and ST-32 (candidate invariants). This story makes the port **real behind one setting**, and makes the consent rule hold **before** any consumer exists: with a remote provider, source code goes to a third party (CONFLIT-16), so only the maintainer at a terminal may allow it, never an assistant connected to the MCP server (R-13, F-32).

Not a core change: `arbitre-core` is frozen and untouched. New crate `arbitre-ai` (its edge, `arbitre-ai` depends on `arbitre-core` only, is already allowed in `scripts/lib/graph.py`: no `scripts/` change, no `ci-change` label), one wiring file `crates/cli/src/wiring/ai.rs`, one out-of-catalogue first word `ai` (like `mcp`, `serve`, `status-line`). **No new dependency** in the default plan (arbitrations A-1: no HTTP client is in `Cargo.lock`; the default calls the system `curl`, as `arbitre-sources` calls `git` and `gh`).

Size M. Without value alone (first consumer ST-31). Zones: consent and the local rule Full, the rest Std (`zones.toml`). Full cycle: consent is a security subject.

## User Stories

### US-1: choose a provider with one setting
**As** the maintainer, **I want** one setting to pick Claude, GPT, Mistral or a local model, **so that** I am not tied to one vendor (US-4, AC-4.2, AC-4.3).
- [ ] AC-1.1: the four providers `claude`, `gpt`, `mistral`, `local` are selectable (INV-16); any other name is refused with the list.
- [ ] AC-1.2: `arbitre ai use <provider> --model <id>` writes the device settings; switching provider changes nothing else: the store, the catalogue and every action's result are identical (PROP-8, AC-4.3).
- [ ] AC-1.3: `arbitre ai use` with no argument prints the settings and the consent state, and writes nothing.
- [ ] AC-1.4: the setting is **not** a catalogue action: it is on no surface but the terminal; an assistant cannot change it (F-41).

### US-2: without a provider nothing breaks
- [ ] AC-2.1: no settings file, no consent, no key, or `curl` missing: every action that does not need an AI behaves as before, byte for byte (INV-17, AC-4.4); one that needs it fails with `ai_not_configured` and nothing else is affected.
- [ ] AC-2.2: nothing calls a provider by itself: no call at start-up, `module list`, `tools/list` or any action that does not declare `ai` (PROP-2, RG-1.2, "on solicitation only").

### US-3: failures are explicit and local to the dependent function
- [ ] AC-3.1: unreachable (no route, refused connection, unusable answer), key refused (HTTP 401 or 403), slow (past the timeout) each map to the matching `AiError` (`Unreachable`, `KeyRefused`, `Timeout`); the dependent action fails, nothing is written (PROP-9, RG-4.5).
- [ ] AC-3.2: the delay is the caller's `timeout_ms`, capped; a call past it ends with `Timeout`, never hangs (AMB-13, arbitrations A-7).

### US-4: consent before code leaves (CONFLIT-16)
**As** the maintainer, **I want** a remote provider unusable until I have agreed, at a terminal, for that provider, **so that** no assistant can send my code to a third party.
- [ ] AC-4.1: `arbitre ai consent <provider>` (remote providers only) runs **only on an interactive terminal** (standard input and standard error are terminals); otherwise it refuses with exit 1 and writes nothing.
- [ ] AC-4.2: it prints the CONFLIT-16 warning (source code, excerpts of diffs, will be sent to that provider's service, on explicit commands only; names the provider and its host) and writes the consent **only if the typed answer is exactly the provider name**; anything else writes nothing.
- [ ] AC-4.3: the consent names **one** provider and lives on the device **outside the Store** (a file; never synced, never written by an action). Consent for `claude` does not allow `gpt`: switching needs a new consent; a new consent replaces the old.
- [ ] AC-4.4: without a consent naming the configured provider, a remote provider is `AiError::NotConfigured` **before any connection** (zero network attempts, PROP-2 observer), whatever the surface: CLI, MCP, serve.
- [ ] AC-4.5: `local` needs no consent. "Local" is a **destination**, not a label (F-41, F-18): the only configurable thing is a port, and the host is the constant `127.0.0.1` in the code. No URL is stored or parsed; no host from a file or a flag reaches `curl`.
- [ ] AC-4.6: `arbitre ai revoke` deletes the consent (no terminal needed: it only restricts); the next call is `NotConfigured`.
- [ ] AC-4.7: `ai` is absent from the MCP tool list and from the catalogue (INV-ST30-1).
- [ ] AC-4.8: the consent's limits are written in the doc, three of them: an agent with a shell can read your code and run `curl` itself; it can drive a pseudo-terminal (F-49); and **any process of your own account that can write a file (an editor agent with a write tool, a script) can write `ai.json` and `ai-consent.json` by hand** (F-17). The sentence: "the consent file protects against the MCP surface and against a mistaken call, not against a process of your own account." Mitigations: files are read only if owned by the current user and not group- or world-writable, and `ARBITRE_AI_DIR` is honoured only in test builds.
- [ ] AC-4.9: no action of the catalogue, on any surface, changes the device directory (INV-ST30-3), proved by a test over the whole catalogue.

## Global business rules
- The consent is read at **every call**, never cached: revoking takes effect at once.
- A key is read from an environment variable, never stored by the tool, never put on a command line.
- Remote endpoints are fixed in the code; `local` has one configurable value, a port, on the constant host `127.0.0.1`.
- No attacker-controlled byte reaches curl's option parser: the request body goes in a private temporary file, the key is charset-restricted.
- No automatic call: the adapter is built per action call and does nothing until `complete` is called.

## Out of scope (named follow-ups)
1. The actions that use the AI (ST-31 proposals, ST-32 invariants): they declare `requires_network: ai` and call `ctx.ai`.
2. A pilot-route consent behind the presence window (ST-36's gesture) instead of the terminal: option b of A-5.
3. An in-process HTTP client (`ureq` / `reqwest`): needed anyway by the relay (ST-19, port `Transport`); the wire layer here does not change when it lands (A-1).
4. Streaming, tool use, token accounting, several providers at once, a custom remote endpoint (Azure, a proxy), a local server on another host or IPv6 only: none asked.
5. Windows (the store has no default location there either).

## Hypotheses
- H-1: `curl` is on the PATH of the maintainer's machine (macOS and Linux ship it). Absent: `ai use` says so and calls are `Unreachable`.
- H-2: the four providers speak two wire formats: Anthropic Messages (`claude`) and OpenAI-style chat completions (`gpt`, `mistral`, and the local servers: Ollama, llama.cpp, LM Studio). To be confirmed by one hand-run live test (DA F-13).
- H-3: one maintainer per device; one provider at a time.

## Arbitrations
See `arbitrations.md` (A-1 to A-8). Defaults taken, pending Quentin.
