//! Verdict assembly and override binding (ST-249).

use crate::merge::{self, Bound, Cycle, Level, Override, Read, Reviewed, Row};
use crate::request::{self, Target};
use crate::review::{Facts, outstanding};
use crate::zones::{Zone, zone_of};
use crate::{analyzers, comparison, stored};
type Evidence<'a> = (crate::compose::Inputs<'a>, &'a crate::account::PrContext);

/// What the forge says of the pull request now.
#[derive(Debug, Clone)]
pub struct Live {
    pub head: String,
    pub base_ref: String,
    pub base_oid: String,
    pub body_hash: String,
    /// The head branch, empty for a fork.
    pub branch: String,
}

fn short(sha: &str) -> &str {
    sha.get(..8).unwrap_or(sha)
}

// ---- the facts

/// Why the report is not the one to merge, in words; `Err` when it cannot be told.
fn outdated(
    f: &Facts,
    live: &Read<Live>,
    asked: Option<&str>,
    a: Option<&Read<Evidence<'_>>>,
) -> Read<Vec<String>> {
    let Some((_, st)) = &f.current else {
        return Ok(vec!["There is no report of this pull request.".into()]);
    };
    let live = live.as_ref().map_err(Clone::clone)?;
    let known = [&live.head, &live.base_ref, &live.base_oid, &live.body_hash];
    if known.iter().any(|x| x.is_empty()) {
        return Err("the forge did not give the head, the base and the description".into());
    }
    let r = &st.report;
    let mut why = Vec::new();
    if let Some(h) = asked.filter(|h| *h != live.head) {
        let now = short(&live.head);
        why.push(format!(
            "The pull request is at {now}, not at {}.",
            short(h)
        ));
    }
    if r.head != live.head {
        let (was, now) = (short(&r.head), short(&live.head));
        why.push(format!(
            "The report is of {was}; the pull request is at {now}."
        ));
    }
    if stored::branch(&r.base.requested_ref) != live.base_ref {
        why.push(format!(
            "The pull request now merges into {}.",
            live.base_ref
        ));
    }
    if r.base.requested_oid != live.base_oid {
        why.push("The base branch moved since the report.".into());
    }
    match st.body.as_deref() {
        Some(b) if b == live.body_hash => {}
        Some(_) => why.push("The description changed since the report.".into()),
        None => why.push("The report does not say which description it was made for.".into()),
    }
    if let Some(a) = a {
        let (inputs, pr) = a.as_ref().map_err(Clone::clone)?;
        if stored::base_key(inputs, pr) != st.base_key {
            why.push("The base or the declared sources changed since the report.".into());
        }
        let all = analyzers::all();
        let refs: Vec<&dyn comparison::Analyzer> = all.iter().map(|x| x.as_ref()).collect();
        let versions = comparison::Versions::of(&refs);
        if comparison::key(&versions, &r.base.requested_oid, &r.head) != r.comparison {
            why.push("The analyzers changed since the report.".into());
        }
    }
    Ok(why)
}

fn analysis(f: &Facts) -> Read<merge::Analysis> {
    let Some((_, st)) = &f.current else {
        return Err("there is no report".into());
    };
    let why = || {
        st.report
            .reason
            .clone()
            .unwrap_or_else(|| "no reason given".into())
    };
    match st.report.status.as_str() {
        "complete" => Ok(merge::Analysis::Complete),
        "partial" => Ok(merge::Analysis::Partial(why())),
        "unavailable" => Ok(merge::Analysis::Unavailable(why())),
        other => Err(format!("the report has the status {other}")),
    }
}

/// The decisions with their state, and the questions on lines still waiting.
fn review(f: &Facts) -> Read<(Vec<Reviewed>, usize)> {
    if let Some(why) = &f.unreadable {
        return Err(why.clone());
    }
    let Some(now) = f.now() else {
        return Err("there is no report".into());
    };
    let reviewed = |d: &crate::model::Decision| {
        let (_, state) = now.decisions.get(&d.id)?;
        Some(Reviewed {
            id: d.id.clone(),
            importance: d.importance.clone(),
            state: *state,
        })
    };
    let decisions = f.live().iter().filter_map(reviewed).collect();
    let open = request::open(&f.requests, &f.answers, |t| f.applies(t));
    let on_lines = open
        .iter()
        .filter(|r| matches!(r.target, Target::Lines { .. }));
    Ok((decisions, on_lines.count()))
}

