# ST-84: Environments page (Settings > Environments), v1

Full cycle (`CONTRIBUTING.md`, `docs/decisions/light-cycle.md`): it adds to the frozen contract (add-only) and stores per-environment credentials (Google OAuth refresh tokens: authorization-adjacent). Phases 1 to 4 in one sheet, as ST-78 did. Builds on PR #310 (train/b: ST-79 Connect GitHub per environment, ST-10 Google calendar read + Today timeline). Sources read: `Settings.tsx` (`GitHub()`), `wiring/prs.rs`, `wiring/connect.rs`, `crates/calendar` (`oauth.rs` PKCE + state, `credential.rs`, `google.rs`, `events.rs`), `wiring/calendar.rs`, `calendar_cmd.rs`, `modules.rs`, `plan` (`dayplan.rs`, `agenda.rs`), `wiring/arbitre_project.rs`, `.ctdd/stories/ST-86/01_story.md` (origin/st-86/pr1).

## 1. Story

**Need.** What belongs to an environment (`employer`, `personal`) is scattered: the GitHub login is in Settings > GitHub (ST-79), the calendar is a CLI-only command (`arbitre calendar connect --client-id`) bound to "the first account", the capacity is one global number (`plan.capacity.set`). A day holds both worlds (e.g. 8 h work + 4 h personal). The pilot wants one page, one card per environment.

**Gives the pilot.** Settings > Environments: GitHub account (the ST-79 connect UI, moved), a Connect Google button, the calendar(s) read, the arbitration capacity in hours per day. Event titles reach the planning agent.

**Out of scope.** Calendar write (ST-15b); a verified Google client injected at build time (option A, later); a third environment; per-environment capacity inside the roadmap forecast (ST-86 PR 3 reads what PR 2 here stores); typing the client id in the page (A-3); GitHub Enterprise hostnames (ST-79).

**Frozen contract.** Add-only; every item is in section 4, written into `CONTRIBUTING.md` and `docs/glossary.md` by T-4 and T-8.

## 2. Arbitrations (pilot, Quentin, 2026-12-07)

- One Settings > Environments page. Per environment: GitHub account (ST-79 connect UI moved there), Connect Google button (OAuth Desktop client, scope `https://www.googleapis.com/auth/calendar.events` only, no readonly scope), calendar(s) to read, arbitration capacity (hours per day per environment; a day can hold 8 h work + 4 h personal).
- Event titles flow everywhere, AI included (precious context for the planning agent).
- The Google client id and secret are never committed to the repo. Personal client now; a verified client injected at build time later (option A, out of scope).
- Calendar write is ST-15b, out of scope.
- ST-86 decided: capacity per environment lives in the plan module as an add-only `environment` field on `plan.capacity.set` / `show`; the page is ST-84's.

