# Requirements: ST-43, Seeing usage limits coming, and work that goes on without me

Sources: `.ctdd/cadre/04_plan.md` § "Après la V1" (ST-43, M, arbitration medium, 296 min; part of the V1 by Q-G5-2) and v4.2 (lane A, after ST-38b); frame `.ctdd/cadre/01_story.md` US-31 (AC-31.1 to 31.4); `02_specs.md` SPEC-US-31 (RG-31.1 to 31.6; PROP-42, 43, 44, 56; INV-142 retired for PROP-56), SPEC-US-30 (RG-30.1: declaration per role, fallbacks "with US-31"), RG-26.1 (state is a function of the report), AMB-34; `05b_da_specs_v4.md` (QD-4: fallback declared per role, otherwise wait and resume); `recalibration_j1.md` (usage limits hit twice on 2026-12-06, about 2 to 3 h of pause, Q-G5-2); `.ctdd/stories/ST-38b/` (roles, model per role, resume, push; read from `origin/st-38b/story`, not yet merged); wireframe `.ctdd/stories/ST-45/wireframe/README.md` (overview, number "sessions running out of the limit", stub) and `crates/web/ui/src/greyed.ts`. Code read at `5ebd796`. Claude Code facts: `03_archi.md` ("Claude Code facts", each with its source). Written in English. Phase 1 applied by hand: the `story-writer` skill returned instructions only; its rules were followed (business level, explicit out of scope, marked assumptions).

## Context

The real bottleneck of 2026-12-06 was the account's usage limit, not the calendar: it was hit twice, and sessions sat stopped for hours with nobody noticing. The pilot learned it by finding idle sessions. This story makes the module (1) notice that a session stopped because of a limit and say until when, (2) put the session back to work when the limit lifts, without the pilot, (3) switch a session to a fallback model the pilot declared for its role when that can help, and (4) show the consumption it can know about, honestly marked where the tool exposes no ceiling.

The facts bend the frame. Claude Code exposes **no consumption, no ceiling and no percentage** to a program: it only writes, after the fact, a rejected request with the limit's type and its reset time (`03_archi.md`). So "warn at 80 %" (AC-31.2) and "estimated moment of reaching it" (AC-31.1) cannot be built from what the tool gives; the frame's own edge case ("a provider that does not expose its limit: consumption shown without estimate, marked") becomes the **normal** case for this tool. And the two limits seen are account-wide: a fallback model of the same provider does not escape them, so the wait is the main path and the fallback the exception. The story is written for that, and says so in the open.

## Target users

- **The pilot**: wants to know at a glance which sessions are blocked by a limit and until when, to not have to relaunch anything, to declare once what a role falls back to, and to see what the switches and waits were.
- **An agent session**: is woken when the limit lifts, or continues on the fallback of its role.

## User Stories

### US-1 : A limit is noticed and its end is known
**As** the pilot, **I want** a session that stopped for a usage limit to say so and say until when, **so that** I stop finding idle sessions without knowing why.

**Acceptance Criteria:**
- [ ] AC-1.1 : Within one poll of the session's last message, a session whose conversation ended on a usage-limit rejection shows "waiting for a limit" with the kind of limit (five hours, weekly, other) and the time it lifts.
- [ ] AC-1.2 : The pilot is alerted once per limit event on that session, whatever the wait (minutes or days): the alert names the time it lifts. It is never repeated while the wait stands.
- [ ] AC-1.3 : A session that went on working after the rejection (the limit lifted, or the tool retried) no longer shows the wait.
- [ ] AC-1.4 : A limit event is kept: which session, which limit, when it hit, when it lifts, what the module did about it. The pilot can read the last ones, per provider.
- [ ] AC-1.5 : An account-wide limit event is shown on the provider, not only on the session that hit it: the other live sessions of that provider are listed as exposed.

**Cases:** nominal: a coder hits the five-hour limit, shows the wait until 04:40, one alert; edge: the weekly limit lifts in four days, one alert, the session waits; edge: two sessions hit the same limit, one event per session, the provider line shows one limit and both sessions; error: the tool's last line is unreadable, the session shows no wait (never a guessed one).

### US-2 : The session goes on when the limit lifts
**As** the pilot, **I want** a waiting session to start working again by itself when its limit lifts, **so that** hours of quota are not wasted waiting for me.

**Acceptance Criteria:**
- [ ] AC-2.1 : At the lift time (plus a short margin), the session is woken with a short message saying the limit lifted and to continue, through the same route as the pilot's pushed answers (ST-38b): never while it works, never against the work item's cap or phase rules.
- [ ] AC-2.2 : If the session is rejected again right after the wake, the module waits for the new lift time; after three failed wakes for one event it stops and alerts once ("limit not lifting").
- [ ] AC-2.3 : A session the pilot stopped on purpose while it waited is not woken.
- [ ] AC-2.4 : The wake is visible: it appears in the event with its time and outcome.

