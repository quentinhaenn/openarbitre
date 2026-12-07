# ST-79: Connect GitHub per environment

Full cycle, decided here (the light cycle excludes authorization: `docs/decisions/light-cycle.md`). Phase 1 only. Pilot's need, 2026-12-07.

## Cycle: full, and why

Size is M and zones are `Gen`/`Std`, but the login chosen decides which account merges pull requests (ST-53 merge guard; `prs.account.set` is a pilot-only action), and the story makes the server spawn a credential-bearing child (`gh auth login`) on that route. That is authorization-adjacent. In doubt, full (A-4).

## Need

Accounts come from the `gh` CLI (`gh auth token --user <login>`, `wiring/pulls.rs` `token_argv`; bound per environment by `prs.account.set`, stored in `prs/account/<environment>`, environments `employer` and `personal`, `wiring/prs.rs`). The pilot must run `gh auth login` by hand per account, then type the login in the Pull requests screen: confusing. Wanted: a "Connect GitHub" button per environment in Settings that runs gh's web/device login and maps the obtained login to that environment itself. No own OAuth app; no secret stored by OpenArbitre (the token stays in gh and the keychain).

## Running gh without a TTY (to verify by running it in phase 2, not guessed)

`gh auth login --web` prints a one-time code and waits for the browser. The server runs it as a child, reads its output for the code and the verification URL, shows both in the UI, waits for exit. To confirm: flags (`--hostname`, `--skip-ssh-key`, `--clipboard`), which stream carries the code, exit codes.

## Acceptance criteria

- AC-1 Button. Settings lists the two environments, each with the bound login (from `prs.account.list`) or "not connected", and a "Connect GitHub" button, a pilot action behind the Touch ID window.
- AC-2 Code shown. Starting it launches one `gh auth login --web` child (fixed argument vector, no shell, timeout 5 min); the UI shows the one-time code and the URL as soon as gh prints them. A second start while one runs is refused `login_running`.
- AC-3 Mapped. On exit 0, the login is the account that appeared (gh logins before and after, A-2), checked by `login_ok`, then bound through the existing `prs.account.set` path to the chosen environment. The UI shows "employer is <login>". No token is read, logged or stored by OpenArbitre in this flow.
- AC-4 Failures. Timeout, gh missing, non-zero exit, no new login, or a login already bound to the other environment (A-3): nothing bound, a refusal id and short reason shown; the child is killed on timeout and on server stop.
- AC-5 Wrong case. Output without a code line: refused `login_no_code` after 20 s; a login failing `login_ok`: refused, not bound.

## Tasks

- T-1 Pure parser: gh output -> `{code, url}`; login diff before/after. Unit tests with literal gh output fixtures.
- T-2 Actions `prs.account.connect` (start, pilot-only) and `prs.account.connect.status` (code, state), on the existing `Gh` runner (`wiring/pulls.rs`); binds through the `prs.account.set` code, not a second path.
- T-3 Settings UI: per-environment row, button, code display, status polling.

## Open questions for the pilot

- A-1 gh scopes: default gh's own (`repo`, `read:org`, `gist`); merge needs `repo`. Nothing more asked.
- A-2 Finding the new login: `gh auth status --json hosts` before and after, take the new one; on a re-login of a known account, take the active one. Default: yes.
- A-3 A login already bound to the other environment: default refuse (one account per environment, ST-53).
- A-4 Cycle: default full (above); light only if you judge the bind unchanged and the child launch outside authorization.
- A-5 Keep the manual "bind a login" field in Pull requests as a fallback? Default: keep.
- A-6 `github.com` only. Default: yes; Enterprise hostnames out of scope.

## Size and zones

Size M. Zones for phase 4: `crates/cli/src/wiring/prs.rs` (Gen in ST-53), `crates/cli/src/wiring/pulls.rs`; the new connect action `Full` if it lands next to the merge guard. `crates/web/ui` is not Rust.

## Pilot decisions (2026-12-07)

All open questions A-n: the proposed defaults are accepted.
A-4 settled: LIGHT cycle. The button only runs gh's web login and shows the login obtained; binding it to the environment goes through the existing pilot-only `prs.account.set` (Touch ID), unchanged. No change to authorization nor to the merge guard.
