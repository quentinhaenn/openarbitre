//! Verdict assembly and override binding (ST-249).

use crate::merge::{Bound, Override, Row};

/// Return only the overrides that actually lifted a refusal, in application order.
pub fn apply_overrides<'a>(
    _rows: Vec<Row>,
    _current: Option<&Bound>,
    _overrides: impl IntoIterator<Item = &'a Override>,
) -> (Vec<Row>, Vec<Override>) {
    todo!()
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
