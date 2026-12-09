# ST-157: plan

Light, zone Std. Tests first, one fresh coder. Checks: `npm test`, `npm run build`. The chantier 5 contract gives the `out` input name (`wait_ms` below); a different name changes `outInput`'s literal after the owner is asked.

## T-1 Project scope of milestones and axis
- Rules: RG-157-1. Files: `gantt.ts`, `gantt.test.ts`. Reuse: `projectOf`, the `buildGantt` fixtures in `gantt.test.ts`.
- Red tests: today `2026-12-09`; projects `bulq` (`AtBulq/bulq`) and `other` (`AtBulq/other`); declared epics `e1` (milestone `M-a`, repo `AtBulq/bulq`) and `e2` (milestone `M-b`, repo `AtBulq/other`); milestones `M-a` target `2026-12-20`, `M-b` target `2027-03-01`; no bars:
  - `scope_drops_foreign_milestones`: scope `'bulq'` gives diamonds with only `M-a` and no table row for `M-b`.
  - `scope_axis_ignores_foreign_dates`: scope `'bulq'` gives `days === 12` (9 to 20 December inclusive).
  - `no_scope_keeps_everything`: no scope gives `days === 83` and both milestones.
  - `a_milestone_without_epic_is_kept_without_scope_only`: milestone `M-c` (no declared epic): kept without scope, dropped with scope `'bulq'`.

## T-2 Scale and labels
- Rules: RG-157-2. Files: `gantt.ts` (`scaleFor`, `maxChars`, `shortLabel`), `Gantt.tsx` (reads the container width with a `ResizeObserver`; no test).
- Red tests:
  - `wide_container_caps_at_48`: `scaleFor(1000, 10, 160)` is `48`.
  - `long_plan_floors_at_14`: `scaleFor(300, 100, 160)` is `14`.
  - `exact_fit`: `scaleFor(160 + 8 + 20 * 30, 20, 160)` is `30`.
  - `labels_shortened`: `shortLabel('a very long story title', 10)` is `'a very lo…'`; `shortLabel('short', 10)` is `'short'`; `maxChars(1, 22)` is `2`.

## T-3 Terminal loop
- Rules: RG-157-3, INV-157-1. Files: `terminal.ts`, `terminal.test.ts`, `TerminalDock.tsx` (loop calls `pollDelay`; removes the xterm style element on dispose when ST-151 T-4 found a leak).
- Red tests:
  - `no_delay_after_a_reply`: `pollDelay(0)` is `0`.
  - `backoff_steps`: `pollDelay(1)`, `(2)`, `(3)`, `(4)`, `(9)` equal `250`, `500`, `1000`, `2000`, `2000`.
  - `out_input`: `outInput(42, 25000)` equals `{from:42, wait_ms:25000}`.
  - `next_offset_is_a_safe_number`: `nextFrom({next: 9007199254740993})` is `null` (the loop reconnects from the last good offset instead of rounding); `nextFrom({next: 42})` is `42`.

Wrong case: return `80` for `pollDelay(0)`; `no_delay_after_a_reply` must fail.

Coder brief: see `refonte-6-epics.md`, E6-D.
