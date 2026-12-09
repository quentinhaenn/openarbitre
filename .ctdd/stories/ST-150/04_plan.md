# ST-150: plan

Light cycle, zone Std. Owner writes the tests (red, own commit); one fresh coder. Checks: `cd crates/web/ui && npm test && npm run build`; `cargo fmt --check`; clippy `-D warnings` and `cargo test -q -p arbitre --all-features --test ui_inputs`; `arbitre diff summarize` before the push.

## T-1 Call parser and observer
- Rules: RG-150-1. Files: `crates/web/ui/src/api.ts`, `crates/web/ui/src/inputs.test.ts`. Reuse: `parse`, `read`, `post`, `pilot` (api.ts:9-68); nothing new.
- Red tests (node, `inputs.test.ts`):
  - `read_call_is_parsed`: `callOf('/api/plan.list?input=%7B%22x%22%3A1%7D')` equals `{action:'plan.list', input:{x:1}, route:'read'}`.
  - `pilot_call_input_is_the_body_input`: `callOf('/api/pilot/agents.gesture.done', {method:'POST', body:'{"input":{"id":"c1"},"seen":{"fingerprint":"f"}}'})` equals `{action:'agents.gesture.done', input:{id:'c1'}, route:'pilot'}`.
  - `post_call_input_is_the_body`: `callOf('/api/plan.capacity.set', {method:'POST', body:'{"minutes":90}'})` equals `{action:'plan.capacity.set', input:{minutes:90}, route:'post'}`.
  - `a_pilot_body_without_input_is_recorded_as_null_input`: body `'{}'` on `/api/pilot/x.y` gives `input: null`.
  - `non_action_urls_are_not_calls`: `/api/presence/close`, `/api/terminal/t1/in`, `/api/changes?since=3` all give `null`.
  - `the_observer_sees_the_call_and_can_be_removed`: with `observe(f)` one `post('plan.add',{title:'t'})` calls `f` once with action `plan.add`; after `observe(null)` it does not.

## T-2 Canonical dump
- Rules: RG-150-2, INV-150-1. Files: `crates/web/ui/src/inputs.test.ts`, `crates/web/ui/src/inputs.cases.ts` (exports `dumpPairs`), `crates/web/ui/ui-inputs.json`.
- Red tests:
  - `dump_dedupes_and_sorts`: `dumpPairs([{action:'b',input:{z:1,a:2}},{action:'a',input:{}},{action:'b',input:{a:2,z:1}}])` equals the string `'[{"action":"a","input":{}},{"action":"b","input":{"a":2,"z":1}}]\n'`.
  - `fixture_is_current`: running every case and dumping equals the committed `ui-inputs.json` (with `UPDATE_UI_INPUTS=1` it writes the file instead).
  - `a_changed_input_changes_the_dump`: a case that sends `{minutes:'90'}` instead of `{minutes:90}` gives a different dump (wrong case).

## T-3 Cases table and uncovered ledger
- Rules: RG-150-3. Files: `crates/web/ui/src/inputs.cases.ts`, `crates/web/ui/src/inputs.uncovered.json`.
- Reuse: exported pure builders: `pilotCall` (card.ts:180), `declareInput` (agentSettings.ts), `startPlan`/`plan` (setup.ts), `addInput` (projects.ts), `projectEdit`, `SYNC_INPUT` (calendarSync.ts), `stepCapacity`. Inline literals (Today, Environments, Questions, Knowledge) get a one-line named builder next to their parser (`capacityInput`, `answerInput`, `searchInput`) so a case can reach them; the screens call the builder.
- Red tests:
  - `scanner_finds_literal_actions`: `scanActions("read('plan.list', {})\npost('plan.add', x)\nuseRead('arbitre.memory.search', y)")` equals `['arbitre.memory.search','plan.add','plan.list']` (sorted, unique; a name needs a dot).
  - `every_literal_action_is_dumped_or_ledgered`: names found in `src/**/*.ts(x)` minus the dump minus the ledger is empty (the failure message lists the names).
  - `a_ledgered_action_that_is_dumped_is_stale`: ledger names intersect dump names is empty.
  - `the_ledger_has_a_reason_each`: every ledger entry has a non-empty `why`.

## T-4 Rust: fill_defaults plus conforms on each pair
- Rules: RG-150-4. Files: `crates/cli/tests/ui_inputs.rs` (new). Reuse: `support::conformance::modules` and the catalog access `conformance.rs` uses; `arbitre_core::catalog::{fill_defaults, conforms}` (chantier 1).
- Red tests (`ui_inputs.rs`, helper `check(action, input, route) -> Result<(), String>`):
  - `filled_default_pair_conforms`: `("arbitre.memory.search", {"project":"p","words":"","kinds":[],"include_withdrawn":false}, read)` is `Ok` (`states` filled by default).
  - `wrong_type_pair_is_reported`: `("plan.capacity.set", {"minutes":"90"}, post)` is `Err` containing `minutes`.
  - `unknown_action_is_reported`: `("plan.nope", {}, read)` is `Err("unknown action plan.nope")`.
  - `a_pilot_pair_on_a_read_action_is_reported`: `("plan.list", {}, pilot)` is `Err` containing `not pilot-only`.
  - `committed_fixture_conforms`: every pair of `crates/web/ui/ui-inputs.json` is `Ok`; the failure message lists `action: reason`.

Wrong case: send `minutes` as a string in the `plan.capacity.set` case; `committed_fixture_conforms` and `fixture_is_current` must fail.

Coder brief: see `refonte-6-epics.md`, E6-A.