**Open questions, each with a reversible default** (they hold unless the pilot answers otherwise at the review).
- **A-1 Calendar list vs the one scope.** `calendar.events` alone probably cannot call `calendarList.list` (that endpoint asks for `calendar`, `calendar.readonly` or a `calendar.calendarlist*` scope; to confirm by a live call in T-1, not guessed). Default: no list; the pilot types calendar ids (the account's own calendar `primary` is the default). If the live call shows listing works, T-1 records it and the page offers a list. No scope is added without the pilot.
- **A-2 Identity scopes stay.** `SCOPE` becomes `openid email https://www.googleapis.com/auth/calendar.events`: `openid email` identify the account (ST-10 A-2), they are not calendar scopes. Existing refresh tokens (readonly) keep reading; no forced reconnect.
- **A-3 Where the client comes from.** `<config_dir>/openarbitre/google-client.json` (`{client_id, client_secret?}`, ignored unless mode 0600) or the env vars `ARBITRE_GOOGLE_CLIENT_ID` / `_SECRET` (env wins). None: `calendar_client_missing`, the hint names the path. No input in the page (a secret typed in a browser form). Option A later adds a build-time default behind the same lookup.
- **A-4 One Google account per environment, one environment per account.** As ST-79 A-3: connecting an account already bound to the other environment is refused `calendar_other_environment`, nothing stored.
- **A-5 Existing single account.** An account in the credential index with no binding is read as bound to `employer` (what the first-account rule did) and shown "bound to employer by default". No migration write.
- **A-6 Day capacity.** `plan.day` and the arbitration use the **sum** of the environments' capacities when no `environment` is asked. `personal` unset counts 0, so a pilot with one capacity set sees no change. Per-environment net-of-events planning is ST-86.
- **A-7 Who delivers the plan field.** `environment` on `plan.capacity.*` is delivered here (PR 2) because the page needs it first; ST-86 only reads it. If ST-86 PR 3 lands it first, T-5 here shrinks to the tests.
- **A-8 Private events.** Titles flow as the calendar gives them. Google returns no summary for an event the account may not see: the title is then empty, shown `(no title)`. No further filter; a per-environment "hide titles from agents" switch is a follow-up, not built.
- **A-9 Capacity unit.** Stored in minutes (as today), typed and shown in hours with 0.25 steps (0.25 to 24); `0` is refused on the default (as today).
- **A-10 Agenda rebuild.** The union agenda is built at server start (as `modules.rs` builds it today); connecting or binding a calendar needs a restart to feed `plan`, said on the page. T-3 may rebuild per call instead if it does not change `modules.rs`'s shape.

## 3. Specs

Rule id `RG-84-n`; each acceptance criterion (AC) is a test with literal expected values.

**RG-84-1 One Google credential per environment, consent scoped to events.**
- `oauth::SCOPE` = `openid email https://www.googleapis.com/auth/calendar.events`. The consent URL (PKCE S256 + `state`, unchanged) carries it; no `readonly` string remains in the crate.
- New foundation actions (wiring `arbitre_environment.rs`): `arbitre.calendar.connect` `{environment}` (`pilot_only`) runs `oauth::connect` on a thread (one at a time, killed with the server, 180 s `WAIT`; the `connect.rs` model); `arbitre.calendar.connection` (`pilot_only`, read through the pilot route: it exposes the consent URL) returns `{state: none|running|done|failed, environment, url?, account?, refusal?, reason?}`; `arbitre.calendar.disconnect` `{environment}` (`pilot_only`) revokes, deletes the credential, clears the binding.
- Client lookup per A-3. The consent URL is in `url` and the server also opens it (`ARBITRE_OPEN`, as `calendar_cmd`).
- Binding record `arbitre/environment/<environment>` (`account`, `calendars`), written only when A-4 holds.
- AC: `SCOPE` equals the literal above (test on the string and on the built URL); connect `employer` with a simulated transport stores one credential and binds `employer` to `a@example.com`; connect `personal` with the same account: `calendar_other_environment`, one entry in the credential index, `personal` unbound; a second connect while running: `calendar_connect_running`; no client configured: `calendar_client_missing`; a client file with mode 0644: `calendar_client_missing` (not read); a callback with a wrong `state`: nothing stored (existing oauth test kept); `disconnect` leaves no credential and no binding, twice is idempotent; a session caller of `connect`, `connection`, `disconnect`: refused `pilot_only`; the serialized output of `connection` holds no token, client secret or code.

**RG-84-2 Calendars read per environment, titles kept.**
- `arbitre.environment.calendars.set` `{environment, calendars: [id]}` (`pilot_only`): 1 to 10 ids, each 1 to 254 characters of `[A-Za-z0-9._%+@#-]` (or `primary`); stored in the binding; no account bound: `environment_unbound`; a bad id: `calendar_invalid`. Default list `["primary"]`.
- `Google::events` reads each selected calendar of its account (`calendars/<pct id>/events`), merges and dedups by `(calendar, id)`. `FIELDS` adds `summary`; `CalEvent` and `plan::Event` gain `title` (control characters stripped, 200 characters at most, empty when Google sends none). The agenda handed to `plan` is the union over the bound environments; a failing environment degrades alone (the others still answer).
- `arbitre.environment.show` (read, open): one row per environment `{environment, account?, calendars, connected}`; `connected` = a credential exists on this device (the binding syncs, the keychain does not).
- AC: `calendars.set` with `["primary","team@x.com"]` then `show` returns both; 11 ids: `calendar_invalid`; `["a b"]`: `calendar_invalid`; unbound environment: `environment_unbound`; two calendars with one event each give 2 events, the same event id in both calendars gives 2; an event with summary `Dentist` has title `Dentist`, one without summary has `""`; a 300-character summary is cut to 200; `employer` failing and `personal` answering: the union holds the personal events and no error; the URL for id `team@x.com` holds `team%40x.com`.

**RG-84-3 Titles flow, AI included.**
- `plan.day.timeline` events gain `title` (add-only; the ST-10 line "no title" is amended). Every other read that lists agenda events (T-6 lists the consumers of `Agenda::events` first: `plan.day` and the arbitration read are the known ones) carries `title` the same way; the text handed to a planning session includes it.
- `plan` stores no title: it is read from the agenda on each call.
- AC: a timeline fixture with event `Dentist` returns `title: "Dentist"`; an event without summary returns `title: ""`; the day/arbitration read used by the planning session carries `Dentist` (literal in the test); no record in the store contains `Dentist` after the call.

**RG-84-4 Capacity per environment, in the plan module.**
- `plan.capacity.set` and `show` gain an optional `environment` (`employer` default, `personal`); absent reads and writes `employer` exactly as today (existing records are `employer`'s, no migration). Record: `settings/capacity` stays `employer`'s; `personal` is `settings/capacity-personal` (same fields `minutes`, `mon` to `sun`).
- A-6: the day capacity is the sum over environments when none is asked; `show` without `environment` returns `employer`'s, as today. Unknown environment: new refusal `environment_invalid`.
- AC: set `personal` 240 then `show` `personal` = 240 while `show` (no environment) still returns the `employer` default 360; `employer` 480 and `personal` 240: the Monday day capacity is 720, Saturday 0; `personal` never set: the day capacity equals today's value (the existing plan tests pass unchanged); `environment: "other"`: `environment_invalid`; `minutes: 0` without weekday: `capacity_out_of_range` (unchanged); a weekday override on `personal` leaves `employer` untouched.

**RG-84-5 The page.** Settings gets "Environments" in place of "GitHub" (the GitHub card is moved, not rewritten). One card per environment:
- GitHub: the existing connect flow and polling (`prs.account.connect/connection/set`), unchanged behaviour.
- Google: account or "Not connected"; **Connect Google** (Touch ID window, then the consent link while `running`, polling `arbitre.calendar.connection` each second); Disconnect; calendar ids in a `ChipInput` (default chip `primary`) with Save (`calendars.set`); the A-5 and A-10 notes.
- Capacity: an hours input (A-9) with Save; the other environment's value and the day total (A-6) read-only.
- Each control greyed with a one-line reason when its action is missing from the catalogue (as `GitHub()` does with `s.can`).
- AC (client tests, literal values): `toEnvironments` of an `arbitre.environment.show` fixture gives `[{environment:'employer', account:'a@example.com', calendars:['primary'], connected:true}, {environment:'personal', connected:false, calendars:[]}]`; hours to minutes: `8` gives 480, `0.25` gives 15; `24.5`, `0`, `abc` are invalid (Save disabled); 240 minutes shows `4`; 480 and 240 total `12 h`; Connect Google is disabled when `arbitre.calendar.connect` is not in the catalogue and while a connect runs; `running` with a `url` shows the link; `failed` shows the refusal text; the GitHub card calls the same three actions as before (`prs.test.ts` kept); both environments are listed when nothing is connected.

## 4. Architecture

Logic in the foundation and its crates; the wiring adapts. No new dependency (`tiny_http`, `sha2`, `getrandom` are already in `arbitre-calendar`). Flow: page -> `arbitre.calendar.connect` -> `oauth::connect` (thread) -> credential in the keychain + binding record -> `calendars.set` -> `calendar::agenda()` builds the union at start (A-10) -> `plan` reads events with titles. Reused as is: `oauth::connect` and `Client`, `Store`, `Curl`, `connect.rs` (thread, snapshot, kill on drop), `prs.account.*`, `s.runInWindow`, `ChipInput`, `Field`, `Card`, the pilot-action list in `crates/cli/tests/pilot.rs`, `wiring/arbitre_project.rs` (shape of a foundation action).

| Change | Where | Zone |
|---|---|---|
| `SCOPE`, client lookup, per-calendar `events`, `title`, live scope check | `crates/calendar/src/oauth.rs`, `google.rs`, `events.rs`, new `client.rs` | Full (credentials, OAuth) |
| foundation actions `arbitre.calendar.*`, `arbitre.environment.*`, binding record, union agenda | new `crates/cli/src/wiring/arbitre_environment.rs`, `calendar.rs`, `modules.rs` | Full (credentials, authorization) |
| `Event.title`, timeline and day reads carry it | `crates/plan/src/agenda.rs`, `day.rs`, `dayplan.rs`, `lib.rs` | Std |
| `environment` on capacity set/show, sum for the day | `crates/plan/src/dayplan.rs`, `lib.rs` | Std |
| CLI `calendar connect` shares the client lookup | `crates/cli/src/calendar_cmd.rs`, `wiring/mod.rs` | Std |
| page, models, hours conversion; GitHub card moved | `Settings.tsx`, new `screens/Environments.tsx`, new `environments.ts`, `crates/web/dist` | Gen |
| contract text | `CONTRIBUTING.md`, `docs/glossary.md`, `crates/cli/tests/pilot.rs` | n/a |

**Contract additions (all add-only).**
- Actions: `arbitre.calendar.connect`, `arbitre.calendar.disconnect`, `arbitre.environment.calendars.set` (`pilot_only`, in `pilot.rs`); `arbitre.calendar.connection` (`pilot_only`, through the pilot route, as `prs.account.connection`); `arbitre.environment.show` (read).
- Add-only fields: `environment` input of `plan.capacity.set` / `show`; `title` on `plan.day.timeline` events and on the other event-listing reads of RG-84-3.
- Records: `arbitre/environment/<environment>` (`account`, `calendars`); `settings/capacity-personal` (plan namespace, same fields as `settings/capacity`).
- Error ids (refusals): `calendar_client_missing`, `calendar_connect_running`, `calendar_other_environment`, `calendar_invalid`, `environment_unbound`, `environment_invalid`, and the consent failures of `ConnectError` as `calendar_<id>`.
- Rust: `plan::Event` gains `title` (`CONTRIBUTING.md` has no `Agenda` or `Event` entry: checked; test constructors change); `CalEvent` gains `title`. No `Module`, `Store` or core type changes.
- Not changed: `prs.account.*`, the merge guard, the `calendar` CLI verbs and their output.
- The client id and secret are never in the repo or the build (RG-84-1, A-3); the live check uses a personal client the pilot runs once by hand.

## 5. Plan

Three PRs, each merges on green CI. PR 1 touches credentials and OAuth: independent devil's advocate on its skeleton. PR 2 and PR 3 do not depend on each other. One fresh subagent per task.

**T-1 Calendar crate: scope, client lookup, per-calendar read, title, live check** (PR 1)
- Rules: RG-84-1, RG-84-2 (crate side), A-1, A-2, A-3
- Files: crates/calendar/src/oauth.rs, google.rs, events.rs, new client.rs, lib.rs, crates/calendar/tests/, an `#[ignore = "live contract, ST-84"]` test of `calendarList` with the new scope
- Reuse: `Client`, `Store`, `map_page` and its fixtures, `pct`, the oauth tests with `Transport` fakes. The pilot runs the live test once by hand; the result goes in the PR.

**T-2 Foundation actions: connect, connection, disconnect, binding** (PR 1)
- Rules: RG-84-1
- Files: crates/cli/src/wiring/arbitre_environment.rs (new), wiring/mod.rs, crates/cli/src/calendar_cmd.rs (shared client lookup)
- Reuse: `connect.rs` (thread, snapshot, kill on drop), `prs.rs` `connect_status` and `login_other_environment`, `arbitre_project.rs` (foundation descriptor shape), `calendar::store()`.

**T-3 Calendars, show, union agenda** (PR 1)
- Rules: RG-84-2, A-10
- Files: crates/cli/src/wiring/arbitre_environment.rs, calendar.rs, crates/cli/src/modules.rs
- Reuse: `calendar::agenda()` (becomes the union), `GoogleAgenda`, `Store::list`. One line in the PR: restart or rebuild per call.

**T-4 Contract text, PR 1** (PR 1)
- Rules: RG-84-1, RG-84-2
- Files: CONTRIBUTING.md, docs/glossary.md, crates/cli/tests/pilot.rs
- Reuse: the ST-79 and ST-10 lines.

**T-5 Capacity per environment** (PR 2)
- Rules: RG-84-4, A-6, A-7
- Files: crates/plan/src/dayplan.rs, lib.rs, crates/plan/tests/
- Reuse: `capacity`, `capacity_show`, `capacity_set`, `day::decode_capacity`, `block::WORDS`; the existing plan tests pass unchanged.

**T-6 Titles flow** (PR 2)
- Rules: RG-84-3, A-8
- Files: crates/plan/src/agenda.rs, day.rs, dayplan.rs, lib.rs, crates/cli/src/wiring/calendar.rs (`event()` mapping)
- Reuse: `plan.day.timeline`, `SimAgenda`, the `an_event_keeps_its_seven_fields` test (becomes eight). First list every consumer of `Agenda::events` in the PR.

**T-7 Environments page** (PR 3)
- Rules: RG-84-5, A-5, A-9
- Files: crates/web/ui/src/screens/Environments.tsx, Settings.tsx, environments.ts, environments.test.ts, crates/web/dist
- Reuse: `GitHub()` (moved as is), `prs.ts` `ENVIRONMENTS` and `toConnect`, `runInWindow`, `ChipInput`, `Field`, `Card`, `useRead`, `s.can`; `npm test` and the dist rebuild.

**T-8 Contract text, PR 2 and PR 3** (PR 2, PR 3)
- Rules: RG-84-3, RG-84-4
- Files: CONTRIBUTING.md, docs/glossary.md
- Reuse: the T-4 lines (one ST-84 entry, amended); amend the ST-10 "no title" line.

**PR split.** PR 1 "Google per environment: consent, calendars, union agenda" (T-1 to T-4). PR 2 "Capacity per environment and event titles" (T-5, T-6, T-8). PR 3 "Settings > Environments page" (T-7, T-8). Each PR states one wrong case tried per rule; phase 8 review per PR (`reviewer`, `ponytail-review`, `07_review.md`).
