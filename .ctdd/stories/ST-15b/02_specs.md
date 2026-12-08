# ST-15b: functional specifications

Sources: `01_story.md`; `.ctdd/stories/ST-15a/02_specs.md` (RG-ST15-2, 3, 6; port contract: `create` of an existing key is `Refused`); `crates/calendar/src/{google,events,http}.rs`; `crates/cli/src/wiring/calendar.rs`. Google behaviours below marked **(verify)** are from the public Calendar v3 API as known, not yet observed here: the S3 live checks (T-6) confirm or change them, and a wrong one changes the port contract as ST-15a A-8 foresees. Written in English.

## Glossary
| Term | Definition |
|---|---|
| marker | two private extended properties on an own event: `openarbitre.block` = the block key (existing, read by `events::map_item`), `openarbitre.written` = `<start>/<end>` epoch ms of the span the tool last wrote |
| event id | client-chosen: base32hex (`0-9a-v`, lowercase) of the key's UTF-8 bytes, 5 to 1024 characters **(verify)**; pure and reversible, so the key never needs the store |
| own event | an event with the marker, a well-formed key (`<YYYY-MM-DD>/<token>`) and no attendee other than the pilot |
| write calendar | the calendar id the adapter writes to (Q-2) |

## RG-ST15B-1: Ownership at the adapter (PROP-14, blocking) `@Property`
- `own_blocks(from, to)` returns only own events of the write calendar, built from the marker. An event with the marker but a malformed key, or with another attendee, is foreign and never returned.
- `update(id)` and `delete(id)` first check the target is an own event: the adapter reads the event (`events.get`) and applies the same test; not own, absent or cancelled-and-foreign: `Refused`, no write request is sent. The id is never trusted from the caller.
- A write request carries `sendUpdates=none` always.
- Wrong cases: a meeting id given to `delete`, an `own` event whose marker key is empty, an own event that gained an attendee: each `Refused`, zero write requests (asserted on the recording transport).

## RG-ST15B-2: Read what the rule needs `@Invariant`
`events.list` fields gain `id`, `summary`, `start`, `end`, `attendees(self,email)` and the two private properties (already read: id, summary, start, end, own mark). `OwnBlock { id, key, title, start, end, written }` is built from them: `written` is `None` when the second property is missing or does not parse (the rule then treats the block as touched, ST-15a). Pages and the 2 500 event ceiling are as today (`Refused` beyond). Window is as the caller gives (whole local days).

## RG-ST15B-3: Create `@Invariant`
`create(block)` sends `events.insert` on the write calendar with: `id` (derived), `summary` = block title, `start`/`end` as RFC 3339 instants with the zone, `transparency` per Q-4, `reminders.useDefault=false`, `extendedProperties.private` = the marker, `eventType` per Q-1; no description, location, attendee, conference. `201`: returns the id. `409` (id exists, live or deleted): see RG-ST15B-4. A `Block` with `end <= start` or a malformed key is `Refused` before any request.

## RG-ST15B-4: A key used before `@Behavior` **(verify)**
Google keeps the id of a deleted event; inserting it again answers `409`. On `409` after a create:
1. `events.get` the id. Own event, live: the key already exists, answer `Refused` (two-device case, rule skips it).
2. Cancelled and the marker says it is ours: restore it by `events.update` with the full body of RG-ST15B-3 (status `confirmed`) and answer `Ok(id)`.
3. Anything else (live foreign event with that id, cancelled without our marker): `Refused`, nothing written.
If S3 shows (2) is not possible, the id gets a generation suffix (`<base32hex(key)>` then `…g2`) and the contract note records it.

## RG-ST15B-5: Update and delete `@Invariant`
`update(id, patch)`: after RG-ST15B-1, `events.patch` with only the patched fields (`summary` and/or `start`/`end`); a span patch also writes the new `written` stamp, a title-only patch leaves it. `delete(id)`: `events.delete`; `404` or `410` (already gone) is `Ok`; a delete never uses a recurring-instance form.

## RG-ST15B-6: Errors map to the port `@Invariant`
No answer, timeout, `5xx`, `429` (after the shared deadline): `Unreachable`; token refused or refresh failing: `CredentialsUnavailable`; `4xx` other than the cases above: `Refused`. The error text never carries a title, token or response body. One call is bounded as reads are (`CALL_MS`, shared `BUDGET_MS` per run).

## RG-ST15B-7: The sync action `@Behavior`
Action `plan.calendar.sync`, input `apply` (boolean, default false) and `from`/`to` (whole local days, default today and the next 6): reads own blocks, draws the wanted blocks (ST-14 with the pins of ST-15a), `reconcile`, then, if `apply`, `apply` the operations. Output: `{ applied: bool, create, update, delete, skipped, stopped }` as counts plus the list of operations as `{ op, key, title, start, end }` for the preview. `apply: true` is pilot-only and mutating; the preview is read-only and open to any caller.
- Precondition (ST-15a RG-ST15 sync): the wanted list was drawn against a calendar that was really read; if the read failed (`Unreachable`, `CredentialsUnavailable`) the run stops with that refusal and writes nothing.
- No environment bound or no write calendar: refusal `calendar_not_ready` naming what is missing. Not connected: same refusal (never a silent empty run).
- A second `apply: true` right after the first returns zero operations (AC-1.2).

## RG-ST15B-8: What leaks `@Invariant`
Summary = wanted title only; no description, location, attendee, conference, source link. The marker holds the key and a span: no item id, no body (the key is opaque, ST-14 A-15). The S3 live check lists what a colleague's calendar shows for one block (R-4).

## Not changed
`Agenda` port and the rule (ST-15a), the draw (ST-14), the read of foreign events, the OAuth scope (`calendar.events` is enough for insert, patch, delete, get **(verify)**), the credential store.

## Wrong cases to try (AGENTS.md)
`delete` sending a request for a foreign id; `409` treated as success; a title-only patch rewriting `written`; `sendUpdates` missing on one verb; id derivation not reversible (collision of two keys); `apply: false` writing.
