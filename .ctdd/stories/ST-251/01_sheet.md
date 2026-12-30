# ST-251 · Run a real Mistral Vibe session from Anvil

Hand-run Full at 54b658d3. The pilot delegated technical decisions and reviews for this work on
2026-12-30 and allowed the repository's code, tests and docs to be sent to Mistral through Vibe
(no secrets, credentials, personal data, documents outside the repository, or real store content).

**Need.** `agents.session.launch` starts Claude Code only. The pilot wants to pick a Mistral model
and get a fresh session in its own working copy, with its mandate, its rights, its observed state,
its result and its consumption, without copying anything between terminals.

**Transport.** Headless `vibe -p`, not ACP: [decision](../../../docs/decisions/vibe-headless.md).

## Rules

- RG-1 Provider. `provider::provider_of(model)` is `Vibe` for a model that starts with `mistral-`,
  else `ClaudeCode`. `adapters::providers::Providers` implements `Launcher` over both tools: `launch`
  goes by `spec.model`, `stop`, `resume`, `effective_model`, `last_sign`, `limit_event` and `report` by
  reference (`vibe-` prefix), `read` is the union and fails when either read fails. A refused or failed
  launch never falls back to the other tool. `capabilities` are Claude Code's; Vibe refuses by itself
  what it lacks.
- RG-2 Choice. `agents.session.launch` takes an optional `model`; with `effort` it overrides the role's
  declaration for this launch (`ModelSource::Launch`, word `launch`). Without it nothing changes. The
  session record's `tool` is `vibe` or `claude`. The Claude quota gate does not hold a launch whose
  explicit or declared model is Vibe's: that model is known before the gate, only the router's choice comes after.
  An agent session may name a `mistral-` model only (no paid call by default); a Claude model named by an
  agent is refused `model_reserved`: the declaration and the router keep that choice for the pilot.
- RG-3 Launch. Files of a session live in `<data>/sessions/<id>/vibe/` (0700; files 0600), created
  once: a second launch of the same id is refused and starts nothing. The process is detached, in its
  own group, holds the kernel lease on `run.log` (`lease::take`, `Taken::launch`), and is reaped by its
  parent when the parent lives. `state.json` is written before the start (a crash in between leaves a
  known session) and again with the group id. Any error once the process is started is `Unconfirmed`,
  never `Refused`: the record and files stay. The reference is `vibe-<id>` (`<id>` = `spec.name` without
  `an-`), given both as `tool_ref` and `session_id` of the observation; Vibe's own UUID stays in
  `state.json`. `read` lists the directories of `<data>/sessions` that hold `vibe/state.json`, ended ones
  included, with `name = spec.name`, so that the existing reconciliation adopts a session whose launch was
  cut. `release_session` refuses while `run.log` is held.
- RG-4 Command. `--session-id <uuid v4>`, `--model`, `--thinking <effort>` for a first run, `--resume <uuid>`
  alone for the next ones (Vibe keeps both); then `--approval-policy <policy>`, `--enabled-tools <name>` per tool,
  `--workdir <copy>`, `--trust`, `--output streaming`, `--output-dir <run dir>`, `--prompt-file`,
  `--time-limit 3600`, `--max-tokens 20000000` (cumulative, cache reads included), `--max-price <spec.max_budget_usd, default 0>` (0 stops
  the run at the first call that costs money; subscription calls count 0).
  The mandate starts with the absolute working copy and says a denied call cannot be approved;
  `mcp__anvil__` reads `mcp_anvil.` in it.
- RG-5 Rights, fail closed. Approval policy `accept-edits`, or `ask` without the edit tools when
  `spec.read_only` (roles `devil-advocate`, `reviewer`, `orchestrator`, `my-agent`:
  `card::read_only`). Headless Vibe denies whatever would need an approval. Tools are a closed list (`--enabled-tools`):
  `read_file`, `bash`, `todo`, `anvil_*`, plus `write_file` and `edit` unless read-only. Bash runs a
  fixed prefix list (read, git read, checks; git add/commit/mv/rm and mkdir unless read-only), each git
  prefix also as `git -C <copy> …`. The session's `settings.json` gives the rest: each `mcp__anvil__X`
  becomes `anvil_X = always`, each `Bash(P:*)` denial becomes the prefix `P`; `git push` is always denied.
  Settings travel in the environment, in the forms tried against Vibe 3.2.7: `VIBE_TOOLS` =
  `{"bash":{"allowlist":[…],"allowlist_extra":[],"denylist":[…]},"anvil_X":{"permission":"always"}}`,
  `VIBE_OUTSIDE_WORKDIR=deny`, and `false` for `VIBE_ENABLE_CONNECTORS`, `VIBE_ENABLE_SUBAGENTS`,
  `VIBE_ENABLE_TELEMETRY`, `VIBE_ENABLE_UPDATE_CHECKS`, `VIBE_HEADLESS_KEEP_PROCESSES`,
  `VIBE_INCLUDE_COMMIT_SIGNATURE`.
  Refused before any start: `spec.sandbox`, `spec.tools` (confined roles), a copy holding `.vibe`.
