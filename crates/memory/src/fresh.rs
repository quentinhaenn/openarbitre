//! Derived states of a knowledge: freshness, `confirmed`, alerts, filter names (RG-ST42-3.1 to 3.5).
//! Pure comparisons over given fingerprints; reading them is the wiring's job.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;

use crate::record::{Fingerprints, Trace};

/// What the reader sees at one path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Seen {
    Print(String),
    Absent,
    /// The repository could not be read.
    Unreadable,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reason {
    /// The attestation holds no fingerprint for the path.
    Missing,
    /// The path was absent when attested.
    Absent,
    /// Absent for the reader.
    Gone,
    Different,
    RepoUnreadable,
}

impl Reason {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Missing => "missing",
            Self::Absent => "absent",
            Self::Gone => "gone",
            Self::Different => "different",
            Self::RepoUnreadable => "repo_unreadable",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Freshness {
    UpToDate,
    NoPath,
    ToRecheck(Reason),
}

impl Freshness {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::UpToDate => "up_to_date",
            Self::NoPath => "no_path",
            Self::ToRecheck(_) => "to_recheck",
        }
    }
}

/// `(repo, path)` of a key text `repo:path`, `None` for a key without a path.
pub fn split_key(key: &str) -> Option<(&str, &str)> {
    key.split_once(':')
        .filter(|(r, p)| !r.is_empty() && !p.is_empty())
}

/// Stale when some path has no matching print at the reader: missing, absent, different or
/// unreadable; no path is never stale; never `UpToDate` unless every path was compared.
pub fn to_recheck(
    paths: &[String],
    attested: Option<&Fingerprints>,
    reader: &BTreeMap<String, Seen>,
) -> Freshness {
    if paths.is_empty() {
        return Freshness::NoPath;
    }
    let mut first = None;
    for p in paths {
        let seen = reader.get(p).unwrap_or(&Seen::Unreadable);
        let was = attested.and_then(|a| a.get(p));
        let reason = match (was, seen) {
            (_, Seen::Unreadable) => Some(Reason::RepoUnreadable),
            (None, _) => Some(Reason::Missing),
            (Some(None), _) => Some(Reason::Absent),
            (Some(Some(_)), Seen::Absent) => Some(Reason::Gone),
            (Some(Some(a)), Seen::Print(b)) => (a != b).then_some(Reason::Different),
        };
        match reason {
            Some(Reason::RepoUnreadable) => return Freshness::ToRecheck(Reason::RepoUnreadable),
            Some(r) => first = first.or(Some(r)),
            None => {}
        }
    }
    first.map_or(Freshness::UpToDate, Freshness::ToRecheck)
}

/// At least two distinct trusted authors among `(author, verified)` of the attestations (A-1).
pub fn confirmed(attestations: &[(&str, bool)]) -> bool {
    let trusted: BTreeSet<&str> = attestations
        .iter()
        .filter(|(_, v)| *v)
        .map(|(a, _)| *a)
        .collect();
    trusted.len() >= 2
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Alert {
    UserKnowledgeWithdrawn,
    UserKnowledgeCorrected,
    UserEdgeRetired,
}

impl Alert {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::UserKnowledgeWithdrawn => "user_knowledge_withdrawn",
            Self::UserKnowledgeCorrected => "user_knowledge_corrected",
            Self::UserEdgeRetired => "user_edge_retired",
        }
    }
}

/// Alert on a knowledge: its latest trace is a withdrawal by a session and an attestation is the
/// pilot's; `corrected` when a `derived_from` edge toward it exists. The pilot's own act never alerts.
pub fn alert(trace: &[Trace], authors: &[&str], corrected: bool) -> Option<Alert> {
    let by_session = trace.last().is_some_and(|t| t.withdrawn && t.by != "user");
    (by_session && authors.contains(&"user")).then_some(if corrected {
        Alert::UserKnowledgeCorrected
    } else {
        Alert::UserKnowledgeWithdrawn
    })
}

/// Alert on an edge retired by a session whose attestation is the pilot's.
pub fn alert_edge(retired_by: Option<&str>, attested_by: &str) -> Option<Alert> {
    (retired_by.is_some_and(|b| b != "user") && attested_by == "user")
        .then_some(Alert::UserEdgeRetired)
}

/// An alert counts in N unless the pilot marked it seen at or after its time (RG-ST42-3.6).
pub fn unseen(alert_at: u64, seen_at: Option<u64>) -> bool {
    seen_at.is_none_or(|s| alert_at > s)
}

/// Names of the `states` filter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Untyped,
    Contradicted,
    ToRecheck,
    Confirmed,
    Alerted,
}

impl State {
    pub fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "untyped" => Self::Untyped,
            "contradicted" => Self::Contradicted,
            "to_recheck" => Self::ToRecheck,
            "confirmed" => Self::Confirmed,
            "alerted" => Self::Alerted,
            _ => return None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::ToString;
    use alloc::vec::Vec;

    fn fp(xs: &[(&str, Option<&str>)]) -> Fingerprints {
        xs.iter()
            .map(|(p, f)| (p.to_string(), f.map(ToString::to_string)))
            .collect()
    }

    fn seen(xs: &[(&str, Seen)]) -> BTreeMap<String, Seen> {
        xs.iter().map(|(p, s)| (p.to_string(), s.clone())).collect()
    }

    fn paths(xs: &[&str]) -> Vec<String> {
        xs.iter().map(ToString::to_string).collect()
    }

