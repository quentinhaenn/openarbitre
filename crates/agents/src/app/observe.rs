//! Session observations on a single clock reading (ST-249).
use crate::launcher::{Observation, ReadError};
use crate::session::{Tracked, Update};
use crate::view::LimitFact;

pub fn poll_updates(
    tracked: &[Tracked],
    read: &Result<Vec<Observation>, ReadError>,
    now: u64,
    started_at: impl Fn(&str) -> Option<u64>,
) -> Vec<Update> {
    todo!()
}

pub fn latest_limit(records: impl IntoIterator<Item = (bool, Option<u64>)>) -> Option<LimitFact> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::session::State;

    #[test]
    fn missing_session_waits_until_listing_grace_and_failed_read_never_ends_it() {
        let tracked = [Tracked {
            id: "s-a".into(),
            tool_ref: Some("r".into()),
            state: Some(State::Active),
            vocabulary_unknown: false,
            resuming: false,
        }];
        let seen = Ok(Vec::new());
        let states = |read, now| {
            poll_updates(&tracked, read, now, |_| Some(10))
                .into_iter()
                .map(|u| (u.id, u.state))
                .collect::<Vec<_>>()
        };
        assert_eq!(states(&seen, 60_009), vec![]);
        assert_eq!(states(&seen, 60_010), vec![("s-a".into(), State::NotFound)]);
        assert_eq!(states(&Err(ReadError::Timeout), 60_010), vec![]);
    }

    #[test]
    fn latest_limit_ignores_released_records() {
        assert_eq!(latest_limit([(true, Some(99)), (false, None)]), None);
        assert_eq!(
            latest_limit([(false, Some(20)), (true, Some(99)), (false, Some(10))]),
            Some(LimitFact {
                until: 20,
                since: None
            })
        );
    }
}
