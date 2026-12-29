//! Session observations on a single clock reading (ST-249).
use std::collections::BTreeMap;
use std::time::Duration;

use crate::chantier::Chantier;
use crate::launcher::{Capability, Launcher, Observation, ReadError};
use crate::reconcile::{Class, Prereq, StoredRefusal, class_of};
use crate::role::{ModelSource, gap, gap_alert};
use crate::session::{
    Alert, Lifecycle, State, T_READ_SECS, Tracked, Update, not_found_is_final, plan_poll,
};
use crate::view::{Facts, Life, LimitFact, PrState, PrereqFact, RecordFact, RefusalFact};

pub const KEEP_ALERTS: usize = 50;

/// RG-ST70-3.1: only an active conversation needs a transcript read for `shown`.
pub fn last_sign_age(
    launcher: &dyn Launcher,
    state: State,
    conversation: &str,
    now: u64,
) -> Option<u64> {
    if state != State::Active || conversation.is_empty() {
        return None;
    }
    launcher
        .last_sign(conversation)
        .map(|t| now.saturating_sub(t))
}

/// RG-216-30: a missing session waits for the listing grace after launch.
pub fn poll_updates(
    tracked: &[Tracked],
    read: &Result<Vec<Observation>, ReadError>,
    now: u64,
    started_at: impl Fn(&str) -> Option<u64>,
) -> Vec<Update> {
    let mut updates = plan_poll(tracked, read);
    updates.retain(|u| {
        u.state != State::NotFound || started_at(&u.id).is_none_or(|t| not_found_is_final(t, now))
    });
    updates
}

/// Facts beyond the state tracked by `plan_poll`.
pub struct PollDetails {
    pub started_at: Option<u64>,
    pub released: bool,
    pub tool_session: String,
    pub model: String,
    pub model_source: Option<ModelSource>,
    pub model_effective: String,
    pub gap: bool,
    pub alerts: Vec<(String, i64)>,
}

/// One session's changes. Absent fields keep their stored values.
#[derive(Default)]
pub struct Pending {
    pub state: Option<(State, bool)>,
    pub tool_session: Option<String>,
    pub model_effective: Option<String>,
    pub gap: Option<bool>,
    pub alerts: Option<Vec<(String, i64)>>,
}

impl Pending {
    /// RG-ST38b-1.5: observe running conversations and alert on entry into a model gap.
    fn model_pass(
        &mut self,
        launcher: &dyn Launcher,
        reads_model: bool,
        seen: &[Observation],
        tracked: &Tracked,
        r: &PollDetails,
    ) -> Option<Alert> {
        let state = self.state.map(|(state, _)| state).or(tracked.state);
        if r.released
            || !matches!(
                state,
                Some(State::Active | State::Inactive | State::WaitingPermission)
            )
        {
            return None;
        }
        let obs = seen
            .iter()
            .find(|o| Some(&o.tool_ref) == tracked.tool_ref.as_ref())?;
        let sid = obs.session_id.as_deref().unwrap_or(&r.tool_session);
        if sid.is_empty() {
            return None;
        }
        if sid != r.tool_session {
            self.tool_session = Some(sid.into());
        }
        if reads_model {
            self.model_effective = launcher
                .effective_model(sid)
                .filter(|m| *m != r.model_effective);
        }
        let effective = self
            .model_effective
            .as_deref()
            .unwrap_or(&r.model_effective);
        let now_gap = gap(
            r.model_source,
            &r.model,
            (!effective.is_empty()).then_some(effective),
        );
        self.gap = (now_gap != r.gap).then_some(now_gap);
        gap_alert(r.gap, now_gap)
    }
}

/// Apply one ordered batch, then stamp every successful read, including an unchanged listing.
pub async fn poll_once<E>(
    launcher: &dyn Launcher,
    sessions: impl IntoIterator<Item = (Tracked, PollDetails)>,
    now: u64,
    read_error: impl FnOnce(ReadError) -> E,
    apply: impl AsyncFnOnce(BTreeMap<String, Pending>) -> Result<(), E>,
    stamp: impl FnOnce(u64) -> Result<(), E>,
) -> Result<(i64, i64), E> {
    let (tracked, details): (Vec<_>, Vec<_>) = sessions.into_iter().unzip();
    if tracked.iter().all(|t| t.tool_ref.is_none()) {
        return Ok((0, 0));
    }
    let read = launcher.read(Duration::from_secs(T_READ_SECS));
    let updates = poll_updates(&tracked, &read, now, |id| {
        tracked
            .iter()
            .zip(&details)
            .find(|(t, _)| t.id == id)
            .and_then(|(_, r)| r.started_at)
    });
    let seen = read.map_err(read_error)?;
    let reads_model = launcher
        .capabilities()
        .contains(&Capability::ModelEffective);
    let mut batch = BTreeMap::new();
    let mut raised = 0;
    for (t, r) in tracked.into_iter().zip(details) {
        let update = updates.iter().find(|u| u.id == t.id);
        let mut pending = Pending {
            state: update.map(|u| (u.state, u.vocabulary_unknown)),
            ..Pending::default()
        };
        let model_alert = pending.model_pass(launcher, reads_model, &seen, &t, &r);
        if update.is_none()
            && pending.tool_session.is_none()
            && pending.model_effective.is_none()
            && pending.gap.is_none()
        {
            continue;
        }
        let mut alerts = r.alerts;
        let before = alerts.len();
        for alert in [update.and_then(|u| u.alert), model_alert]
            .into_iter()
            .flatten()
        {
            alerts.push((alert.as_str().into(), now as i64));
        }
        if alerts.len() > before {
            raised += (alerts.len() - before) as i64;
            alerts.drain(..alerts.len().saturating_sub(KEEP_ALERTS));
            pending.alerts = Some(alerts);
        }
        batch.insert(t.id, pending);
    }
    if !batch.is_empty() {
        apply(batch).await?;
    }
    stamp(now)?;
    Ok((updates.len() as i64, raised))
}

