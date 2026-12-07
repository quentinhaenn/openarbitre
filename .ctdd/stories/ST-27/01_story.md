# Requirements: ST-27, accept or reject each decision

Epic 3, story 7 (`.ctdd/cadre/04_plan.md`, "Plan v4.3: by epics"). Sources: `.ctdd/cadre/history/04_plan_v3.md` § ST-27 (Core / Full, M, "à trancher : AMB-19, format exact des champs"); `.ctdd/cadre/01_story.md` US-16 (AC-16.3), US-17 (AC-17.2, 17.3); `.ctdd/cadre/02_specs.md` RG-16.4, INV-73, CONFLIT-13, AMB-19, RG-17.3; `.ctdd/cadre/03_archi.md` D-5; `.ctdd/stories/ST-26/` (decision `id` and `summary`, opaque ids, "ST-27 stores `id`"), `ST-64/` (summary stored by head, `diff.summary` pure read), `ST-44/` and `ST-36/` (pilot actions, presence), `ST-35/` (serve, INV-166), `ST-45/wireframe` frames 05a to 05c (the panel "What it decides": no accept or reject control yet).

Names follow the `CONTRIBUTING.md` glossary. New terms: **verdict** (the pilot's judgement of one decision of one pull request: `accepted`, `rejected` or `to_review`, with an optional reason), **applies** (a verdict applies to a decision iff it names the same `id` and the same `digest`), **stale** (a verdict of the pull request that applies to no decision of the head being read).

## Context

ST-26 lists what a pull request decides. The pilot reads 5 decisions instead of 40 files (US-16); this story lets them **judge each one** and keeps the judgement, the part of review that today lives in the pilot's head or in a GitHub comment. The accepted state is what ST-28 uses to avoid showing again what was already read (AC-17.2) and to say "N acceptances lost" after a forced push (CONFLIT-13); the rejected state is what ST-28 flags when a decision comes back (AC-17.3).

Two things differ from the 2026-10 cadre, both because the tool has since gained a store and pilot-only actions (ST-A1, ST-36, ST-44): the verdict is **a record in the pilot's store, written by a pilot-only action**, not a line in a file of the branch (D-5); and it is therefore **written from the interface's pilot route behind the presence window**, while the terminal and MCP **read** it (arbitrations A-1 and A-2: defaults taken and flagged, because both depart from what the cadre and the sheet say).

Size M. Zone Core / Full for the verdict rule and record, Std for the wiring (`zones.toml`).

## User Stories

### US-1: judge a decision
**As** the pilot reviewing an agent's PR, **I want** to accept or reject each decision, with an optional reason, **so that** I keep what I judged and the agent can see it (US-16, AC-16.3).
- [ ] AC-1.1: an action sets the verdict of one decision of one PR: `accepted`, `rejected` or `to_review` (back to unjudged), with an optional one-line reason; the decision must be one of the decisions of the head I was shown.
- [ ] AC-1.2: only the pilot can set it: from the interface's pilot route, with the presence window open. The terminal and MCP refuse it (`pilot_only`); an agent cannot accept its own decisions.
- [ ] AC-1.3: setting the same verdict again changes nothing (no new write); changing it overwrites, the history stays in the log.
- [ ] AC-1.4: nothing is written when the presence window is closed, the decision is unknown, or the reason is invalid.

### US-2: read the verdicts of a PR
**As** the pilot (panel), a **session** (to learn what was rejected and why) and **ST-28**, **I want** the decisions of a head with their verdict and the verdicts that no longer apply, **so that** nobody reconciles ids by hand.
- [ ] AC-2.1: a read action returns, for a PR and a head, every decision of that head with its state (`to_review` when no verdict applies) and reason, and the list of stale verdicts.
- [ ] AC-2.2: it is a pure read (GET on the interface, no write, ST-35 INV-166), the same on CLI, MCP and the interface.
- [ ] AC-2.3: a verdict follows the PR across pushes, a forced push included: an accepted decision whose id and digest are unchanged in the new head reads `accepted` with nothing to redo (AC-17.2); one whose id or digest changed reads `to_review` and its verdict is listed as stale (CONFLIT-13: signalled, never silently dropped).

### US-3: a verdict is neither forgeable nor transferable
- [ ] AC-3.1: a verdict is bound to the decision it was given to: same `id` **and** same `digest`. A decision that changed meaning under the same id is `to_review` again.
- [ ] AC-3.2: no file of the repository is read as a verdict: a PR's author cannot accept its own decisions by committing a file.

## Global business rules
- A rejection is a **signal**, not a gate (AMB-19, default pending Quentin, A-3): it blocks no merge and fails no check; ST-53 may read it later.
- Verdicts are never deleted by the tool; a verdict that stops applying is kept and listed as stale, and applies again if the decision returns unchanged (AC-17.3 follows).
- A verdict does not alter the decision, the summary or the check's verdict (INV-72).

## Out of scope (named follow-ups)
1. The interface control (button, reason field, chip): Quentin's call on the frame, options in `01b_ux.md`; a small Gen React follow-up once chosen.
2. The iteration delta, the words "N acceptances lost", the "a rejected one is back" flag: ST-28, which reads `stale` from here.
3. Publishing verdicts on the PR: ST-29. The Action runs in CI without the pilot's store; what it shows of verdicts (nothing, or an export the pilot pushes) is that story's decision (A-2).
4. A shareable `.arbitre/decisions/<branch>.toml` as an **export** of the pilot's verdicts (A-2, option b).
5. Several reviewers: one pilot, one store.
6. A verdict on a branch with no pull request yet (the key needs the PR locator).

## Hypotheses
- H-1: one pilot per store; the verdicts of a PR are theirs alone.
- H-2: ST-28's `digest` of a decision's substance is a sound "same meaning" test; the `summary` text is not (a dependency bump keeps it).
- H-3: the PR locator `owner/repo#n` is known where the panel is open (ST-53 holds it).

## Arbitrations
See `arbitrations.md` (A-1 to A-6). Defaults taken, pending Quentin.
