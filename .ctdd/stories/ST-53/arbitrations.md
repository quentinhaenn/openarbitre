# Arbitrations for Quentin: ST-53 (A-1 to A-6 and A-8 decided by Quentin, 2026-12-07; A-7 open)

The specs and plan hold the decided answer or the default of each entry. A-2 and A-5 were changed by Quentin (below). A-7 may amend the frozen contract.

## A-1 : Which pull requests are "for me"?
- **Question**: plan v4.3 says "PRs assigned to Quentin"; frame 05a says "where you are reviewer or assignee".
- **Options**: (a) assigned only; (b) assigned or review requested, one row with both roles; (c) also authored by me.
- **Decided by Quentin, 2026-12-07**: (b), accepted.
- **Recommendation / default**: (b). It is what the frame shows, costs one more search alias in the same single call, and each row says why it is for me. (c) mostly lists agent PRs already visible in Sessions, and adds noise.

## A-2 : Merge method
- **Decided by Quentin, 2026-12-07: merge commit only, never squash.** His words: a squash commit is a git heresy, the merge commit is the only thing that matters to him. The adapter sends `merge_method=merge`; there is no other method and no setting. `commit_title` and `commit_message` are still always sent explicitly, so the PR body never lands in the commit. The squash spike (R-3) is dropped.
- Superseded recommendation was squash only.

## A-3 : Merge with checks running or with no checks at all
- **Decided by Quentin, 2026-12-07**: the recommended default holds.
- **Question**: refuse, or allow?
- **Options**: (a) refuse both (only `success` merges); (b) refuse running, allow none; (c) allow both when GitHub says the PR is mergeable.
- **Recommendation / default**: (a). A PR whose checks have not registered yet looks like "none" for a few seconds after a push: allowing it merges before CI starts. A repository without CI can be merged on GitHub; if you need it here, (b) is one line.

## A-4 : Does your own merge respect a work item's unvalidated phases?
- **Decided by Quentin, 2026-12-07**: the recommended default holds (warn, allow).
- **Question**: ST-39 refuses an agent's merge go while a phase is unvalidated; the pilot route merges without looking. The server cannot read the work item without touching `crates/agents/`.
- **Options**: (a) warn in the interface naming the first unvalidated phase, allow (ST-39 then raises "cycle bypassed" afterwards); (b) refuse in the interface (a rule in the page, trivial to bypass, so only a guard rail); (c) enforce on the server, which needs a read of `agents/chantier` from a new module: not possible without a core or agents change.
- **Recommendation / default**: (a). You are the authority of the cycle; the alert keeps the trace. (c) would be the real fix and is a separate story if you want it.

## A-5 : Which GitHub account lists and merges
- **Decided by Quentin, 2026-12-07: one GitHub account per environment (`employer` / `personal`), never per project, never the ambient `gh` account, so the two never mix.** Always shown as "Reading as ...".
- **How environments are modelled today**: the closed set `employer` / `personal` (`crates/memory/src/ops.rs` `ENVIRONMENTS`) is a field of the project record `arbitre/project/<name>` (ST-41, `arbitre.memory.project.set`); global memory (ST-55) will scope by it. A project's repositories are **local paths**, with no GitHub `owner/repo`, so a PR cannot be mapped to a project's environment; the environment is therefore chosen at the screen: one list per environment, each read with exactly one account.
- **Smallest binding (reversible default, no frozen change)**: the module's own record `prs/account/<environment>` with field `login`, written by the new pilot-only action `prs.account.set {environment, login}` (set from the interface, behind presence). For each call the adapter runs `gh auth token --user <login>` (with `GH_TOKEN` and `GITHUB_TOKEN` removed from that child) and passes the token to the `gh api` child as `GH_TOKEN`, never in an argument, never stored or logged. No account set for an environment: refusal `pr_account_unset`, **no fallback to the ambient account**. A login not signed in on the machine: refusal `pr_account_unavailable`. Merge input carries `environment`; it uses the same account, so a PR the account cannot see answers `pr_not_found` or `pr_forbidden`. No frozen type, no settings-schema change: additive action, record category and error ids only. Rejected: a key of `arbitre/settings/pilot` (the generic `settings.set` cannot validate a login; the module cannot read a foundation record) and an environment variable (invisible, mixes silently).
- Single flight of `prs.list` is per environment (a shared flight would hand one account's list to the other).

## A-6 : A fresh Touch ID per merge?
- **Decided by Quentin, 2026-12-07**: the presence window is enough; the residual of about 16 s after a lock is accepted (DA F-1, F-16).

## A-7 : Foundation amendment `Network::Forge`, only if needed
- **Status**: default kept (decide after the conformance run); being explained to Quentin.
- **Question**: conformance check 6 may see `gh` on the network during the minimal-input call of `prs.list`; `Network` has `Calendar`, `Relay`, `Ai` only.
- **Options**: (a) decide after the local conformance run of T-3: no change if it passes; (b) add the additive variant `Network::Forge` (a frozen enum, an amendment) and declare it on `prs.list` and `prs.merge`; (c) edit the test (refused: it would hide the very property the check is for).
- **Recommendation / default**: (a), then (b) only if the run is red. Your go is needed for (b).

## A-8 : Is a change in `crates/agents/` needed? (orchestrator constraint)
- **Status**: not needed; no change.
- **Answer in the plan**: no. The screen reads `agents.session.list` (it already returns `branch`, `chantier`, `state`) and `agents.chantier.show`; both are open reads. A server-side join, or a PR number on the session record, would need `crates/agents/`; it is not built.
- **Question only if you want it later**: a `pr` field on the session record would remove the branch-name join; leave to a story after the other writer on `crates/agents/` is done.

## Out of the questions
- Decision summary (second slice) and "Hand to an agent" (ST-57): not built, seams kept.
- Making module `prs` on by default: a one-line foundation change (`DEFAULT_ON`), not part of this story; until then `arbitre module enable prs`.
