# Decision: Google calendar read (ST-10)

- Date: 2026-12-07 · Decided by Quentin (answers A-1 to A-9, `.ctdd/stories/ST-10/arbitrations.md`) · Code: `crates/calendar/`.

## Decision

- **Scope**: `openid email calendar.events.readonly`. Read only: a token that can write would sit in the keychain for nothing (writing is ST-14, a later consent).
- **HTTP**: the `curl` executable behind one `Transport` (`crates/calendar/src/http.rs`): fixed argv starting with `-q`, `--proto =https`, no redirect, scrubbed environment, secrets on stdin, a deadline, curl's stderr never surfaced. `Cargo.lock` has no HTTP client, TLS stack or async runtime; none is added. Upgrade path: a Rust client if `curl` is missing on a target (`Unreachable` names it).
- **Account**: the email of the `id_token` (checked for `aud` and `state`), stored as the account id; one account is read (the first stored).
- **Secrets**: the macOS login keychain through `keyring` (foundation amendment in `ST-01-dependencies.md`); other systems use 0600 files. Access goes through a deadline wrapper; `Debug` is redacted.
- **No title crosses the port**: `Event` has no title; `status` and `plan.day.timeline` never show one.
- **Timeline of Today**: the read action `plan.day.timeline` (events and own blocks as local minutes of the day) feeds the Calendar card; without the action the card stays greyed.

## Open until the pilot's gesture

- The keychain ACL measurement is partial (R-3 in `07_review.md`): `security find-generic-password -w` and a read from a rebuilt binary are not run. Result to record here after T-9; the `security-framework` fallback is neither triggered nor excluded.
- The real run (T-8, T-9) and the fixtures against a real calendar: `crates/calendar/tests/live.rs` (`#[ignore]`, ST-10 T-8).
