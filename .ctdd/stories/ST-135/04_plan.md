# ST-135: plan

Full cycle (executor surface). Owner writes the red tests; one fresh coder makes them green without touching a test.

## T-1 Environment sanitiser
- Rules: RG-135-1
- Files: `crates/agents/src/adapters/claude_code.rs` (delete `SCRUBBED` `:46-47`; add `pub fn inherited_to_remove(vars: &[(&str, &str)]) -> Vec<String>` and `pub fn scrub_from(cmd, vars)`; `scrub(cmd)` keeps its signature and calls `scrub_from(cmd, std::env::vars())`), `crates/agents/tests/claude_code.rs` (delete `a_session_does_not_inherit_the_google_client_secret` `:44-53`, replaced by the tests below)
- Reuse: `scrub` and its two call sites (`:345`, `:377`) unchanged; `get_envs` technique of the deleted test for the wiring test.
- Red tests (literal inputs, no environment mutation), in `tests/claude_code.rs`:
  - `removes_the_forge_and_cloud_credentials`: `[("GH_TOKEN","x"),("GITHUB_TOKEN","y"),("AWS_SECRET_ACCESS_KEY","s"),("PATH","/bin"),("HOME","/h")]` gives `["GH_TOKEN","GITHUB_TOKEN","AWS_SECRET_ACCESS_KEY"]` (output order = input order).
  - `keeps_what_the_tool_needs`: `[("ANTHROPIC_API_KEY","k"),("CLAUDE_CODE_OAUTH_TOKEN","t")]` gives `[]`.
  - `the_session_token_is_not_kept`: `[("ARBITRE_SESSION_TOKEN","z")]` gives `["ARBITRE_SESSION_TOKEN"]`.
  - `still_removes_the_google_client_secret`: `[("ARBITRE_GOOGLE_CLIENT_SECRET","g")]` gives that name.
  - `matching_is_by_name_not_value`: `[("NOTE","TOKEN=abc")]` gives `[]`.
  - `a_name_ending_in_key_is_removed_but_not_one_containing_it`: `STRIPE_KEY` removed, `KEYBOARD` kept.
  - `the_name_is_compared_without_case`: `[("github_token","x")]` gives `["github_token"]`.
  - `scrub_from_marks_the_removals_on_the_command`: `scrub_from(&mut Command::new("claude"), [("GH_TOKEN","x"),("PATH","/bin")])`, then the `get_envs` entries with `None` are exactly `["GH_TOKEN"]`.

## T-2 Dash-led resume message
- Rules: RG-135-2
- Files: `claude_code.rs` (`resume_args` `:114-118`), `tests/claude_code.rs`
- Red tests:
  - `a_dash_led_message_is_prefixed_with_a_space`: `resume_args("abc", Some("--help")) == ["--bg","--resume","abc"," --help"]`; `Some("-x")` gives `" -x"`.
  - `an_ordinary_message_keeps_today_s_vector`: `Some("go")` gives `["--bg","--resume","abc","go"]`; `Some("")` gives `["--bg","--resume","abc",""]`.
  - `no_message_is_unchanged`: `None` gives `["--bg","--resume","abc"]`.
- A live check of the space-led message with `claude --bg --resume` is a pilot gate before merge, only if the pilot wants it (the unit result does not depend on it).

## T-3 Process group kill
- Rules: RG-135-3
- Files: `lease.rs` (`kill_args` `:174` and `signal` `:178` become `pub(crate)`), `claude_code.rs` (`run` `:202-236`: `cmd.process_group(0)` before the spawn; on timeout `signal("KILL", i64::from(child.id()))` then `child.kill()` and `wait`), in-crate `#[cfg(test)] mod tests` of `claude_code.rs` (`run` and `Ran` are private)
- Reuse: `lease::signal` (never signals `pgid <= 1`), `std::os::unix::process::CommandExt`.
- Red test `a_timeout_kills_the_grandchild_too`: `run` of `sh -c 'sleep 30 & echo $! > <pidfile>; wait'` with a 300 ms limit, pidfile in the test's own temp dir. Asserts: the result is `Ran::TimedOut`; `run` returned in under 3 s from the call (the backgrounded `sleep` holds the pipe, so without the group kill the drain threads block about 30 s); then within 2 s `kill -0 <pid>` fails. Passes on macOS and Linux (`sh`, `kill`).
- `lease.rs` keeps its own test (`a_group_id_below_two_is_never_signalled`).

## Checks before push
`cargo fmt --check`; `cargo clippy -p arbitre-agents --all-targets --all-features -- -D warnings`; `cargo test -p arbitre-agents --all-features -q` (`make agents`).

## Wrong case to try
T-3: replace `signal("KILL", pgid)` with `child.kill()` only: the test must fail on the 3 s bound. T-1: drop `_KEY` matching: the `STRIPE_KEY` test must fail.

## Coder
Fresh Haiku makes green, touches no test; the owner checks `git diff --name-only <start>..HEAD`. Closing line for epic E4.2: see ST-136's plan.
