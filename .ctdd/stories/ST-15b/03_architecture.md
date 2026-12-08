# ST-15b: architecture (short)

Zone Full for every Rust file (`zones.toml`: Full by omission; the interface file is Gen). No new crate, no new dependency. `arbitre-calendar` stays free of `arbitre-plan` (CADRAGE: modules depend on the foundation only); the port is implemented in `crates/cli/src/wiring/calendar.rs`, as the read side is today.

| File | Role | Change |
|---|---|---|
| `crates/calendar/src/http.rs` | `Request` gains `method` and an optional `json` body; the curl config sends them (secrets still on stdin) | extend |
| `crates/calendar/src/events.rs` | `CalEvent` gains `key`, `written`, `others` (attendee other than self); pure mapping | extend |
| `crates/calendar/src/google.rs` | `FIELDS` widened; `own_events`, `insert`, `patch`, `delete`, `get` on a write calendar; `event_id(key)`; the ownership guard; 409 handling | extend |
| `crates/cli/src/wiring/calendar.rs` | `GoogleAgenda` implements `own_blocks`, `create`, `update`, `delete` (no more `Refused` stubs); picks the write calendar from the environment binding | extend |
| `crates/plan/src/calendarsync.rs` (new) and `lib.rs` | action `plan.calendar.sync` in the plan module, over the injected `Agenda` port (the module never imports the calendar crate); uses ST-15a `sync` and ST-14 `draw_days` | new, extend |
| `crates/web/ui/src/screens/Today.tsx` | preview and apply button | extend, Gen |
| `crates/cli/tests/calendar.rs`, `crates/calendar/tests/` | recording-transport tests, live test `#[ignore]` with reason and ST-15b | extend |
| `CONTRIBUTING.md`, `docs/glossary.md`, `docs/contract/ST-15b.md` | contract text | extend, new |

## Decisions
1. **The adapter is the second line.** The rule can only name own blocks (ST-15a); the adapter re-checks on the live event before any write (RG-ST15B-1). Cost: one `events.get` per update or delete, accepted for a Full-zone external write.
2. **Id from the key, reversible.** base32hex of the key bytes: no store, same id on every device, a create collision is Google's `409`. The key is opaque (`<date>/<hex>`), so the id leaks nothing.
3. **Marker = two private properties**, the first already read by ST-10. Private properties are not shown to attendees or other readers (verify in T-6).
4. **Verbs through the existing curl transport**, not a new HTTP client: the credential rule (nothing secret in argv) holds for writes too; `Request.form` stays for the token endpoint, a `json` body is the new case. YAGNI: no retry loop, no batching.
5. **One write calendar** (Q-2), chosen by the wiring from the ST-84 binding; the Google client takes it as a parameter, it knows no environment.
6. **The action lives in `crates/plan`** (plan actions are there, `Agenda` is injected by the wiring) and does the order read own, draw, reconcile, apply, and is the only caller; the preview shares the code of the apply minus the last step.
7. **Not done**: background sync, several targets, `focusTime`, retries with backoff, a local cache of what was written.

## Flow
`plan.calendar.sync` → `GoogleAgenda::own_blocks` (list own events) → pins → `draw_days` → `reconcile` → preview, or `apply` → per op: guard, one HTTPS call → `Applied { done, skipped, stopped }`.
