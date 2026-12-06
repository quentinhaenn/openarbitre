# Architectural framing: ST-38a, Sessions

Sources: `02_specs.md`, `.ctdd/cadre/03_archi.md` ("Lancement d'une session", port `Launcher`, process table), `.ctdd/spikes/S7.md`, `s7_replay.md`, code at `7d54ff7`. Descriptive: the plan decides the how. (The `architecte` skill returned instructions only; applied by hand.)

## Codebase scope

| Module | Current role | Impact | Action |
|---|---|---|---|
| `crates/core` (`ports.rs`) | frozen contract: `Repo` already declares `worktree_add/remove/list` | consumed as is | none |
| `crates/sources/src/git.rs` | `Git` implements `head`, `tracked_clean`; worktree methods return `NOT_IMPLEMENTED, ST-38a` | real implementation | edit (`git worktree add -b`, `remove`, `list --porcelain`) |
| `crates/agents` | pure gesture rules, exec, lease, pilot, reply | session rules (pure) + `Launcher` port + `SimLauncher` + Claude Code adapter | new `session.rs` (pure), `launcher.rs` (port + sim), `adapters/claude_code.rs` |
| `crates/cli/src/wiring/agents*.rs` | `Module` impl, child files by `#[path]` | actions `agents.session.launch`, `.list`, `.stop`, `.refresh`; deposit identity | new child `agents_session.rs`; `#[path]` line + descriptors in `agents.rs`; deposit code in `agents.rs` reads the verified identity (`verified`, `depositor` words already exist) |
| `crates/cli/src/serve/refresh.rs` | 30 s source loop (ST-34/36) | its owner passes to lane A with ST-38a | one registration line for a second loop at `P_session` |
| `crates/agents/src/settings.rs` | `critical_targets`; `d_exec_secs` set by a pilot-only action (ST-37b) | `n_sessions`, `a_session_secs`, `default_sandbox` | add fields; one pilot-only action `agents.settings.session-limit` (no screen field) |

Tree:
```
crates/agents/src/{session.rs, launcher.rs, adapters/claude_code.rs}   new
crates/agents/tests/{session.rs, launcher.rs, claude_code.rs, fixtures/}  new (fixtures = recorded `agents --json`, launch stdout, refusal texts)
crates/sources/src/git.rs                                              edit
crates/cli/src/wiring/{agents.rs (edit), agents_session.rs (new)}
crates/cli/src/serve/refresh.rs                                        one line
```

## Existing patterns to follow
| Pattern | Where | Notes |
|---|---|---|
| Pure rules in `arbitre-agents`, thin wiring | ST-33, ST-37, ST-44 | `session.rs` pure; I/O only in the adapter and wiring |
| Child wiring file by `#[path]` | `agents_exec.rs`, `agents_pilot.rs` | same |
| Port + simulator inside the module crate | ADR in `03_archi.md` decision 11: "`Launcher` au module agents" | not in core (core is frozen) |
| One atomic `apply_items` | ST-33/37 | count + insert of a session in one apply (PROP-ST38a-2) |
| Fields canonical JSON, empty = absent, add-only | extension records | session record `agents/session/<id>` follows it |
| `std` only, argument vectors, never a shell | `Git`, `lease.rs` | adapter spawns `claude` with an argument vector; no new dependency |
| Error ids stable `snake_case`, add-only, in `CONTRIBUTING.md` | ST-33 | new ids from the spec; a docs line each |
| Conformance runs non-pilot actions with minimal input | ST-33 F-1 | `launch` and `stop` must refuse deterministically on minimal input (missing repo) before any process |
| Pilot-only marks by story | RG-25.12 | only `agents.settings.session-limit` is `pilot_only` here |

## Interfaces

Port `Launcher` (in `arbitre-agents`, boxed futures not needed: blocking calls under the action thread, as `lease.rs`):
```
capabilities() -> set of {Launch, ReadState, SendReply, Restrict, Stop, Resume}
launch(LaunchSpec{name, copy, model?, effort?, sandbox, settings_file, mcp_config, env, prompt?}) -> Result<ToolRef, LaunchError{Refused(reason), Untrusted, Other}>
read(timeout) -> Result<Vec<Observation{tool_ref, name, state_raw, waiting_for?, model?}>, ReadError>
stop(ToolRef) -> Result<(), _>
```
`send_reply`, `resume_link`: declared absent in ST-38a; ST-38b adds them (the trait grows additively). `SimLauncher`: scripted accept/refuse/untrusted/hang, scripted observations over a `Clock`.

