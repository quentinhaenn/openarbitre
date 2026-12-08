# ST-87 Onboarding and in-app help

Size M, zone Gen, **light cycle** (`docs/decisions/light-cycle.md`): UI plus one add-only output field of an open read (`docs/contract/ST-87.md`); no Rust type, authorization, presence code or executor change (presence is only read). A devil's-advocate review of this plan still runs; if it finds a Full zone or a frozen-contract change, switch to the full cycle.

No earlier sheet, remote branch or epic mentions ST-87 (checked `.ctdd/`, `git ls-remote`, `.claude/epics` absent).

## Need
Pilot live test 2026-12-08: a first-time user cannot find their way. Prerequisites are scattered (Google client file with the FULL client_id, gh accounts, Touch ID window, `serve install`, capacity), and screens rely on steps the user does not see (Today: proposal-only before "Sync to calendar"; a task needs a project to sync; the Touch ID window is lost on reload).

## Acceptance criteria
- AC-1: Overview shows a "Get started" card, one row per prerequisite, each `done` or `to do` read from the real state, with the one action that fixes it (a link to the screen, or the file path to write). The card is hidden once every row is done.
- AC-2: rows (reads reused): presence key enrolled (`GET /api/presence`); GitHub account per environment (`prs.account.list`); Google client file present and valid (new field `client` of `arbitre.calendar.connection`: `ok`, `missing`, `truncated`); Google connected per environment (`arbitre.environment.show`); capacity set per environment (`plan.capacity.show`); at least one project with repositories (`arbitre.project.list`); each repository trusted and set up (`agents.setup.show` per project).
- AC-3: a read that fails or is not offered by the server shows "unknown", never `done`.
- AC-4: Today says in place that a task needs a project to reach the calendar, next to the proposal-only sentence; the Touch ID window chip/help says the window closes on reload.
- AC-5: `client` never carries the client id or secret (only the three words).

## Out of scope
`serve install` state: no read exists (the UI is already served), so a static line in the card, not a row (Q-1). A guided wizard; persisting the window across reload (D-9: the secret lives in JS memory only).

## Open questions (defaults)
- Q-1: row for `serve install`? Default no, static hint.
- Q-2: "truncated" = client_id not ending in `.apps.googleusercontent.com`. Default yes.
- Q-3: placement: Overview card. Default yes; a Settings page later if wanted.

## Tasks (briefs)
- T-1 `client` field. Rules: AC-2, AC-5. Files: `crates/cli/src/wiring/arbitre_environment.rs` (`connection_value`, descriptor text), `crates/calendar/src/client.rs` only if a pure `client_state` helper fits there (reuse `lookup`/`client()` in `wiring/calendar.rs`), a Rust test in the existing test module, `docs/contract/ST-87.md`. Wrong case: truncated id reads `ok`.
- T-2 pure model. Rules: AC-1..3. Files: `crates/web/ui/src/onboarding.ts` (`rows(inputs)`, one row = `{id,label,state,fix}`), `onboarding.test.ts`. Reuse `toEnvironments`, `toGoogle` (`environments.ts`), `toProjects` (`projects.ts`), `toSetup` (`setup.ts`), `toPresence` (`presence.ts`), `ENVIRONMENTS` (`prs.ts`), `href` (`route.ts`). Extend `toGoogle` with `client`.
- T-3 card. Rules: AC-1, AC-3. Files: `crates/web/ui/src/screens/GetStarted.tsx` (reads via `useRead`/`useProjects`), one line in `Overview.tsx`. Avoid `Progress.tsx`.
- T-4 help lines. Rules: AC-4. Files: `crates/web/ui/src/screens/Today.tsx` (one sentence), the presence chip text in `presence.ts`/`App.tsx` (one sentence). Existing tests updated.
