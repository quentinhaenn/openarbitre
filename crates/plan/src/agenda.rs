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
    /// A snapshot agenda that was never refreshed (ST-180).
    Empty,
}

impl AgendaError {
    /// Stable error id, as shown by `plan.day`.
    pub fn id(self) -> &'static str {
        match self {
            Self::Unreachable => "agenda_unreachable",
            Self::CredentialsUnavailable => "agenda_credentials",
            Self::Refused => "agenda_refused",
            Self::Empty => "empty",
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
    /// As the calendar gives it, empty when none (ST-84).
    pub title: String,
    /// The environment of the account that listed it; `None` takes time from both (ST-147).
    pub environment: Option<String>,
}

/// A block the tool writes. `key` is the block's identity across runs and devices (ST-14:
/// `<date>/<hash>` or `<date>/daily`); the calendar's event id is only a handle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    pub key: String,
    pub title: String,
    pub start: i64,
    pub end: i64,
    /// `employer` or `personal`: the account that gets it; `None` is routed by nobody (ST-15b).
    pub environment: Option<String>,
}

/// An event of the tool as `Agenda::own_blocks` reads it. `written` is the span the tool last
/// wrote (`None` when the marker does not give it).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OwnBlock {
    pub id: String,
    pub key: String,
    pub title: String,
    pub start: i64,
    pub end: i64,
    pub written: Option<(i64, i64)>,
    /// The environment whose account holds it.
    pub environment: Option<String>,
}

/// Changes to an own block; `None` leaves a field as is. Patching the span re-arms `written`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Patch {
    pub title: Option<String>,
    pub span: Option<(i64, i64)>,
}

/// The calendar port. `create` marks what it writes as `own`.
pub trait Agenda {
    /// False when no account is behind the agenda: the day then reads as `none`.
    fn connected(&self) -> bool {
        true
    }
    /// True when `environment` has an explicitly bound, connected account to write to (ST-15b).
    fn writable(&self, _environment: &str) -> bool {
        true
    }
    /// `focusTime` or `plain`: the kind written for `environment`; `focusTime` until a write has
    /// shown the account refuses it.
    fn kind(&self, _environment: &str) -> &'static str {
        "focusTime"
    }
    /// True when reads go through the stored snapshot (`calsnap`), not `events` (ST-180).
    fn snapshotted(&self) -> bool {
        false
    }
    /// The accounts behind the agenda; a snapshot of other accounts reads as never fetched.
    fn account(&self) -> String {
        String::new()
    }
    /// Every event overlapping `[from, to)`.
    fn events(&self, from: i64, to: i64) -> LocalBoxFuture<'_, Result<Vec<Event>, AgendaError>>;
    /// The tool's own blocks overlapping `[from, to)`: events with a well-formed key
    /// (`<YYYY-MM-DD>/<token>`); never a foreign event.
    fn own_blocks(
        &self,
        from: i64,
        to: i64,
    ) -> LocalBoxFuture<'_, Result<Vec<OwnBlock>, AgendaError>>;
    /// Writes a block; returns its event id. `end <= start`, a malformed key or a key that an own
    /// block already has is `Refused`.
    fn create<'a>(&'a self, block: &'a Block) -> LocalBoxFuture<'a, Result<String, AgendaError>>;
    /// Patches an own block; an unknown or foreign id, or a span with `end <= start`, is `Refused`.
    fn update<'a>(
        &'a self,
        id: &'a str,
        patch: &'a Patch,
    ) -> LocalBoxFuture<'a, Result<(), AgendaError>>;
    /// Removes an own block; an unknown or foreign id is `Refused`.
    fn delete<'a>(&'a self, id: &'a str) -> LocalBoxFuture<'a, Result<(), AgendaError>>;
}

