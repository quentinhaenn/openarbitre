# Arbitrations for Quentin: ST-43 (none answered yet)

The specs and plan hold the recommended option of each entry; a different answer is cheap to apply before phase 6. A-1, A-2, A-3, A-6 and A-7 change code; A-4 and A-8 change a default; A-5 gates a merge and a capability. Nothing blocks phases 1 to 5. The facts behind the recommendations are in `03_archi.md` ("Claude Code facts", each with its source).

## A-1 : No forecast and no 80 % warning, events only
- **Question**: the frame (RG-31.1, 31.2, AC-31.1, AC-31.2) asks to show consumption against each limit, an estimated moment of reaching it, and a warning at 80 %. Claude Code exposes no ceiling, no percentage and no warning event to a program (`agents --json` has no usage field; the transcript only records a limit after it is **hit**, with its kind and `resetsAt`). Nothing to divide by.
- **Options**: (a) build what is provable: notice a hit, say until when, wake the session at the lift; show the module's own token counts marked "OpenArbitre sessions only"; the forecast and the 80 % warning become watched rules with the reason; (b) add a pilot-declared ceiling (tokens per window) and warn at 80 % of it; (c) learn a ceiling from past hits.
- **Recommendation**: (a).
- **Why**: (b) and (c) compare counts the tool does not weigh the way its limit does (models, cache, the pilot's terminal sessions all draw on the same account), so the 80 % would be a made-up number. (a) fixes what actually cost 2 to 3 hours on 2026-12-06: sessions sitting stopped unnoticed and unresumed. Cost: AC-31.1 and AC-31.2 are met only in their "provider that does not expose its limit" edge form. A future launcher that exposes a ceiling plugs into the same view (`Capability::LimitCeiling`).

## A-2 : Switch to a fallback model only for a model-scoped limit
- **Question**: RG-31.3 switches to the role's fallback "when a limit is reached". Both limit kinds seen locally (`five_hour`, `seven_day`, 12 lines) are account-wide: another model of the same provider hits the same wall. A model-specific kind (`seven_day_<model>`) has never been seen here; its name is unverified.
- **Options**: (a) switch only when the kind is model-scoped (a table, unknown kinds count as account-wide and wait); (b) switch on any limit anyway; (c) build no switch in the V1, wait only.
- **Recommendation**: (a), with the switch behind the capability of A-5 so it stays off until measured.
- **Why**: (b) restarts a conversation as a copy (S7 Q4), re-bills its whole context and then hits the same limit. (c) drops "repli déclaré par rôle" of QD-4 while its cost is one pure function and one wiring task; if time is short it is PR 3, the cut of A-7.

## A-3 : Waiting is a value beside the state, not a new state
- **Question**: the frame lists `attente de limite` among the session states (RG-26.1).
- **Options**: (a) a derived field (`limit` on the session list, from an open event), `State` untouched; (b) a new `State::WaitingLimit`.
- **Recommendation**: (a).
- **Why**: RG-26.1 defines state as what the tool reports; the tool never reports a limit state (it just ends the turn). A variant means every `match` on `State` in two crates changes for a value that only the module computes. "Attend le pilote" is already a derived value displayed next to the state; this follows it.

## A-4 : No automatic return to the main model after a switch
- **Question**: AMB-34 proposes "yes, at the next task boundary, visibly".
- **Options**: (a) no return in V1: the session stays on the fallback, the list shows primary and running models, the next launch of the role uses the primary; (b) return at a task boundary.
- **Recommendation**: (a).
- **Why**: a session has no task boundary the module can see; returning would be another copy and another re-billed context at an arbitrary moment. Revisit if switches turn out frequent.

## A-5 : A live contract run, and what it would turn on
- **Question**: three behaviours are unmeasured and ST-38a/38b's own live run (their A-6) was never done: (1) a `--bg` session at a limit: does the turn end, what does `claude agents --json` show; (2) the stop then `--bg --resume <id> <text>` wake after a lift (the same call as ST-38b); (3) `--bg --resume <id> --model <m>` with the saved flags re-passed: does it keep `--settings` (token, sandbox) and the name. Hitting a real limit on purpose is not an option; (1) can be taken from the next real rejection of a background session, (2) and (3) from a trusted scratch repository at low cost (haiku, effort low).
- **Options**: (a) one run for ST-38b and ST-43 together before PR 2 of ST-43 merges, with `#[ignore]` cases left in `agents_session_live.rs`; the `ResumeWithModel` capability stays off until (3) is seen; (b) no run, the wake and the switch stay fixture-proven and the PR says so; (c) run only what ST-38b needs.
- **Recommendation**: (a).
- **Why**: the wake is the value of this story and it rests on one undocumented behaviour; a wrong guess means a session that never resumes while the screen says it will. About 15 minutes and under a dollar (S7 spent $0.30 on 10 sessions).

## A-6 : The module wakes a session by itself (amends "no session is pushed text unless the pilot answered")
- **Question**: ST-38b limits pushes to the pilot's answers and the pilot's free text (its RG-25.12 amendment, A-1). Resuming a limited session "sans action du pilote" (AC-31.3) is a push of the module's own, fixed text, origin `limit`.
- **Options**: (a) accept a module-origin push of fixed text (`OpenArbitre: the usage limit lifted (<kind>). Continue where you stopped. [key]`), refused when the pilot stopped the session, subject to the cap and the phase; (b) resume without any text (a bare wake, no message); (c) wake only after the pilot's go (a gesture per wake).
- **Recommendation**: (a).
- **Why**: (c) defeats the story (you are asleep at 04:40). (b) wakes a conversation that has nothing to continue from: the last turn ended on an error, and an empty resume may start it idle. The text is fixed, with one validated word, so it is no new way for an agent to steer another.

## A-7 : Slicing, and what to cut if the usage budget is short
- **Question**: three PRs.
- **Options**: (a) PR 1 read, store, alert, view (T-1 to T-4); PR 2 wake (T-5, gated by A-5); PR 3 fallbacks and switch, restart, live cases, docs (T-6, T-7); (b) one PR; (c) detection and wake only, fallbacks deferred.
- **Recommendation**: (a); if time is short cut PR 3 (the switch is the exception path under A-2).
- **Why**: PR 1 alone already ends "sessions idle for hours without anyone knowing" and is shippable. 530 min of human-scale tasks against 296 in the frame (+79%): the frame counted the event read, the wake with backoff and cancel, the switch and the view as one line. Divided by 3 for agents it is about 3 h against the 2.5 h of plan v4.2.

## A-8 : Use the tool's own `--fallback-model`?
- **Question**: `claude --help` (2.1.337) offers `--fallback-model <model>`: "models to fall back to when the main model is busy or unavailable (comma-separated, in order). The main model is tried again at the start of each turn". It could replace the module's switch (no copy, no re-billed context, a return to the main model for free), if it applies to a usage limit and to `--bg`. The help does not say; "busy or unavailable" reads as overload. Every rejection sample shows `unifiedRateLimitFallbackAvailable: false`.
- **Options**: (a) not now: ST-43 builds the module-side decision; the live run (A-5) also tries the flag on a launched session and reports whether it covers a limit; (b) pass the role's fallbacks to `--fallback-model` at launch from this story; (c) drop the module-side switch and rely on the flag alone.
- **Recommendation**: (a).
- **Why**: (b) and (c) bet the story on a flag whose scope nobody measured. If A-5 shows it covers limits, the decision is cheap to revisit: T-6 shrinks to a launch argument and the capability `ResumeWithModel` is never needed.

## Minor points taken as defaults (say if you want another)

- Constants: `LIFT_MARGIN` 60 s, `WAKE_BACKOFF` 300 s, `K_WAKES` 3, `MAX_FALLBACKS` 3, last 10 events in the view. A rejected-again wake is one of the three tries.
- One alert per event, including a weekly limit that lifts in a day or more: the same single alert.
- The pilot's stop in OpenArbitre cancels the wait; a `claude stop` typed by hand does not (stated ceiling).
- A replaced role declaration without `fallbacks` clears them (a declaration is replaced whole, as in ST-38b).
- Consumption is the job file's `tokens`, labelled as the tool counts it, never turned into a ratio or an end time.
- Start condition: ST-38b merged; the plan names its designed files and re-reads the merged code first.
