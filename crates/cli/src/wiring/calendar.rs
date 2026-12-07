//! The `Agenda` port over Google Calendar (ST-10): conversions and the first stored account.

use std::ffi::OsString;
use std::path::PathBuf;

use arbitre_calendar::{CalError, CalEvent, CalResponse, Curl, Google, Store, system_now};
use arbitre_core::{Clock, LocalBoxFuture};
use arbitre_plan::agenda::{Agenda, AgendaError, Block, Event, OwnBlock, Patch, Response};

use crate::clock::SystemClock;

/// Read-only: no write scope is held, so `create`, `update` and `delete` are `Refused`; `own_blocks` too until ST-15b.
pub struct GoogleAgenda(Google);

impl Agenda for GoogleAgenda {
    fn events(&self, from: i64, to: i64) -> LocalBoxFuture<'_, Result<Vec<Event>, AgendaError>> {
        Box::pin(async move {
            let found = self.0.events(from, to).map_err(error)?;
            Ok(found.into_iter().map(event).collect())
        })
    }

    fn own_blocks(
        &self,
        _from: i64,
        _to: i64,
    ) -> LocalBoxFuture<'_, Result<Vec<OwnBlock>, AgendaError>> {
        Box::pin(async { Err(AgendaError::Refused) })
    }

    fn update<'a>(
        &'a self,
        _id: &'a str,
        _patch: &'a Patch,
    ) -> LocalBoxFuture<'a, Result<(), AgendaError>> {
        Box::pin(async { Err(AgendaError::Refused) })
    }

    fn create<'a>(&'a self, _block: &'a Block) -> LocalBoxFuture<'a, Result<String, AgendaError>> {
        Box::pin(async { Err(AgendaError::Refused) })
    }

    fn delete<'a>(&'a self, _id: &'a str) -> LocalBoxFuture<'a, Result<(), AgendaError>> {
        Box::pin(async { Err(AgendaError::Refused) })
    }
}

fn event(e: CalEvent) -> Event {
    Event {
        id: e.id,
        start: e.start,
        end: e.end,
        all_day: e.all_day,
        response: match e.response {
            CalResponse::Accepted => Response::Accepted,
            CalResponse::Tentative => Response::Tentative,
            CalResponse::NoResponse => Response::NoResponse,
            CalResponse::Declined => Response::Declined,
        },
        free: e.free,
        own: e.own,
        // ponytail: the title joins here once `CalEvent` has one (ST-84 PR 1).
        title: String::new(),
    }
}

fn error(e: CalError) -> AgendaError {
    match e {
        CalError::Unreachable(_) => AgendaError::Unreachable,
        CalError::CredentialsUnavailable => AgendaError::CredentialsUnavailable,
        CalError::Refused => AgendaError::Refused,
    }
}

/// `$XDG_CONFIG_HOME/openarbitre`, else `$HOME/.config/openarbitre`.
pub fn config_dir() -> Option<PathBuf> {
    let var = |k| {
        std::env::var_os(k)
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
    };
    let base = var("XDG_CONFIG_HOME").or_else(|| var("HOME").map(|h| h.join(".config")))?;
    Some(base.join("openarbitre"))
}

/// `ARBITRE_CALENDAR_STORE=file` picks the 0600 files, in a `test-actions` build only.
fn file_selected(over: Option<OsString>, allowed: bool) -> bool {
    allowed && over.is_some_and(|v| v == "file")
}

/// The login keychain on macOS, the 0600 files elsewhere (and when a test selects them).
pub fn store() -> Option<Store> {
    let file = file_selected(
        std::env::var_os("ARBITRE_CALENDAR_STORE"),
        cfg!(feature = "test-actions"),
    );
    Some(Store::system(config_dir()?, file))
}

/// The agenda of the first connected account (id order), none when nobody is connected. Reads
/// the account index only: no secret, no network, until the first `events` call.
pub fn agenda() -> Option<Box<dyn Agenda>> {
    let store = store()?;
    let account = store.list().ok()?.into_iter().next()?;
    let google = Google::new(
        Box::new(Curl::system()),
        store,
        &account,
        SystemClock.timezone(),
        Box::new(system_now),
    );
    Some(Box::new(GoogleAgenda(google)))
}

#[cfg(test)]
mod tests {
    use arbitre_calendar::http::{Request, Response as Http, Transport, TransportError};
    use arbitre_core::ready;

    use super::*;

    struct NoCall;
    impl Transport for NoCall {
        fn send(&self, _: &Request<'_>) -> Result<Http, TransportError> {
            panic!("the read-only agenda must not call out");
        }
    }

    fn google() -> GoogleAgenda {
        GoogleAgenda(Google::new(
            Box::new(NoCall),
            Store::memory(),
            "a@example.com",
            jiff::tz::TimeZone::UTC,
            Box::new(|| 0),
        ))
    }

    #[test]
    fn the_store_selector_counts_only_in_a_test_build() {
        let file = Some(OsString::from("file"));
        assert!(file_selected(file.clone(), true));
        assert!(!file_selected(file, false));
        assert!(!file_selected(None, true));
        assert!(!file_selected(Some("keychain".into()), true));
    }

    #[test]
    fn case_28_writes_and_own_blocks_are_refused_without_a_call() {
        let a = google();
        let block = Block {
            key: "2026-01-15/daily".into(),
            title: "x".into(),
            start: 1,
            end: 2,
        };
        assert_eq!(ready(a.create(&block)), Err(AgendaError::Refused));
        assert_eq!(ready(a.delete("id")), Err(AgendaError::Refused));
        assert_eq!(
            ready(a.update("id", &Patch::default())),
            Err(AgendaError::Refused)
        );
        assert_eq!(ready(a.own_blocks(0, 1)), Err(AgendaError::Refused));
    }

    #[test]
    fn errors_map_one_to_one() {
        assert_eq!(
            error(CalError::Unreachable("x".into())),
            AgendaError::Unreachable
        );
        assert_eq!(
            error(CalError::CredentialsUnavailable),
            AgendaError::CredentialsUnavailable
        );
        assert_eq!(error(CalError::Refused), AgendaError::Refused);
    }

    #[test]
    fn an_event_keeps_its_seven_fields() {
        let e = event(CalEvent {
            id: "e1".into(),
            start: 10,
            end: 20,
            all_day: true,
            response: CalResponse::Tentative,
            free: true,
            own: true,
        });
        assert_eq!(
            e,
            Event {
                id: "e1".into(),
                start: 10,
                end: 20,
                all_day: true,
                response: Response::Tentative,
                free: true,
                own: true,
                title: String::new(),
            }
        );
        assert_eq!(
            event(CalEvent {
                response: CalResponse::NoResponse,
                ..sample()
            })
            .response,
            Response::NoResponse
        );
        assert_eq!(
            event(CalEvent {
                response: CalResponse::Declined,
                ..sample()
            })
            .response,
            Response::Declined
        );
    }

    fn sample() -> CalEvent {
        CalEvent {
            id: "s".into(),
            start: 1,
            end: 2,
            all_day: false,
            response: CalResponse::Accepted,
            free: false,
            own: false,
        }
    }
}
