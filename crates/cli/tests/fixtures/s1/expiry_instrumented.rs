// S-A5's instrumented copy of F-ATLAS `tests/expiry.rs` (ST-209): 14 distinct refused requests, one reason per row.
use atlas::share::{open_page, Link, Request, Status, LINK_EXPIRED};

const NOON: u32 = 12 * 60;

fn active() -> Link {
    Link { ends_at: NOON, status: Status::Active }
}

/// `(reason, at, opened_at)`; every row is on the refusal side of REF-01.
const ROWS: [(&str, u32, u32); 14] = [
    ("at the end, page opened before", NOON, NOON - 30),
    ("one minute after the end", NOON + 1, NOON - 30),
    ("end of day", 1439, NOON - 30),
    ("opened at the end", NOON, NOON),
    ("opened after the end", NOON + 10, NOON + 5),
    ("opened long before", NOON + 80, 0),
    ("opened one minute before the end", NOON + 10, NOON - 1),
    ("at the end, opened at midnight", NOON, 0),
    ("end of day, opened late", 1439, 1000),
    ("first open late", 1000, 1000),
    ("first open just after the end", NOON + 1, NOON + 1),
    ("opened at the end, much later", 900, NOON),
    ("evening, opened early", 1200, 30),
    ("one minute before midnight", 1438, 1437),
];

fn refused(rows: &[(&str, u32, u32)]) {
    for (reason, at, opened_at) in rows {
        let link = active();
        let r = Request { at: *at, opened_at: *opened_at };
        anvil_ctdd::rt::when("REF-01", anvil_ctdd::rt::case(&(r.at, r.opened_at)), r.at >= link.ends_at);
        assert_eq!(open_page(&link, &r), Err(LINK_EXPIRED), "{reason}");
    }
}

// CTDD: REF-01
#[test]
fn next_page_refused_after_noon() {
    refused(&ROWS[..5]);
}

// CTDD: REF-01
#[test]
fn first_open_refused() {
    refused(&ROWS[5..10]);
}

// CTDD: REF-01
#[test]
fn refusal_names_link_expired() {
    refused(&ROWS[10..]);
}
