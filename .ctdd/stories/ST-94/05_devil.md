# ST-94: devil's advocate (plan review, all findings accepted by the pilot, 2026-12-08)

Sources read: `01_story.md` (both "Pilot decisions" sections), `02_specs.md`, `03_architecture.md`, `04_plan.md`, the code they name. Pilot decisions 5 and 6 replace D-4/D-8 timing and widen D-1.

| Id | Finding | Resolution (what 02/03/04 now say) |
|---|---|---|
| B-1 blocker | Reusing `orchestrates` for "one triager at a time": `orchestrator_of` (`agents_orchestrator.rs:204`) treats any non-empty `orchestrates` as an orchestrator; the lists at `:305` and `agents_session.rs:1061` would show the triager. | No `orchestrates`. `reserve` copies setup's liveness check, keyed on `role == triage::ROLE`, not released, live; refusal `launch_exists`. No new record, no flag. |
| B-2 blocker | Replaced by pilot decision 5: no delete-on-launch. | At a story launch `HandBox` keeps `inbox.triage {to: story}`. Later the pilot deletes handed notes in bulk, `inbox.delete {ids}` (`pilot_only`). |
| B-3 | `inbox.edit` open to sessions. | `inbox.edit` becomes `pilot_only` (decision 6, notes only). grep: no session or script caller (callers: `inbox.rs` tests, `Inbox.tsx`). |
| B-4 | `inbox.propose` is open to every session. | Call gate: allowed to the triager role and the pilot only. `proposal_by` stored and shown. |
| B-5 | Accept can apply a proposal replaced after it was rendered. | The row carries the stamp of the proposal as rendered (`proposal_at`). `accept` takes `items: [{id, at}]`; a moved stamp skips that id with `proposal_changed`. Test: propose, propose again, accept with the old stamp: skipped. |
| B-6 | Accept applying a status is too much. | `accept` applies text and ref only; status stays `new`; the row offers Hand and the usual status buttons. `story` is left out of the UI's "tick all" and of bulk accept. |
| B-7 | Generalising `is_setup` touches every setup gate. | `is_setup` and `setup::check_allowed` untouched. New `confined(role)` used only in `setup_gate` and `make_copy`. Tests: triager calling `agents.setup.*` gets `triage_forbidden`; setup session calling `inbox.propose` gets `setup_forbidden`; `check_plain_role` twin: `agents.session.start` refuses role `inbox-triager`. |
| B-8 | Built-in tools of the triager. | Empty built-in tool set (`--tools ""`), MCP only, if the launch allows it (checked in T-6). |
| B-9 | Callers of the tightening. | `inbox/src/lib.rs:399`; `inbox/tests/inbox.rs:172, 187, 219, 233, 243` and the exact action list `:311-324`; UI `inbox.ts:5` NEEDS; `Inbox.tsx:85` (HandBox), `:191` (keyboard bulk through `Promise.all`: one presence window covers N calls, else one bulk call), `:238`, `:259-261`. No script calls them. |
| B-10 | `inbox.delete {id}` is one by one. | `inbox.delete {ids}`; empty `ids` fail `proposal_invalid` (the schema has no list minimum). |
| B-11 | Tests that must fail. | RG-94-7: snapshot the settings files of a setup session and of a plain session before and after; the triager calling `inbox.edit` or `inbox.add` is refused; a session calling accept, dismiss or delete is refused as a pilot-only action. |
