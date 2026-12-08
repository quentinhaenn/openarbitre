# ST-15b: functional specifications

Sources: `01_story.md`; `.ctdd/stories/ST-15a/02_specs.md` (RG-ST15-2, 3, 6; port contract: `create` of an existing key is `Refused`); `crates/calendar/src/{google,events,http}.rs`; `crates/cli/src/wiring/calendar.rs`. Google behaviours below marked **(verify)** are from the public Calendar v3 API as known, not yet observed here: the S3 live checks (T-6) confirm or change them, and a wrong one changes the port contract as ST-15a A-8 foresees. Revised after `05_devil.md` and the pilot decisions of 2026-12-08. Written in English.

## Glossary
| Term | Definition |
|---|---|
| marker | two private extended properties on an own event: `openarbitre.block` = the block key, `openarbitre.written` = `<start>/<end>` epoch ms of the span the tool last wrote |
| event id | client-chosen: base32hex (`0-9a-v`, lowercase, **no padding**) of the key's UTF-8 bytes, 5 to 1024 characters **(verify)**; pure and reversible |
| own event | marker present AND well-formed key (`<YYYY-MM-DD>/<token>`) AND `id == event_id(key)` AND no `recurringEventId` AND `organizer.self` AND no attendee other than the pilot. One function `is_own`, used by `own_blocks` and by the guard |
| write target | for a block: the `primary` calendar of the account explicitly bound to the block's environment (`implicit == false`); nothing else is ever written |
| block environment | `employer` or `personal`, from the project of the block's items (see `03_architecture.md`); unresolved or mixed: the block is refused |
| kind | `focusTime` on an account that accepts it, else a plain busy event; per account |

## RG-ST15B-1: Ownership at the adapter (PROP-14, blocking) `@Property`
- `own_blocks(from, to)` returns only own events (definition above) of the write targets. A copied marker on a foreign id, a recurring instance, an event organised by someone else, a malformed key or another attendee: foreign, never returned.
- `update(id)` and `delete(id)` first `events.get` the target and apply `is_own`; not own, absent or cancelled-and-foreign: `Refused`, no write request. The id is never trusted from the caller; the account is the one `own_blocks` found it on (an id not seen in this run: `Refused`).
- Every write carries `sendUpdates=none`.
- Wrong cases (zero write requests asserted on the recording transport): a meeting id given to `delete`; a copied marker on a foreign id; a recurring instance; an event whose organizer is not the pilot; an empty marker key; an own event that gained an attendee.

## RG-ST15B-2: Read what the rule needs `@Invariant`
`events.list` fields gain `id`, `etag`, `summary`, `start`, `end`, `recurringEventId`, `organizer(self)`, `attendees(self,email)` and the two private properties. `OwnBlock { id, key, title, start, end, written }` is built from them; `written` is `None` when missing or unparsable (the rule then treats the block as touched). Pages and the 2 500 ceiling as today.

## RG-ST15B-3: Create `@Invariant`
`create(block)` sends `events.insert` on the write target with `id` (derived), `summary` = title, `start`/`end` as RFC 3339 instants, **whole seconds** (epoch ms rounded down to a multiple of 1000 before writing and before stamping), `transparency: opaque`, `reminders.useDefault=false` with no overrides, `extendedProperties.private` = the marker, `eventType` = the account's kind (D-2); no description, location, attendee, conference. `201`: returns the id. `409`: RG-ST15B-4. A block with `end <= start` or a malformed key is `Refused` before any request.
- Kind per account: try `focusTime` where T-0 says the account type accepts it; if Google answers that the event type is not supported, retry once as a plain event and remember the kind for the run (**verify** the exact error in T-0). The preview names the kind per account.

