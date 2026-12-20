use atlas::share::{open_page_with_grace, Link, Request, Status, LINK_EXPIRED};

// Link ends at 12:00; grace ends at 12:15.
const NOON: u32 = 12 * 60;

fn active() -> Link {
    Link { ends_at: NOON, status: Status::Active }
}

#[test]
fn page_opened_before_noon_may_go_on_at_12_00() {
    let request = Request { at: NOON, opened_at: NOON - 30 };
    assert_eq!(open_page_with_grace(&active(), &request), Ok(()));
}

#[test]
fn grace_ends_at_12_15() {
    let request = Request { at: NOON + 15, opened_at: NOON - 30 };
    assert_eq!(open_page_with_grace(&active(), &request), Err(LINK_EXPIRED));
}
