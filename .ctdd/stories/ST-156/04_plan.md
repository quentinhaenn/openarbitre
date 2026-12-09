# ST-156: plan

Light, zone Std. Tests first, one fresh coder. Checks: `npm test`, `npm run build`.

## T-1 Capacity acts on the base
- Rules: RG-156-1, INV-156-1. Files: `model.ts`/`day.ts` (`toDay` reads `base`), `Today.tsx`.
- Red tests (`day.test.ts`, `model.test.ts`; `hm(300)` is `5 h`, `hm(480)` is `8 h`, `hm(510)` is `8 h 30`):
  - `to_day_reads_the_base`: `toDay({date:'2026-12-09', capacity:300, base:480, load:0, over:0, fits:0, slipped:0, later:0})` has `capacity === 300` and `base === 480`.
  - `plus_changes_the_base_not_the_net`: `capacityInput({capacity:300, base:480}, 1)` equals `{minutes:510}`; `-1` gives `{minutes:450}`.
  - `the_net_is_never_the_source`: `capacityInput({capacity:300, base:480}, 1).minutes !== 330`.
  - `no_base_disables_the_controls`: `capacityControls({capacity:300})` equals `{enabled:false, why:'This server does not report the permanent capacity.'}`.
  - `bounds`: `capacityInput({capacity:30, base:30}, -1)` equals `{minutes:30}`; `{capacity:1440, base:1440}` with `+1` gives `{minutes:1440}`.
  - `words`: `capacityWords({capacity:300, base:480})` is `'5 h today of 8 h'`.

## T-2 Project scope
- Rules: RG-156-2. Files: `projects.ts` (`scopeOf`), `Today.tsx` (`useRoute`).
- Red tests: `scopeOf({page:'today', project:'bulq'})` is `'bulq'`; `scopeOf({page:'today'})` is `''`; `addInput('t', 30, scopeOf({page:'today',project:'bulq'}))` equals `addInput('t', 30, 'bulq')` with the literal object read from `projects.test.ts`.

## T-3 Sync headline
- Rules: RG-156-3. Files: `calendarSync.ts`, `CalendarSync.tsx`, `Today.tsx` (passes the `unplaced` of `plan.blocks`).
- Red tests:
  - `nothing_to_do`: `syncHeadline({counts:{create:0,update:0,delete:0,applied:0,skipped:0,unresolved:0}, ops:[], unresolved:[], stopped:'', written:false}, [])` is `'Calendar already matches the plan.'`.
  - `one_unplaced_task`: unplaced `[{id:'i1',reason:'no_slot'}]` gives `'No slot today for 1 task: move to tomorrow?'`.
  - `two_unplaced_tasks_with_operations`: two `no_slot` tasks plus one create operation give `'No slot today for 2 tasks: move to tomorrow?'`.
  - `only_no_slot_counts`: unplaced `[{id:'i1',reason:'recurring'}]` with no operations gives `'Calendar already matches the plan.'`.
  - `tomorrow_ids`: `tomorrowIds([{id:'i1',reason:'no_slot'},{id:'i2',reason:'recurring'}])` equals `['i1']`.

## T-4 Event contrast
- Rules: ST-154 RG-154-4 (shared helper). Files: `Today.tsx`, `Timeline.tsx` (event text and background from `EVENT[theme]`). Test: ST-154 `calendar_events_readable_in_every_theme`; none added here.

Wrong case: build `capacityInput` from `day.capacity`; `plus_changes_the_base_not_the_net` must fail.

Coder brief: see `refonte-6-epics.md`, E6-D.
