//! Submission preconditions (ST-249).
use crate::cycle::{FileFact, Zone};
use crate::precheck::Finding;
use crate::work::DocKind;

pub fn missing_document(
    story: bool,
    phase: &str,
    start: u64,
    documents: impl IntoIterator<Item = (DocKind, u64)>,
) -> Option<Finding> {
    todo!()
}

pub fn strictest_zone(files: &[FileFact]) -> Option<Zone> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_current_attempt_can_supply_da_or_review() {
        let docs = [(DocKind::Sheet, 2), (DocKind::Da, 9), (DocKind::Review, 10)];
        let missing = |phase| missing_document(true, phase, 10, docs);
        assert_eq!(
            missing("da"),
            Some(Finding {
                rule: "document_missing",
                file: "da".into(),
                line: 0
            })
        );
        assert_eq!(missing("review"), None);
        assert_eq!(missing("code"), None);
        assert_eq!(missing_document(false, "skeleton", 10, []), None);
        assert_eq!(
            missing_document(true, "skeleton", 10, []),
            Some(Finding {
                rule: "sheet_missing",
                file: "sheet".into(),
                line: 0
            })
        );
    }

    #[test]
    fn missing_zone_and_full_path_outweigh_declared_std() {
        let file = |zone, full_path| FileFact {
            path: "src/lib.rs".into(),
            zone,
            full_path,
        };
        let std = file(Some(Zone::Std), false);
        assert_eq!(strictest_zone(&[]), None);
        assert_eq!(
            strictest_zone(&[std.clone(), file(Some(Zone::Gen), false)]),
            Some(Zone::Std)
        );
        assert_eq!(
            strictest_zone(&[std.clone(), file(None, false)]),
            Some(Zone::Full)
        );
        assert_eq!(
            strictest_zone(&[std, file(Some(Zone::Gen), true)]),
            Some(Zone::Full)
        );
    }
}
