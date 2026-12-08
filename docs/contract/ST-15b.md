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
