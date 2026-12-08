# ST-96 Setup sessions without permission prompts

Size M, zone Full (authorization; `agents_session.rs` is a Full path), full cycle. No contract change (no action, record, error id or frozen type).

## Need
Live test of "Set up this project" (ST-78), 2026-12-08:
1. The session runs `--permission-mode default`; each arbitre MCP call asks a permission only a terminal attach can answer, so the web UI cannot finish a setup.
2. 14 knowledge candidates were dropped as `kind_unknown`: the prompt never names the accepted kinds.
3. The agent called `arbitre.memory.project.list`, which a setup session may not call (`setup::ALLOWED` has `arbitre.project.list`): the prompt names no tool list, the agent guessed.

## Acceptance criteria
- AC-1: the settings file of a `setup` session carries `permissions.allow` naming exactly `mcp__arbitre__<action, dots as underscores>` for each action of `setup::ALLOWED` (6 entries); nothing else. A setup session launches with `--permission-mode dontAsk`; other roles unchanged.
- AC-2: the settings file of any other session has no `permissions` key (byte-for-byte what it is today).
- AC-3: the accepted knowledge kinds live in one constant used by the validation and by the prompt; the prompt lists them, with their class.
- AC-4: every `arbitre.`/`agents.` action named in the prompt is in `ALLOWED`; the prompt tells the agent not to list projects (its project is given).
- AC-5: server-side confinement is unchanged: `check_allowed` still refuses every other action (`setup_forbidden`).

## Out of scope
A change of `--permission-mode` for other roles; a wildcard (`mcp__arbitre__*`); any rule for Bash, Write, Edit or another server; a rule for other roles.