    fn p(s: &str) -> Seen {
        Seen::Print(s.into())
    }

    #[test]
    fn missing_absent_different_gone_equal() {
        let ps = paths(&["a"]);
        let at = fp(&[("a", Some("h1"))]);
        let r = |s| seen(&[("a", s)]);
        assert_eq!(to_recheck(&ps, Some(&at), &r(p("h1"))), Freshness::UpToDate);
        assert_eq!(
            to_recheck(&ps, Some(&at), &r(p("h2"))),
            Freshness::ToRecheck(Reason::Different)
        );
        assert_eq!(
            to_recheck(&ps, Some(&at), &r(Seen::Absent)),
            Freshness::ToRecheck(Reason::Gone)
        );
        assert_eq!(
            to_recheck(&ps, Some(&fp(&[("a", None)])), &r(p("h1"))),
            Freshness::ToRecheck(Reason::Absent)
        );
        assert_eq!(
            to_recheck(&ps, Some(&fp(&[])), &r(p("h1"))),
            Freshness::ToRecheck(Reason::Missing)
        );
        assert_eq!(
            to_recheck(&ps, None, &r(p("h1"))),
            Freshness::ToRecheck(Reason::Missing)
        );
    }

    #[test]
    fn no_path_is_never_stale_and_one_stale_path_among_several_is_enough() {
        assert_eq!(to_recheck(&[], None, &BTreeMap::new()), Freshness::NoPath);
        let ps = paths(&["a", "b"]);
        let at = fp(&[("a", Some("1")), ("b", Some("2"))]);
        let ok = seen(&[("a", p("1")), ("b", p("2"))]);
        assert_eq!(to_recheck(&ps, Some(&at), &ok), Freshness::UpToDate);
        let one = seen(&[("a", p("1")), ("b", Seen::Absent)]);
        assert_eq!(
            to_recheck(&ps, Some(&at), &one),
            Freshness::ToRecheck(Reason::Gone)
        );
    }

    #[test]
    fn an_unreadable_repository_or_unknown_path_is_never_up_to_date() {
        let ps = paths(&["a", "b"]);
        let at = fp(&[("a", Some("1")), ("b", Some("2"))]);
        let r = seen(&[("a", Seen::Unreadable), ("b", p("9"))]);
        assert_eq!(
            to_recheck(&ps, Some(&at), &r),
            Freshness::ToRecheck(Reason::RepoUnreadable)
        );
        let partial = seen(&[("a", p("1"))]);
        assert_eq!(
            to_recheck(&ps, Some(&at), &partial),
            Freshness::ToRecheck(Reason::RepoUnreadable)
        );
        assert_eq!(Freshness::ToRecheck(Reason::Gone).as_str(), "to_recheck");
        assert_eq!(Reason::RepoUnreadable.as_str(), "repo_unreadable");
    }

    #[test]
    fn keys_split_into_repo_and_path() {
        assert_eq!(split_key("r:src/a.rs"), Some(("r", "src/a.rs")));
        assert_eq!(split_key("r:"), None);
        assert_eq!(split_key("nokey"), None);
    }

    #[test]
    fn confirmed_needs_two_distinct_trusted_authors() {
        assert!(confirmed(&[("user", true), ("s1", true)]));
        assert!(!confirmed(&[("s1", true), ("s1", true)]));
        assert!(!confirmed(&[("s1", false), ("s2", false)]), "unverified");
        assert!(!confirmed(&[("s1", true), ("s2", false)]));
    }

    fn t(withdrawn: bool, by: &str) -> Trace {
        Trace {
            withdrawn,
            by: by.into(),
            at: 0,
        }
    }

    #[test]
    fn alerts_only_when_a_session_withdrew_what_the_pilot_attested() {
        let w = [t(true, "s1")];
        assert_eq!(
            alert(&w, &["user"], false),
            Some(Alert::UserKnowledgeWithdrawn)
        );
        assert_eq!(
            alert(&w, &["user"], true),
            Some(Alert::UserKnowledgeCorrected)
        );
        assert_eq!(alert(&w, &["s2"], false), None);
        assert_eq!(alert(&[t(true, "user")], &["user"], false), None, "own act");
        assert_eq!(
            alert(&[t(true, "s1"), t(false, "s1")], &["user"], false),
            None,
            "restored"
        );
        assert_eq!(alert(&[], &["user"], false), None);
        assert_eq!(
            Alert::UserKnowledgeCorrected.as_str(),
            "user_knowledge_corrected"
        );
        assert_eq!(alert_edge(Some("s1"), "user"), Some(Alert::UserEdgeRetired));
        assert_eq!(alert_edge(Some("user"), "user"), None);
        assert_eq!(alert_edge(None, "user"), None);
        assert_eq!(alert_edge(Some("s1"), "s2"), None);
    }

    #[test]
    fn an_alert_counts_until_seen_at_or_after_its_time() {
        assert!(unseen(5, None));
        assert!(unseen(5, Some(4)), "a newer alert");
        assert!(!unseen(5, Some(5)));
        assert!(!unseen(5, Some(6)));
        assert!(!unseen(0, Some(0)), "an edge");
    }

    #[test]
    fn the_five_state_names_parse_and_others_do_not() {
        for n in [
            "untyped",
            "contradicted",
            "to_recheck",
            "confirmed",
            "alerted",
        ] {
            assert!(State::parse(n).is_some(), "{n}");
        }
        assert_eq!(State::parse("stale"), None);
    }
}
