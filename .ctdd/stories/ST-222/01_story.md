# ST-222 - Tests never touch the login keychain

Light cycle, size S, zone Std.

## Need
Every recompiled `anvil` test binary became a new application in the ACL of the keychain item `anvil.calendar`, so each `cargo nextest run -p anvil` prompted the pilot. `wiring::calendar::store()` returned `Store::system`, the real keychain unless `ANVIL_CALENDAR_STORE=file`; unit tests reached it through `anvil_environment` and `agenda()`.

## Acceptance criteria
- AC-1: in a test build, `store()` is not the keychain backend (`st222_store_is_never_the_login_keychain`, red before the fix on macOS).
- AC-2: spawned binaries in `crates/cli/tests/support` get `ANVIL_CALENDAR_STORE=file` and no inherited `XDG_CONFIG_HOME`.
- AC-3: production unchanged: the served binary still uses the keychain.

## Tasks
- T-1: `Store::is_keychain` (read-only probe) in `crates/calendar/src/credential.rs`.
- T-2: `cfg(test)` guard in `store()`; support env in `cmd()`.
