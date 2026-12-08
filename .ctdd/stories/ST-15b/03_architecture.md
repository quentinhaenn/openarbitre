# ST-15b: architecture (short)

Zone Full for every Rust file (`zones.toml`: Full by omission; the interface file is Gen). No new crate, no new dependency. `arbitre-calendar` stays free of `arbitre-plan` (CADRAGE: modules depend on the foundation only); the port is implemented in `crates/cli/src/wiring/calendar.rs`, as the read side is today.

| File | Role | Change |
|---|---|---|
| `crates/calendar/src/http.rs` | `Request` gains `method` and an optional `json` body; the curl config sends them (secrets still on stdin) | extend |
| `crates/calendar/src/events.rs` | `CalEvent` gains `key`, `written`, `others` (attendee other than self); pure mapping | extend |
| `crates/calendar/src/google.rs` | `FIELDS` widened; `own_events`, `insert`, `patch`, `delete`, `get` on a write calendar; `event_id(key)`; the ownership guard (`is_own`, `If-Match`); 409 handling; 403 rate-limit mapping | extend |
| `crates/cli/src/wiring/calendar.rs` | `GoogleAgenda` implements `own_blocks`, `create`, `update`, `delete` (no more `Refused` stubs); builds one write client per explicitly bound account (`implicit == false`, `primary`), never from the union read closure; keeps id to account from the run's `own_blocks` | extend |
| `crates/plan/src/agenda.rs` | add-only `environment` on `Block` and `OwnBlock` (routing) | extend |
| `crates/plan/src/calendarsync.rs` (new) and `lib.rs` | action `plan.calendar.sync` in the plan module, over the injected `Agenda` port (the module never imports the calendar crate); uses ST-15a `sync` and ST-14 `draw_days` | new, extend |
| `crates/web/ui/src/screens/Today.tsx` | preview, then apply with Touch ID | extend, Gen |
| `crates/cli/tests/calendar.rs`, `crates/calendar/tests/` | recording-transport tests, live test `#[ignore]` with reason and ST-15b | extend |
| `CONTRIBUTING.md`, `docs/glossary.md`, `docs/contract/ST-15b.md` | contract text | extend, new |

## Decisions
1. **The adapter is the second line.** The rule can only name own blocks (ST-15a); the adapter re-checks on the live event before any write (RG-ST15B-1). Cost: one `events.get` per update or delete, accepted for a Full-zone external write.
2. **Id from the key, reversible.** base32hex of the key bytes: no store, same id on every device, a create collision is Google's `409`. The key is opaque (`<date>/<hex>`), so the id leaks nothing.
3. **Marker = two private properties**, the first already read by ST-10. Private properties are not shown to attendees or other readers (verify in T-6).
4. **Verbs through the existing curl transport**, not a new HTTP client: the credential rule (nothing secret in argv) holds for writes too; `Request.form` stays for the token endpoint, a `json` body is the new case. YAGNI: no retry loop, no batching.
5. **One write target per environment** (D-1): the `primary` of the explicitly bound account, chosen by the wiring; the Google client takes account and calendar as parameters, it knows no environment. An implicit binding is never a target.
6. **The action lives in `crates/plan`** (plan actions are there, `Agenda` is injected by the wiring) and does the order read own, draw, reconcile, apply, and is the only caller; the preview shares the code of the apply minus the last step.
7. **Ownership is five checks, not one** (`is_own`): marker, id derived from the key, no recurring id, organizer is the pilot, no other attendee. `If-Match` from the guard's get closes the window between check and write.
8. **focusTime per account** (D-2): chosen from T-0 and the API error, remembered for the run, named in the preview.
9. **Not done**: background sync, picking among calendars, retries with backoff, a local cache of what was written, generation-suffix ids.

## Environment of a block (what the code says today)
A `Drawn`/`Block` is `{key, title, start, end}` plus the item ids it came from (ST-14). A plan item (`arbitre_core::Item` with the `plan/item/<id>` extension) has **no project and no environment**: only `title`, `kind`, `parent`, `origin_object`, `due`, recipient. A project carries its environment (`arbitre_memory::record::Project { name, environment, repos }`, `ops::set_project`, listed by `arbitre.project.list`), and membership goes through a **repository** (`membership::owner`), known today for agent requests and sessions, not for plan items. ST-95 states it ("items carry no environment") and leaves the join item to project to environment to ST-86. So the chain exists up to the project and breaks at the item. A daily block also merges several items, which may span projects. Hence: the action takes an injected resolver `item id -> environment`; a block whose items resolve to one environment is written there; otherwise it is refused with its key (unresolved or mixed). Until the join lands the resolver returns nothing and the sync writes nothing: open question Q-6.

## Flow
`plan.calendar.sync` → `GoogleAgenda::own_blocks` (list own events) → pins → `draw_days` → `reconcile` → preview, or `apply` → per op: guard, one HTTPS call → `Applied { done, skipped, stopped }`.
