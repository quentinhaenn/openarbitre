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
