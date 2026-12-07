# Review: ST-12 PR 1a (recurring blocks and net capacity)

Phase 8, T-1 to T-3. The `reviewer` and `ponytail:ponytail-review` skills returned instructions only; both were applied by hand, adversarially, on the diff against `origin/main`.

## Verdict: APPROVED

## Conformity with the specs
| Rule / case | Status | Where |
|---|---|---|
| RG-ST12-5 grammar, checks, replace on re-declare (31, 32) | covered | `block.rs` unit tests, `tests/blocks.rs` |
| `block.remove`, `block_not_found`, read-back, `logged_as: delete` (33, 42) | covered | `tests/blocks.rs`, `tests/plan.rs` descriptors |
| Stored block that does not decode: ignored, listed with `problem`, `bad_block` (34) | covered | `tests/blocks.rs`; removed records are not reported |
| Blocks net of calendar, capped by it, closed day takes nothing (9-11) | covered | `block::taken`, tests |
| `plan.day` net capacity and `blocks`; overflow and push on it (8, 35, 36) | covered | `dayplan::capacity_of` |
| Weekend closed with or without agenda, after an agenda error (12, 46; A-10) | covered | `day::bare_days` fallback |
| A-8: block actions open to any caller | covered | test with `Author::Assistant` |

## Findings
- R-1 (minor, fixed): `format!("{}", n)` in `Recurring::changes`; now `to_string()`.
- Ponytail: `capacities(n)` always receives 1 in this PR. Kept: PR 1b needs the one-read window and `capacity_of` is its single-day wrapper, so no speculative code remains unused (clippy clean). `DayCap` carries only `capacity` and `blocks`; PR 1b adds `date` and `closed` when it reads them (adding them now would be dead code).
- Ponytail: no flag, no second weekend rule, no new store helper; `day::dates` extracted from `read_days` instead of duplicated.
- Not done on purpose: unit tests of `Recurring::decode` (needs a `RecordState`; covered at module level, including the 1440 boundary read back and the `days` field).
- Follow-up outside this PR: when #204 merges, add one line to ST-09 A-5, "superseded by ST-12 A-10" (its arbitration file is not on this branch).
- Input type errors (a non-string `days`) rely on the surface's schema check, as `plan.capacity.set` does.

## Mutation catch-up (suspended during sprint v4.1)
`block.rs`, `blockact.rs`, `dayplan.rs` (`capacities`, `capacity_of`), `day.rs` (`bare_days`, `dates`).

## Independent review
Read adversarially against `origin/main`, specs cases 8 to 12, 31 to 36, 42, 46, A-8 and A-10. Six mutants run by hand, all killed: deleted records no longer filtered, calendar cap removed from `taken`, fallback reason replaced by `read`, undecodable block counted as 1440, `WEEKDAYS` with Saturday, weekday offset from Sunday.
- No contract type changed (`arbitre-core` untouched); one source of truth holds: `capacity_of` wraps `capacities`, weekend closed in `calendar_day` for read and fallback alike, the fallback names the port error id.
- Note for PR 1b: `capacities` drops a date `calendar_day` cannot bound, and `DayCap` carries no date, so with `n > 1` a dropped day would shift the rest. Unreachable with generated dates short of year 9999; 1b should add `date` to `DayCap` (it needs it anyway) and test `n > 1`, which no test exercises yet.
- Bitmask weekday set and `DayCap` are small and justified; no change asked.
- ST-09 A-5 now carries the "superseded by ST-12 A-10" line.
