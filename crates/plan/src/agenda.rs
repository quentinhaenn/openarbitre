//! Port `Agenda`: the pilot's calendar, read and write (ST-09 specs RG-ST09-1, `.ctdd/stories/ST-09/`).

use alloc::string::String;
use alloc::vec::Vec;

use arbitre_core::LocalBoxFuture;

/// Why an agenda call failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AgendaError {
    Unreachable,
    /// Credentials missing or expired.
    CredentialsUnavailable,
    Refused,
}

impl AgendaError {
    /// Stable error id, as shown by `plan.day`.
    pub fn id(self) -> &'static str {
        match self {
            Self::Unreachable => "agenda_unreachable",
            Self::CredentialsUnavailable => "agenda_credentials",
            Self::Refused => "agenda_refused",
        }
    }
}

/// The pilot's answer to an invitation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Response {
    Accepted,
    Tentative,
    NoResponse,
    Declined,
}

/// A dated occurrence; `start` and `end` are epoch milliseconds, `end` excluded. An all-day event
/// runs from local midnight to local midnight in the pilot's zone (the adapter converts dates).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    pub id: String,
    pub start: i64,
    pub end: i64,
    pub all_day: bool,
    pub response: Response,
    /// Marked "available".
    pub free: bool,
    /// Written by the tool through `Agenda::create`.
    pub own: bool,
}

/// A block the tool writes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    pub title: String,
    pub start: i64,
    pub end: i64,
}

/// The calendar port. `create` marks what it writes as `own`.
pub trait Agenda {
    /// Every event overlapping `[from, to)`.
    fn events(&self, from: i64, to: i64) -> LocalBoxFuture<'_, Result<Vec<Event>, AgendaError>>;
    /// Writes a block; returns its event id. `end <= start` is `Refused`.
    fn create<'a>(&'a self, block: &'a Block) -> LocalBoxFuture<'a, Result<String, AgendaError>>;
    /// Removes an event; an unknown id is `Refused`.
    fn delete<'a>(&'a self, id: &'a str) -> LocalBoxFuture<'a, Result<(), AgendaError>>;
}

/// Shared handle: a test keeps one end of an `Rc`, the module owns the other.
impl<A: Agenda + ?Sized> Agenda for alloc::rc::Rc<A> {
    fn events(&self, from: i64, to: i64) -> LocalBoxFuture<'_, Result<Vec<Event>, AgendaError>> {
        (**self).events(from, to)
    }
    fn create<'a>(&'a self, block: &'a Block) -> LocalBoxFuture<'a, Result<String, AgendaError>> {
        (**self).create(block)
    }
    fn delete<'a>(&'a self, id: &'a str) -> LocalBoxFuture<'a, Result<(), AgendaError>> {
        (**self).delete(id)
    }
}

#[cfg(feature = "sim")]
pub use sim::SimAgenda;

#[cfg(feature = "sim")]
mod sim {
    use alloc::boxed::Box;
    use alloc::string::String;
    use alloc::vec::Vec;
    use core::cell::RefCell;

    use arbitre_core::LocalBoxFuture;

    use super::{Agenda, AgendaError, Block, Event, Response};

    #[derive(Default)]
    struct State {
        events: Vec<Event>,
        next: u32,
        failure: Option<AgendaError>,
    }

    /// In-memory `Agenda`; every call fails while a failure is set.
    #[derive(Default)]
    pub struct SimAgenda {
        state: RefCell<State>,
    }

    impl SimAgenda {
        pub fn add(&self, event: Event) {
            self.state.borrow_mut().events.push(event);
        }

        /// Removes an event; `false` when unknown.
        pub fn remove(&self, id: &str) -> bool {
            let mut st = self.state.borrow_mut();
            let n = st.events.len();
            st.events.retain(|e| e.id != id);
            st.events.len() != n
        }

        pub fn set_failure(&self, failure: Option<AgendaError>) {
            self.state.borrow_mut().failure = failure;
        }

        fn check(&self) -> Result<(), AgendaError> {
            self.state.borrow().failure.map_or(Ok(()), Err)
        }
    }

    impl Agenda for SimAgenda {
        fn events(
            &self,
            from: i64,
            to: i64,
        ) -> LocalBoxFuture<'_, Result<Vec<Event>, AgendaError>> {
            Box::pin(async move {
                self.check()?;
                let st = self.state.borrow();
                Ok(st
                    .events
                    .iter()
                    .filter(|e| e.start < to && e.end > from)
                    .cloned()
                    .collect())
            })
        }

        fn create<'a>(
            &'a self,
            block: &'a Block,
        ) -> LocalBoxFuture<'a, Result<String, AgendaError>> {
            Box::pin(async move {
                self.check()?;
                if block.end <= block.start {
                    return Err(AgendaError::Refused);
                }
                let mut st = self.state.borrow_mut();
                st.next += 1;
                let id = alloc::format!("sim-{}", st.next);
                st.events.push(Event {
                    id: id.clone(),
                    start: block.start,
                    end: block.end,
                    all_day: false,
                    response: Response::Accepted,
                    free: false,
                    own: true,
                });
                Ok(id)
            })
        }

        fn delete<'a>(&'a self, id: &'a str) -> LocalBoxFuture<'a, Result<(), AgendaError>> {
            Box::pin(async move {
                self.check()?;
                if self.remove(id) {
                    Ok(())
                } else {
                    Err(AgendaError::Refused)
                }
            })
        }
    }
}
