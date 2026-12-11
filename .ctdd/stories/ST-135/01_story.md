# ST-135: agents, launcher and process hardening

Chantier 4, epic E4.2. Audit 4.3.3. Independent of chantiers 1 and 2.

## Need
A launched session inherits the pilot's environment (`GH_TOKEN` and friends), a pilot message that begins with `-` is read as a flag by `claude --resume`, and a launch or list that times out kills only the direct child, leaving what it forked.

## Verdicts
| Finding | Verdict | Evidence |
|---|---|---|
| env leak (`GH_TOKEN`) | confirmed | `crates/agents/src/adapters/claude_code.rs:46-55`: `SCRUBBED` has one name (`ARBITRE_GOOGLE_CLIENT_SECRET`), used by `scrub` at `:345` (launch) and `:377` (resume); every other variable is inherited |
| option injection in `launcher.rs` | partly false | the prompt follows `--` (`claude_code.rs:99-101`), `model` is validated to start alphanumeric (`role.rs`), `--name` is `valid_name`; `launcher.rs` builds no command |
| option injection through the resume message | confirmed | `resume_args` (`claude_code.rs:114-118`) appends the message with no `--` |
| `--` before the resume message is safe | not shown | `.ctdd/spikes/S7.md:108-119` only shows `--` after flags on a copy start, not a resume message: no evidence the tool takes it, so the message is prefixed with one space instead |
| kill without process group | false for the envelope, confirmed for the adapter | `agents_exec.rs:518` `.process_group(0)`; `claude_code.rs:202-236` `run` spawns without it and `child.kill()` (`:218`) reaches the direct child only; the drain threads (`:193-199`) then wait for the pipe that a forked child still holds |
| `libc` needed for the group kill | no | `crates/agents/src/lease.rs:174-187` already has `kill_args` and `signal` (`kill -SIG -- -pgid` through `Command::new("kill")`, never for `pgid <= 1`) and `:88` starts its group with `process_group(0)` |

## Rules
**RG-135-1 Sensitive variables are not inherited.** A launched or resumed `claude` inherits no variable whose name, compared case-insensitively, contains `TOKEN`, `SECRET`, `PASSWORD` or `CREDENTIAL`, or ends in `_KEY`, except the keep list `ANTHROPIC_API_KEY` and `CLAUDE_CODE_OAUTH_TOKEN`. `ARBITRE_SESSION_TOKEN` is not kept: a launch sets it itself through `spec.env`, applied after the scrub (`claude_code.rs:345-348`), and a resume sets none, so a resumed session must not inherit the pilot's. The removal list keeps the order of the environment it is given.

**RG-135-2 A dash-led message is data.** `resume_args` prefixes a message that starts with `-` with one space (`" --help"`); any other message and no message keep today's vector.

**RG-135-3 A timeout kills the group.** `run` starts the child in its own process group (`CommandExt::process_group(0)`) and, past the limit, signals `KILL` to the whole group through `lease::signal`, then reaps the child. No new dependency (`libc` stays out; pilot decision 2026-12-10).

## Acceptance criteria
- AC-1 the three rules on literal inputs; AC-2 `make agents` green; AC-3 the group-kill test with a real backgrounded grandchild passes on macOS and Linux and `run` returns within 3 s of the call.

## Notes
A timeout of `claude --bg` (`LAUNCH_TIMEOUT` 60 s) now also kills what `claude --bg` forked into the group: acceptable, the launch did not answer. A normal exit signals nothing, so a session that backgrounded itself survives. The group is no longer reached by a terminal Ctrl-C aimed at the pilot's process; `run` has its own timeout.

## Dependencies
None.
