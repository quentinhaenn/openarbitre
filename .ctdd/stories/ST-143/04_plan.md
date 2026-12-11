# ST-143: plan

One PR, zone Full (presence). Tests first; owner writes skeleton and red tests; one fresh coder; owner checks `git diff --name-only <start>..HEAD`. Devil's advocate on this plan: pending. Checks: `cargo fmt --check`; clippy `-D warnings` and `cargo test -q --all-features` for `arbitre-core` and `arbitre-cli`; `arbitre diff summarize`.

## T-1 field (RG-143-1)
Files: `core/src/presence.rs`, and the enrolment writer in `serve/presence.rs` (`enrol`). RED TESTS (`core/tests`): `authenticator_roundtrips_sign_count` (7 gives `fields()` containing `("sign_count","7")` and back to 7); `legacy_record_reads_zero` (fields without `sign_count`: 0); `malformed_sign_count_is_none` (`"x"`: `from_fields` is `None`).

## T-2 check (RG-143-2, RG-143-3)
Files: `serve/webauthn.rs`. Reuse: the test builders of `:335` (`key()`, `spki()`, signing with counter bytes). RED TESTS (`webauthn.rs`): `counter_zero_zero_ok`, `counter_zero_then_seven_ok` (returns 7), `counter_seven_seven_refused`, `counter_seven_six_refused`, `counter_seven_zero_refused`, `counter_seven_eight_ok`: each builds the authenticator data with the counter bytes written in, stored value set on the `Authenticator`, and asserts `Ok((_, n))` with `n` literal or `Err("counter did not increase")`.

## T-3 persist (RG-143-4, INV-143-1)
Files: `serve/presence.rs`. RED TESTS (`tests_go.rs`, real store): `go_proof_stores_the_counter` (counter 7 proof: the record field reads `"7"`); `replayed_proof_is_refused` (the same assertion sent twice: the second is `proof_invalid`, the challenge was single-use anyway; a fresh challenge signed with counter 7 again: `proof_invalid`); `refused_counter_leaves_the_store_unchanged` (stored 7, proof with counter 6: the record still reads `"7"`).
Wrong case to try: skip `check_counter`; `counter_seven_six_refused` fails.

## Close
`07_review.md`, `docs/contract/ST-143.md`, `state.json`, project card.

## Amendment 2026-12-11 (devil's advocate on main 863d6b47)
Red tests as written by the owner: `core/tests/presence_sign_count.rs` (roundtrip, legacy 0, malformed `x`, `-1`, `2^32`: `None`); `serve/webauthn.rs` tests (`counter_*`, big-endian read, signature checked before the counter; `verify_assertion` returns `(&Authenticator, u32)`); `serve/tests_go.rs` (`a_proof_stores_the_counter`, `a_replayed_counter_is_refused`, `a_refused_counter_leaves_the_store_unchanged`, `a_counter_that_stays_zero_keeps_working`). The old pin `a_good_assertion_verifies_with_counter_zero_or_seven` is replaced by the owner. Enrolment stores `sign_count` 0 explicitly (F-1).