/// Shared handle: a test keeps one end of an `Rc`, the module owns the other.
impl<A: Agenda + ?Sized> Agenda for alloc::rc::Rc<A> {
    fn connected(&self) -> bool {
        (**self).connected()
    }
    fn writable(&self, environment: &str) -> bool {
        (**self).writable(environment)
    }
    fn kind(&self, environment: &str) -> &'static str {
        (**self).kind(environment)
    }
    fn snapshotted(&self) -> bool {
        (**self).snapshotted()
    }
    fn account(&self) -> String {
        (**self).account()
    }
    fn events(&self, from: i64, to: i64) -> LocalBoxFuture<'_, Result<Vec<Event>, AgendaError>> {
        (**self).events(from, to)
    }
    fn own_blocks(
        &self,
        from: i64,
        to: i64,
    ) -> LocalBoxFuture<'_, Result<Vec<OwnBlock>, AgendaError>> {
        (**self).own_blocks(from, to)
    }
    fn create<'a>(&'a self, block: &'a Block) -> LocalBoxFuture<'a, Result<String, AgendaError>> {
        (**self).create(block)
    }
    fn update<'a>(
        &'a self,
        id: &'a str,
        patch: &'a Patch,
    ) -> LocalBoxFuture<'a, Result<(), AgendaError>> {
        (**self).update(id, patch)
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

    use super::{Agenda, AgendaError, Block, Event, OwnBlock, Patch, Response};

    /// What the tool stores with an event it wrote (a private property on Google).
    struct Marker {
        key: String,
        title: String,
        written: Option<(i64, i64)>,
        environment: Option<String>,
        /// An attendee other than the pilot: no longer an own block.
        guest: bool,
    }

    #[derive(Default)]
    struct State {
        events: Vec<(Event, Option<Marker>)>,
        next: u32,
        failure: Option<AgendaError>,
        disconnected: bool,
        /// Environments with a bound account; `None`: all.
        bound: Option<Vec<String>>,
    }

    /// `<YYYY-MM-DD>/<token>`: a real date, a non-empty token (as the calendar crate's).
    fn well_formed(key: &str) -> bool {
        key.split_once('/')
            .is_some_and(|(d, t)| crate::day::valid_date(d) && !t.is_empty())
    }

    impl State {
        /// Index of an own block (well-formed marker) by event id.
        fn own(&self, id: &str) -> Option<usize> {
            self.events.iter().position(|(e, m)| {
                e.id == id && m.as_ref().is_some_and(|m| well_formed(&m.key) && !m.guest)
            })
        }
    }

    /// In-memory `Agenda`; every call fails while a failure is set.
    #[derive(Default)]
    pub struct SimAgenda {
        state: RefCell<State>,
    }

    impl SimAgenda {
        pub fn add(&self, event: Event) {
            self.state.borrow_mut().events.push((event, None));
        }

        /// Adds an own event with an arbitrary marker (a malformed `key` makes it foreign).
        pub fn add_marked(
            &self,
            mut event: Event,
            key: &str,
            title: &str,
            written: Option<(i64, i64)>,
        ) {
            event.own = true;
            let marker = Marker {
                key: key.into(),
                title: title.into(),
                written,
                environment: None,
                guest: false,
            };
            self.state.borrow_mut().events.push((event, Some(marker)));
        }

        /// Removes an event; `false` when unknown.
        pub fn remove(&self, id: &str) -> bool {
            let mut st = self.state.borrow_mut();
            let n = st.events.len();
            st.events.retain(|(e, _)| e.id != id);
            st.events.len() != n
        }

        /// Moves an event by hand: `written` stays. `false` when unknown.
        pub fn touch(&self, id: &str, start: i64, end: i64) -> bool {
            let mut st = self.state.borrow_mut();
            let found = st.events.iter_mut().find(|(e, _)| e.id == id);
            found.is_some_and(|(e, _)| {
                (e.start, e.end) = (start, end);
                true
            })
        }

        /// Invites someone to an own block: it stops being one. `false` when unknown.
        pub fn set_guest(&self, id: &str) -> bool {
            let mut st = self.state.borrow_mut();
            let found = st.events.iter_mut().find(|(e, _)| e.id == id);
            found.and_then(|(_, m)| m.as_mut()).is_some_and(|m| {
                m.guest = true;
                true
            })
        }

        /// Plays an agenda with no account behind it.
        pub fn set_connected(&self, on: bool) {
            self.state.borrow_mut().disconnected = !on;
        }

        /// Only these environments have a bound account.
        pub fn bind_only(&self, environments: &[&str]) {
            let list = environments.iter().map(|e| String::from(*e)).collect();
            self.state.borrow_mut().bound = Some(list);
        }

        pub fn set_failure(&self, failure: Option<AgendaError>) {
            self.state.borrow_mut().failure = failure;
        }

        fn check(&self) -> Result<(), AgendaError> {
            self.state.borrow().failure.map_or(Ok(()), Err)
        }
    }

    impl Agenda for SimAgenda {
        fn connected(&self) -> bool {
            !self.state.borrow().disconnected
        }

        fn writable(&self, environment: &str) -> bool {
            let st = self.state.borrow();
            st.bound
                .as_ref()
                .is_none_or(|b| b.iter().any(|e| e == environment))
        }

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
                    .map(|(e, _)| e)
                    .filter(|e| e.start < to && e.end > from)
                    .cloned()
                    .collect())
            })
        }

        fn own_blocks(
            &self,
            from: i64,
            to: i64,
        ) -> LocalBoxFuture<'_, Result<Vec<OwnBlock>, AgendaError>> {
            Box::pin(async move {
                self.check()?;
                let st = self.state.borrow();
                Ok(st
                    .events
                    .iter()
                    .filter(|(e, _)| e.start < to && e.end > from)
                    .filter_map(|(e, m)| {
                        let m = m.as_ref().filter(|m| well_formed(&m.key) && !m.guest)?;
                        Some(OwnBlock {
                            id: e.id.clone(),
                            key: m.key.clone(),
                            title: m.title.clone(),
                            start: e.start,
                            end: e.end,
                            written: m.written,
                            environment: m.environment.clone(),
                        })
                    })
                    .collect())
            })
        }

        fn create<'a>(
            &'a self,
            block: &'a Block,
        ) -> LocalBoxFuture<'a, Result<String, AgendaError>> {
            Box::pin(async move {
                self.check()?;
                let unbound = block
                    .environment
                    .as_deref()
                    .is_some_and(|e| !self.writable(e));
                let mut st = self.state.borrow_mut();
                let taken = st
                    .events
                    .iter()
                    .any(|(_, m)| m.as_ref().is_some_and(|m| m.key == block.key));
                if block.end <= block.start || !well_formed(&block.key) || taken || unbound {
                    return Err(AgendaError::Refused);
                }
                st.next += 1;
                let id = alloc::format!("sim-{}", st.next);
                let event = Event {
                    id: id.clone(),
                    start: block.start,
                    end: block.end,
                    all_day: false,
                    response: Response::Accepted,
                    free: false,
                    own: true,
                    title: block.title.clone(),
                    environment: None,
                };
                let marker = Marker {
                    key: block.key.clone(),
                    title: block.title.clone(),
                    written: Some((block.start, block.end)),
                    environment: block.environment.clone(),
                    guest: false,
                };
                st.events.push((event, Some(marker)));
                Ok(id)
            })
        }

        fn update<'a>(
            &'a self,
            id: &'a str,
            patch: &'a Patch,
        ) -> LocalBoxFuture<'a, Result<(), AgendaError>> {
            Box::pin(async move {
                self.check()?;
                let mut st = self.state.borrow_mut();
                let i = st.own(id).ok_or(AgendaError::Refused)?;
                if patch.span.is_some_and(|(s, e)| e <= s) {
                    return Err(AgendaError::Refused);
                }
                let (event, marker) = &mut st.events[i];
                let marker = marker.as_mut().expect("own block has a marker");
                if let Some(title) = &patch.title {
                    marker.title = title.clone();
                }
                if let Some((start, end)) = patch.span {
                    event.start = start;
                    event.end = end;
                    marker.written = Some((start, end));
                }
                Ok(())
            })
        }

        fn delete<'a>(&'a self, id: &'a str) -> LocalBoxFuture<'a, Result<(), AgendaError>> {
            Box::pin(async move {
                self.check()?;
                let own = self.state.borrow().own(id).is_some();
                if own && self.remove(id) {
                    Ok(())
                } else {
                    Err(AgendaError::Refused)
                }
            })
        }
    }
}
