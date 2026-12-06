## ST-36: the stack on screen, the presence window and the go

The page shows the stack and one card per gesture; answers to an agent need a Touch ID presence window; a go runs through an ordered gate.

### Trade-offs (where)
- Pilot actions on their own route `POST /api/pilot/<action>` (`serve/routes.rs` `pilot_route`, `serve/gate.rs` `go`); strict origin in `expose::pilot_origin_ok`.
- Lock polled every 2 s only while a window is open (`serve/presence.rs` `watch`, `serve/lock.rs`); macOS only.
- Challenge spent when verified, valid or not (`webauthn.rs` `take`); a refused go after a good proof needs a new touch.
- Refresh loop 30 s: `source status`, then `source refresh` when `due` (`serve/refresh.rs`); the 10 s bound is the forge adapter timeout; a slow run is logged after it ends (spec amendment).
- Cards say first what is asked, on what, and what yes and no do (`crates/web/src/card.rs` `wording`), per Quentin's feedback; facts below in words.
- WebAuthn and POST in a few lines of inline JS (`browser.rs`) instead of many `web-sys` features.
- Why: `docs/decisions/ST-36-presence.md`.

### Wrong case tried
- `serve install` bootstrap retry set to one try: `a_bootstrap_refused_while_the_old_job_unloads_is_retried` fails
- lock read while closed (observe guard removed): `nothing_reads_the_lock_and_no_thread_runs_while_closed` fails
- fingerprint check removed: `a_changed_gesture_...`, `the_first_failing_check_wins` fail
- production delay `<` to `<=`: boundary test fails
- window re-read after forge read removed: `a_lock_during_the_forge_read...` fails
- window check removed from the gate: `the_first_failing_check_wins` fails
- refresh slow threshold `>=` to `>`; due check removed: both fail
- `go_plan` always Direct; blocked state never set; repo fallback removed: card tests fail
- (T-1 to T-3, T-9 earlier commits: see their commits)

### Found in Quentin's manual test, fixed
- The page read `plan.now` by GET; it writes (ST-06 announcement), so the server answered 405 and the page showed "does not understand". Now a POST (`browser.rs` `load`). Web tests run on canned answers, never the real server: gap noted for the catch-up.
- Re-running `serve install` while the agent runs failed with launchctl error 5 (bootout is asynchronous) and left serve stopped; bootstrap is now retried (`serve/agent.rs` `install`).

### Reported gaps
- No read action for the critical-target list; the settings screen replaces it whole.
- Drag and drop not built (move to place is).
- Mutation suspended; catch-up files in `07_review.md`.

### Manual check left for Quentin (Safari and Chrome, macOS)
1. `trunk build`, `arbitre serve install`, open `http://localhost:8406` (not 127.0.0.1).
2. Settings, Enrol this device (Touch ID). Banner disappears.
3. Open window (Touch ID): bar shows minutes left. Lock the screen, unlock: window stays closed.
4. Go on a plain gesture; on a production one (type the target; 30 s rule); on a critical one (a second touch).
5. Move a row; send back with a note.
