//! Real Google read (ST-10 T-8). Needs the pilot's OAuth client and a connected account
//! (`arbitre calendar connect`); `ARBITRE_LIVE_ACCOUNT` names it, `ARBITRE_LIVE_DIR` the data dir.

use arbitre_calendar::{Curl, Google, Store, system_now};
use jiff::tz::TimeZone;
use std::path::PathBuf;

#[test]
#[ignore = "needs the pilot's OAuth client and a connected account: ST-10 T-8 (pilot gesture)"]
fn reads_today_from_the_real_calendar() {
    let account = std::env::var("ARBITRE_LIVE_ACCOUNT").expect("ARBITRE_LIVE_ACCOUNT");
    let dir = PathBuf::from(std::env::var("ARBITRE_LIVE_DIR").expect("ARBITRE_LIVE_DIR"));
    let g = Google::new(
        Box::new(Curl::system()),
        Store::system(dir, false),
        &account,
        TimeZone::system(),
        Box::new(system_now),
    );
    let now = i64::try_from(system_now()).unwrap();
    let day = 86_400_000;
    let events = g.events(now - day, now + day).expect("a real read");
    println!("{} events, no title printed", events.len());
}

#[test]
#[ignore = "ST-84: live"]
fn calendar_list_with_the_events_scope() {
    // ST-84 A-1: does `calendarList` answer to `calendar.events` alone? Needs a connect made
    // with the new scope; the answer goes in the PR, no calendar id printed.
    let account = std::env::var("ARBITRE_LIVE_ACCOUNT").expect("ARBITRE_LIVE_ACCOUNT");
    let dir = PathBuf::from(std::env::var("ARBITRE_LIVE_DIR").expect("ARBITRE_LIVE_DIR"));
    let g = Google::new(
        Box::new(Curl::system()),
        Store::system(dir, false),
        &account,
        TimeZone::system(),
        Box::new(system_now),
    );
    match g.calendar_list() {
        Ok(ids) => println!("calendarList open to the scope: {} calendars", ids.len()),
        Err(e) => println!("calendarList refused with the scope: {e:?}"),
    }
}
