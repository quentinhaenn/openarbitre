# Implementation notes and review: ST-38a

(The `reviewer` and `ponytail:ponytail-review` skills returned instructions only; applied by hand to the diff.)

## Deviations from the plan
| # | Deviation | Why |
|---|---|---|
| D-1 | One branch, three commits, but T-7 (adapter) sits in commit 1 | `lib.rs` and the `serde_json` edge land once; no separate merge needed |
| D-2 | `base` other than the repository head is refused (`base_unsupported`) | the frozen `Repo::worktree_add` has no base argument; amendment needed |
| D-3 | Adapter lives in `arbitre-agents` and `arbitre-agents` depends on `serde_json` | JSON parsing; already a workspace dependency, no new crate |
| D-4 | No in-process wiring tests with `SimLauncher`; wiring is tested through the binary with a fake `claude` script, and `plan_poll` (the poll's logic) with `SimLauncher` in `crates/agents/tests/launcher.rs` | the data directory comes from the store path of the process; an in-process test would write to the user's real data directory |
| D-5 | Freshness is the time of the last good read in `<data>/sessions/read-at`; ended sessions do not age | avoids a store write per poll (spec 2.5 "writes only what changed") and keeps the cap from filling with aged stopped sessions |
| D-6 | A poll with no started session does not call the tool | one `claude` process per 10 s for nothing otherwise |
| D-7 | `sandbox_unsupported` is tested on the pure rule only | the Claude Code adapter declares `restrict`, so the binary cannot reach it |
| D-8 | Identity is checked before the deposit's form checks | a wrong claim is refused first |
| D-9 | `ARBITRE_CLAUDE`, `ARBITRE_CLAUDE_BUDGET_USD` variables | fake tool for tests; budget cap for the local run |
| D-10 | `NOT_IMPLEMENTED` message no longer says ST-38a | worktrees are implemented |

## Skipped
- A6 contract run: not done (no trusted scratch repository; see `docs/decisions/ST-38a-launcher.md`). The real tool's refusal of an untrusted repository was observed twice, which exercised `Untrusted` -> `repo_not_trusted` end to end.
- M9 exclude entry for `.claude/.cc-writes/` (to confirm in the contract run).
- Alert as a signal (A5 only asks for the session field).
- `idle_threads` is Linux-only: updated (6 names, `session` = 1), not run on this Mac.

## Reviewer pass (conformity)
| Item | Status |
|---|---|
| INV-ST38a-1 (state = fresh report else unknown) | covered: unit, proptest |
| INV-ST38a-2 (copy and branch unique) | covered: pure + two real worktrees |
| INV-ST38a-3 (capability gap watched) | covered |
| INV-ST38a-4 (never bypass; downgrade refused) | covered: argv asserted, `sandbox_downgrade` through the binary |
| INV-ST38a-5 (failed read never not_found) | covered: pure + binary |
| INV-ST38a-6 (token nowhere stored) | covered: scan of every write, argv, outputs |
| PROP-ST38a-1..5 | covered (1 sim + proptest; 2 two processes; 3 each refusal step; 4 sim vanish/stop; 5 binary) |
| RG-ST38a-1.1 steps | all; step order asserted by "nothing left" checks |
- R-1 (minor, fixed): `deposit` exceeded the complexity gate; split into `deposit`/`deposit_as`/`proven`.
- R-2 (minor, fixed): `reserve` took `n_sessions` it re-read; dropped the parameter.
- R-3 (open, minor): `idle_threads` unverified here.

## Ponytail pass
- `agents.rs`: yagni: `Agents::with_launcher` with no caller. Inlined into `new` (done).
- `agents_session.rs`: shrink: `KEEP_ALERTS` trimming, kept (bounded record) -- 4 lines.
- `launcher.rs`: `Capability::ReadState`/`Stop` are declared but no rule reads them; kept, they are the port's vocabulary (specs list them).
- Nothing else to cut.

## Wrong cases tried (each test fails when the code is broken)
- `state_of`: age `<=` -> `<`: `an_ended_session_does_not_age_and_the_others_do` fails (a boundary test sits beside it).
- `check_cap`: `>=` -> `>`: `the_cap_refuses_at_n_and_not_at_n_minus_one` fails.
- `alert_transition`: re-arm condition removed: `one_alert_per_entry_and_none_on_staying` fails.
- `map_observation`: `busy` -> inactive: `every_state_follows_every_state` fails.
- `Git::worktree_add` (branch left after a failed add) and `worktree_remove` (branch kept on a clean remove, path compared without canonicalisation) failed their tests before the fix.
