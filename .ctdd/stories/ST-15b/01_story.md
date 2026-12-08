# ST-15b: Write planned blocks to Google Calendar (story sheet, phase 1)

Sources: `.ctdd/stories/ST-15a/*` (the pure rule `reconcile`/`apply`, port `Agenda`: `own_blocks`, `create`, `update`, `delete`; it names this story's work: Google write, marker as an extended property, client-chosen event id, S3 checks); `.ctdd/cadre/04_plan.md` v4.x row 11 "Google calendar write of blocks (ST-15b)", Full, about 2.5 h; `.ctdd/cadre/history/04_plan_v3.md` (R-4, S3 criteria 5 and 6: title and marker must not leak to colleagues); `crates/calendar` (client, oauth: scope already `calendar.events`), `crates/cli/src/wiring/calendar.rs` (`GoogleAgenda`, read-only today). Written in English.

## Need
The plan draws blocks (focus time on the pilot's day). Today they live only inside arbitre; the pilot's calendar, which colleagues read, does not show them. ST-15b writes the planned blocks into the Google calendar, and keeps them in line with the plan, without ever touching an event the tool did not create.

## Cycle
**Full.** Zone Full (writes to an external calendar; PROP-14 "never touch what is not ours" is enforced here at the adapter, second line after the rule). Size M, about 2.5 h with agents per the plan; the transport extension and the live checks likely push it to about 3.5 h (see `04_plan.md`).

## Dependencies
- Merged: ST-10 (read, `calendar.events` scope already requested), ST-15a PR 1 (port with `key`, `OwnBlock`, `Patch`), ST-84 (environments with account and calendar bindings), ST-98 (calendar colours).
- **Not yet on `main` at the time of this plan**: ST-15a PR 2 (`reconcile`, `apply`, `sync`) and PR 3 (pins in `draw_days`), and ST-14 (the draw, `draw_days`). Tasks T-1 to T-4 (transport, read, write client, adapter) do not need them; T-5 (the action) does. Order is stated in `04_plan.md`.
- A live Google account for the S3 checks (T-6): pilot gesture, Quentin is Workspace admin. T-0 also needs a scratch calendar (name to come) on a Workspace account and on a personal Gmail account.

## User stories

### US-1: My planned blocks appear in my Google calendar
**As** the pilot, **I want** the blocks the plan drew to be written to my calendar, **so that** colleagues see when I am focused and my agenda says what I will do.
- [ ] AC-1.1: with a preview run, the tool lists what it would create, update and delete and writes nothing.
- [ ] AC-1.2: with an apply run, a wanted block with no block of the tool is created as an event with the wanted title and span; a second apply run writes nothing (idempotent).
- [ ] AC-1.3: a block no longer wanted is deleted; a changed title or a plan-moved span is patched (rules of ST-15a, not redefined here).

- [ ] AC-1.4: each block goes to the primary calendar of the account explicitly bound to its environment; an unbound (or only implicitly bound) environment is `calendar_not_ready`, an unresolvable block is refused and named; nothing is written for either.
- [ ] AC-1.5: the Today screen previews, then applies after Touch ID; the preview says which event kind (focus time or busy) each account gets.

### US-2: Only what the tool created is ever touched
**As** the pilot, **I want** the tool to never modify or delete an event it did not create, **so that** meetings and personal events are safe.
- [ ] AC-2.1: every update and delete targets an own event (marker, id derived from the key, not a recurring instance, organizer is the pilot, no other attendee); checked in the adapter, not only by the rule.
- [ ] AC-2.2: an event without the marker, with a malformed key, or with another attendee gets `Refused` on update and delete, and nothing is sent (wrong case: a meeting id handed to `delete`).
- [ ] AC-2.3: no write sends a notification (`sendUpdates=none`).

### US-3: Failure and two devices leave no doubles
**As** the pilot, **I want** an outage, a retry or a second computer not to create duplicates, **so that** the calendar stays clean.
- [ ] AC-3.1: the event id is derived from the block key (client-chosen); a create whose id exists answers `409` and is `Refused` (the rule's "key already exists"), so two devices cannot both create.
- [ ] AC-3.2: an outage in the middle of a run stops it (`Unreachable`), a later run completes it with no duplicate.
- [ ] AC-3.3: a block deleted by the tool and wanted again later (same key) is written again (Google keeps a deleted id: restored, see specs RG-ST15B-4).

### US-4: Titles are as private as the pilot decided
**As** the pilot, **I want** the title written to be exactly the planned one, **so that** nothing leaks that the plan did not choose.
- [ ] AC-4.1: the event summary is the wanted title as given by the plan (private titles kept as-is in arbitre, as decided); the marker values are an opaque key and a span, never an item id or a body.
- [ ] AC-4.2: no description, location or attendee is written; the S3 live check (criteria 5 and 6) shows what a colleague sees.

## Pilot decisions honoured (from the brief)
- Events the tool did not create are never modified or deleted.
- Private titles are kept as-is in arbitre (no masking here; what is written is the wanted title).

## Decisions (pilot, 2026-12-08) and open questions
- **D-1 Both environments.** A block goes to the **primary** calendar of the account **explicitly bound** to the environment of the block (`employer` or `personal`, ST-84; an `implicit` binding does not count). An environment with no explicit binding: `calendar_not_ready`, never a fallback. A block whose environment cannot be resolved is refused with its key, and the preview says so.
- **D-2 `focusTime` where accepted.** `eventType: focusTime` on accounts that support it (Workspace); on accounts that refuse it (personal Gmail) a plain busy event. Decided per account from the T-0 findings and the API error; the preview says which kind each account gets.
- **D-3 Button on Today.** Preview, then apply with Touch ID (pilot-only, mutating). The CLI/MCP action is the same one.
- **D-4 Calendar.** The account's `primary` only; no choosing among read calendars.
- **D-5 Event shape.** Busy (`transparency: opaque`), no reminders, `sendUpdates=none`, summary exactly the planned title.
- **Q-3 (kept)** Preview unless `apply` is true; the first live apply only on the pilot's go, on a scratch day.
- **Q-6 Where does the item-to-project link come from?** No plan item carries a project or an environment on `main` (ST-95 says so; the join belongs to ST-86). Default: the action takes an injected resolver `item id -> environment`; a block whose items all resolve to one environment is written there; unresolved or mixed items: block refused and listed. Until the join exists every block is unresolved and the sync writes nothing: the pilot decides whether to wait for the join or accept a stopgap (e.g. a default environment).

## Out of scope
A hand-moved block following the stack (ST-16), picking among several calendars of an account (BL-2), CalDAV (ST-17), `focusTime` properties beyond the event type, attendees, descriptions, recurring events, a scheduler that runs the sync by itself (the action is called by the existing recompute flow or by the pilot; wiring a timer is a later story).

## Tasks (summary; detail in `04_plan.md`)
T-0 live spike with the pilot (before T-3); T-1 transport verbs and JSON body; T-2 read the marker, written stamp and attendees; T-3 write client (insert, patch, delete) with the ownership guard; T-4 `GoogleAgenda` write side; T-5 action `plan.calendar.sync` (preview or apply, block environment resolver); T-6 live S3 checks; T-7 interface button; T-8 contract text and checks.
