# ST-142: plan

One PR, zone Full (presence, gate). Tests first; owner writes skeleton and red tests; one fresh coder; owner checks `git diff --name-only <start>..HEAD`. Devil's advocate on this plan: pending. Checks: `cargo fmt --check`; clippy `-D warnings` and `cargo test -q --all-features` for `arbitre-cli` (and `arbitre-sources` if `forge.rs` is touched); `arbitre diff summarize`. Tests live in `crates/cli/src/serve/tests_go.rs` (its `FakeForge`, line 77 builds the pinned `seen_version`).

## T-1 version as a string (AC-1)
Brief: files `serve/gate.rs` (`grant`, `:177-180`). Reuse: `text`, `get`.
RED TESTS:
- `seen_version_string_roundtrips_u64_max`: forge object version `18446744073709551615`, body `seen:{fingerprint, version:"18446744073709551615"}`: the go passes `fresh`.
- `seen_version_string_mismatch_is_object_changed`: forge version `18446744073709551615`, body version `"18446744073709551614"`: `object_changed`, message ends `18446744073709551615`.
- `seen_version_small_int_still_accepted`: forge version 7, body `version: 7`: passes.
- `seen_version_float_or_negative_refused`: body `version: -1` and `version: "x"`: `input_invalid`.

## T-2 `Open` (AC-2)
Brief: `fresh` (`gate.rs:142`), `ForgeState` from `arbitre_core`. Only for `ForgeKind::Review`.
RED TESTS: `merged_review_is_refused` (forge state `Merged`, same version: id `object_not_open`); `closed_review_is_refused` (`Closed`); `open_review_passes`; `completed_ci_run_passes` (a `CiRun` is `Closed` when done: not refused).

## T-3 re-read for by-hand and decision (AC-3)
Brief: `go` (`:337-376`) calls `fresh` for `agents.gesture.done` and `arbitre.item.choose` when the card has a main object; `grant` keeps proof and confirm. Add `form` to `Gesture` (`read_card`, field `form` of `agents.gesture.show`).
RED TESTS:
- `done_on_a_by_hand_gesture_rereads_the_object`: card form `by_hand`, forge version moved since `seen.version`: `done` is `object_changed`, the item unchanged.
- `choose_on_a_decision_rereads_the_object`: same for `arbitre.item.choose`.
- `done_without_main_object_passes`: no objects, passes as today.
- `by_hand_needs_no_proof_even_if_critical`: critical card, `done` without `proof`: passes (question 3).

## T-4 unreadable card (AC-4)
Brief: `go` after `read_card`. Fixed list: `agents.gesture.{grant,revoke,send-back,done,defer,tick,sub-add}`.
RED TESTS: `gesture_action_on_an_unreadable_card_is_refused` (id `agents.gesture.show` refused: `done` gives `gesture_unreadable`, was a silent pass); `empty_fingerprint_is_refused` (show returns fingerprint "": `gesture_unreadable`); `choose_on_a_non_gesture_item_passes`.
Wrong case to try: drop the `seen.version` string branch; `seen_version_string_roundtrips_u64_max` fails.

## Close
`07_review.md`, `docs/contract/ST-142.md`, `state.json`, project card; PR body: until chantier 6 sends the string, a number above 2^53 still fails closed (`object_changed`), as it does today.

## Amendment 2026-12-11 (devil's advocate on main 863d6b47)
- T-1: `seen.version` accepts a non-negative Int or a string of canonical decimal digits (no sign, no leading zero, not empty) up to `u64::MAX`; anything else is `input_invalid`. `card.ts` stays in chantier 6 (pilot).
- T-2: a `Review` object not `Open` is `object_not_open`; a `CiRun` is never refused for its state.
- T-3 reduced (F-2): re-read on `arbitre.item.choose` only, when the card has a main object. `agents.gesture.done` never re-reads: a done after a by-hand merge passes. No `form` field needed.
- T-4 (F-1): the fixed list `agents.gesture.{grant,revoke,send-back,done,defer,tick,sub-add}` on an unreadable card (show refused) is `gesture_unreadable`; a `grant` on an empty fingerprint is `gesture_unreadable`; other actions on an empty fingerprint pass; `arbitre.item.choose` on a non-gesture item passes.
- Red tests in `serve/tests_go.rs` "ST-142" section; the `Sim` forge gains a `state`.
