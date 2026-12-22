# ST-225, P0: a source of a decision opens at once

Light cycle, zone Std (interface only, no served shape, no stored record).

## Need

On 2026-12-22 the pilot opened the only source of a decision (#589, `crates/agents/src/work.rs` 1-285). The panel said "Reading lines…" and never showed the text, so the source stayed "0 of 1 opened" and the verdict stayed locked.

## Cause

The excerpt needs the declared repositories. Each mount of the panel read `anvil.project.list` again and sent nothing before its answer, although the page already had one. `useRead` dropped an answer when the store changed before it arrived: with agents writing to the store faster than the list answers, the panel waited for ever. The list is reread by every screen that uses `useProjects`.

The excerpt itself is not the cause: 85 ms at a machine load of 35 (deployed build, #589, five git processes, no report, no parse). Two multipliers exist: about 55 ms for each declared repository tried before the right one (521 ms with eight others), and the 60 reads of "File changes" when they are open (1.2 s for a source behind them).

## Acceptance criteria

- AC-1 The review page reads the declared repositories once and hands them to its panels: a source that opens never waits for a read of its own.
- AC-2 A store that changes faster than a read answers does not starve that read: the late answer is shown, the newer one replaces it, an older one never replaces a newer one.
- AC-3 The declared repository whose folder is named like the pull request's repository is tried first.
- AC-4 A refused project list is said in the panel; when another list arrives, the source is read with it.
- AC-5 This PR does not touch what counts as opened. ST-235 changes it (pilot, 2026-12-22: only a text that was shown counts, a failed read never does).

## Tasks

- T-8 The four corrections, red first in `render/review-live.mjs` and `live.test.ts`.
