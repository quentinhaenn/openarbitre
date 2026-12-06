# Requirements: ST-38a, Sessions: launch, see the real state, one working copy per session

Sources: `.ctdd/cadre/04_plan.md` v4.1 § ST-38a (M, arbitration high, 346 min), risk R-14; `02_specs.md` SPEC-US-26 (RG-26.1 to 26.6), RG-29.1, RG-21.8, RG-21.10 (verified branch); `03_archi.md` "Lancement d'une session", port `Launcher`; `.ctdd/spikes/S7.md` and `s7_replay.md` (this folder). Merged code read at `7d54ff7`. Written in English.

## Context

Until now sessions are invisible to OpenArbitre: a gesture names a session as free text, nothing proves who deposited it, and nobody knows that an agent has been waiting on a permission prompt for an hour. This story lets OpenArbitre start agent sessions itself, each in its own working copy, give each one an identity, and show what each is really doing, including "waiting for a permission" within a minute. Where the execution tool cannot provide something, the rule that needs it is shown as watched, never silently dropped.

## Target users

- **The pilot**: wants to start a session and see, without opening each terminal, which are running, blocked on a permission, stopped or gone.
- **An agent session**: can start another one (within a cap), and deposits gestures under an identity OpenArbitre can check.

## User Stories

### US-1 : Start a session in its own working copy
**As** the pilot (or a session), **I want** to start a session on a chantier, **so that** it works in a copy no other session shares.

- [ ] AC-1.1 : A started session works in `<data>/worktrees/<chantier>/<session>` on branch `oa/<chantier>/<session>`, created for it; two sessions on the same repository never share a copy.
- [ ] AC-1.2 : A start beyond `N_sessions` live sessions on the chantier is refused with the reason; nothing is created.
- [ ] AC-1.3 : If the execution tool refuses (including an untrusted repository), the answer is an explicit error, no session is listed and its copy is removed.
- [ ] AC-1.4 : A sandbox requested for a tool that cannot sandbox is refused; a session started without sandbox shows "no sandbox".
- [ ] AC-1.5 : The session receives, with no setting by the pilot, its identity and the way to reach OpenArbitre's tools.

Edge cases: the repository is not trusted by the tool (refusal says what the pilot does once); two starts at the same moment at `N_sessions - 1` (only one succeeds); a session starts one more than the cap (refused).

### US-2 : See the real state of each session
**As** the pilot, **I want** each session's state to be what the tool reports, fresh, never guessed, **so that** I trust the list.

- [ ] AC-2.1 : The state is one of active, waiting for permission, inactive, stopped, not found, unknown. A report older than `A_session`, no report, or an unreadable one gives unknown, never active.
- [ ] AC-2.2 : A session that starts waiting for a permission raises an alert for the pilot in less than 60 s, background sessions included; one alert per wait, not one per reading.
- [ ] AC-2.3 : A stopped session that is still present is listed as stopped.
- [ ] AC-2.4 : A session the tool no longer knows is listed "not found" with the alert "session introuvable"; its gestures are kept, nothing is deleted.
- [ ] AC-2.5 : Each session shows chantier, role, assigned model and effective model (unknown if the tool does not say).
- [ ] AC-2.6 : A tool that fails to answer does not turn sessions into "not found": they age to unknown.

### US-3 : Know which rules hold and which are watched
**As** the pilot, **I want** each session to show which rules the tool holds and which it can only watch, **so that** I know what is guaranteed.

- [ ] AC-3.1 : A rule needing a capability the tool lacks (reply to a running session, resume with link, state freshness beyond observation) is listed on the session as watched, with the reason.
- [ ] AC-3.2 : No rule or display names the execution tool; the tool is data on the session.

### US-4 : A deposit proves its session
**As** the pilot, **I want** a gesture deposited under a started session's identity to be marked verified, **so that** one session cannot speak for another.

- [ ] AC-4.1 : A deposit carrying a started session's identity is "verified" and attached to that session.
- [ ] AC-4.2 : A deposit that names another started session without that session's identity is refused as a routing error.
- [ ] AC-4.3 : A deposit with no identity stays "unverified depositor", accepted.

## Business rules
- Starting a session is not a pilot action (a session may start one, within the cap); changing the cap is.
- A copy is never shared, never reused for another session.
- A state is a report, not a history: any value may follow any other.

## Out of scope
- Replying to a running session, resuming with a link, roles' models and phases (ST-38b, ST-39); the role-in-current-phase refusal at launch (needs ST-39 chantiers; `arbitrations.md` A1).
- Cleanup of copies, `claude rm` / `purge` (ST-39). Memory wired into the session (RG-26.7, ST-42).
- Any new PWA screen or field: an interface design story follows. Here sessions are readable through the action catalogue (CLI, MCP) and the existing alert surface only.
- Another execution tool; remote or phone launch.

## Hypotheses
- [HYPOTHESIS] The pilot has run `claude` once in each repository to accept the trust prompt (S7 arbitration 2026-12-05: a pilot gesture per project).
- [HYPOTHESIS] Semi-trusted agents: the identity token protects against mistakes, not against a hostile session of the same account.

## Open questions
See `arbitrations.md` (A1 to A7).
