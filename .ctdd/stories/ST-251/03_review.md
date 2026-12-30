# ST-251 · Review

Two independent read-only Mistral Flash sessions (effort high), neither of which wrote tests or code: `5ce10959` on the
launcher (accept with changes), `7b088338` on the wiring (accept with changes). Arbitrated by the delegated orchestrator,
who read every diff and compared the seals after each implementation session. No human validation is claimed here.

## Findings

| # | Finding | Decision |
|---|---|---|
| L1 | A launch refused before the start blocks its id for ever | Not taken: a refused launch deletes the session's directory and record (`undo`), and every launch has a new id |
| L2 | Consumption lost when the end word is unknown | Fixed, test added (RG-8) |
| L3 | Stop and resume read the state before the lease | Fixed: the lease is looked at first in both |
| L4 | `limit_event` said "no limit" | Fixed: `Unread`, test added |
| L5 | An unreadable state is listed under `an-<id>` | Kept: every Anvil session has that name |
| L6 | The write after the start cannot be made to fail with a live process | Accepted ceiling: `confirmed` is unit-tested, its call is read |
| L7 | `tail` and the file time duplicated | Fixed: shared with the Claude Code adapter |
| W1 | An agent could name a costly Claude model at launch | Fixed: `model_reserved`, test added (RG-2) |
| W2 | False model gap when Vibe answers a longer model name | Not seen in 17 real exports: the name asked for comes back unchanged |
| W3 | `undetermined` also raises the unknown-vocabulary mark | Kept: an undetermined run must be visible |
| W4 | Quota gate not tested for a declared Mistral model | Test added |

Found by the orchestrator: a resume that wrote its state after the start could read as the previous run's `finished`
(rule and test corrected before any implementation); two git commands in one shell call are denied by Vibe, so the
mandate says it; a resume keeping the previous group id passed the tests (test and `next_run` added).

Contested by the coder and granted: a release test that looked at the wrong result layer.

## Wrong cases tried

| Wrong version | Caught by |
|---|---|
| an undetermined run reads `idle` | 4 tests of `adapter_vibe` |
| a caller's token kept in the run's environment | `ambient_tokens_never_reach_the_run` |
| the model rule inverted between agent and pilot | 2 tests of `run::tests` |
| the previous group kept at a resume | nothing at first; then `the_next_run_has_its_number_no_group_and_is_not_stopped` |

## Live run

`cargo test -p anvil --all-features --test agents_vibe_live -- --ignored --nocapture`, throwaway store and repository,
Mistral Nano, $0: launch, file committed, result read, resume with the same conversation, report through Anvil's own
tools (`handed_over` true), stop during a long command with no child left. 41 s.

## Limits

- Quota exhaustion was read from Vibe's source and tested with a crafted export, never provoked.
- The rights bound tools and shell commands, not what `make` or `cargo` run: `read_only` is not a sandbox. The git diff
  stays the proof of what a session did.
- A finished session is stopped before it is resumed, the existing rule for every session.
- Mistral Flash accepts the efforts `low`, `high` and `max` only; another one ends `failed` with the reason.
