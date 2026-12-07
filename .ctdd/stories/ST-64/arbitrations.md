# ST-64 arbitrations

## Q-1: how a PR finds its local clone. Accepted (Quentin, 2026-12-07), **reopened by Q-3**
The clone of a declared project (ST-49) whose `origin` is `github.com/<owner>/<repo>`; else `pr_not_local`.

## Q-2: fetching the PR head. Accepted (Quentin, 2026-12-07)
`git fetch origin refs/pull/<n>/head`, in the CLI wiring only. Now only in `summarize --pr` for a PR nobody summarized locally (A-1, Q-4); `diff.summary` never fetches.

## A-1: offline first. Decided (Quentin, 2026-12-07)
The summary is computed locally on the working copy against its merge base, before the push and again for each new head, and stored by head sha. The PR panel and the merge gate read the stored summary whose head matches the PR's head. The contract shape with epic 4 is unchanged.

**Trigger** (epic 3's choice, reversible). Options weighed:
- (a) The `arbitre diff summarize` command only, run by the agents' push step. Simplest, but it misses a human's push.
- (b) An opt-in `pre-push` hook only. Covers every push from a clone that installed it, but no agent clone has it unless the agent installs it.
- (c) A watcher on the branch head. A daemon and its failure modes, for no gain: a PR's head only moves through a push.
- **Chosen: (a) + (b)**. The command is the single primitive; the hook and the push step each call it. The hook never blocks a push. Head moves are covered because a PR head only changes through a push.

**Consequence**: the cycle moves from light to full. The summary becomes a write to the store and an installable hook.

---

Questions found in phases 2 to 5 (2026-12-07). Each is defaulted so the plan can proceed; none changes the contract with epic 4. State in `state.json`: "default (pending Quentin)".

## Q-3: Q-1 cannot be built as accepted. Default: a clone registry in the `diff` namespace
**Problem.** The declared projects (`arbitre/project/<name>`, foundation namespace) cannot be read from the `diff` module: `ModuleStore` is bound to the module's own namespace (frozen type, conformance check 4). `Context` gives no other read.
**Options.**
- (O) *Registry*: `diff/clone/<owner>/<repo>` = path of the main working tree, written by `diff summarize` and `diff hook install` run inside a clone, re-verified at use (path exists, origin matches). No foundation change. A PR of a repository where neither command ever ran gives `pr_not_local`.
- (P) *Foundation amendment*: a read of the declared projects' repos reachable from a module (a new `ModuleStore` method or a `Context` field). Matches Q-1 exactly (any declared project works), but changes a frozen type: Quentin's go, a PR on the foundation, conformance updates.
- (X) A second store handle opened from the wiring: a back door around the isolation. Rejected.
**Recommendation: (O) now, (P) as a follow-up (F-f) if the pilot finds `pr_not_local` too often.** The lookup is one function, so the swap is small. Built as (O).

**Answer (Quentin, 2026-12-07):** default kept.

## Q-4: `diff.summary` is a pure read; the base is not refreshed. Decided by the orchestrator, 2026-12-07
**Decision 1 (replaces the default).** `diff.summary` writes nothing: no store write, no `git fetch` (objects written into a clone are a write too). Reason: the frozen serve rule "no write by GET" (ST-35, INV-166), and the interface reads `diff.summary` through the GET route. Behaviour: stored summary for the head if any; else, if the head's objects are in the registered clone, computed offline **without storing**; else `head_unavailable`. The fetch moves to the mutating action: `diff.summarize --pr <owner/repo#n>` resolves the clone, fetches `refs/pull/<n>/head` if missing (60 s, CLI wiring only), computes and stores. Contract with epic 4 unchanged (same input, output, four error codes); `head_unavailable` now also means "not computed and not present locally". Cost: an unstored summary is recomputed on each call.
**Decision 2 (kept as documented).** Q-2 allows fetching `refs/pull/<n>/head` only, so the base is the clone's local `origin/main` (or `main`), possibly stale. A stale base can show a spurious `weakened` and extra `changed_files`, never a spurious `violated`. The answer carries `base`, so the panel can show it. Built so.

## Q-5: ST-53's gate must pass `head` to `diff.summary`. Needs a fix on ST-53's side
**Problem.** ST-53 `RG-ST53-3.8` (branch `st-53/server`) calls `diff.summary` with `{pr: <locator>}` only; the agreed contract is `{pr, head}`, both required. As built, the call fails the input schema, the gate reads `unreadable` and refuses every merge (fail closed) once `diff` is enabled.
**Options.** (a) ST-53's gate adds `head` (the PR row's head, which it already holds for the "head moved" check): one line in the gate and its spec. (b) Make `head` optional here and resolve it from the forge: needs the network and a forge read in epic 3, breaks "offline first".
**Recommendation: (a).** Until it lands, module `diff` stays off for the interface (the action is then absent: "not available yet", merge not gated). Tell the ST-53 owner; nothing to build here.

## Q-6: `--base` computes but does not store. Default: yes
**Problem.** The story sheet writes `arbitre diff summarize [--base <rev>]` storing under HEAD's sha. Anyone who can run the action (an agent through MCP) could store a summary computed against `--base HEAD` (no changed files, no weakening, `pass`) over a `fail`, which defeats ST-53's "the gate never takes the verdict from the client".
**Options.** (a) Store only when no `--base` was given (default base = `origin/main`, else `main`); `--base` is a what-if (printed, `written: false`). (b) Store always, as written. (c) Drop the flag.
**Recommendation: (a).** Residual: moving the local `main` before summarizing is not prevented; the CI judge and the pilot's merge are the defence (stated in the docs). A repository whose trunk is not `main` needs a configurable trunk (follow-up F-h).

**Answer (Quentin, 2026-12-07):** default kept.
