# Requirements: ST-43, Seeing usage limits coming (v2, reduced scope)

Sources: `.ctdd/cadre/04_plan.md` § "Après la V1" (ST-43, M, arbitration medium; part of the V1 by Q-G5-2) and v4.2; frame `.ctdd/cadre/01_story.md` US-31 (AC-31.1, 31.2, 31.4 kept in part; AC-31.3 moved to `backlog.md` BL-6); `02_specs.md` SPEC-US-31 (RG-31.1, 31.2, 31.4, 31.5, 31.6; PROP-42, 43, 44); `recalibration_j1.md` (usage limits hit twice on 2026-12-06, about 2 to 3 h of pause); QD-4 in `05b_da_specs_v4.md` (fallback per role: now BL-6); Quentin's answers of 2026-12-07 (`arbitrations.md`, "Decisions"); `.ctdd/stories/ST-38a/` (the `--settings` OpenArbitre passes to each session it launches), `.ctdd/stories/ST-38b/` (read from `origin/st-38b/story`: `tool_session`, transcript tail read; needed only by US-3); wireframe `.ctdd/stories/ST-45/wireframe/README.md` (overview, "sessions running out of the limit") and `crates/web/ui/src/` (greyed parts). Code read at `a3f58ba` (main `5ebd796`). Claude Code facts: `03_archi.md`, each with its source. Written in English. Phase 1 applied by hand: the `story-writer` skill returned instructions only; its rules were followed.

Revision note: v1 (commit `a3f58ba`) concluded that Claude Code exposes no consumption. That was wrong: the JSON a status line command receives carries the 5-hour and 7-day usage. v1 had looked at `agents --json` and transcripts only. The wake at lift and the fallback models of v1 are out of this story (BL-6).

## Context

On 2026-12-06 the account's usage limit was the real bottleneck: hit twice, 2 to 3 hours of pause, noticed late. The pilot needs to see the 5-hour and 7-day usage with their reset times before the limit hits, to be warned when the 5-hour usage passes 80 %, and to see when a session stopped because the limit was hit. Claude Code gives a program the usage percentage and reset time of both windows through the **status line** mechanism: a command declared in the settings receives that JSON on stdin. OpenArbitre already passes its own settings to every session it launches, so it declares **its own** command there, never a script of the user's, and stores the latest reading. The user's own status line is untouched.

One thing is not known and decides how much of this works for background sessions: whether a `--bg` session (no terminal) runs its status line command at all. It is settled by the live run shared with ST-38b (`arbitrations.md`, A-1). Without it, the only source left is the record of a limit being **hit** in the transcript, and the gauges say "unavailable".

## Target users

- **The pilot**: wants the two gauges always in view in the interface, a warning at 80 % of the 5-hour window, and to know which sessions are blocked by a hit limit and until when.

## User Stories

### US-1 : The usage gauges, from a source OpenArbitre owns
**As** the pilot, **I want** to read my 5-hour and 7-day usage and when each resets, **so that** I see a limit coming instead of finding stopped sessions.

**Acceptance Criteria:**
- [ ] AC-1.1 : For each of the two windows (5 hours, 7 days) the pilot reads the percentage used and the reset time, and the time of the reading.
- [ ] AC-1.2 : The reading comes from the sessions OpenArbitre launched, through a command OpenArbitre declares for them. The pilot's own status line and settings are not read, written or required.
- [ ] AC-1.3 : A window whose reset time has passed is no longer shown as a value ("reset, waiting for a new reading"). A reading older than 15 minutes is shown with its time and marked old.
- [ ] AC-1.4 : When no reading exists (no session reported, the tool gives none, or the account has no such limits), each gauge says "unavailable" and why, never 0 %.
- [ ] AC-1.5 : A reading that is not a number between 0 and 100, or a reset time that is not plausible, is ignored for that window; the other window is kept.

**Cases:** nominal: two sessions running, 5 h at 23.5 % resetting at 14:20, 7 d at 41.2 %; edge: only the 5-hour window is present (the tool may omit either independently); edge: the 5-hour window passes its reset with no new reading: "reset"; error: percentage 140, or text; edge: no session ever reported: "unavailable".

### US-2 : A warning before the 5-hour limit
**As** the pilot, **I want** to be alerted once when the 5-hour usage passes 80 %, **so that** I can arrange my work before sessions stop.

