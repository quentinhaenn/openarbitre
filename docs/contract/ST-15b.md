# ST-15b: live Google Calendar findings (T-0 spike)

Run on 2026-12-08 against one empty scratch (secondary) calendar per account, Calendar API v3 `events`, token from the stored refresh token, `sendUpdates=none` on every write. Every event created was deleted; both calendars listed empty (`showDeleted=false`) afterwards. No calendar id or token is recorded here.

| # | Probe | Employer (Workspace) | Personal (Gmail) |
|---|-------|----------------------|------------------|
| 1 | insert with client-chosen id (base32hex, lowercase, no padding) | 200, id echoed, `etag` returned | 200, same |
| 2 | delete, then insert same id | delete 204; insert 409 `duplicate` ("The requested identifier already exists.") | same |
| 3 | restore a cancelled event | `PUT` with `status: confirmed` 200 (summary and private properties kept); `PATCH {status: confirmed}` 200 | same |
| 4 | `get` on a cancelled event | 200; `status: cancelled`; keeps `etag`, `summary`, `start`, `end`, `eventType`, `iCalUID`, `sequence`, `extendedProperties.private` | same |
| 5 | stale `If-Match` | patch 412 `failedPrecondition` ("Precondition check failed."); delete 412 `conditionNotMet` ("Precondition Failed"); fresh etag 200 | same |
| 6 | insert `eventType: focusTime` | 400 `malformedFocusTimeEvent`: "A focus time event can only be created on a primary calendar." (with and without `focusTimeProperties`) | same |
| 7 | private properties on `events.list` | returned; `privateExtendedProperty=k%3Dv` filter works (n=1) | same |
| 8 | `403` vs `429` rate limit | not provoked | not provoked |

## Findings and limits

- Probe 6 is **not answered** for the Workspace/Gmail difference: the rule forbade writing to a `primary` calendar, and focus time is refused on any secondary calendar before the account type matters. D-2 stays open until a pilot-approved check on a real `primary` (T-6).
- A cancelled event is not hidden: `get` returns it whole, so `get` then `is_own` works on it, and re-inserting its id is impossible (409): restore by `PUT` or `PATCH` is the only path.
- A delete with a stale `If-Match` answers 412 `conditionNotMet`, a patch `failedPrecondition`: map both on the status 412, not on the reason.
- Not probed: a colleague's view of private properties (single user), rate-limit reasons (documented by Google as `403` `rateLimitExceeded`/`userRateLimitExceeded` and `429`; not verified).

# ST-15b contract additions (add-only)

- Actions (module `plan`): `plan.blocks.preview` (read-only; the pilot sees operations and titles, a session or an assistant sees `counts` and `kinds` only) and `plan.blocks.apply` (mutating, `pilot_only`: GUI with Touch ID, refused to any other author with `pilot_only`). One action cannot be read-only for sessions and `pilot_only` for the apply, hence two; neither name contains `calendar` (case 51 of `tests/calendar.rs`: no calendar action in the assistants' catalogue). Both take the window of `plan.blocks` (`from`, `span`).
- Answer (both): `counts { create, update, delete, applied, skipped, unresolved }`, `kinds [{ environment, kind }]` (`focusTime` until an account refuses it, then `plain`), `stopped` (error id or empty), `written`; pilot only: `operations [{ op: create|move|retitle|delete, key, title, start, end, environment, kind, result: planned|written|skipped|not_tried }]` and `unresolved [{ key, reason: unknown_environment|mixed_environments }]`.
- Refusals: `calendar_not_ready` (no explicitly bound, connected account, or none for an environment that has blocks; the message names the environment; an implicit binding never counts), `environment_unavailable` (projects unreadable), `calendar_plan_invalid` (ST-15a refuses the wanted list), the agenda error id when the calendar could not be read; nothing is written in any refusal.
- Block environment: the one environment of the projects of the block's items (`arbitre.item.project`, ST-101). A block whose items have an unknown or several environments is `unresolved`: not written, and left alone on the calendar if it is already there.
- Port `Agenda` (add-only): `Block.environment` and `OwnBlock.environment` (`Option<String>`), `writable(environment)`, `kind(environment)`; `SimAgenda::bind_only`. `create` goes to the `primary` of the environment's explicit binding, `update` and `delete` to the account that listed the block; no binding: `Refused`, no request.
- Written event: `primary` only, title as planned, busy, no reminder, no attendee, `sendUpdates=none`, marker = two private properties (`openarbitre.block`, `openarbitre.written`), id = base32hex (lowercase, no padding) of the key.
- A binding change leaves the blocks already written on the old account's calendar: they are **not** deleted (the tool no longer lists that account as a target). A key then found on two calendars makes ST-15a delete the extra own block on the next apply.
- Not changed: `Context`, `Module`, `Clock`, `Store`, the OAuth scope.
- Live checks (T-6) are a pilot gesture: `cargo test -p arbitre --all-features --test calendar_live -- --ignored` on a quiet day; results are added here.
