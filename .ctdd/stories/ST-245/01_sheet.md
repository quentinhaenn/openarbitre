# ST-245 sheet: a work item finds its own pull request

Need and rules: `00_brief.md`. Words used below: **candidate** = a listed pull request that satisfies rule 1 for one work item.

## Where the list comes from (rule 1)

The stored `prs.refresh` snapshot of the environment of the work item's repository, then one forge read of the single candidate.

- The row carries `locator`, `head_ref`, `cross_repo`, `state` (`wiring/prs.rs` `pr_value`), enough for rule 1.
- Limits: the list holds only the open pull requests the account authored, is assigned to or is asked to review, 50 per search, and only as old as the last `prs.refresh` (the round does not fetch it). A pull request outside it is not found by the round; rule 5 still covers its merge.
- Staleness: before writing, `self.forge.read(repo, Review, locator)` must answer `Open`; `Merged`, `Closed` or unreadable writes nothing. The read happens only for a candidate, and no longer once the review is set.
- The list is unreadable, so nothing is written, when: no account is bound to the environment, no snapshot of that login, `status` is not `ok`, or `truncated` is true (a second candidate could be missing).

## Acceptance criteria

| AC | Rule | Criterion | Tests (`agents_delivery_tests.rs` unless said) |
|---|---|---|---|
| 1 | 1 | The round writes `review = owner/repo#n` from the branch of a current-attempt session (stopped included) or of the last submitter | `the_round_names_...`, `a_stopped_session_...`, `the_last_submitter_counts_...` |
| 2 | 1 | Not taken: fork, closed, merged (row or forge), other repository with the same branch, released or lost session, old attempt that is not the last submitter | guards: `a_fork_a_closed_...`, `the_same_branch_of_another_repository_...`, `a_released_or_lost_...`, `an_old_attempt_...` |
| 3 | 2 | Nothing written: two candidates (one branch or two sessions), a branch of two work items, held by a live item, origin unreadable, list unreadable (four ways), candidate unreadable on the forge. An ended holder does not hold | `two_open_...`, `two_sessions_...`, `a_branch_of_two_...`, `a_pull_request_a_live_...`, `an_ended_work_item_...`, `an_origin_...`, `a_list_...`, `a_candidate_...` |
| 4 | 3 | A review already set stays | `a_review_already_set_stays` |
| 5 | 4 | Only `review` changes: `rev` and history unchanged; no action, card or input added | inside `found`/`not_found` and the first test |
| 6 | 1 | The search runs before the routing: one round finds and pushes the question | `a_question_reaches_the_session_...` |
| 7 | 5 | `diff.gate`, `diff.override`, `prs.merge` find the work item by review, else by rule 1 on the judged pull request; phases open refuse before any round; two possible owners or an unreadable origin refuse `cycle_refused`; other branch or fork stays `no_work_item` | `diff_merge_tests.rs`, section ST-245 |
| 8 | chain | The item found by the round closes at the merge | `the_work_item_found_...` (close itself already works, see Facts) |
| 9 | 6 | Needs you lists each `unrouted` entry with its sentence and a link to the pull request in Review; an absent `unrouted` is "not read", never empty | `cockpit.test.ts` |

## Tasks

**T-1 Matching (rules 1, 2).** One pure function, used by the round and the merge: work items, sessions, candidate pull requests in; the one owner, "ambiguous", or "nobody" out. Home: `crates/agents/src/delivery.rs` next to `route`. Reuse: `holder` (`wiring/agents_delivery.rs`) for "current attempt", `Chantier::last_submitter`, `Rec::lifecycle` (`Released`, `Lost`), `scope::session_item`, `scope::works_for`, `as_locator`, `checkout::origin_repo` compared ignoring case as `merged_items` does (`agents_end.rs`). The origin of the work item's `repo` must be the pull request's repository.

**T-2 The round (rules 1 to 4).** New step in `push_round` (`agents_wake.rs`) before `deliver_questions`, under the launch lock (`session::lock`), writing as the session path of `review` does (`agents_chantier.rs`): `record(CAT, key, [("review", locator)])`, no history entry. Port to add: a reader of module `prs` for agents, modelled on `StoreReviews` in `wiring/review_port.rs` (open the store by path, `ModuleStore` of `prs`), e.g. `wiring/pulls_port.rs`: rows of one environment or why they cannot be read. Reuse `prs::login_of`, `snapshot::read` (it already filters on the account), `diff_current::list_of`, `envforge::environment_of` with `anvil_memory::ops::projects` (as `merge_verdict::gesture`). No trait: the tests write real records, there is one implementation.

**T-3 The merge (rule 5).** `cycle_of` (`agents_chantier.rs`) takes the judged pull request's `head_ref` and `cross_repo` and falls back to T-1 when no review names the locator. They must reach it from both reads: `Live` in `merge_verdict.rs` (`live`: `pr.head_ref`, `pr.cross_repo`) and the `forge` input of `diff.gate`/`diff.override` (`row` in `diff_current.rs`, `snapshot` in `merge_verdict.rs`). A found item is judged as one named by its review; ambiguity is `Some(vec![reason])`.