- RG-6 Environment. Only a fixed list of variables passes (home, path, locale, shell, cargo homes,
  proxies, certificates), then the `VIBE_*` settings. No token of the caller. The session identity
  is read from `mcp.json` and given to the Anvil tool server; `settings.json` is read for its permissions
  only. The session's own commands can read it from the tool's environment, as with Claude Code.
- RG-7 End of a run, `provider::RunEnd`, from the lease and this run's `export.json`:

  | Fact | End | Session state |
  |---|---|---|
  | lease held (even with an export: something still runs) | `working` | active |
  | `finished`, exit 0, no error, same session | `finished` | inactive |
  | stopped by Anvil, `terminated`, `aborted` | `interrupted` | stopped |
  | `turn_limit`, `token_limit`, `price_limit`, `deadline`, `length` | `budget` | stopped |
  | any other end with error code `usage_limit` or `model_billing_denied` | `quota` | stopped |
  | `usage_error`, `config_error`, `infrastructure_failure`, `refusal` | `failed` | stopped |
  | lease free and no readable export, another session's, an unknown word | `undetermined` | unknown |

  Observation words: `working` status `busy`, `finished` status `idle`, `interrupted`, `budget`, `quota` and
  `failed` state `failed` (`stopped` after a stop by Anvil), `undetermined` status `undetermined`.
  `agents.session.list` gives `run <end>` as `alert` for `budget`, `quota`, `failed` and `undetermined`.

  A finished run says nothing of the mandate: `agents.session.result` says apart whether the session
  handed something over.
- RG-8 Report. `Launcher::report(ref)` gives `RunReport { end, detail, answer, model, runs, tokens,
  cost_usd, ran_ms, denied }`: last assistant message, sums over the session's runs — consumption counts
  every readable export of the session, whatever its end word —, absent stays absent
  (`None`, never 0); `denied` holds only the warnings that start with `Tool call denied`; `answer` is the last
  run's. Default for a launcher without reports: `Read::Unread`.
- RG-9 Stop. `SIGTERM` to the group, grace, `SIGKILL` (`lease::stop_group`), never on a free lease;
  an error when the lease is held and no group id was written;
  then the session reads `stopped`. A group that survives is an error. Stopping an undetermined session
  settles it.
- RG-10 Resume. Same conversation, copy, model and rights, new run directory; refused while the lease is
  held (`lease::take` comes first and decides). Before the start, `state.json` already names
  the new run with no group id, and is written again with the group id after it: a resume cut in between
  reads `undetermined`, never the previous run's end, and never signals the previous group. The next run's end replaces the previous one; consumption adds up.
- RG-11 Result. `agents.session.result {id}` (read only): `id`, `tool`, `end`, `detail`, `answer`,
  `model`, `runs`, `tokens_in`, `tokens_out`, `tokens_cached`, `cost_usd` (text), `ran_ms`, `denied`,
  `handed_over`, `copy`, `branch`, `base`, `head`, `clean`. Absent facts are absent. For a tool without
  reports `end` is `unread`. `agents.session.list` rows gain `run_end` (empty when unread).

Out of scope: chaining phases (ST-252), routing and stored consumption history (ST-253), a dedicated
Vibe home, confined roles, projects whose checks are not in the prefix list.

## Tasks

- T-1 `provider.rs` (RG-1, 7, 8 types), `ModelSource::Launch` (`role.rs`), `Launcher::report`, `LaunchSpec::read_only`, `card::read_only`.
- T-2 `adapters/vibe.rs`: command, rights, environment (pure functions), export reading, launcher.
- T-3 `adapters/providers.rs`.
- T-4 Wiring: `Agents::new`, `model` input, `tool`, quota gate, `agents.session.result`, `run_end`.
- T-5 Contract and decision documents; live test against the real tool, ignored by default.
