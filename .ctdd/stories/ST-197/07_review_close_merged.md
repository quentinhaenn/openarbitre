# ST-197 RG-197-13: which work item a merge ends (2026-12-22)

Range: branch `fix/close-merged-identity`. Independent Opus review by reading (it ran no test), in two rounds after an earlier one on the first version; `ponytail:ponytail-review` on the source diff.

**Verdict: merge. Contract rows signed by the pilot on 2026-12-22 (`docs/contract/ST-197.md`).**

Found and fixed: a branch from a fork was accepted; a review stored as a URL never matched; a repository renamed since, and a released session, closed nothing without a word; the fork flag of `prs.merge` had no test that could fail.

Kept: a second clone whose `origin` does not read blocks the close, it may be the target; a session that repeats its review in another letter case is refused `review_set`.

Known gap: the merged commit is not compared with the submitted one (Q-1, revision); it comes with the lifecycle story. No automatic release relies on this close: `a_merge_that_closes_a_work_item_releases_none_of_its_resources`.

Ponytail: nothing to cut.
