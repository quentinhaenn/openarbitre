# Arbitrations for Quentin: ST-53 (open)

The specs and plan hold the default of each entry (marked "default" below). A different answer is cheap to apply before phase 6. A-1, A-3 and A-4 change a constant or a rule; A-7 may amend the frozen contract.

## A-1 : Which pull requests are "for me"?
- **Question**: plan v4.3 says "PRs assigned to Quentin"; frame 05a says "where you are reviewer or assignee".
- **Options**: (a) assigned only; (b) assigned or review requested, one row with both roles; (c) also authored by me.
- **Recommendation / default**: (b). It is what the frame shows, costs one more search alias in the same single call, and each row says why it is for me. (c) mostly lists agent PRs already visible in Sessions, and adds noise.

## A-2 : Merge method
- **Question**: GitHub offers merge, squash and rebase; repositories allow different sets.
- **Options**: (a) squash only; (b) a choice in the panel, limited to what the repository allows; (c) the repository's default.
- **Recommendation / default**: (a). Your repositories squash and the squash message is written by hand (memory rule). (b) costs a repository read and a UI control for a choice you do not make today. Note: GitHub may fall back to the PR body when `commit_message` is empty (risk R-3, spike in T-2); if so, the title goes alone with a one-line body, to be agreed then.

## A-3 : Merge with checks running or with no checks at all
- **Question**: refuse, or allow?
- **Options**: (a) refuse both (only `success` merges); (b) refuse running, allow none; (c) allow both when GitHub says the PR is mergeable.
- **Recommendation / default**: (a). A PR whose checks have not registered yet looks like "none" for a few seconds after a push: allowing it merges before CI starts. A repository without CI can be merged on GitHub; if you need it here, (b) is one line.

## A-4 : Does your own merge respect a work item's unvalidated phases?
- **Question**: ST-39 refuses an agent's merge go while a phase is unvalidated; the pilot route merges without looking. The server cannot read the work item without touching `crates/agents/`.
- **Options**: (a) warn in the interface naming the first unvalidated phase, allow (ST-39 then raises "cycle bypassed" afterwards); (b) refuse in the interface (a rule in the page, trivial to bypass, so only a guard rail); (c) enforce on the server, which needs a read of `agents/chantier` from a new module: not possible without a core or agents change.
- **Recommendation / default**: (a). You are the authority of the cycle; the alert keeps the trace. (c) would be the real fix and is a separate story if you want it.

## A-5 : Which GitHub account lists and merges?
- **Question**: the list and the merge run as the account the `gh` of the `serve` process is signed in as (an agent account is possible on this machine).
- **Options**: (a) the ambient `gh` account, always shown on the screen ("Reading as ..."); (b) a setting for a login and a token; (c) refuse to merge unless the account equals a configured login.
- **Recommendation / default**: (a). No token handling in OpenArbitre; you see whose account acts. (b)/(c) become worth it if you run `serve` under an agent account.

## A-6 : A fresh Touch ID per merge?
- **Question**: ST-36 asks a fresh proof for a critical target. Frame 05b says "No Touch ID needed (window open)" for a merge.
- **Options**: (a) the window is enough; (b) a fresh proof per merge for every merge; (c) a fresh proof for merges into protected branches only.
- **Recommendation / default**: (a), as the frame. The merge is tied to the head you saw and to the checks; (b) needs a gate branch by action name (an anti-pattern flagged in `03_archi.md`). Residual: a merge can complete up to about 16 s after a lock (DA F-1/F-16); confirm it is acceptable.

## A-7 : Foundation amendment `Network::Forge`, only if needed
- **Question**: conformance check 6 may see `gh` on the network during the minimal-input call of `prs.list`; `Network` has `Calendar`, `Relay`, `Ai` only.
- **Options**: (a) decide after the local conformance run of T-3: no change if it passes; (b) add the additive variant `Network::Forge` (a frozen enum, an amendment) and declare it on `prs.list` and `prs.merge`; (c) edit the test (refused: it would hide the very property the check is for).
- **Recommendation / default**: (a), then (b) only if the run is red. Your go is needed for (b).

## A-8 : Is a change in `crates/agents/` needed? (orchestrator constraint)
- **Answer in the plan**: no. The screen reads `agents.session.list` (it already returns `branch`, `chantier`, `state`) and `agents.chantier.show`; both are open reads. A server-side join, or a PR number on the session record, would need `crates/agents/`; it is not built.
- **Question only if you want it later**: a `pr` field on the session record would remove the branch-name join; leave to a story after the other writer on `crates/agents/` is done.

## Out of the questions
- Decision summary (second slice) and "Hand to an agent" (ST-57): not built, seams kept.
- Making module `prs` on by default: a one-line foundation change (`DEFAULT_ON`), not part of this story; until then `arbitre module enable prs`.
