# Code review: ST-61, Execution outcome in the request

Phase 8, applied by hand (the `reviewer` and `ponytail:ponytail-review` skills returned instructions only; their formats were followed).

## Verdict: APPROVED

The outcome is read from the executor's own record and shown without writing anything. The server adds two optional keys to `agents.gesture.show`; the page derives the run state and hides actions. Nothing here grants, consumes or runs a go. One known gap is stated, not fixed (ST-72).

## Conformity to specs

| Rule | Status | Evidence |
|---|---|---|
| RG-1.1 (PROP-1, PROP-2) | Covered | `crates/cli/tests/agents_exec.rs`: show after exit 3 (code, cause), process gone (`run_lost`, no outcome), after recovery (unknown, lost, no code), process alive (no `run_lost`); `crates/agents/tests/pilot.rs`: five-key, three-key and wrong-typed records |
| RG-1.2 (INV-1) | Covered | `card.test.ts`: rows 1 to 7, 9 to 11, 13, 14 with literal strings; boundary `outcome.at == authorized_at` |
| RG-1.3 (INV-3) | Covered | each cause, code present and absent |
| RG-2.1 (INV-2) | Covered | no `go` or `done` under unknown, for waiting and authorized |
| RG-2.2 | Covered | row line and panel sentence asserted |
| RG-3.1 | Covered | `liveCheck` call order, source refresh skipped when not offered, refusal returned, no pilot call |
| Matrix row 8, 12, 15 | Row 8 by `unknown` + `authorized`; 12 by never-run; 15 by the refusal test | |

## Conformity to plan and architecture

| Task | Status |
|---|---|
| T-1 | Done: `Outcome` gains `cause`, `code` (`crates/agents/src/pilot.rs` only in `crates/agents`) |
| T-2 | Done: `show` descriptor and body in `agents_reply.rs`; `lost` boolean kept from the existing `is_lost` call |
| T-3 | Done in `card.ts` (`runOf`, `causeWords`, words, actions, `rowVerb`) |
| T-4 | Done: `checkLive` in `store.tsx` via `liveCheck`, panel banner, row line, greyed `askCheck` |
| T-5 | Done: `crates/web/dist` rebuilt |

Deviation: the failed banner of a waiting (critical) request sits in the panel's action block, not a separate section. Frame 07a (stale) is unchanged; its "Dismiss" label vs "Send back" stays DA F-7.

## Issues

### [MINOR] R-1: no UI test of `Panel` and `Needs` rendering
- The rendering of the banner and row line is not asserted (the page has no DOM test harness); their text comes from `card.ts`, which is tested. Accepted.

### [MINOR] R-2: the `agents.reply` outcome has no `cause`
- Left on purpose (archi: session side).

## DA findings

| Finding | Status |
|---|---|
| F-1 done with an old failure | Fixed, tested (row 7) |
| F-2 session can re-run after unknown | Not fixed by design; Quentin chose its own story ST-72; panel copy says "Withdraw the go: the session could still run it again" |
| F-3 outcome older than the go | Fixed, boundary tested |
| F-4 no back door | `liveCheck` calls only `agents.exec.recover` and `arbitre.source.refresh` (test) |
| F-5 records without cause or code | Fixed, tested |
| F-6 action width | Fixed (130 px) |
| F-7 07a wording | Left, noted |

## Wrong cases tried (each made a test fail, then reverted)
- `outcome.at < authorizedAt` to `<=`.
- Keep `go` under an unknown outcome.
- Map a failure to `unknown`.
- Change the `interrupted` cause words.
- "The go still stands" on `waiting` instead of `authorized`.
- A lost run reported as running.
- Server: `run_lost` without the `lost &&` condition (killed once a live-process assertion was added); drop `code` from the `show` outcome.
- Not killed by a test of its own: removing the `cause` read in `Outcome::decode` is covered by `crates/agents/tests/pilot.rs` (not run as a mutation).

