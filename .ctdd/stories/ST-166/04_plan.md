# ST-166: plan

Light cycle. Red tests in one commit by the owner; one fresh coder makes them green, touching no test and no `*.cases.ts`. Checks: `cd crates/web/ui && npm test && npm run build`. Fixture for the later Rust test: `crates/web/ui/ui-inputs.json` (`[{"action","input"}]`, sorted by action then input JSON, deduplicated).

## T-1 Call parser, observer, presence header (api.ts; api.test.ts, inputs.test.ts)
- `callOf('/api/plan.list?input=%7B%22x%22%3A1%7D')` = `{action:'plan.list',input:{x:1},route:'read'}`; pilot body `{"input":{"id":"c1"},"seen":..}` on `/api/pilot/a.b` = route pilot, input `{id:'c1'}`; `/api/plan.capacity.set` POST body is the input, route post; pilot body without `input` gives `input:null`; `/api/presence/close`, `/api/terminal/t1/in`, `/api/changes?since=3` give `null`.
- `observe(f)` sees one `post('plan.add',..)` once; `observe(null)` stops it.
- With a secret held, `read` and `post` (not only pilot/secured) send `X-Arbitre-Presence`; without one, none.
- Red names: `read_call_is_parsed`, `pilot_call_input_is_the_body_input`, `post_call_input_is_the_body`, `a_pilot_body_without_input_is_recorded_as_null_input`, `non_action_urls_are_not_calls`, `the_observer_sees_the_call_and_can_be_removed`, `reads_and_posts_carry_the_secret_while_held`.

## T-2 Pilot writes (pilotWrites.ts, api.ts; pilotWrites.test.ts)
- `PILOT_WRITES` equals the pinned sorted list; `isPilotWrite`. `read('agents.settings.get',{})` and `post('prs.merge',{a:1})` hit `/api/pilot/<action>` POST body `{input}` with the secret; `post('plan.add',..)` stays `/api/plan.add`.
- Red names: `the_list_is_pinned`, `a_listed_read_goes_through_pilot`, `a_listed_post_goes_through_pilot`, `an_unlisted_post_stays_plain`.

## T-3 Input dump and fixture (inputs.ts, inputs.cases.ts [owner], ui-inputs.json, inputs.uncovered.json)
- `dumpPairs` dedupes and sorts; `scanActions` finds literal actions; `fixture_is_current` (UPDATE_UI_INPUTS=1 rewrites); a wrong input changes the dump; ledger entries each have a `why` and are not in the dump.
- Red names: `dump_dedupes_and_sorts`, `fixture_is_current`, `a_changed_input_changes_the_dump`, `scanner_finds_literal_actions`, `a_ledgered_action_that_is_dumped_is_stale`, `the_ledger_has_a_reason_each`, `every_literal_action_is_dumped_or_ledgered`.

## T-4 Version string, no empty fingerprint (card.ts, store.tsx; card.test.ts)
- `a_huge_version_is_kept_exactly` ("18446744073709551615"), `a_small_version_stays_a_string`, `a_non_numeric_version_is_dropped`, `no_number_applied_to_versions`, `a_card_without_fingerprint_sends_nothing` (`pilotCall` returns null; `fingerprint` becomes `string | undefined`), `refusal_sentence_is_stable` (`noVersionSentence`).

## T-5 Validate survives (setup.ts, SetupPanel.tsx; setup.test.ts)
- `a_throwing_write_is_a_failed_outcome`, `a_throwing_mark_keeps_the_writes_and_says_so`. Panel: `ensureWindow` before the writes, `try/finally` around `setBusy`.

## T-6 Style adoption undone (xtermCsp.ts; xtermCsp.test.ts)
- `install_twice_patches_once`, `a_style_element_feeds_a_sheet`, `remove_drops_the_sheet`, `restore_puts_the_original_back`.

## T-7 Google return (environments.ts, Environments.tsx; environments.test.ts)
- `a_running_connection_resumes_its_environment`, `done_failed_and_none_do_not_resume`, `a_result_is_reported_once`, `no_timestamp_is_reported_only_on_the_poll_path`; `toGoogle` keeps `at`. Wiring: on mount read the connection, `resumeEnv` restarts the poll, `shouldReport` gates the sentence.

## T-8 Terminal long poll (terminal.ts, TerminalDock.tsx; terminal.test.ts)
- `out_asks_for_the_long_poll` (`outBody(7)` = `{from:7, wait:25000}`), `no_pause_between_long_polls` (`POLL_PAUSE_MS` 0 after a reply with bytes or none; retry pause 1000 only after an error: `nextPause(false)=0`, `nextPause(true)=1000`). The loop never reads `shown`.

Wrong cases: send `minutes` as a string in one case (T-3 fails); `pilotCall` returns a body for an empty fingerprint (T-4 fails); drop the header from `read` (T-1 fails).
