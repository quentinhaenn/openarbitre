# ST-215: `claude_code::run` must not wait for a background holder of the pipes

Light cycle (`docs/decisions/light-cycle.md`): zone Std, no frozen contract, no authorization, presence or executor change. Design note: `03_design.md`.

## Need
After a normal exit, `run` joins the stdout/stderr drain threads without bound. A background process that inherited the pipes (the `claude` daemon after `claude --bg`) keeps them open, so `run` (hence `list`, `launch`, `resume`, `stop`) blocks forever. The daemon must never be killed.

## Acceptance criteria
1. With a fake executable that prints to stdout and stderr, backgrounds `sleep 30` on its stdio and exits 0, `run` returns `Ran::Done` in under 2 s with stdout and stderr verbatim.
2. The background process is still alive after `run` returns.
3. 20 consecutive calls leave the process thread count bounded (no reader thread, none leaked).
4. The child's stdout/stderr are files in a private directory (mode 0700, name `anvil-claude-run-<pid>-<n>`); the directory is gone after every call (Done, TimedOut, SpawnFailed, panic).
5. A timeout still kills the process group as today (`a_timeout_kills_the_grandchild_too`, unchanged).
6. Each captured stream is read up to a cap (see design note); beyond it the call is an error, never a silent truncation.
7. No new dependency; callers (`list`, `launch`, `resume`, `stop`) unchanged.

## Tasks
- T-1: red tests (done in the story's session).
- T-2: `run` redirects stdout/stderr to files in a private temp dir with a drop guard; no threads; remove `drain`.
- T-3: capped read and the over-cap outcome.
- T-4: wrong case tried (restore the pipes, watch the tests fail) and local checks.
