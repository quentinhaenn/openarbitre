# S7 replay for ST-38a (2026-12-06)

Source: `.ctdd/spikes/S7.md` (spike branch `spike/s7`, written 2026-12-05 on Claude Code 2.1.337). Replay = read-only checks of the installed CLI, **no agent session launched** (the live contract run needs Quentin's accord: `arbitrations.md` A6).

## Result: **no change, `launch` holds, no re-plan (R-14 not triggered)**

Installed: `claude --version` = **2.1.337**, the version S7 measured. Checked with `claude --help`, `claude agents --help`, `claude stop|purge --help`, and `claude agents --json [--all]` on this machine (5 live entries, 42 with `--all`).

| Capability | S7 verdict | Replay check | Delta | Rule status in ST-38a |
|---|---|---|---|---|
| `launch` (cwd, model, effort, MCP, env, id) | GO, reservations | flags still present: `--bg`, `--model`, `--effort`, `--name`, `--mcp-config`, `--strict-mcp-config`, `--settings`, `--permission-mode`, `--tools`, `--setting-sources`, `--session-id`; `--bg --resume` still documented "same ID or a copy" | none | held. Reservations kept: `--bg` ignores `--session-id`; trust preflight; `--` before the prompt |
| `read_state` | GO, format not a contract | `claude agents --json [--all]` present, "for scripts"; entries seen carry `id, sessionId, name, cwd, kind, startedAt, state` (stopped jobs: no `status`) | none | held with the parse-failure rule: any unparsable or unknown value gives `inconnu` and a **watched** mark (RG-26.5) |
| permission wait | confirmed < 9 s (`waitingFor: "permission prompt"`) | not replayable without a live session | not re-measured | held on the S7 measurement; re-measured by the local contract test (A6) |
| `restrict` (sandbox) | GO, `/tmp` writable | `--settings` (sandbox key), `--permission-mode`, `--tools`, `--allowedTools`, `--disallowedTools`, `--restricted` still in `--help` | none | held; `/tmp` hole shown on the session card when the sandbox is on (accepted 2026-12-05) |
| `stop` | GO | `claude stop <id>` ("conversation is kept; resume with `claude attach <id>`"), `rm`, `purge [--dry-run] [path]` present | none | held |
| `resume` with link | GO, reservations | `--bg --resume <id>` documented as same id, or a copy "and says so" | none | **not built here** (ST-38b); listed as not offered in ST-38a |
| `send_reply` | reservation: no path to a running session | `claude agents --help` and `claude --help` show no send or inject command; `attach` and `logs` exist (interactive) | none | **not built here** (ST-38b); displayed as watched/not offered |
| `--permission-prompt-tool`, hook that answers a prompt | not exercised | no `--permission-prompt-tool` in `--help` | none | stays out of ST-38a (ST-38b candidate) |
| `model_effective` | print mode only (`init`, `modelUsage`); background: banner or transcript | `agents --json` entries carry no model field | none | `inconnu` for a background session (RG-26.3 allows it) |
| status freshness | tool writes `~/.claude/sessions/<pid>.json`; `agents --json` reads it | no timestamp in the JSON entries | none | observation age only (A4) |

## What this changes for the story
- Nothing in the plan: all rules requiring `launch`, `read_state`, `restrict`, `stop` are **held**; the rules needing `send_reply` and `resume` belong to ST-38b and show as watched until then.
- Two things S7 left to ST-38a are decided in `arbitrations.md`: setting sources of a launched session (A2) and the staleness the tool's own report can hide (A4).
