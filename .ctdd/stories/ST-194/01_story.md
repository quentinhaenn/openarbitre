# ST-194 — Alert a session that ended its turn without returning (light cycle)

Light cycle (size S, zone Gen). Touches `agents.session.list` only, read side: no authorization, presence or executor file; the one contract change is an add-only `alert` value (`docs/contract/ST-194.md`).

## Origin

Pilot friction, component interaction pass: a story session ended its turn on a plain chat question; the app showed nothing.

## Need

A session that stops without handing back, depositing or reporting must be visible, with the Terminal button (ST-191) to reach it.

## Acceptance criteria

- AC-1 `agents.session.list` gives `alert = "ended without returning"` to a session whose state is `inactive` (tool idle/done/blocked; `shown` = `idle`) and that returned nothing (AC-2).
- AC-2 "Returned" = any of: a `submitted` entry with `by` = its id in its work item history; a gesture whose depositor (`session`) is its id; a report (`agents.report` items carry no session: a `point` or framing-question item of its work item counts for every session of that work item, ceiling noted `ponytail:`).
- AC-3 Never for `active`, `waiting_permission`, `stopped`, `not_found`, `unknown`; never for a confined role (`triage::confined`: `setup`, `inbox-triager`) nor an orchestrator (`orchestrates` set).
- AC-4 The alert is derived at list time, so it clears when the session submits, deposits, reports, resumes (active) or is stopped. It reuses the `Alert` enum (`Alert::EndedWithoutReturn`) and the `alert` field; `alert_transition` and the stored `alerts` counter are untouched.
- AC-5 The UI shows the alert text on every session card (Sessions screen, orchestrator/story cards that list sessions), the Terminal button stays as is.

## Tasks

- T-1 `crates/agents/src/session.rs`: `ended_without_return(state, confined, orchestrator, returned)`, `Alert::EndedWithoutReturn` (AC-1, AC-3). Tests: `crates/agents/tests/session.rs`.
- T-2 `crates/cli/src/wiring/agents_session.rs`: fill `returned_ids` (reuse `chantier::load`, `Chantier.history`, `waiting`/gesture records, `point_id` items); list uses it (AC-2, AC-4). Tests: `agents_ended_tests.rs` (add a report test).
- T-3 `crates/web/ui`: check every place a session card renders `s.alert` (Sessions.tsx shows it; Story/Orchestrator cards to check) (AC-5).

## Out of scope

- A push notification; per-session attribution of reports (needs a schema field); a stored alert history entry.