Pure core of `session.rs`: `state_of(report, now, a_session)`, `map_observation(raw) -> (State, watched?)`, `check_start(capabilities, sandbox, live_count, n_sessions)`, `identify(claim, digests)`, `alert_transition(prev_state, new_state, already_alerted)`, `watched_rules(capabilities, flags)`.

Claude Code adapter (Gen): builds the argument vector `claude --bg --name oa-<session> [--model m] [--effort e] --strict-mcp-config --mcp-config <file> --settings <file> --setting-sources <A2> --permission-mode default -- <prompt>` in the copy; resolves the tool reference by `name` in `claude agents --json --all` (stdout line `backgrounded · <short> · <name>` is parsed only as a cross-check); reads with `claude agents --json --all` under `T_read`; stops with `claude stop <id>`. Maps `Workspace not trusted` to `Untrusted`.

## Process flow
```
CLI/MCP/PWA-less call: agents.session.launch
  -> pure checks -> ONE apply (count + insert record) -> Repo::worktree_add -> identity + settings file (0600)
  -> Launcher::launch (in the copy)  -> apply (tool_ref, watched)        refusal: undo copy + record
arbitre serve: loop every P_session -> agents.session.refresh
  -> Launcher::read(T_read) -> pure state/alert rules -> one apply of the changes only
deposit: ARBITRE_SESSION=<id> (core, opaque) + ARBITRE_SESSION_TOKEN (read by the wiring only) -> identify -> verified | identity_mismatch | unverified
```
No new process kind: the loop is a `serve` thread like `refresh.rs`; `launch` runs in the calling CLI/MCP process.

## DDD zones (C-TDD rigor)
| Component | Zone | Rigor |
|---|---|---|
| `session.rs` (state function, alert transition, start checks, identity, watched) | Core | Full |
| `launcher.rs` port + `SimLauncher` | Core (simulator is the oracle of PROP-ST38a-1/3) | Full for the port types, Std for the sim |
| `Git` worktree methods | Supporting | Std |
| `wiring/agents_session.rs`, deposit change | Supporting | Std |
| `adapters/claude_code.rs` | Generic | Gen: fixtures tests, not mutated; local live contract test |
| `serve/refresh.rs` line | Generic | Gen |

## Dependencies
Internal: `arbitre-core` (`Repo`, `Clock`, store), `arbitre-sources` is **not** a dependency of `arbitre-agents` (the CLI passes a `&dyn Repo`). External: `claude` CLI (R-14; high, formats non-contractual: recorded fixtures are the contract oracle), `git`. No new crate, no new dependency, no CI graph row.

## Constraints
- **Backward compatibility:** `verified` and `depositor` in deposit and gesture rows change from constant to computed; field names unchanged. Gestures deposited before keep "unverified".
- **Performance:** one `claude agents --json` per 10 s; a bounded run (`T_read` 8 s). Cost of the call is unmeasured (open point for the contract run).
- **Security:** token only in the 0600 settings file and the session environment, never on the command line (argv is visible to the same user in `ps`); digest stored; permission mode never bypass.
- **Bounded context:** no rule names a tool; the tool name is data. The launcher is the single door to `claude`.
- **Migration:** none (new keys only).

## Anti-patterns and debt that touch this story
| Item | Location | Impact | Recommendation |
|---|---|---|---|
| `Git` worktree methods stubbed | `git.rs:40` `ponytail:` | first real implementation, needs real-git tests | implement in this story |
| `serve/refresh.rs` loop is source-only, 30 s | `refresh.rs` | cannot serve a 30 s `A_session` | second loop beside it, one line, no change to the first |
| Deposit takes `ctx.caller` as an unchecked session | `agents.rs:350` | the verified branch must not break CLI deposits of sessions not started here | identity read before, fall back to current behaviour |
| `agents --json` format undocumented | tool | silent change would read as idle | parse failure = unknown + watched (INV-ST38a-1) |