**T-4 Needs you (rule 6).** Replace the stub `unroutedEntries` (`cockpit.ts`). In `screens/Cockpit.tsx`: render each with `NeedEntry`, count them in the total, keep them under every scope (they have no project; nothing leaves the page without a filter that says so), and add "the pilot's questions" to `sources` as failed when the list was read and `unroutedEntries` is `null`. The list data is the `agents.chantier.list` read in `workSource.tsx` (unscoped: pilot only). Link: `href({ page: 'review', sel: selOf(pr) })`. The render is not covered by `node --test`: the reviewer reads it.

## Contract rows, signed by the pilot on 2026-12-23

| Row | Change |
|---|---|
| `agents.session.refresh` | May write `review` on a live work item without one (system write, `rev` unchanged) |
| `prs.merge`, `diff.gate`, `diff.override` (merge gate, also reached by `agents.gesture.grant`) | A pull request no review names is matched by branch: `cycle_refused` where it was the warning `no_work_item` |

## Facts that bear on the rules

1. The brief's "the work item does not close at the merge" is not true through `prs.merge`: `close_merged` already matches the last submitter's branch when the review is empty (`merged_items`, `own`). It holds for a merge outside Anvil.
2. Once the review is named, another pull request merged from the same branch now gives `close_not_ready` (it gave `Ended`). Consistent with rule 3.
3. Rule 1 excludes released sessions, so rule 5 does too: a work item whose only sessions on that branch are released merges with the warning `no_work_item`, phases open or not. `close_merged` still sees it (`NotReady`). **Decided by the pilot on 2026-12-23**: it stays a warning. They keep the right to merge what they read themselves.
4. Rule 6 "a link to the question in Review": Review has no route to a question (`g` names a decision), so the link opens the pull request.
5. A reviewer session that later gives another pull request is refused `review_set`: the found one stays.

## Choices where the brief is silent

Stricter each time: truncated or non-`ok` list writes nothing; the forge confirms `Open`; only the list of the repository's environment counts; the origin of an ended holder is irrelevant (it holds nothing); a `not_found` session is not excluded (rule 1 names only released and lost).

## Amendment after the independent review of a41123ce

These rows supersede the text above where they differ.

| # | Criterion | Tests |
|---|---|---|
| R1 | Rule 5, added: when the judged head branch (not a fork) belongs to a live work item (sessions of rule 1) that names **another** pull request, `prs.merge`, `diff.gate`, `diff.override` refuse `cycle_refused`; the reason names the item, the review it names and `agents.chantier.review` (by the pilot). Whoever set that review: the round, a session, the pilot | `another_pull_request_of_the_branch_...` (two), `a_merge_is_refused_when_the_work_item_of_the_branch_names_another_pull_request`; guard `a_work_item_that_names_another_pull_request_holds_only_its_own_live_branch` |
| R5 | A branch of several live items stays refused until **each** names the judged pull request or is ended, even when one naming it is clean. The reason names the items still to name and the way out | `a_shared_branch_stays_refused_...`, `a_merge_that_two_work_items_could_own_is_refused` |
| R3 | A search that fails does not stop question delivery, pushes or the limit scan; the next round retries | `a_search_that_fails_stops_nothing_and_the_next_round_retries` |
| R4 | Rule 6 sentence, also true with two holders: "No single work item holds X: no agent will answer." | `cockpit.test.ts` |
| R2 | The link opens the listed pull request whatever its capitals (Review's store lowercases the key) | `live.test.ts` |
| R6 | A fork still merges through `prs.merge` when a work item's session has a branch of the same name | guard `a_fork_merges_past_...` |

Briefs for the coder:

- R1, R5: the review lookup and the branch lookup are no longer alternatives (`cycle_fact` in `merge_verdict.rs` stops at the first): after the items found by review, every other live item of the judged branch is checked. `cycle_by_branch` (`agents_chantier.rs`) and `owner` (`crates/agents/src/delivery.rs`).
- R3: `push_round` (`agents_wake.rs`). Say the failure somewhere the pilot or a log can see it if a channel already exists; do not add one.
- R2: `locatorIn` (`live.ts`, a stub today, already used by `ReviewG3.tsx`) returns the row's spelling, matched ignoring case. The `ComputeSummary` callback in `ReviewG3.tsx` compares `locatorOfSel(...) === loc`: it must use the same spelling.

Limits left, for the pilot:

- The way out of R5 (name the pull request on each item) gives it two holders, so the pilot's questions on it reach nobody (they are listed in Needs you).
- R2 covers capitals only: a pull request outside the global scope or outside the account's list still shows as not listed in Review.
