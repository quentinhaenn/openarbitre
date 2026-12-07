# UX: ST-27 (two actions, one reading on every surface; the interface control is Quentin's call)

Users: the **pilot** (sets and reads verdicts in the PR panel, frames 05a to 05c), a **session** (reads what was judged and why, from the terminal or MCP), **ST-28** (reads `stale`). The interface's button and frame are not designed here: options in `arbitrations.md` A-5.

## What a reader sees (text rendering; the interface gets the same fields)

```
$ arbitre diff verdict list --pr acme/bulq-app#215 --head 3f1c...e9a2
decisions (3), judged 2
  accepted   adds dependency "sha2" to crates/diff/Cargo.toml
  rejected   changes the public API of crates/core/src/lib.rs: adds 1, removes 1, changes 0   "breaks the frozen contract"
  to_review  creates module rust:arbitre_diff::verdict
stale (1)
  accepted   removes dependency "regex" from crates/diff/Cargo.toml   (was judged at 91b0...77c4)
```
Order of `decisions`: as the summary lists them (category, first file, id). Order of `stale`: by decision id. A reason is shown after the summary when there is one. No decisions: `decisions (0)`.

## What the pilot does (interface route only)
`POST /api/pilot/diff.verdict.set`, body `{"input": {"pr": "acme/bulq-app#215", "head": "<40 hex>", "decision": "<id>", "state": "accepted", "reason": "..."}}` with the presence window open (Touch ID once, then the window stays open, ST-36). Result `{pr, decision, state, reason?, head, written}`; `written: false` when nothing changed. From a terminal or MCP the call is refused: `pilot_only: diff.verdict.set is offered by the interface only`.

## Errors the pilot can meet (refusals, nothing written)
| id | When | Message shape |
|---|---|---|
| `presence_required` | window closed | open the presence window first (Touch ID) |
| `pr_input_invalid` | locator or head outside the grammar | as `diff.summary` |
| `head_unavailable`, `pr_not_local` | the head's summary cannot be read | as `diff.summary` |
| `decisions_unavailable` | the summary has no `decisions` (`change_too_large`, or an older summary) | `no decisions for this head: <reason>` |
| `decision_unknown` | `decision` is not an id of that head | `no decision <id> in this head` |
| `input_invalid` (usage) | `state` outside the three, an undeclared key | the schema's message |
| `verdict_invalid` | the reason breaks A-6, or the decision is empty | `the reason is at most 200 characters, no control characters` |

## Edge cases
A decision judged, then the agent force-pushes a head with the same decision unchanged: it reads as judged (no action). A decision judged, then its summary changes (one more public item): `to_review`, the old verdict listed under `stale`. A decision removed and later back, unchanged: judged again. `to_review` set on a decision clears its reason.
