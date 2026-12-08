//! Google Calendar read adapter (ST-10, `.ctdd/stories/ST-10/`). No dependency on the
//! foundation: the CLI wiring converts `CalEvent` and `CalError` to the `Agenda` port.

pub mod client;
pub mod credential;
pub mod eventid;
pub mod events;
pub mod google;
pub mod http;
pub mod oauth;

pub use credential::{Credential, Store};
pub use events::{CalEvent, CalResponse};
pub use google::{CalError, Google};
pub use http::{Curl, Transport};

/// Wall clock in epoch milliseconds.
pub fn system_now() -> u64 {
    let d = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default();
    u64::try_from(d.as_millis()).unwrap_or(u64::MAX)
}