**Acceptance Criteria:**
- [ ] AC-2.1 : When the 5-hour usage reaches 80 % or more, one alert is raised for that window; it names the percentage and the reset time.
- [ ] AC-2.2 : It is not repeated for the same window, even if the usage goes under and over 80 % again, nor at each new reading. A new window (a later reset time) can raise a new alert.
- [ ] AC-2.3 : The alert stays visible until its window resets, and is readable by every surface that reads the usage.

**Cases:** nominal: 79 % then 81 %, one alert; edge: exactly 80 %, alert; edge: 85 % at the first reading ever, alert; edge: 90 % then 70 % then 90 % in one window, still one; edge: next window, a new alert.

### US-3 : A limit that was hit, and until when
**As** the pilot, **I want** a session that stopped because the limit was hit to say so and say until when, **so that** idle sessions do not stay unexplained.

**Acceptance Criteria:**
- [ ] AC-3.1 : Within one poll of the session's last message, a session whose conversation ended on a usage-limit rejection shows "limit hit" with the kind of limit (five hours, weekly, other) and the time it lifts.
- [ ] AC-3.2 : The pilot is alerted once per limit event on that session, naming the time it lifts. Never repeated while the event stands.
- [ ] AC-3.3 : When the session goes on working after the rejection, the event is closed and no longer shown.
- [ ] AC-3.4 : Events are kept and readable (the last ones: session, kind, hit time, lift time).
- [ ] AC-3.5 : This is the **only** source of limit information when the status line source gives no reading (US-1 AC-1.4): the gauge side says "unavailable" and the event side still shows what was hit.

**Cases:** nominal: a coder hits the 5-hour limit at 03:12, shows "limit hit until 04:40", one alert; edge: the weekly limit lifts tomorrow, one alert; edge: the tool's last line is unreadable, no event (never guessed).

### US-4 : Always in view in the interface
**As** the pilot, **I want** the two gauges and the alerts on every screen of the React interface, **so that** I do not have to open a page to know.

**Acceptance Criteria:**
- [ ] AC-4.1 : The two gauges (5 h, 7 d) with percentage, reset time and age of the reading are visible on every screen, not only the overview.
- [ ] AC-4.2 : The 80 % alert and the number of sessions blocked by a hit limit are shown with them; an alert is announced like the existing alerts of the interface (readable by a screen reader).
- [ ] AC-4.3 : An "unavailable" gauge says why in words and is visibly not a value (no empty bar that reads as 0 %).
- [ ] AC-4.4 : The overview's number "sessions running out of the limit" (wireframe `01a`, stub until now) is real.

**Cases:** nominal: both gauges, one alert; edge: the server cannot answer, the block says it cannot read, not "0 %"; edge: the usage action is missing from the server's catalogue, the block is greyed with its story (the existing real-or-greyed rule).

## Business rules

- The usage shown is the account's, as of the last reading of a session OpenArbitre launched; it is never computed, extrapolated or estimated by the module.
- OpenArbitre never reads, edits or depends on the user's own settings or status line script.
- One alert per window (80 %) and one per limit event; never repeated while the situation stands.
- An absent reading is "unavailable", never zero.

## Out of scope

- Waking a session when its limit lifts, fallback models per role, several providers and models, a switch of model (all `backlog.md` BL-6).
- A pilot-declared budget, a spending cap, an estimate of the moment a limit will be reached (the percentage and reset time are shown as given).
- The spend limit behind a gateway (`rate_limits.spend_limit`).
- Usage by sessions the module did not start, except as the account percentage that the module's sessions report.
- Alert at 80 % of the 7-day window (asked for the 5-hour window only).
- Pausing or stopping sessions as the usage grows.
- Notification delivery outside the interface (the bell, browser notifications: no story yet).

## Hypotheses

- [HYPOTHESIS] A `--bg` session runs its status line command; **unknown**, settled by the live run (A-1). Without it, only US-3 gives information.
- [HYPOTHESIS] The pilot's account type returns `rate_limits`: the documentation says only claude.ai Pro, Max and Ultra subscribers (or a gateway with a spend limit), and `claude auth status` on this machine says `subscriptionType: team`. The pilot's own status line script reads those fields; whether they show for him is to check (A-2).
- [HYPOTHESIS] The usage of a window does not need to be monotonic: the newest reading wins.
- [HYPOTHESIS] The last assistant line of the transcript carries the limit rejection as in the 12 local samples (US-3); undocumented, fail-soft.
- [HYPOTHESIS] Semi-trusted agents (as ST-38a): a session can report a false usage; the guard is validation, not trust.

## Open questions

`arbitrations.md` (A-1 to A-3).
