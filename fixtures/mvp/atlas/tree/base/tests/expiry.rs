use atlas::share::{open_page, Link, Request, Status, LINK_EXPIRED};

const NOON: u32 = 12 * 60;

fn active() -> Link {
    Link { ends_at: NOON, status: Status::Active }
}

// CTDD: REF-01
#[test]
fn next_page_refused_after_noon() {
    let request = Request { at: NOON + 1, opened_at: NOON - 30 };
    assert_eq!(open_page(&active(), &request), Err(LINK_EXPIRED));
}

// CTDD: REF-01
#[test]
fn first_open_refused() {
    let request = Request { at: NOON + 5, opened_at: NOON + 5 };
    assert_eq!(open_page(&active(), &request), Err(LINK_EXPIRED));
}

// CTDD: REF-01
#[test]
fn refusal_names_link_expired() {
    let request = Request { at: NOON, opened_at: NOON - 1 };
    assert_eq!(open_page(&active(), &request).unwrap_err(), "link_expired");
}
