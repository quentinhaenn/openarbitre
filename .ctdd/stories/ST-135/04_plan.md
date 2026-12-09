# ST-135: plan

Full cycle (executor surface). Owner writes the red tests; one fresh coder makes them green.

## T-1 Environment sanitiser
- Rules: RG-135-1
- Files: `crates/agents/src/adapters/claude_code.rs` (`scrub` becomes `scrub(cmd)` calling a pure `inherited_to_remove(vars)`), its tests
- Reuse: existing `scrub` and the `SCRUBBED` constant (replaced), `from_env`.
- Red tests (pure, no env mutation):
  - `removes_the_forge_and_cloud_credentials`: input `[("GH_TOKEN","x"),("GITHUB_TOKEN","y"),("AWS_SECRET_ACCESS_KEY","s"),("PATH","/bin"),("HOME","/h")]` gives `["GH_TOKEN","GITHUB_TOKEN","AWS_SECRET_ACCESS_KEY"]`.
  - `keeps_what_the_tool_needs`: `[("ANTHROPIC_API_KEY","k"),("CLAUDE_CODE_OAUTH_TOKEN","t"),("ARBITRE_SESSION_TOKEN","z")]` gives `[]`.
  - `still_removes_the_google_client_secret`: `[("ARBITRE_GOOGLE_CLIENT_SECRET","g")]` gives that name.
  - `matching_is_by_name_not_value`: `[("NOTE","TOKEN=abc")]` gives `[]`.
  - `a_name_ending_in_key_is_removed_but_not_one_containing_it`: `STRIPE_KEY` removed, `KEYBOARD` kept.

## T-2 Dash-led resume message
- Rules: RG-135-2
- Files: `claude_code.rs` (`resume_args`), tests
- Reuse: `launch_args` already uses `--` before the prompt (so the tool accepts it); a live check of `--resume` with `--` is a pilot gate before merge (open question).
- Red tests:
  - `a_dash_led_message_follows_a_double_dash`: `resume_args("abc", Some("--help")) == ["--bg","--resume","abc","--","--help"]`.
  - `an_ordinary_message_keeps_today_s_vector`: `resume_args("abc", Some("go")) == ["--bg","--resume","abc","go"]`.
  - `no_message_is_unchanged`: `["--bg","--resume","abc"]`.

## T-3 Process group kill
- Rules: RG-135-3
- Files: `claude_code.rs` (`run`), tests
- Reuse: `std::os::unix::process::CommandExt::process_group(0)` as `agents_exec.rs:518` does.
- Red test: `a_timeout_kills_the_grandchild_too`: `run` of `sh -c 'sleep 30 & echo $! > <pidfile>; wait'` with a 300 ms limit returns `Ran::TimedOut`; within 2 s `kill -0 <pid>` fails (process gone). Wrong case: kill only the child; the test must fail.

Closing line for epic E4.2: see ST-134's plan.
