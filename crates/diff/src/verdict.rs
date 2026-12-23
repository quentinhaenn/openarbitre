//! The review of one decision of one PR: record layout and `resolve` (ST-27 RG-ST27-1 to 3).

use std::collections::BTreeMap;

use anvil_core::{Value, decode, encode};

use crate::summary::field;

/// Longest reason, in characters (RG-ST27-2).
const REASON_MAX: usize = 200;

/// The pilot's judgement; no record means `ToReview`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Accepted,
    Rejected,
    ToReview,
}

impl State {
    pub fn as_str(self) -> &'static str {
        match self {
            State::Accepted => "accepted",
            State::Rejected => "rejected",
            State::ToReview => "to_review",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        [State::Accepted, State::Rejected, State::ToReview]
            .into_iter()
            .find(|st| st.as_str() == s)
    }
}

/// One stored review, as written at judgement time (RG-ST27-1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Review {
    pub decision: String,
    pub state: State,
    pub reason: Option<String>,
    pub head: String,
    pub digest: String,
    pub summary: String,
    pub at: i64,
    /// Analysis of the summary it was given on (`Summary::analysis`); `None` in a record written before the key.
    pub analysis: Option<String>,
}

/// A recorded review that does not decode: it may be a rejection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unreadable {
    pub decision: String,
    /// Of the stored bytes: what taking it back names.
    pub digest: String,
}

/// A decision of the head read, with the review that applies to it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Judged {
    pub decision: String,
    pub summary: String,
    pub state: State,
    pub reason: Option<String>,
    pub reviewed_head: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resolved {
    pub decisions: Vec<Judged>,
    pub stale: Vec<Review>,
}

/// The PR key of a locator `owner/repo#n`: lower-cased (the grammar is checked by the caller).
pub fn pr_key(locator: &str) -> String {
    locator.to_ascii_lowercase()
}

/// Record id of the review of `decision` in the PR `pr` (decision id verbatim).
pub fn key(pr: &str, decision: &str) -> String {
    format!("{}/{decision}", pr_key(pr))
}

/// Id prefix of every review of `pr`; the trailing `/` keeps `#1` apart from `#12`.
pub fn prefix(pr: &str) -> String {
    format!("{}/", pr_key(pr))
}

/// `(PR key, decision id)` of a record id; `None` unless it is `owner/repo#n/<non-empty id>`.
pub fn parse_key(id: &str) -> Option<(&str, &str)> {
    let hash = id.find('#')?;
    let digits = id[hash + 1..]
        .bytes()
        .take_while(u8::is_ascii_digit)
        .count();
    let (pr, rest) = id.split_at(hash + 1 + digits);
    let decision = rest.strip_prefix('/').filter(|d| !d.is_empty())?;
    let (owner, repo) = pr[..hash].split_once('/')?;
    let n = &pr[hash + 1..];
    let named = !owner.is_empty() && !repo.is_empty() && !repo.contains('/');
    (named && !n.is_empty() && !n.starts_with('0')).then_some((pr, decision))
}

/// At most `REASON_MAX` characters, no control character, not empty.
pub fn valid_reason(r: &str) -> bool {
    !r.is_empty() && r.chars().count() <= REASON_MAX && !r.chars().any(char::is_control)
}

fn is_head(h: &str) -> bool {
    h.len() == 40 && h.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

impl Review {
    /// The canonical JSON stored in the field `body`; no key for an absent reason.
    pub fn to_body(&self) -> Vec<u8> {
        let s = |v: &str| Value::Str(v.into());
        let mut m = BTreeMap::from([
            ("state".to_string(), s(self.state.as_str())),
            ("head".into(), s(&self.head)),
            ("digest".into(), s(&self.digest)),
            ("summary".into(), s(&self.summary)),
            ("at".into(), Value::Int(self.at)),
        ]);
        if let Some(r) = &self.reason {
            m.insert("reason".into(), s(r));
        }
        if let Some(a) = &self.analysis {
            m.insert("analysis".into(), s(a));
        }
        encode(&Value::Object(m)).into_bytes()
    }

    /// `Some` iff `id` parses and `body` has exactly the keys of RG-ST27-1 with valid values;
    /// anything else is ignored by the reader.
    pub fn from_body(id: &str, body: &[u8]) -> Option<Self> {
        let (_, decision) = parse_key(id)?;
        let v = decode(std::str::from_utf8(body).ok()?)?;
        let Value::Object(m) = &v else { return None };
        let text = |k: &str| match field(&v, k)? {
            Value::Str(s) => Some(s.clone()),
            _ => None,
        };
        let reason = m.contains_key("reason").then(|| text("reason"));
        let analysis = m.contains_key("analysis").then(|| text("analysis"));
        if m.len() != 5 + usize::from(reason.is_some()) + usize::from(analysis.is_some()) {
            return None;
        }
        let state = State::parse(&text("state")?)?;
        let reason = match reason {
            Some(r) => Some(r?),
            None => None,
        };
        let reason_ok = match (&reason, state) {
            (None, _) => true,
            (Some(_), State::ToReview) => false,
            (Some(r), _) => valid_reason(r),
        };
        let Some(Value::Int(at)) = field(&v, "at") else {
            return None;
        };
        if !reason_ok || *at < 0 {
            return None;
        }
        Some(Review {
            decision: decision.into(),
            state,
            reason,
            head: text("head").filter(|h| is_head(h))?,
            digest: text("digest")?,
            summary: text("summary")?,
            at: *at,
            analysis: match analysis {
                Some(a) => Some(a?),
                None => None,
            },
        })
    }

    /// Whether this review, which applies to no decision of the summary of `head`, still blocks the merge
    /// (ST-225, `docs/contract/ST-118.md`). `listed`: the summary has a decision list; `analysis`: its own.
    pub fn holds(&self, head: &str, listed: bool, analysis: Option<&str>) -> bool {
        let pushed = listed
            && head != self.head
            && analysis.is_some()
            && analysis == self.analysis.as_deref();
        self.state == State::Rejected && !pushed
    }

    /// A review applies to the decision of the same id and the same digest (RG-ST27 glossary).
    pub fn applies(&self, id: &str, digest: &str) -> bool {
        self.decision == id && self.digest == digest
    }
}

/// Each decision `(id, digest, summary)` of the head with its review, and the reviews that apply
/// to none of them, sorted by decision id (RG-ST27-3). Pure and total.
// ponytail: linear scan, decisions x reviews; a map by id past a few hundred.
pub fn resolve(decisions: &[(&str, &str, &str)], reviews: &[Review]) -> Resolved {
    let mut used = vec![false; reviews.len()];
    let judged = decisions
        .iter()
        .map(|&(id, digest, summary)| {
            let hit = (0..reviews.len()).find(|&i| !used[i] && reviews[i].applies(id, digest));
            let (state, reason, reviewed_head) = match hit {
                Some(i) => {
                    used[i] = true;
                    let r = &reviews[i];
                    (r.state, r.reason.clone(), Some(r.head.clone()))
                }
                None => (State::ToReview, None, None),
            };
            Judged {
                decision: id.into(),
                summary: summary.into(),
                state,
                reason,
                reviewed_head,
            }
        })
        .collect();
    let mut stale: Vec<Review> = reviews
        .iter()
        .zip(used)
        .filter(|(_, u)| !u)
        .map(|(r, _)| r.clone())
        .collect();
    stale.sort_by(|a, b| a.decision.cmp(&b.decision));
    Resolved {
        decisions: judged,
        stale,
    }
}
