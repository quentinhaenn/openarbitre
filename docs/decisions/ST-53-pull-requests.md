# Decision ST-53: pull requests for me, the server part

- Date: 2026-12-07 · Story: ST-53 · Sources: `.ctdd/stories/ST-53/` (specs v3+, archi, plan, `arbitrations.md` A-1 to A-10).
- Status: adopted. Code comments point here; this file holds the *why*.

## Shape

Pure rules and the port: crate `arbitre-prs` (no dependency): `decide`, `blocker`, the input grammars, `PullForge`, the simulator `SimPullForge`. Adapter: `arbitre_sources::pulls::GhPulls` (`gh api`). Wiring: `crates/cli/src/wiring/prs.rs` (module `prs`), one gate step in `serve/gate.rs`, one single flight in `serve/routes.rs`.

## Why it is built this way

- **A new port, `PullForge`, next to the frozen `Forge`** (A-8): `Forge` is read-only and frozen; merge and per-account tokens do not fit it, and changing it would break ST-34 and ST-36. The new port is sync like `Forge`'s adapter, and every call carries one account's `Token`.
- **No dependency in `arbitre-prs`**: the rules need no JSON and no core type; the adapter owns `serde_json`. Fewer edges to the foundation.
- **One GitHub account per environment, never the ambient one** (A-5): bound by the record `prs/account/<environment>`, written by a pilot-only action. The token comes from `gh auth token --user <login>` and goes only into the child's `GH_TOKEN`; `GITHUB_TOKEN` and `GH_ENTERPRISE_TOKEN` are removed from it. `Token` has no `Debug` or `Display`, so it cannot reach a log or an error text.
- **Merge commit only** (A-2): `merge_method=merge`, title and message always sent, so GitHub never composes its own.
- **`sha` on the merge call closes the race** between the read and the merge: GitHub answers 409 if the head moved (`pr_head_moved`). The remaining ceiling is the presence lock flipping during the call (about 16 s, accepted by Quentin, A-6).
- **A lost answer is read again, not guessed**: a timeout maps to `MergeError::Unknown`; the module reads the pull request once more: merged is a success, anything else is `pr_merge_unconfirmed`.
- **Free text goes after `-f`, never `-F`**: `-F` reads `@file`. A locator is checked against its grammar before it is placed in a GraphQL query or a path.
- **The decision summary gates the merge, and the pilot may derogate** (A-10): the gate (not the module, which cannot call another module) reads `diff.summary` through the catalogue, drops any `decision_*` the caller sent, and injects the verdict. A fail or an unreadable summary refuses; `override_reason` (one line, at most 500 characters) allows it and nothing else. The trace is two trailer lines of the merge commit message (`Decision-Override`, `Decision-Check`) and the fields `override_reason`, `override_check` of the merge record: no extra API call. No `diff.summary` in the catalogue: allowed, reported `not_available`. The contract read from it is epic 3's final one (ST-64): input `{pr, head}`, output checked for the same head; another head or an unknown state is unreadable.
- **The input has no nested object and no optional list** (catalogue rule), so the verdict travels as `decision_state` and `decision_rules` (one rule per line).
- **A list is one GraphQL call** with two searches (assigned, review requested), 50 pull requests, 50 checks each, `truncated` when more exist. One flight per environment in `serve` so three tabs make one call.
- **Fork pull requests are never held by a session** (`cross_repo`): a branch name on a fork proves nothing.
- **Record write failure after a merge is a success** with `recorded = false`: the merge happened, the answer must say so.
- **Error ids**: refusals except `forge_unreachable`, `forge_failed` (tool errors: the forge or the network, not a rule).

## Left for the interface (PR 2) and later

Frames 05a to 05c are served by the data above; "Hand to an agent" and server-side exclusion go to ST-57 (A-9).
