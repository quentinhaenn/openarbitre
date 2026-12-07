# Requirements: ST-10, Google calendar read

Sources: `.ctdd/cadre/history/04_plan_v3.md` "ST-10" (US-8 AC-8.5, US-1 AC-1.2 calendar side; RG-8.5, 1.2; PROP-2 replayed, 12; CONFLIT-8; D-3, D-4); `.ctdd/cadre/04_plan.md` v4.3 epic 5 row 10 and the spikes table (S3-L, S3-V); `.ctdd/cadre/backlog.md` BL-2; `.ctdd/spikes/S8.md` (keychain); ST-09 (`crates/plan/src/agenda.rs`, `.ctdd/stories/ST-09/`), ST-11 (`.ctdd/stories/ST-11/`, its DA F-6 test inherited here), ST-12 and ST-13 (consumers); `docs/decisions/ST-01-dependencies.md`; issue #69. Written in English.

## Pilot's framing

Until now the day's capacity ran on a simulated calendar. This story reads the pilot's real Google calendar so that the morning proposal and the overnight job count the real meetings. Read only: no block is written (ST-15b). Several calendars and accounts (BL-2) come later, but nothing here may need redoing for them: credentials and accounts are keyed per account from the start.

Where this differs from the v3 sheet:
- The crate `arbitre-calendar` is born here, as an adapter that does **not** depend on `arbitre-plan` (arbitration A-6): the CLI wiring implements the `Agenda` port over it.
- "Unreachable calendar ⇒ last known capacity, not up to date, with its date" is **not** built (arbitration A-5): ST-09 AC-2.2 already falls back to the setting and names the reason, and ST-11 deposits a signal. The cache is a follow-up story.
- The S3-L spike is **folded into this cycle** as a gesture (arbitration A-1): it needs a real Google project, which is `docs/google-calendar-setup.md`. S3-V (visibility of written blocks for colleagues) concerns ST-15b only and stays with it.

## User Stories

### US-1: My capacity follows my real calendar
**As** the pilot, **I want** the day's capacity to shrink by the meetings of my Google calendar, **so that** the plan fits the day I actually have.

- [ ] AC-1.1: with a connected account, `plan.day`, `plan.week` and `plan.arbitrate` count the events of the primary calendar through the `Agenda` port; the event kinds below are mapped as specified (cases 1 to 17).
- [ ] AC-1.2: occurrences of recurring events are individual events (expanded by the API); an all-day event runs from local midnight to local midnight in the pilot's zone.
- [ ] AC-1.3: out-of-office, focus time and an event the pilot declined, tentatively accepted or never answered are all returned with their response and availability; the capacity rule of ST-09 decides what counts. `working location` entries and events marked "free" are returned as free.
- [ ] AC-1.4: an event the tool itself wrote (marker, ST-15b) is returned as `own`, also after the pilot moved it by hand: same id, new time.
- [ ] AC-1.5: with no connected account nothing changes: `Plan::default()` as today (ST-09 AC-1.5).

### US-2: Connect once, safely
**As** the pilot, **I want** to connect my Google account once with a consent in my browser, **so that** no password or token is ever typed or stored in a file.

- [ ] AC-2.1: `arbitre calendar connect --client-id <id> [--secret-stdin]` runs the loopback OAuth flow with PKCE and the read-only scope, and stores one credential per account in the login keychain (macOS) or a 0600 file (other systems, documented limit).
- [ ] AC-2.2: a wrong `state`, a denied consent, a missing refresh token or a timeout stores nothing and says why.
- [ ] AC-2.3: `arbitre calendar status` shows the account, the scope, the time of the last read and counts per event kind, never a title, a token or a secret. `arbitre calendar disconnect` revokes at Google and deletes the credential.
- [ ] AC-2.4: `docs/google-calendar-setup.md` lets the pilot create the Google client alone, step by step.

### US-3: No secret leaves the process, no stray connection
**As** the pilot, **I want** the calendar adapter to talk only to Google and never show a secret, **so that** an agent session running as me gets calendar actions, not credentials (S8 point 1).

- [ ] AC-3.1: no command, action, MCP tool, log line, error text or process argument contains a token, a client secret or an authorization code.
- [ ] AC-3.2: the only hosts contacted are `oauth2.googleapis.com` and `www.googleapis.com`, through the proxy variables (the observer sees them, CONTRIBUTING "Network clients"); the browser, not `arbitre`, contacts `accounts.google.com`.
- [ ] AC-3.3: a failure maps to the `Agenda` errors of ST-09 (`Unreachable`, `CredentialsUnavailable`, `Refused`) and never blocks: every keychain and network call has a deadline.
- [ ] AC-3.4: the system job of ST-11, started by launchd outside any session, reads the real calendar with the token from the keychain (real check on the Mac, recorded in the PR).

## Out of scope

Writing blocks and the write scope (ST-15b); several calendars and accounts as a feature (BL-2: only the keys are per account); CalDAV (ST-17); last-known-capacity cache (A-5); free/busy of colleagues; Linux keychain beyond the 0600 file (S8 recommends `systemd-creds`, a later story); sync tokens and incremental fetch (a week is one list call).

## Glossary

| Term | Definition |
|---|---|
| account id | the non-secret id of a connected account: its e-mail address, read from the `id_token` that the token endpoint returns when the scopes include `openid email` (no extra call; the `calendars.get` call would need a wider calendar scope). Key of the credential: `google:<account id>`. |
| credential | JSON `{client_id, client_secret?, refresh_token}` stored as the secret of one keychain item. The access token is never stored. |
| marker | the private extended property `openarbitre.block` set by ST-15b on events it writes; read here to fill `own`. |