**Cases:** nominal: lift at 04:40, wake at 04:41, session continues; edge: the machine restarted during the wait (session stopped, not by the pilot), the wake resumes it; error: pilot stopped it, nothing happens; edge: still rejected at the wake, backoff, then alert after three tries.

### US-3 : A fallback model per role, used when it can help
**As** the pilot, **I want** to declare, for each role, the models a session may fall back to when its model's limit is reached, **so that** cheap work continues on another model instead of waiting.

**Acceptance Criteria:**
- [ ] AC-3.1 : The pilot declares an ordered list of fallback models for a role (at most three), in the same declaration as its model and effort. A session cannot declare or change it.
- [ ] AC-3.2 : When a limit that is specific to the session's model is reached and the role has an untried fallback, the session continues on the first untried fallback of its role, and never on a model the role does not declare.
- [ ] AC-3.3 : When the limit is account-wide, or its scope is not known, or the role has no fallback, or the tool cannot continue a conversation on another model, the session waits (US-2).
- [ ] AC-3.4 : Each switch is visible: which session, model before and after, why, until when the first model is limited. It is kept.
- [ ] AC-3.5 : After a switch the session is not flagged as running "the wrong model" (ST-38b gap alert) and keeps showing its role's primary model next to the one it runs.

**Cases:** nominal: a limit specific to the main model, two coders with a fallback switch, the decider without one waits; edge: first fallback also limited, the second is tried; edge: all fallbacks tried, wait; error: a five-hour account-wide limit, no switch even with fallbacks declared.

### US-4 : What consumption is known, and what is not
**As** the pilot, **I want** to see how much OpenArbitre's own sessions consumed and to be told plainly what the tool does not let me see, **so that** I do not read an invented percentage.

**Acceptance Criteria:**
- [ ] AC-4.1 : The pilot reads, per provider, the consumption of the sessions the module started (per session and per role) as the tool counts it, marked "OpenArbitre sessions only".
- [ ] AC-4.2 : Where the tool exposes no ceiling, no estimate of the moment of reaching a limit is shown, and the line says "ceiling not exposed by the tool".
- [ ] AC-4.3 : The rules "warning before a limit" and "estimated end" are shown as watched rules of the provider, with the reason (existing watched-rule list).
- [ ] AC-4.4 : The number "sessions running out of the limit" of the overview can be read from one read-only action (the screen itself is an interface story).

**Cases:** nominal: two sessions with counts, no estimate, marked; edge: the count of one session cannot be read, it shows "unknown", never 0; edge: a provider that does expose a ceiling later (a future launcher) is displayed with its estimate by the same view.

## Business rules

- A limit is a fact of the tool read from what the tool wrote; the module never infers a limit from a silence.
- A session never moves to a model its role does not declare. The pilot alone declares roles and their fallbacks.
- A wake never interrupts a turn, never ignores the cap or the phase rules, and never revives a session the pilot stopped.
- One alert per limit event per session.

## Out of scope

- Other providers and their keys (RG-30.5); a fallback to another provider. The view already carries a provider key, one value today.
- Predicting a limit, a pilot-declared budget, a spending cap per chantier; the "warning at 80 %" (not buildable from the tool's output, see arbitrations A-1).
- Account-level consumption by sessions the module did not start (the pilot's terminal sessions).
- Returning a session to the main model after a switch (AMB-34: arbitrations A-4).
- Choosing the model of a session from its task or cost; the orchestrator's decisions (ST-50).
- A screen: the interface stories wire the overview number and the roles form to the actions added here.
- Pausing running sessions before a limit hits.

## Hypotheses

- [HYPOTHESIS] The last assistant line of the conversation's transcript carries the rejection (`error: rate_limit`, `quotaLimits`) as it did in the 12 local samples; the format is undocumented, so the read fails soft to "no event".
- [HYPOTHESIS] A background session that hit a limit ends its turn (state idle or done) rather than looping; not measured with `--bg` (listed for the live run, `arbitrations.md` A-5).
- [HYPOTHESIS] Continuing a conversation on another model needs the saved flags re-passed with `--model` (a copy with a new id, S7 Q4); not measured. The fallback switch ships behind a capability that the live run turns on.
- [HYPOTHESIS] Only `five_hour` and `seven_day` limits exist for this account's sessions; a model-specific limit type has never been seen locally and its name is unverified.
- [HYPOTHESIS] Semi-trusted agents (as ST-38a/b).

## Open questions

All in `arbitrations.md` (A-1 to A-8).
