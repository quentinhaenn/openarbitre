# Decision ST-27: a verdict is a record of the pilot's store, written by the interface only

- Date: 2026-12-07 · Story: ST-27 · Sources: `.ctdd/stories/ST-27/` (specs, archi, plan, devil's advocate, arbitrations A-1 to A-6).
- Status: adopted as the defaults of `arbitrations.md`, pending Quentin on A-1 and A-2 (both depart from the cadre). Contract amendment by addition: error ids `decision_unknown`, `decisions_unavailable`, `verdict_invalid`, problem `verdict_unreadable`; actions `diff.verdict.set` (`pilot_only`) and `diff.verdict.list`; record `diff/verdict/<pr key>/<decision id>`.

## Decision

The pilot's judgement of one decision of one PR is the record `diff/verdict/<owner>/<repo>#<n>/<decision id>` (owner and repo lower-cased, the decision id verbatim), one field `body` holding `{state, head, digest, summary, at, reason?}`. `diff.verdict.set` writes it, `pilot_only`, from `POST /api/pilot/diff.verdict.set` with the presence window open. `diff.verdict.list` reads it on every surface and says which verdicts no longer apply (`stale`). Rule and codec: `crates/diff/src/verdict.rs`; store and actions: `crates/cli/src/wiring/diff_verdict.rs`.

## Why a store and not a file of the branch (A-2)

A file in the branch (`.arbitre/decisions/<branch>.toml`, the cadre's D-5) is written by whoever commits to the branch: the agent that authored the PR could write its own acceptance, and a forced push erases it (CONFLIT-13 needed a "N acceptances lost" signal only because of that). A record in the pilot's store has neither problem; nothing a push does touches it, so what remains is a verdict that no longer applies (`stale`), computed at read from two stored things and never stored itself.

Cost, named: a CI Action has no store, so a PR page shows decisions without judgement unless ST-29 adds an export (a file derived from the store, never read back); a second reviewer does not see your verdicts (one pilot). If sharing matters more than the forgery risk, the answer is a file reader with a trust rule: another story.

## Why pilot-only (A-1)

Accepting means a human judged. A session runs the CLI and MCP too, and an unproven call is indistinguishable from the pilot's: an open action would let an agent accept its own decisions. `pilot_only` is one flag: `check_pilot` refuses `CliUser` and `Assistant`, MCP does not list it, the CLI does not offer it, conformance check 7 already covers it. Reading stays identical on CLI, MCP and `GET /api/diff.verdict.list`; writing is refused identically on CLI and MCP. This replaces the sheet's "acceptance identical by CLI and MCP". Reversible towards an open action by one flag; the other way, after agents wrote verdicts, is not.

## The key and what a verdict is bound to (A-4)

Keyed by PR, not by head: a push must not erase a judgement on a decision that did not change. A verdict applies to the decision of the same `id` and the same `digest` (ST-28), not the summary text: a dependency bump leaves the text as is. The stored `head` lets ST-28 tell a forced push from a normal one. The digest and the text come from the head's summary, never from the caller: the input has neither.

## Small choices

- The input field is `decision`, never `id`: the pilot route's gate reads an `id` input as a gesture id.
- `state` is a string checked in code (`verdict_invalid`), not a schema enum: the catalogue refuses `_` in enum values and `to_review` is the name ST-28 uses.
- One `body` field: atomic across devices (as ST-64's summary). Presence yes, per-action proof no: a verdict is reversible, local, a signal.
- Nothing is deleted: a reset writes `to_review`; a decision that comes back unchanged is judged again.
- A rejection is a signal, not a gate (A-3, AMB-19): it blocks no merge by itself; ST-53 may read `state` through `diff.verdict.list`.

## What ST-29 must decide

What a pull request page shows of verdicts: nothing, or an export pushed by the pilot (a derived file, never an input). With A-2 in front of it.

## Open until ST-26 PR 4

The stored summary has no `decisions` yet, so `set` and `list` refuse `decisions_unavailable` end to end. The tests run on a fixture summary at module level; one end-to-end test with a real `diff.summarize` replaces it before the PR is ready.
