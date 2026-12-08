# ST-97 reuse a gh account; first Google connection without restart

Size S, zone Std, light cycle (`docs/decisions/light-cycle.md`). Contract: `docs/contract/ST-97.md`. No new `pilot_only` action: binding stays `prs.account.set`.

## Need
Pilot live test 2026-12-08. A: an account already signed in with `gh` should be reusable without the web device-code login. B: the first Google connection needed a server restart (ST-84 A-10).

## Acceptance criteria
- AC-1: `prs.account.logins` lists the github.com logins `gh` holds (`login`, `active`), only those in state `success`; not `pilot_only` (logins only, no token or code; binding stays pilot only).
- AC-2: `prs.account.set` refuses a login held by the other environment (`login_other_environment`, case-insensitive), as the connect flow already did.
- AC-3 (UI): Environments shows one "Use <login>" button per `gh` login no environment holds, next to "Connect GitHub"; it calls `prs.account.set`.
- AC-4: the union agenda exists with no account at start; a first connection feeds `plan` without restart.
- AC-5: with no account, `plan.day` and `plan.day.timeline` still say `agenda: none` ("No calendar is connected"); once one account exists, `read`.

## Limit (ponytail)
`connected` is "the account index is not empty" (as the old start test), not "an environment is bound to a connected account".

## Tasks
- T-1: `prs.account.logins`, `set` refusal, tests. Files: `crates/cli/src/wiring/prs.rs`, `connect.rs`, `prs_tests.rs`.
- T-2: "Use <login>" buttons. Files: `crates/web/ui/src/screens/Environments.tsx`, `prs.ts`.
- T-3: `Agenda::connected` (default true), `Plan::agenda()` filters it, `calendar::agenda()` always built. Files: `crates/plan/src/agenda.rs`, `lib.rs`, `crates/cli/src/wiring/calendar.rs`.
