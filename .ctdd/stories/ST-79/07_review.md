# ST-79 review (phase 8)

Reviewer pass plus `ponytail:ponytail-review`, on `origin/main...st-79/connect-github`. Light cycle, binding through the unchanged pilot-only `prs.account.set`.

## Verdict: APPROVED (after the fixes below)

## Findings

- MAJOR (fixed) `gh auth login` makes the new account active in gh machine-wide, silently switching the pilot's active account. Now: the active login is read before the login (`gh auth status --json hosts`, already taken for A-2) and, after a successful login, `gh auth switch --hostname github.com --user <previous>` puts it back (flags checked with `gh auth switch --help`). Nothing active before: no switch. The login returned is computed before the restore.
- MAJOR (fixed) `prs.account.connection` is a read action (the catalog forbids `pilot_only` without `mutating`), so MCP listed it and an agent could read the device code, which lets someone finish a login into the pilot's gh. The web routes run reads as `UiUser`, MCP as `Assistant`: the action now refuses any author but `UiUser` with `pilot_only`. CONTRIBUTING line updated.
- MAJOR (fixed) `prs.account.connect` and `prs.account.connect.status` made `connect` both an action and a command group on the CLI: `prs account connect --help` exited 1 and failed three conformance checks (1/2, 5, 7). The read action is renamed `prs.account.connection` (the story sheet keeps the old name, `01_story.md` untouched).
- OK child safety: fixed argv, no shell, `GH_TOKEN`/`GITHUB_TOKEN`/`GH_ENTERPRISE_TOKEN` removed, stdin null, killed on timeout, no-code timeout and `Drop`, second start refused `login_running`; code and URL kept in memory only, never logged. URL parser accepts only `https://github.com/`.
- OK A-3 case-insensitive (`eq_ignore_ascii_case`, test with `Same-Login`/`same-login`); `prs.account.set` unchanged.
- OK UI: polling interval cleared on unmount and `env` reset on done/failed.
- Minor, not fixed: if the status read keeps failing (server down), the UI polls on every second until unmount; harmless, no loop on the server.
- Ponytail: lean already. Ship. (Restore helper is 9 lines, no new type.)

## Fixes after review

- `the_previously_active_account_is_put_back_after_a_login` and `nothing_is_switched_when_no_account_was_active` (`connect_tests.rs`, scripted fake gh now handles `auth switch`).
- `connect_status_and_its_one_time_code_are_for_the_interface_only` (`prs_tests.rs`: Assistant, CliUser, System refused; UiUser reads).
- Wrong case tried: restore disabled -> first test fails; author check disabled -> second fails; both back, all green.

## Checks

`cargo fmt --check`, `clippy -D warnings` clean; UI `npm test` and `npm run build` green, `crates/web/dist` unchanged.