## Ponytail review

- `card.ts` `runStatus`: one record of four sentences, only the ones that differ from the existing `status`; lean.
- `store.tsx` `checkLive`: 5 lines over `liveCheck`; the pure helper exists only to make the call order testable (kept).
- No new action, no new server state word, no new dependency, no new file besides the story files.
- `Outcome` fields: both read by `show`, none dead.

net: -0 lines possible. Lean already.

## Mutation catch-up (gate suspended in sprint v4.1)
- `crates/agents/src/pilot.rs` (Std)
- `crates/cli/src/wiring/agents_reply.rs` (Std)
- Page files (`card.ts`) are Gen: no gate.

## Checks run
fmt, clippy (`-D warnings`) on `arbitre-agents` and `arbitre` with `test-actions`; tests of both crates; `npm test` (96) and `tsc --noEmit`. `scripts/ci.sh` not run.

## Independent review

Fresh read by a second reviewer (`reviewer` and `ponytail:ponytail-review` skills applied). Verdict: **APPROVED after one test fix** (done).

- **Read-only**: `show` only calls `is_lost` (a lease probe) and reads `last_outcome`; no store write, no authorization or presence change.
- **Never more optimistic than the truth**: `runOf` rows match RG-1.2. A lost run reads `unknown`, never `running`; failed and unknown outcomes replace the state status; `unknown` removes `go` and `done` for waiting and authorized, and the row verb and panel bar switch to "Check live state". `s.act(..., go)` appears only in the row verb and the panel bar, both behind the filter.
- **Older than the go**: `outcome.at < authorized_at` hides it; equal times show it (conservative, consistent with `recovery`'s `o.at >= started`). Clock skew: both times come from the same host clock; a backward skew could only hide a failure that happened within the skew of the go. Accepted, same ceiling as ST-37.
- **Check live state**: `liveCheck` calls only `agents.exec.recover` then `arbitre.source.refresh`; neither runs, grants or revokes. Recovery closes a lost run as `unknown` and launches nothing (existing ST-37 test).
- **Backward compatibility**: `Outcome::decode` reads `cause` and `code` with `.ok()`: absent or wrong-typed gives `None`; three-key and wrong-typed records are tested.
- **Frame 02b**: banner, no-retry sentence, "Check live state", greyed "Ask the session to check", row line and locked row action are present. Frame 07a unchanged.
- **Mutations tried** (reverted): keep `done` under unknown (killed by `card.test.ts`); `liveCheck` ignores a refused recover (killed); `Outcome::decode` drops `code` (killed by `tests/pilot.rs`); `show` emits `at: 0` (**survived**, no server test read `at`).

### Fixed
- Commit "Assert the outcome time and copy flag in show": `crates/cli/tests/agents_exec.rs` now compares `outcome.at` and `copy_changed` of `show` with the stored record; the `at: 0` mutation now fails.

### Left over (minor, not fixed)
- A lost run with no recorded start renders "since ." (empty time): `executing_since` is missing. Cosmetic; small follow-up.
- A `by_hand` or `decision` request with an unknown outcome also gets the "Check live state" row verb; harmless.
- F-2 (session can re-run after unknown) stays with ST-72, as arbitrated.
- Ponytail: nothing to cut. net: -0 lines.

## Follow-up after Quentin's answers (2026-12-07)
- A-5 real: `crates/web/ui/src/askCheck.ts` (target session, text, grey cases) tested in `askCheck.test.ts`; `show` returns `session`. Wrong cases tried: ended sessions not greyed, unverified not greyed, wrong target id, `session` dropped from the card: each failed a test.
- 07a: Dismiss maps to send-back with a fixed note (arbitrations A-6).
- "since" dropped when the time is absent (test).
- Authorize hidden on unknown only while a go stands; shown again in waiting (tests for both states; wrong case: hiding `go` in both states fails).
- Mutation catch-up files unchanged plus none new (page files are Gen).
