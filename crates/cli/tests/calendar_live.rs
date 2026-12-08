//! ST-15b T-6: live checks on the real `primary` calendars; a pilot gesture, never run by CI.
//! Run on a quiet day, watching: `cargo test -p arbitre --all-features --test calendar_live -- --ignored`.
//! Checks (`.ctdd/stories/ST-15b/04_plan.md`): focusTime accepted or refused on each bound account,
//! the 409 then restore path, private properties hidden from a colleague, no mail with `sendUpdates=none`.

#[test]
#[ignore = "live Google, ST-15b T-6"]
fn the_first_live_apply_on_each_primary_calendar() {
    unimplemented!(
        "ST-15b T-6: the pilot runs `plan.blocks.apply` from the Today button and records the results in docs/contract/ST-15b.md"
    );
}