// ponytail: latest limit across kept sessions, match attempts if windows overlap.
pub fn latest_limit(records: impl IntoIterator<Item = (bool, Option<u64>)>) -> Option<LimitFact> {
    records
        .into_iter()
        .filter(|(released, _)| !released)
        .filter_map(|(_, until)| until)
        .max()
        .map(|until| LimitFact { until, since: None })
}

/// One record in the work item's project scope, across all attempts.
pub struct ScopedSession<'a> {
    pub id: &'a str,
    pub attempt: Option<u32>,
    pub lifecycle: Lifecycle,
    pub started_at: Option<u64>,
    pub lost_at: Option<u64>,
    pub has_ref: bool,
    pub adopted: bool,
    pub limit_until: Option<u64>,
}

#[derive(Default)]
pub struct Gathered<'a> {
    pub records: Vec<RecordFact>,
    pub refusal: Option<&'a StoredRefusal>,
    limit: Option<LimitFact>,
    question_open: bool,
}

/// RG-217-26, 36, 37: the displayed refusal and blocking view share one validity check.
pub fn gather<'a, 's>(
    rec: &Chantier,
    refusal: Option<&'a StoredRefusal>,
    sessions: impl Iterator<Item = ScopedSession<'s>> + Clone,
    since: Option<u64>,
    question_open: bool,
) -> Gathered<'a> {
    let limit = latest_limit(
        sessions
            .clone()
            .map(|r| (r.lifecycle == Lifecycle::Released, r.limit_until)),
    );
    let records: Vec<_> = sessions
        .map(|r| RecordFact {
            id: r.id.into(),
            attempt: r.attempt,
            life: match r.lifecycle {
                Lifecycle::Reserved => Life::Reserved,
                Lifecycle::Running => Life::Running,
                Lifecycle::Ended(_) => Life::Ended,
                Lifecycle::Lost => Life::Lost,
                Lifecycle::Released => Life::Released,
            },
            started_at: r.started_at,
            lost_since: r.lost_at,
            observation_since: since.filter(|_| r.lifecycle == Lifecycle::Running),
            has_ref: r.has_ref,
            adopted: r.adopted,
        })
        .collect();
    let refusal = refusal.filter(|r| {
        let holders: Vec<_> = records.iter().map(|r| r.attempt).collect();
        let lost = records.iter().any(|r| r.life == Life::Lost);
        r.valid_for(rec.attempt(), &holders, lost)
    });
    Gathered {
        records,
        refusal,
        limit,
        question_open,
    }
}

impl Gathered<'_> {
    /// Keep facts supplied by later stories absent until explicitly observed (RG-217-16).
    pub fn collect<'a>(
        &'a self,
        name: &'a str,
        rec: &'a Chantier,
        pr: PrState,
        digest: &'a str,
        now: u64,
    ) -> Facts<'a> {
        let prerequisite = self
            .refusal
            .filter(|r| r.id == "story_blocked")
            .and_then(|r| {
                let kind = match r.cause.as_str() {
                    "prerequisite_open" => Prereq::Open,
                    "prerequisite_abandoned" => Prereq::Abandoned,
                    "prerequisite_not_started" => Prereq::NotStarted,
                    _ => return None,
                };
                Some(PrereqFact {
                    story: r.after.clone(),
                    kind,
                })
            });
        Facts {
            refusal: self.refusal.map(|r| RefusalFact {
                id: r.id.clone(),
                transient: class_of(&r.id) == Class::Transient,
                at: r.at,
                not_before: r.not_before,
            }),
            pr,
            limit: self.limit.clone(),
            prerequisites: prerequisite.into_iter().collect(),
            question_open: self.question_open,
            ..Facts::later_absent(name, rec, &self.records, now, digest)
        }
    }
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