/// Lines and facts nobody explains: in a `Full` zone, then elsewhere. A zones file makes `Full` what
/// it does not cover; without one no zone is known.
fn residuals(f: &Facts, a: Option<&Read<Evidence<'_>>>) -> Read<(u32, u32)> {
    let Some((_, st)) = &f.current else {
        return Err("there is no report".into());
    };
    // an unavailable report has no analysis: its rows say so
    let Some(a) = a else {
        return Ok((0, 0));
    };
    let (i, _) = a.as_ref().map_err(Clone::clone)?;
    let mut count = (0u32, 0u32);
    let mut add = |path: &str, n: usize| {
        let n = u32::try_from(n).unwrap_or(u32::MAX);
        if i.zones.declared() && zone_of(path, i.zones) == Zone::Full {
            count.0 = count.0.saturating_add(n);
        } else {
            count.1 = count.1.saturating_add(n);
        }
    };
    let cited = &st.report.attributions.fragments;
    for b in i
        .comparison
        .blocks
        .iter()
        .filter(|b| b.mechanical.is_none())
    {
        add(
            &b.path,
            b.fragments
                .iter()
                .filter(|x| !cited.contains_key(&x.id))
                .count(),
        );
    }
    for id in &st.report.unaddressed {
        let first = i.comparison.observations.iter().find(|o| &o.id == id);
        let first = first.and_then(|o| o.fragments.first());
        let block = first.and_then(|g| {
            i.comparison
                .blocks
                .iter()
                .find(|b| b.fragments.iter().any(|x| &x.id == g))
        });
        add(block.map_or("", |b| b.path.as_str()), 1);
    }
    Ok(count)
}

pub struct Verdict {
    pub raw: Vec<Row>,
    pub rows: Vec<Row>,
    pub used: Vec<Override>,
}

/// Only the caller reads the store and the forge.
pub fn judge(
    f: &Facts,
    live: &Read<Live>,
    asked: Option<&str>,
    cycle: Read<Cycle>,
    invariants: Read<(Vec<String>, Vec<String>)>,
    a: Option<Read<Evidence<'_>>>,
) -> Verdict {
    let parts = merge::Facts {
        cycle,
        outdated: outdated(f, live, asked, a.as_ref()),
        rejections: outstanding(f),
        invariants,
        laws: Ok(vec![]),
        tests: Ok(vec![]),
        analysis: analysis(f),
        review: review(f),
        residuals: residuals(f, a.as_ref()),
    };
    let raw = merge::merge_verdict(&parts);
    let bound = f.current.as_ref().map(|(id, st)| Bound {
        head: st.report.head.clone(),
        report: id.clone(),
        version: f.version,
    });
    let (rows, used) = apply_overrides(
        raw.clone(),
        bound.as_ref(),
        f.overrides.iter().map(|(_, o)| o),
    );
    Verdict { raw, rows, used }
}

/// Return only the overrides that actually lifted a refusal, in application order.
pub fn apply_overrides<'a>(
    mut rows: Vec<Row>,
    current: Option<&Bound>,
    overrides: impl IntoIterator<Item = &'a Override>,
) -> (Vec<Row>, Vec<Override>) {
    let Some(bound) = current else {
        return (rows, Vec::new());
    };
    let count = |rows: &[Row]| {
        rows.iter()
            .flat_map(|row| &row.reasons)
            .filter(|reason| reason.level == Level::Refused)
            .count()
    };
    let mut before = count(&rows);
    let mut used = Vec::new();
    for next in overrides.into_iter().filter(|o| &o.bound == bound) {
        rows = merge::lift(rows, Some(next), bound);
        let after = count(&rows);
        if after < before {
            used.push(next.clone());
        }
        before = after;
    }
    (rows, used)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::merge::{Level, Reason};

    #[test]
    fn stale_duplicate_and_unliftable_reasons_never_earn_override_credit() {
        let now = Bound {
            head: "head".into(),
            report: "report".into(),
            version: 3,
        };
        let live = Override {
            bound: now.clone(),
            codes: vec!["request_open".into(), "report_out_of_date".into()],
            reason: "first".into(),
        };
        let mut stale = live.clone();
        stale.bound.version = 2;
        let mut duplicate = live.clone();
        duplicate.reason = "second".into();
        let reason = |code: &str, override_allowed| Reason {
            code: code.into(),
            level: Level::Refused,
            text: code.into(),
            override_allowed,
        };
        let raw = vec![Row {
            dimension: "review",
            reasons: vec![
                reason("request_open", true),
                reason("report_out_of_date", false),
            ],
        }];
        let overrides = [stale, live.clone(), duplicate];
        assert_eq!(
            apply_overrides(raw.clone(), None, &overrides),
            (raw.clone(), vec![])
        );
        let (rows, used) = apply_overrides(raw, Some(&now), &overrides);
        assert_eq!(used, vec![live]);
        assert_eq!(rows[0].reasons[0].level, Level::Warning);
        assert_eq!(rows[0].reasons[1].level, Level::Refused);
    }
}
