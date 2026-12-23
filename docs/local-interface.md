# The local interface

`anvil serve` listens on `127.0.0.1:8406` (`--port` changes it) and serves the PWA and a JSON API over the same catalogue as the CLI: `GET /api/<action>?input=<json>` for reads, `POST /api/<action>` for writes, `GET /api/actions`, `GET /api/changes?since=<n>`. It never creates the store; run any `anvil` command once first. Only the loopback address is bound; requests with a foreign `Host`, `Origin` or `Sec-Fetch-Site` are refused. Residual risk: a local process can still talk to it (no header cap, connection cap or read timeout in `tiny_http`). Design and thresholds: [docs/decisions/ST-35-serve.md](decisions/ST-35-serve.md).

On macOS, keep it running as a per-user launchd agent:

```sh
cargo build --release
bash scripts/sign.sh                   # signs target/release/anvil with the anvil-local identity
codesign -dv target/release/anvil      # check: Authority=anvil-local, not Signature=adhoc
codesign -dr - target/release/anvil    # check: designated => identifier "dev.anvil.anvil" ...
bash scripts/build-ui.sh               # builds the interface and runs `anvil serve install`
```

Deploy in exactly this order. An unsigned (ad-hoc) binary makes the keychain ask again at every build. Keep the `anvil-local` identity between builds, and sign only trusted builds meant for deployment. If `scripts/sign.sh` would create the identity (it prints "creating"), ask the pilot first; never change keychain-wide permissions.

**First update to a store with a place** (`.ctdd/stories/ST-243/step-0.md`), once, in the usual order above. The store only reads until it is taken over, so the `serve install` that `scripts/build-ui.sh` runs copies the page, then refuses with `store_is_copy` and exits non-zero, that once. Restart with `launchctl kickstart -k gui/$(id -u)/dev.anvil.serve` and take the store over at once in the page (Touch ID); this cancels the approvals not used yet. Agents already running are refused when they write until then.

`serve install` copies the interface next to the store (`<data>/web/`), writes `~/Library/LaunchAgents/dev.anvil.serve.plist` for the binary you ran it with (run it again after moving the binary) and loads it; `--port` and `--store` are recorded in it. Open `http://localhost:8406`: the page shows what waits for you and follows changes made from a terminal; it is installable (Dock icon) but has no offline mode. The agent restarts after a crash no sooner than every 30 seconds and not after a clean stop. Logs: `~/Library/Logs/anvil-serve.log`. Status: `launchctl print gui/$(id -u)/dev.anvil.serve`. Remove it with `anvil serve uninstall` (the store, the interface copy and the log stay).

## Presence window

Answers to an agent (go, send back, done, choose, settings) need an open presence window: a Touch ID proof at `http://localhost:8406` (not `127.0.0.1`: WebAuthn needs the host name). Enrol once from Settings, then "Open window". The window lasts 15 minutes (`anvil.presence_minutes`, 1 to 480), ends when the screen locks, and is never reopened by an unlock. A go on a critical target asks for a fresh touch; a production go also needs the target typed and 30 seconds since the command last changed. macOS only: elsewhere the window refuses to open. Why: [docs/decisions/ST-36-presence.md](decisions/ST-36-presence.md).

## Signing on macOS

A locally built binary is ad-hoc signed and changes identity at every build, so the keychain asks again for the calendar credential each time. `scripts/sign.sh` signs `target/release/anvil` as `dev.anvil.anvil` with a self-signed ECDSA P-384 identity, `anvil-local`, created in the login keychain on first run; allow once, and rebuilds keep it. Run it after each `cargo build --release`. macOS does not import Ed25519 or ML-DSA identities. A distributed binary would need an Apple Developer ID instead.
