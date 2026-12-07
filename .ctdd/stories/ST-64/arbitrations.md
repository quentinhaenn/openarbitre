# ST-64 arbitrations

## Q-1: how a PR finds its local clone. Accepted (Quentin, 2026-12-07)
The clone of a declared project (ST-49) whose `origin` is `github.com/<owner>/<repo>`; else `pr_not_local`.

## Q-2: fetching the PR head. Accepted (Quentin, 2026-12-07)
`git fetch origin refs/pull/<n>/head`, in the CLI wiring only. Now only the fallback for a PR nobody summarized locally (A-1).

## A-1: offline first. Decided (Quentin, 2026-12-07)
The summary is computed locally on the working copy against its merge base, before the push and again for each new head, and stored by head sha. The PR panel and the merge gate read the stored summary whose head matches the PR's head. The contract shape with epic 4 is unchanged.

**Trigger** (epic 3's choice, reversible). Options weighed:
- (a) The `arbitre diff summarize` command only, run by the agents' push step. Simplest, but it misses a human's push.
- (b) An opt-in `pre-push` hook only. Covers every push from a clone that installed it, but no agent clone has it unless the agent installs it.
- (c) A watcher on the branch head. A daemon and its failure modes, for no gain: a PR's head only moves through a push.
- **Chosen: (a) + (b)**. The command is the single primitive; the hook and the push step each call it. The hook never blocks a push. Head moves are covered because a PR head only changes through a push.

**Consequence**: the cycle moves from light to full. The summary becomes a write to the store and an installable hook.
