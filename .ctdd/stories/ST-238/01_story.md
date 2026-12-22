# ST-238 · Only the pilot ends a work item, and nothing is freed on an old merge

Full cycle (authorization), sheet in one document. Signed in principle by the pilot on 2026-12-22; the exact contract rows are quoted to the pilot before the merge.

## Need

`agents.chantier.end` returns what a work item holds: containers, session files, copies. Two limits written in `docs/contract/ST-197.md`:

1. It is `mutating`, not `pilot_only`. Its description says "The pilot only", but only a caller with a session is refused: a terminal without one, or a session that drops its identity, may call it.
2. On a work item already ended, it frees the containers and the ended sessions without reading the merge. Since ST-197 a merge ends the work item by itself (`close_merged`), and that close does not compare the merged commit with the submitted one. The pilot accepted that on condition that nothing is freed on the strength of the close alone.

## Rules

- **RG-238-1** `agents.chantier.end` is `pilot_only`. Any principal but the authenticated pilot is refused `pilot_only` at dispatch, nothing read or written. It leaves the CLI and MCP surfaces, as `abandon` and `settle` did.
- **RG-238-2** `end` on a work item already `ended` or `outside_cycle` reads the review again before its cleanup pass. Merged: the pass runs as before.
- **RG-238-3** Otherwise that pass frees no container and no session, and keeps each with a reason:
  - the review does not read: `unreadable`, which the pilot's `release` does not cover (a later `end` tries again);
  - the review reads and is not merged, or the work item names no review: `not_proven`, which `release` covers.
  A session still live keeps its reason `session_live`. What is kept opens the end question, as today.
- **RG-238-4** Copies do not change: each already reads the merge and its head at every pass.
- **RG-238-5** Unchanged, and why:
  - the first `end` reads the merge to decide the end;
  - `abandon`, and `end` on an `abandoned` work item: the pilot said there is no merge to wait for;
  - `settle` with `release`: the pilot's answer to a question that lists what is kept.

No new name, id, field or stored record.

## Acceptance

| Case | Given | When | Then |
|---|---|---|---|
| AC-1 | any work item | `end` by a terminal without a session, an agent without or with a session, an untrusted client | refused `pilot_only`; the pilot passes |
| AC-2 | ended, review merged, one ended session, one container | `end` again | both freed |
| AC-3 | the same, the forge does not answer | `end` again | nothing freed; both kept `unreadable`; one question |
| AC-4 | the same, the review reads open, then the pilot answers `release` | `end`, then `settle` | first kept `not_proven`; then freed |
| AC-5 | ended with no review named | `end` again | both kept `not_proven` |
| AC-6 | `abandoned`, a session that ended since | `end` | freed, no forge read needed |
| AC-7 | ended by the close at merge, never by `end`, the forge down | first `end` | nothing freed |
| AC-8 | the same with a live session | `end` | `session_live`, not `not_proven` |

## Design

- `wiring/agents_end.rs`: `END` goes through `pilot(...)`. `Env` gets `unproven: Option<Reason>`, set by `end_run` only on the already-ended path of `end`; the kinds `Compose` and `Sessions` answer it as their verdict. One new helper reads the review (`merge_read`).
- The handler's refusal `not_pilot_action` stays as a second line; dispatch answers first.
- The interface already sends `end` through the pilot route, like `abandon`: no change.
- `crates/cli/tests/pilot_only/ST-238.txt` lists the name.

## Tests that lose their surface

Four tests of `crates/cli/tests/agents_chantier.rs` call `end` through the binary. What each protects is kept elsewhere: the account used for the forge read, and no read without an account, through `agents.chantier.resources` (it reads the same review); the launch lock through `agents.chantier.review`; two ends at once in process, on two connections to one store.

## Tasks

- T-1 red tests (AC-1 to AC-8) and the four moved tests. Files: `agents_end_tests.rs`, `agents_end_real_tests.rs`, `agents_bound_tests.rs`, `tests/agents_chantier.rs`, `tests/pilot_only/ST-238.txt`.
- T-2 code. File: `agents_end.rs`. Reuse: `pilot`, `Env`, `copy_verdict`'s reasons, `session_verdict`.
- T-3 contract rows (`docs/contract/ST-238.md`), and the sentences of ST-197, ST-208 and the lifecycle decision that say otherwise.
