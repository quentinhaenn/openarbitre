# Requirements: ST-61, Execution outcome in the request

Sources: `.ctdd/cadre/04_plan.md` v4.3 (epic 4, row 6; v4.2 sheet: "the executor's result (running, done, failed, unknown) exposed in `agents.gesture.show`, so frame 02b becomes real; no retry offered on unknown"); frames `02b-unknown-outcome` and `07a-stale-request` (`.ctdd/stories/ST-45/wireframe/`); ST-37 (executor), ST-44 (`last_outcome`, `agents.gesture.show`). Code read at `origin/main`. Written in English; phases 1 to 5 applied by hand (the skills returned instructions only; their formats were followed, adapted to the repository's shape).

## Context

The executor (ST-37) runs an authorized request once and records how it ended. The request card ignores that record: a run that failed still reads "Authorized at ..." (the go is kept after a non-critical failure), a run that lost contact reads "Running since ..." forever, and a finished run reads a bare "Done". The pilot cannot tell, from the request, whether the command ran, failed, or may have run. Frame 02b asks for the four outcomes, and for "Check live state" when the outcome is unknown, because running it again could deploy twice.

## Target users

- **The pilot**: reads the request, decides what to do after a run.
- **An agent session**: unchanged (it already reads its outcome through `agents.reply`).

## User Stories

### US-1: See how the run ended
**As** the pilot, **I want** a request that was run to say running, done, failed or unknown, **so that** I never take "Authorized" for "it worked".

**Acceptance Criteria:**
- [ ] AC-1.1: A request whose run is in progress says "Running since <time>".
- [ ] AC-1.2: A request whose last run exited with status 0 says it ran successfully, with the time.
- [ ] AC-1.3: A request whose last run failed says "Run failed" with the time and the exit status when there is one, and no longer says "Authorized" alone.
- [ ] AC-1.4: A run whose process is gone with no outcome written, or whose recorded outcome is unknown, says "Outcome unknown" with the cause in plain words (executor lost contact, ran past its time limit, stopped by you) and the time.
- [ ] AC-1.5: The outcome of an older run is not shown once the pilot gave a newer go.
- [ ] AC-1.6: A request never run shows no outcome.
- [ ] AC-1.7: A failed or unknown run says what the go is now (kept or used up) and what the pilot can do.

**Cases:**
- Nominal: non-critical run exits 2: "Run failed (exit 2) at 17:24. The go still stands; withdraw it to stop a retry."
- Edge: critical target, run fails: the go was used up; the request waits again and says the last run failed.
- Edge: run fails, pilot authorizes again: the failure is not shown, the new go is.

### US-2: Unknown outcome, no retry offered
**As** the pilot, **I want** an unknown outcome to offer no way to run again, **so that** I do not deploy twice.

**Acceptance Criteria:**
- [ ] AC-2.1: With an unknown outcome the panel and the row offer no Authorize; the row's only action is "Check live state"; the panel also keeps Send back, and Withdraw the go when a go is still held.
- [ ] AC-2.2: The row says "Outcome unknown, do not retry", the cause and the time (frame 02b).
- [ ] AC-2.3: The panel says the command may or may not have happened and that running it again could repeat it.

### US-3: Check live state
**As** the pilot, **I want** "Check live state" on an unknown outcome, **so that** I get the freshest facts before deciding.

**Acceptance Criteria:**
- [ ] AC-3.1: The action settles a run whose process is gone (records it as unknown) and re-reads the sources (a request citing a pull request that merged since becomes "source changed", frame 07a), then re-reads the card.
- [ ] AC-3.2: It never runs the command, never grants or consumes a go, never needs the presence window.
- [ ] AC-3.3: It says what it did in one line, and says plainly that it cannot look inside a deploy target.
- [ ] AC-3.4: The frame's second button "Ask the session to check" stays greyed (needs the session chat, ST-50).

### US-4: The frames are the target
- [ ] AC-4.1 (02b): panel banner with the sentence, "Check live state" primary; row line "Outcome unknown, do not retry · <cause> · since <time>".
- [ ] AC-4.2 (07a): a stale request keeps its current rendering (obsolete command struck, Re-check); a stale request that also ran shows no Authorize.

## Business rules

- A run's outcome is read, never written, by this story.
- Unknown is never shown as failed or done.
- The page decides nothing about authorization; it hides actions only.

## Out of scope

- Server-side refusal to run again after an unknown outcome when the go is still held (executor, authorization: separate story, see A-3).
- Asking the session to check (ST-50), mark done by the pilot after verifying, notifications of outcomes.
- Probing a deploy target; any new executor behaviour.

## Assumptions

- [HYPOTHESIS] "Check live state" = settle lost runs + source refresh + re-read (A-1).
- [HYPOTHESIS] Outcome of an older run is hidden once a newer go exists (A-2).

## Open questions

See `arbitrations.md`.
