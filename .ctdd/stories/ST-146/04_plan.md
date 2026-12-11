# ST-146: plan

One PR, zone Full (calendar writes; `calendarsync.rs` is pilot-only). Tests first; owner writes skeleton and red tests; one fresh coder; owner checks `git diff --name-only <start>..HEAD`. Devil's advocate on this plan: pending. Checks: `cargo fmt --check`; clippy `-D warnings` and `cargo test -q --all-features` for `arbitre-plan` and `arbitre-cli`; `arbitre diff summarize`. Before merge (not a test): run `plan.calendar.sync` as a preview on a read-only copy of the pilot's store and read the ops.

## T-1 mirror and bind on show (RG-146-1)
Files: `wiring/arbitre_environment.rs:487-492`. RED TESTS (`arbitre_environment.rs` tests, `Fx`): `show_mirrors_a_finished_connection` (phase `Done("a@x")` for `employer`, then `show`: `mirror_read()` has account `a@x` for employer); `show_with_nothing_finished_mirrors_the_current_bindings` (a binding written by sync from another device appears in the mirror after `show`).

## T-2 keys with environment (RG-146-2, RG-146-3)
Files: `plan/src/draw.rs`, `calendarsync.rs`. RED TESTS (`draw.rs` tests): `small_items_of_two_environments_give_two_daily_blocks` (items a (employer, 10 min) and b (personal, 10 min) on `2026-01-12`: keys `2026-01-12/daily/employer` and `2026-01-12/daily/personal`, each with one item); `no_small_item_no_daily_block` (unchanged); `daily_floor_of_thirty_per_environment` (each block 30 min). `calendarsync.rs` tests: `mixed_small_items_are_written_in_both_calendars` (was `unresolved mixed_environments`; now two creates, one per environment). The owner rewrites `draw.rs:400` (`d.drawn[1].block.key == "2026-01-12/daily"`) to the new key in their own commit.

## T-3 `own_blocks` by account (RG-146-4)
Files: `wiring/calendar.rs:92-112`, the `owner` map type. RED TESTS (`calendar.rs` tests with the two-account fake): `same_event_id_on_two_accounts_is_two_own_blocks` (both listed, environments employer and personal); `update_goes_to_the_account_that_listed_it` (an update of the personal block calls the personal client only).

## T-4 `reconcile` by environment (RG-146-5)
Files: `plan/src/reconcile.rs`. RED TESTS (`reconcile.rs` tests; literal ops): `moved_item_deletes_old_and_creates_new` (CASE-146-1: ops `[Delete{id:"e1"}, Create(block key "2026-01-12/item-a" environment personal)]`); `same_key_in_both_environments_is_left_alone` (CASE-146-2: `[]`); `daily_of_the_other_environment_is_replaced` (CASE-146-3); `legacy_key_without_environment_is_replaced_once` (own `2026-01-12/daily`, environment None, wanted `2026-01-12/daily/employer`: `[Delete, Create]`, then a second reconcile on the result gives `[]`).
Wrong case to try: group by key only again; `moved_item_deletes_old_and_creates_new` fails.

## Close
`07_review.md`, `docs/contract/ST-146.md` (the key), `state.json`, project card; PR body: the one-time legacy replacement.

## Amendment 2026-12-11 (devil's advocate on main 863d6b47, pilot decision 5)
DA F-1: one Google account may serve both environments, so an own block's environment can never come from the account. Design: **every mirror block key ends with `/<environment>`** (`<date>/<hash>/<env>`, `<date>/daily/<env>`); `reconcile` stays keyed by key alone (a moved item changes key: delete + create; the same item key in two environments are two keys; a legacy key without environment matches no wanted block and is replaced once).
- T-1: `arbitre.environment.show` writes the mirror (`mirror_write(read_bindings)`) like the other arms. Red test: `cli/tests/calendar.rs` `show_rewrites_the_mirror_of_the_bindings` (binding seeded in the store, no mirror file, `environment show` writes it).
- T-2: `DrawItem` gains `environment: Option<String>`; `calendarsync::run` resolves the environments of the window's items BEFORE drawing and sets them; `draw` makes one daily block per `(date, environment)`; a key gets `/<env>` when the environment is known (items with none keep today's key and stay `unknown_environment`). `plan.draw`/`plan.blocks.*` previews without environments are unchanged. Red tests (`plan/tests/calendarsync.rs`): `small_items_of_two_environments_give_one_daily_block_each` (replaces the owner's contested `a_block_whose_items_mix_environments_or_have_none_is_refused_and_named`, whose unknown half is kept as `an_item_without_environment_is_refused_and_named`), `every_block_key_ends_with_its_environment`, `an_item_moved_to_the_other_environment_moves_its_block`, `a_legacy_key_without_environment_is_replaced_once`.
- T-3 replaced: `own_blocks` reads an own block's environment from its key suffix (`employer`/`personal`), the account's environment only for a legacy key. Red test (`wiring/calendar.rs`): `one_account_for_both_environments_takes_the_environment_from_the_key`. Dedupe by event id stays (one event, one block).
- T-4 dropped: `reconcile` unchanged (covered by the T-2 tests).
