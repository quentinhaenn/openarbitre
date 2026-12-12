# ST-180: Calendar snapshot

Light cycle (size M, zone Gen: `crates/cli/**`; `crates/plan/**` is Std, no Full file; no frozen-contract, authorization, presence or executor file touched). Epic: `.ctdd/cadre/refonte-6b-epics.md`, row ST-180. Rules R-SNAP-1 to 4, 6, 9.

## Need

`plan.day.timeline` and every capacity read call Google live per environment on each read (the ~23 s Agenda load). They must answer from a stored snapshot; only `plan.calendar.refresh` fetches.

## Design (facts found while reading)

- `calendar::agenda()` is built before the DB opens and `Agenda::events` has no store handle. Only two code paths call `events`: `dayplan::timeline` and `day::read_days` (behind `dayplan::calendars`, which serves day, week, arbitrate, overflow/push, blocks, recompute). Both read through `calsnap::events(ctx, agenda, from, to)`.
- The port gains `snapshotted()` (default false: a plain agenda such as `SimAgenda` stays live, so no existing test changes) and `account()` (identity of the connected accounts and calendars; a snapshot of another identity reads as never fetched). `AgendaError::Empty` (id `empty`) is "bound, never refreshed": the day falls back to the settings, as on any agenda error.
- ONE record `plan/snapshot/calendar` holds the events of both environments, as `GoogleAgenda::events` returns them (already merged: an event read through both environments has `environment: None`). Only `Event` fields are stored.
- The actions are `plan.calendar.refresh` and `plan.calendar.version` (a module `calendar` would need its own records, which `plan` could not read). `PlanCalendar` wraps `Plan` in `wiring/calendar_snapshot.rs` and shares one agenda with it.
- `plan.blocks.preview` and `plan.blocks.apply` read live (the draw must match what is written); apply refreshes the window before answering.
- A binding change (connect, disconnect, calendars set) drops the snapshot: all three go through `write_binding`.
- `snapshot.max_age` reaches the action through `with_max_age` in `call.rs` (a module cannot read `arbitre/settings`).

## Acceptance criteria

- AC-1 With a live agenda that panics on `events`, `plan.day.timeline`, `plan.day`, `plan.week`, `plan.arbitrate`, `plan.overflow` answer from the snapshot (R-SNAP-1).
- AC-2 `agenda` is `none` when unbound, `empty` when bound and never refreshed (or the snapshot is of other accounts), `read` otherwise. A read keeps the events overlapping its window.
- AC-3 `plan.calendar.refresh` writes one merged record (version 1), window yesterday 00:00 to today + 14 days, skipped under `max_age` (default 120 s) unless `force`, runs after it (R-SNAP-2).
- AC-4 A failed refresh keeps the old events and version and stores `failed:<words>` (R-SNAP-3). The version rises only when the events change (R-SNAP-4).
- AC-5 The body holds only `Event` fields; an event text carrying a token fails the refresh (R-SNAP-9).
- AC-6 `plan.calendar.version` answers `{version, fetched_at, status, agenda}` from the store, never calling the calendar; `status` is `never` before a first fetch.
- AC-7 `plan.blocks.apply` refreshes before answering and still answers if the refresh fails; `plan.blocks.preview` reads live and writes no snapshot (R-SNAP-6).
- AC-8 A binding change drops the snapshot (R-SNAP-8).
- AC-9 `plan.calendar.refresh` in a sandbox answers `sandbox_no_write`.

## Tasks

- T-1 `crates/plan/src/calsnap.rs`: `encode`, `decode`, `window`.
- T-2 `crates/plan/src/{calsnap,dayplan,day,calendarsync}.rs`: reads through the snapshot; preview and apply stay live.
- T-3 `crates/cli/src/wiring/calendar_snapshot.rs`: `refresh`, `version`, apply hook.
- T-4 `forget` (called by `write_binding`).
- T-5 `with_max_age`, `call.rs` (cut list, injection), `modules.rs`.
