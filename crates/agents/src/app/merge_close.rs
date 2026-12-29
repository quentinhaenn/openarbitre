//! Work-item ownership at the post-merge boundary (ST-249 RG-5).

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Closed {
    Nothing,
    Ended(String),
    Outside(String),
    NotReady(String),
    Failed(String),
}

/// Only one proven candidate of a recorded merge may proceed to the phase gate.
pub fn close_merged<T>(
    _recorded: bool,
    _candidates: Vec<(String, T, bool)>,
    _elsewhere: Option<String>,
) -> Result<(String, T), Closed> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_remote_only_or_ambiguous_merge_cannot_select_an_owner() {
        let one = ("a".to_string(), 7, true);
        let two = ("b".to_string(), 9, true);
        assert_eq!(
            close_merged(false, vec![one.clone()], None),
            Err(Closed::Nothing)
        );
        assert_eq!(
            close_merged(true, vec![one.clone(), two], None),
            Err(Closed::NotReady("b".into()))
        );
        assert_eq!(close_merged(true, vec![one], None), Ok(("a".into(), 7)));
    }

    #[test]
    fn missing_proof_and_a_branch_namesake_are_not_ready() {
        assert_eq!(
            close_merged(true, vec![("a".into(), 7, false)], None),
            Err(Closed::NotReady("a".into()))
        );
        assert_eq!(
            close_merged::<i32>(true, vec![], Some("other".into())),
            Err(Closed::NotReady("other".into()))
        );
        assert_eq!(
            close_merged::<i32>(true, vec![], None),
            Err(Closed::Nothing)
        );
    }
}