## RG-ST15B-4: A key used before `@Behavior` **(verify in T-0)**
Google keeps the id of a deleted event; inserting it answers `409`. On `409`: `events.get` the id.
1. Own event, live: the key exists, `Refused` (two devices; the rule skips it).
2. Cancelled and the marker is ours: restore by `events.update` with the full body of RG-ST15B-3 (`status: confirmed`), `Ok(id)`.
3. Anything else: `Refused`, nothing written.
No generation-suffix fallback. If T-0 shows restore fails, case 2 is `Refused` and the contract says a deleted key is not reusable.

## RG-ST15B-5: Update and delete `@Invariant`
- `update`: after the guard, `events.patch` with `If-Match: <etag>` from the guard's get and only the patched fields; a span patch also writes the new `written` stamp, a title-only patch leaves it. `412`: `Refused` (skipped).
- `delete`: guard get; `404`/`410`, or `cancelled` with a matching id: `Ok`, **no request sent**. Otherwise `events.delete` with `If-Match: <etag>`; `412`: `Refused`. Never a recurring-instance form.

## RG-ST15B-6: Errors map to the port `@Invariant`
No answer, timeout, `5xx`, `429` (after the shared deadline), and `403` with reason `rateLimitExceeded` or `userRateLimitExceeded`: `Unreachable` (the run stops). Token refused or refresh failing: `CredentialsUnavailable`. Other `4xx`: `Refused`. The error text never carries a title, token or body. One call is bounded as reads are (`CALL_MS`, shared `BUDGET_MS`).

## RG-ST15B-7: The sync action `@Behavior`
Action `plan.calendar.sync`, input `apply` (boolean, default false), `from`/`to` (whole local days, default today and the next 6): reads own blocks, draws the wanted blocks (ST-14 with the pins of ST-15a), resolves each block's environment, `reconcile`, then, if `apply`, `apply`. Output: counts `{ applied, create, update, delete, skipped, stopped, unresolved }`, the per-account kind, and the operations `{ op, key, title, start, end, environment }`.
- Visibility: `apply: true` is pilot-only and mutating. The preview is read-only; titles and spans are listed only with the same visibility as `plan.day` for sessions, a non-pilot caller gets counts only.
- The wanted list must have been drawn against a calendar that was really read; a failed read stops the run with that refusal, nothing written.
- No explicit binding for an environment that has blocks, or no connected account: refusal `calendar_not_ready` naming the environment. Not connected: same. A block with no resolvable environment: listed in `unresolved` with its key, not written; the rest of the run proceeds only if every environment that has resolved blocks is writable.
- A second `apply: true` right after the first gives zero operations.

## RG-ST15B-8: What leaks `@Invariant`
Summary = wanted title only; no description, location, attendee, conference, source link. The marker holds the key and a span: no item id, no body. T-0/T-6 list what a colleague sees for one block (R-4).

## RG-ST15B-9: Write target per account `@Invariant`
The write client is built per account from the explicit binding of the block's environment (`implicit == false`, account connected), calendar `primary` only, never from the union read closure. Implicit binding, no binding or an unconnected account: `calendar_not_ready`, zero requests. A binding change leaves blocks on the old calendar; they are not deleted (contract text). A key whose environment changed between runs shows up as two own blocks with one key: `DuplicateKey` refuses the run (ST-15a), visible, nothing written.

## Not changed
The rule and the draw (ST-15a, ST-14), the read of foreign events, the OAuth scope (`calendar.events` should suffice **(verify)**), the credential store. Add-only port change: `Block.environment` and `OwnBlock.environment` (ST-15a port, for routing).

## Wrong cases to try (AGENTS.md)
`delete` sending a request for a foreign id; copied marker accepted; recurring instance accepted; `409` treated as success; a title-only patch rewriting `written`; `sendUpdates` missing on one verb; `If-Match` missing; `412` not skipped; id derivation with padding or not reversible; fractional seconds written; implicit binding writing; `403` rate limit not stopping the run; an unresolved-environment block written; `apply: false` writing; non-pilot preview showing titles.
