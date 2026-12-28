//! `Clock::timezone` and the bundled database (E-ST04-8; specs RG-ST04-8.1, 8.2; plan T-3).
use anvil_core::{Clock, SimClock};
use jiff::tz::TimeZone;

#[test]
fn sim_clock_is_utc_until_set() {
    // Matrix US-8 row 2.
    let c = SimClock::new(0);
    assert_eq!(c.timezone(), TimeZone::UTC);
    let ny = TimeZone::get("America/New_York").expect("bundled");
    c.set_timezone(ny.clone());
    assert_eq!(c.timezone(), ny);
    assert_eq!(c.now(), 0);
}
