# Arbitrations for Quentin: ST-43 (reduced scope; decisions of 2026-12-07 recorded, three questions open)

v1 of this file (commit `a3f58ba`, eight questions about forecast, switch, wake and fallback) is replaced. The facts behind the recommendations are in `03_archi.md` ("Claude Code facts", each with its source).

## Decisions (Quentin, 2026-12-07)

| # | Decision | Applied in |
|---|---|---|
| D-1 | Claude Code **does** expose consumption: the status line command receives `rate_limits.five_hour` and `seven_day` (`used_percentage`, `resets_at`). The v1 finding "no consumption exposed" was wrong (it had looked at `agents --json` and transcripts only). Cited: status line documentation, `03_archi.md` | `03_archi.md`, `01_story.md` |
| D-2 | The source is **owned by OpenArbitre**: its own command, declared in the `--settings` it already passes to each launched session, never a script of the user's; the user's status line is untouched | RG-ST43-1.5 |
| D-3 | Whether a `--bg` session (no terminal) runs its status line command is **unknown** and goes to the live run shared with ST-38b. If not: the limit-hit events from the transcript are the fallback and the gauge says "unavailable"; hook input is the next source to check | A-1 below, RG-ST43-1.6, US-3 |
| D-4 | Display and alert: 5 h and 7 d gauges with reset time, always visible in the React interface (the overview number made real), an alert when the 5 h usage passes 80 %, plus the limit-hit event | US-1, US-2, US-3, US-4 |
| D-5 | Wake at lift, fallback models, several providers and models: out of scope, `backlog.md` **BL-6** | `01_story.md` out of scope, BL-6 |

## A-1 : One live run, shared with ST-38b, and what it must answer
- **Question**: the gauge source works only if a launched `--bg` session runs OpenArbitre's status line command. Three more points are undocumented: that command gets the session's `env` (identity), it can write the store when the session is sandboxed, and the account's `rate_limits` appear for a `team` plan (the documentation names Pro, Max, Ultra or a gateway; `claude auth status` here says `team`).
- **Options**: (a) one run for ST-38b's contract cases and these four checks together, before the `UsageReport` capability is declared and before PR 3's live cases are trusted: launch one `haiku`, effort low `--bg` session with the settings OpenArbitre writes (a throwaway `status-line` that logs its stdin keys, `env` names present and whether a write outside the cwd works, with sandbox on and off), send one message, read what was logged; (b) no run: ship the source and the display, the gauge stays "unavailable" if the tool does not run it, the capability stays off; (c) also try hook payloads for `rate_limits` in the same run.
- **Recommendation**: (a), with (c) only if the status line does not run in `--bg`.
- **Why**: about 15 minutes and under a dollar (S7: 10 sessions for $0.30). Without it the V1 value of this story is unknowable: the code would be right and the gauge could be empty for good. PR 1 and PR 2 are written and merged regardless; the capability and the live cases wait for it.

## A-2 : Does your own status line show the 5-hour gauge?
- **Question**: your `~/.claude/statusline.sh` reads `.rate_limits.five_hour` (field names read, nothing else). If it shows a percentage on your `team` account, the tool does send `rate_limits` there.
- **Options**: (a) you check in an interactive session (one glance at your status line) and tell me; (b) skip, the live run (A-1) will show it in the stored readings.
- **Recommendation**: (a): ten seconds, and it removes one of the two reasons the gauge could stay empty.
- **Why**: if it is absent for `team`, the whole gauge feature is moot for this account whatever the background behaviour, and the story should drop to the hit events and say so.

## A-3 : Where the "sessions running out of the limit" number goes on the overview
- **Question**: the wireframe's fourth number does not exist in the real overview (the four cards are waiting, running, planned, pull requests). The gauges are always in the sidebar.
- **Options**: (a) a sub-line on the `Sessions running` card, "n blocked by the usage limit", shown when n > 0; (b) a new card, replacing "Planned today" or a fifth column; (c) only the sidebar block shows it.
- **Recommendation**: (a).
- **Why**: it keeps the four-card grid and the pull-request stub (ST-53) in place; blocked sessions are a subset of running ones, so the sub-line reads naturally. Switchable in minutes if you prefer (b).

## Minor points taken as defaults (say if you want another)

- Alert threshold 80 % (inclusive), 5-hour window only; `old` marker after 15 minutes; a window past its reset reads "reset", not a value.
- The newest report wins per window, except that an earlier `resets_at` than the stored one never overwrites it.
- An identical reading less than 60 s after the stored one is not written.
- An 80 % banner can be hidden in the page (back after a reload); there is no stored acknowledge.
- A report with no session identity is accepted as a pilot-origin report (the gauge is the account's).
- PR 3 (limit-hit events) waits for ST-38b to merge; PR 1 and 2 do not.

## Quentin's answers (2026-12-07)

- **A-1**: yes, the live run shared with ST-38b.
- **A-2**: yes, his own status line shows the 5 h percentage on this account.
- **A-3, changed**: not a sub-line on the overview card. The usage gauges (5 h and 7 d, reset time) sit **in the top bar, next to the Touch ID window chip**, visible on every screen: it is global, shared information he wants to see at all times. The sidebar block is dropped in favour of the top bar. PR 2 is amended accordingly.

## A-4 (PR 3, 2026-12-07): hash of the limit-hit event key
RG-ST43-3.2 says SHA-256; `arbitre-agents` has no `sha2`, and adding it is a foundation amendment. The key only dedupes events (not a security boundary).
- Option 1 (default taken, reversible): FNV-1a through the existing `key::id`.
- Option 2: add `sha2` to `arbitre-agents` and follow the spec literally.
Checked 2026-12-07: `arbitre-core` exposes no SHA-256 helper (`sha2` is a dependency of `cli` and `memory` only), so option 1 holds and RG-ST43-3.2 is amended in `02_specs.md`. Quentin can still ask for option 2.
