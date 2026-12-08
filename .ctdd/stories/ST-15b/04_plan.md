# ST-15b: plan (task briefs)

Cycle: full, zone Full. One fresh agent per task, Sonnet (Opus only for the one devil's-advocate pass on this plan). Quiet outputs: `cargo test -q -p arbitre-calendar`, `-p arbitre-cli`, `-p arbitre-plan` as touched. Every write path is tested on a **recording transport** (no network): assert the exact requests sent, and zero requests for refused cases. Each task: a wrong case tried and said in the PR.

**Order and PRs.** PR A = T-1 to T-4 (calendar crate and adapter; needs only ST-15a PR 1, already merged). PR B = T-5, T-7, T-8 (action, button, contract; **needs ST-15a PR 2 and PR 3 and ST-14 on `main`**). T-6 (live checks) runs after PR A and before PR B's apply is ever used; it is a pilot gesture. Sizes: PR A M, PR B S to M, T-6 S.

### T-1 Transport verbs and JSON body
- Rules: RG-ST15B-3, 5 (requests), credential rule of ST-10 (no secret in argv).
- Files: `crates/calendar/src/http.rs`, tests in `crates/cli/tests/calendar.rs` (the curl config tests live there).
- Reuse: `Request`, the curl `--config -` stdin config; add `method: Method` (Get default, Post, Patch, Delete) and `json: Option<String>` beside `form`; `form` untouched for the token endpoint.
- Tests: a PATCH with a JSON body appears in the config with the content type; the bearer and body never in argv; a body with a character the config grammar cannot carry is `TransportError::Refused`, nothing sent (as for form values).

### T-2 Read the marker, stamp and attendees
- Rules: RG-ST15B-1 (own definition), 2.
- Files: `crates/calendar/src/events.rs`, `google.rs` (`FIELDS`).
- Reuse: `map_item`, `OWN_MARK`, `clean_title`, `calendar_events` paging; new const for the stamp property; `well_formed` key test shared with the sim of ST-15a (`crates/plan/src/agenda.rs` keeps its own copy: do not make calendar import plan; duplicate the 3-line check and test both against the same table of cases).
- Tests (`events.rs` pure): own event with key and stamp; stamp missing or garbled gives `written: None`; empty key, `2026-13-40/x`, `no-slash` are not own; an attendee other than self makes it foreign; the existing `own` flag behaviour for ST-10 stays identical for other consumers.

### T-3 Write client with the ownership guard
- Rules: RG-ST15B-1, 3, 4, 5, 6.
- Files: `crates/calendar/src/google.rs` (+ a small `eventid.rs` for the pure id), tests with the recording transport.
- Reuse: `access_token`, `call_status` (status beside the error), `CalError`, `pct`, the deadline budget; `Block`-like input as plain fields (no plan types in this crate).
- Pure first: `event_id(key)` base32hex lowercase, reversible, 5 to 1024 chars; tests: round trip, two keys never collide, `<date>/daily` and `<date>/<hex>` valid.
- Then `insert`, `patch`, `delete`, `get`; `sendUpdates=none` on every write; guard = `get` then own test before `patch`/`delete`; 409 flow of RG-ST15B-4; status mapping of RG-ST15B-6 (404/410 on delete is Ok).
- Wrong cases to try: guard skipped; 409 read as success; `sendUpdates` missing on `delete`; the body carrying a description.

### T-4 `GoogleAgenda` write side
- Rules: RG-ST15B-1 to 6 through the port; Q-2 (write calendar from the `employer` binding).
- Files: `crates/cli/src/wiring/calendar.rs` (replace the four `Refused` stubs; keep the "no account: `connected` false, writes `Refused`" behaviour), tests in the same file and `crates/cli/tests/calendar.rs`.
- Reuse: `Read`/`Binding` and the environment bindings (`calendar-environments.json` mirror), `error()` mapping, the existing `Agenda` impl shape; the `SimAgenda` conformance tests of ST-15a re-run against the Google adapter on the recording transport (same cases: foreign id refused, existing key refused, `end <= start` refused).
- Tests: the existing test asserting the four stubs are `Refused` is replaced by behaviour tests; with no write calendar, writes are `Refused`.

### T-5 Action `plan.calendar.sync` (needs ST-15a PR 2 and 3, ST-14)
- Rules: RG-ST15B-7, AC-1.1, 1.2, 3.2.
- Files: new `crates/plan/src/calendarsync.rs`, `lib.rs` (descriptor, dispatch, `pilot_only`/`mutating` for the apply branch only: if one descriptor cannot be split, declare two actions `plan.calendar.preview` (read) and `plan.calendar.apply` (pilot, mutating) instead; decide in the task and note it in the contract).
- Reuse: ST-15a `blocksync::sync`/`apply`, `reconcile`, `own_blocks`, pins; ST-14 `draw_days`; refusal style of `plan.day`; the injected `Agenda`.
- Tests on `SimAgenda`: preview writes nothing and lists the ops; apply twice, second gives zero; read failure writes nothing and returns the refusal; not connected gives `calendar_not_ready`; `apply` from a session is `not_pilot_action`.

### T-6 Live S3 checks (pilot gesture, `#[ignore = "live Google, ST-15b T-6"]`)
- Rules: the **(verify)** items of the specs and criteria 5 and 6 of S3 (R-4).
- Files: `crates/cli/tests/` live test next to `agents_*_live.rs`; results written into `docs/contract/ST-15b.md`.
- Checks, one scratch day, one block: (1) the client-chosen id is accepted; (2) re-insert of the same id after a delete answers 409 and the restore path works (RG-ST15B-4); (3) the private properties come back on read and are absent from a colleague's view; (4) summary, no description, no attendee, visible to a colleague as expected (screenshot or list, stored in the contract doc); (5) `sendUpdates=none` sends no mail; (6) `focusTime` accepted or refused on this account (answer for Q-1); (7) `calendar.events` scope suffices for get/insert/patch/delete. A failing item changes the specs before PR B, as ST-15a A-8 foresees.

### T-7 Interface button (Gen)
- Rules: RG-ST15B-7 (preview, then apply).
- Files: `crates/web/ui/src/screens/Today.tsx` and its test.
- Reuse: `post`, `useStore().can`, the Button pattern of the capacity controls; native elements; text equivalent for every state ("Preview calendar changes", "Write to calendar", counts line); disabled with the usual wording when the action is missing; colours only from `KIND` in `timeline.ts` (block tone).

### T-8 Contract text and local checks
- Files: `CONTRIBUTING.md` (add-only: action(s), refusal `calendar_not_ready`), `docs/glossary.md`, new `docs/contract/ST-15b.md` (marker, id derivation, live-check results).
- Checks before each push: `cargo fmt --check`, `cargo clippy -p <crate> --all-targets --all-features -- -D warnings`, `cargo test -q -p <crate> --all-features` for each touched crate, `npm test` for T-7; `arbitre diff summarize`; mutation suspended in v4.1 (catch-up at the sprint's end: this story's files are Full, 85%). Phase 8 review replaced by CI green (pilot decision 2026-12-08), wrong cases listed in each PR body; the first live apply only on the pilot's go.
