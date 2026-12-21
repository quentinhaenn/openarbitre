# ST-215: `claude_code::run` must not wait for a background holder of the pipes

Light cycle (`docs/decisions/light-cycle.md`): zone Std, no frozen contract, no authorization, presence or executor change. Design note: `03_design.md`.

## Need
After a normal exit, `run` joins the stdout/stderr drain threads without bound. A background process that inherited the pipes (the `claude` daemon after `claude --bg`) keeps them open, so `run` (hence `list`, `launch`, `resume`, `stop`) blocks forever. The daemon must never be killed.

## Acceptance criteria
1. With a fake executable that prints to stdout and stderr, backgrounds `sleep 30` on its stdio and exits 0, `run` returns `Ran::Done` in under 2 s with stdout and stderr verbatim.
2. The background process is still alive after `run` returns.
3. 20 consecutive calls leave the process thread count bounded (no reader thread, none leaked).
4. The child's stdout/stderr are files (0600, O_EXCL, `anvil-claude-run-<pid>-<n>-<out|err>`) unlinked right after opening: no entry in the temp root even while the child runs.
5. A timeout still kills the process group as today (`a_timeout_kills_the_grandchild_too`, unchanged).
6. Each stream is read up to its size observed after the main process exits (a descendant that keeps writing does not extend it); beyond the 1 MiB cap, or on a read error, the call is an error, never a silent truncation.
7. A fake daemon that survives and keeps writing neither blocks `run` nor dies.
8. No new dependency; callers (`list`, `launch`, `resume`, `stop`) unchanged.

## Tasks
- T-1: red tests (done in the story's session).
- T-2: `run` redirects stdout/stderr to unlinked 0600 files; no threads; remove `drain`.
- T-3: fstat-bounded read, 1 MiB cap, `Ran::Unreadable`, one new arm per caller.
- T-4: wrong case tried (restore the pipes, watch the tests fail) and local checks.
