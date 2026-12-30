//! Merge execution and recording (ST-249 RG-5).

use crate::{
    Checked, MergeError, Pr, PrState, PullForge, ReadError, Refusal, Token, Verdict, decide,
    head_ok, message_ok, message_with_override, parse_locator, title_ok,
};

pub struct MergeRequest<'a> {
    pub locator: &'a str,
    pub head: &'a str,
    pub base: &'a str,
    pub title: &'a str,
    pub message: &'a str,
    pub reason: Option<&'a str>,
    pub verdict: Option<Verdict>,
    pub judged_base_oid: Option<&'a str>,
    pub judged_body_hash: Option<&'a str>,
}

pub struct Validated<'a>(MergeRequest<'a>);

impl<'a> MergeRequest<'a> {
    /// Input errors take precedence over account and forge errors.
    pub fn validate(self) -> Result<Validated<'a>, &'static str> {
        let Self {
            locator,
            head,
            base,
            title,
            message,
            ..
        } = self;
        if parse_locator(locator).is_none() {
            return Err("the locator is owner/repo#n");
        }
        if !head_ok(head) {
            return Err("the head is 40 lowercase hexadecimal digits");
        }
        if base.is_empty() {
            return Err("the base is the branch shown");
        }
        if !title_ok(title) {
            return Err("the title is 1 to 256 characters on one line");
        }
        if !message_ok(message) {
            return Err("the message is at most 20000 characters");
        }
        Ok(Validated(self))
    }
}

#[derive(Debug)]
pub enum Failure {
    Read(ReadError),
    Stale,
    Refused(Refusal),
    Merge(MergeError),
    Unconfirmed(&'static str),
}

/// The confirmed remote fact is stable across local write attempts.
pub struct MergeFact {
    pub merge_sha: String,
    pub at: u64,
    pub override_detail: Option<(String, &'static str)>,
}

pub struct Merged {
    pub merge_sha: String,
    pub head_ref: String,
    pub cross_repo: bool,
    pub checked: Checked,
    pub recorded: bool,
}

impl Validated<'_> {
    pub async fn merge(
        self,
        forge: &dyn PullForge,
        token: &Token,
        now: impl FnOnce() -> u64,
        mut persist: impl AsyncFnMut(&MergeFact) -> bool,
    ) -> Result<Merged, Failure> {
        let MergeRequest {
            locator,
            head,
            base,
            title,
            message,
            reason,
            verdict,
            judged_base_oid,
            judged_body_hash,
        } = self.0;
        let pr = forge.get(token, locator).map_err(Failure::Read)?;
        if judged_base_oid.is_some_and(|was| was != pr.base_oid)
            || judged_body_hash.is_some_and(|was| was != pr.body_hash)
        {
            return Err(Failure::Stale);
        }
        let checked =
            decide(&pr, head, base, verdict.as_ref(), reason).map_err(Failure::Refused)?;
        let (sent, override_detail) = match (checked, reason, &verdict) {
            (Checked::Overridden, Some(r), Some(v)) => {
                let check = if matches!(v, Verdict::Unreadable) {
                    "unreadable"
                } else {
                    "fail"
                };
                (
                    message_with_override(message, r, v),
                    Some((r.trim().to_owned(), check)),
                )
            }
            _ => (message.to_owned(), None),
        };
        let merge_sha = match forge.merge(token, locator, head, title, &sent) {
            Ok(a) => a.merge_sha,
            Err(MergeError::Unknown) => confirm(forge, token, locator, head)?,
            Err(e) => return Err(Failure::Merge(e)),
        };
        let fact = MergeFact {
            merge_sha,
            at: now(),
            override_detail,
        };
        let recorded = record_with_recovery(forge, token, &pr, &fact.merge_sha, async || {
            persist(&fact).await
        })
        .await;
        Ok(Merged {
            merge_sha: fact.merge_sha,
            head_ref: pr.head_ref,
            cross_repo: pr.cross_repo,
            checked,
            recorded,
        })
    }
}

/// The merge request may have reached GitHub: read again and decide (RG-ST53-3.5). Ours only
/// if it is merged, of the head the pilot saw, with a merge commit; else unconfirmed.
fn confirm(
    forge: &dyn PullForge,
    token: &Token,
    locator: &str,
    head: &str,
) -> Result<String, Failure> {
    match forge.get(token, locator) {
        Ok(pr) if pr.state == PrState::Merged && pr.head == head => {
            match pr.merge_sha.filter(|m| !m.is_empty()) {
                Some(sha) => Ok(sha),
                None => Err(Failure::Unconfirmed(
                    "merged, but GitHub gave no merge commit: refresh the list",
                )),
            }
        }
        Ok(pr) if pr.state == PrState::Merged => Err(Failure::Unconfirmed(
            "the pull request was merged at another commit than the one you saw",
        )),
        Ok(_) => Err(Failure::Unconfirmed("the merge did not happen; ask again")),
        Err(_) => Err(Failure::Unconfirmed(
            "GitHub did not answer: cannot tell whether it merged",
        )),
    }
}

/// Persist once, retrying the local fact only on fresh proof of the same merge.
pub async fn record_with_recovery(
    forge: &dyn PullForge,
    token: &Token,
    pr: &Pr,
    merge_sha: &str,
    mut persist: impl AsyncFnMut() -> bool,
) -> bool {
    if persist().await {
        return true;
    }
    let Ok(fresh) = forge.get(token, &pr.locator) else {
        return false;
    };
    !merge_sha.is_empty()
        && fresh.state == PrState::Merged
        && fresh.locator == pr.locator
        && fresh.base == pr.base
        && fresh.head == pr.head
        && fresh.merge_sha.as_deref() == Some(merge_sha)
        && persist().await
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
