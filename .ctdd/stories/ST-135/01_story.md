# ST-135: agents, launcher and process hardening

Chantier 4, epic E4.2. Audit 4.3.3. Independent of chantiers 1 and 2.

## Need
A launched session inherits the pilot's environment (`GH_TOKEN` and friends), a pilot message that begins with `-` is read as a flag by `claude --resume`, and a timeout kills only the direct child, leaving grandchildren.

## Verdicts
| Finding | Verdict | Evidence |
|---|---|---|
| env leak (`GH_TOKEN`) | confirmed | `crates/agents/src/adapters/claude_code.rs:38-53` `SCRUBBED` has one name (`ARBITRE_GOOGLE_CLIENT_SECRET`); every other variable is inherited |
| option injection in `launcher.rs` | partly false | the prompt follows `--` (`claude_code.rs:107-109`), `model` is validated to start alphanumeric (`role.rs:56-64`), `--name` is `valid_name`; `launcher.rs` itself builds no command (it is the port and the simulator) |
| option injection through the resume message | confirmed | `resume_args` (`claude_code.rs:114-118`) appends the message with no `--`, so a message `--help` is a flag |
| `exec.rs` kill without process group | false for the envelope, confirmed for the adapter | `agents_exec.rs:518` `spawn_envelope` uses `.process_group(0)`; `claude_code.rs:202-228` `run` spawns without it and `child.kill()` reaches the direct child only; `crates/agents/src/exec.rs` is a pure module with no process |

## Rules
**RG-135-1 Sensitive variables are not inherited.** A launched or resumed `claude` does not inherit any variable whose name contains `TOKEN`, `SECRET`, `PASSWORD`, `CREDENTIAL`, ends in `_KEY`, or is `GH_TOKEN`/`GITHUB_TOKEN`, except the keep list (`ANTHROPIC_API_KEY`, `CLAUDE_CODE_OAUTH_TOKEN`, `ARBITRE_SESSION_TOKEN`, which the launch spec sets itself).

**RG-135-2 A dash-led message is data.** `resume_args` puts `--` before a message that starts with `-`; any other message keeps today's vector.

**RG-135-3 A timeout kills the group.** `run` starts the child in its own process group and, past the limit, kills the whole group.

## Acceptance criteria
- AC-1 the three rules above on literal inputs; AC-2 `make agents` green; AC-3 the adapter test with a real grandchild passes on macOS and Linux.

## Dependencies
None. Dependency note: `libc` is already a workspace dependency, adding it to `crates/agents` is a foundation amendment (`CONTRIBUTING.md`): open question 3. The alternative, `std::os::unix::process::CommandExt::process_group` plus `kill -- -<pgid>` through `Command::new("kill")`, needs no dependency; T-3 uses that.
