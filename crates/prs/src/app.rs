//! Merge execution and recording (ST-249 RG-5).

use crate::{Pr, PullForge, Token};

/// Persist once, retrying the local fact only on fresh proof of the same merge.
pub async fn record_with_recovery(
    _forge: &dyn PullForge,
    _token: &Token,
    _pr: &Pr,
    _merge_sha: &str,
    _persist: impl AsyncFnMut() -> bool,
) -> bool {
    todo!()
}

#[cfg(test)]
mod tests {
    use std::future::Future;
    use std::task::{Context, Poll, Waker};

    use super::*;
    use crate::{CheckState, Mergeable, PrState, sim::SimPullForge};

    const HEAD: &str = "0123456789abcdef0123456789abcdef01234567";

    fn open() -> Pr {
        Pr {
            locator: "acme/app#7".into(),
            title: "title".into(),
            author: "a".into(),
            base: "main".into(),
            head_ref: "topic".into(),
            head: HEAD.into(),
            state: PrState::Open,
            draft: false,
            cross_repo: false,
            mergeable: Mergeable::Mergeable,
            merge_state: "clean".into(),
            checks: CheckState::Success,
            items: vec![],
            review: String::new(),
            roles: vec![],
            additions: 0,
            deletions: 0,
            updated_at: String::new(),
            merge_sha: None,
            files: vec![],
            changed_files: 0,
            paths_truncated: false,
            base_oid: String::new(),
            body_hash: String::new(),
        }
    }

    fn attempt(
        change: impl FnOnce(&mut Pr),
        success_at: usize,
    ) -> (Poll<bool>, usize, Vec<&'static str>) {
        let forge = SimPullForge::default();
        forge.sign_in("pilot");
        let token = forge.token("pilot").unwrap();
        let pr = open();
        forge.put(pr.clone());
        let reply = forge.merge(&token, &pr.locator, HEAD, "title", "").unwrap();
        let mut current = pr.clone();
        current.state = PrState::Merged;
        current.merge_sha = Some(reply.merge_sha.clone());
        change(&mut current);
        forge.put(current);
        let mut writes = 0;
        let result = {
            let future = record_with_recovery(&forge, &token, &pr, &reply.merge_sha, async || {
                writes += 1;
                writes == success_at
            });
            std::pin::pin!(future).poll(&mut Context::from_waker(Waker::noop()))
        };
        let ops = forge.calls().into_iter().map(|call| call.op).collect();
        (result, writes, ops)
    }

    #[test]
    fn only_a_failed_write_needs_a_fresh_read_and_the_merge_is_never_replayed() {
        assert_eq!(attempt(|_| {}, 1), (Poll::Ready(true), 1, vec!["merge"]));
        assert_eq!(
            attempt(|_| {}, 2),
            (Poll::Ready(true), 2, vec!["merge", "get"])
        );
        assert_eq!(
            attempt(|_| {}, 3),
            (Poll::Ready(false), 2, vec!["merge", "get"])
        );
    }

    #[test]
    fn changed_or_incomplete_forge_evidence_cannot_repair_the_record() {
        let changes: [fn(&mut Pr); 5] = [
            |p| p.state = PrState::Closed,
            |p| p.head = "a".repeat(40),
            |p| p.base = "release".into(),
            |p| p.merge_sha = None,
            |p| p.merge_sha = Some("b".repeat(40)),
        ];
        for change in changes {
            assert_eq!(
                attempt(change, 2),
                (Poll::Ready(false), 1, vec!["merge", "get"])
            );
        }
    }
}
