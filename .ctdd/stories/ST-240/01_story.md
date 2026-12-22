# ST-240 · Only the pilot ends a work item, and nothing is freed on an old merge

Full cycle (authorization), sheet in one document. Signed in principle by the pilot on 2026-12-22; the exact contract rows are quoted to the pilot before the merge.

## Need

`agents.chantier.end` returns what a work item holds: containers, session files, copies. Two limits written in `docs/contract/ST-197.md`:

1. It is `mutating`, not `pilot_only`. Its description says "The pilot only", but only a caller with a session is refused: a terminal without one, or a session that drops its identity, may call it.
2. On a work item already ended, it frees the containers and the ended sessions without reading the merge. Since ST-197 a merge ends the work item by itself (`close_merged`), and that close does not compare the merged commit with the submitted one. The pilot accepted that on condition that nothing is freed on the strength of the close alone.

## Rules

- **RG-240-1** `agents.chantier.end` is `pilot_only`. Any principal but the authenticated pilot is refused `pilot_only` at dispatch, nothing read or written. It leaves the CLI and MCP surfaces, as `abandon` and `settle` did.
- **RG-240-2** On a work item already `ended` or `outside_cycle`, a cleanup pass (`end` again, or `settle` with `release`) reads the review first. Merged: the pass runs as before.
- **RG-240-3** Otherwise that pass frees a container or a session only on the pilot's answer, and never when the review does not read:
  - the review does not read: `unreadable`, which `release` does not cover (a later pass tries again);
  - the review is not merged, does not exist any more, or the work item names none: `not_proven`, which `release` covers.
  A harder reason of a session comes first (`session_live`, its record unreadable). What `end` keeps opens the end question, as today.
- **RG-240-4** Copies do not change: each already reads the merge and its head at every pass.
- **RG-240-5** Unchanged, and why:
  - the first `end` decides the end: it reads the review, or, for a work item that names none with every phase validated, ends without one (signed in ST-39);
  - `abandon`, and any pass on an `abandoned` work item: the pilot said there is no merge to wait for.
- **RG-240-6** `agents.chantier.resources` gives these verdicts on an ended work item (it says what a pass would do now).
- **RG-240-7** The page can always start the cleanup of a final work item: with no end question open, `other_actions` ends with the row `clean_up` (`agents.chantier.end`, `rev`, `confirm`, label `Clean up`). Until now only a terminal could: the close at merge opens no question and serves no verb.

One new `action` value (`clean_up`); no new refusal id, field or stored record.

## Acceptance

| Case | Given | When | Then |
|---|---|---|---|
| AC-1 | any work item | `end` by a terminal without a session, an agent without or with a session, an untrusted client | refused `pilot_only`; the pilot passes |
| AC-2 | ended, review merged, one ended session, one container | `end` again | both freed |
| AC-3 | the same, the forge does not answer | `end` again, then `settle` `release` with the forge still down | nothing freed by either; both kept `unreadable`; one question. The forge answers: `end` frees both |
| AC-4 | the same, the review reads open, then the pilot answers `release` | `end`, then `settle` | first kept `not_proven`; then freed |
| AC-5 | ended with no review named, or a review that no longer exists | `end` again | both kept `not_proven` |
| AC-6 | `abandoned`, a session that ended since | `end` | freed, no forge read needed |
| AC-7 | ended by the close at merge, never by `end`, the forge down | first `end` | nothing freed |
| AC-8 | ended, a live session, the review open | `end`, then `release` | `session_live` both times: never released |
| AC-9 | ended, the review open | `resources` | container and session `kept: not_proven` |
| AC-10 | a final work item, no question open, then one open | `show` | `clean_up` last with the current `rev`; then the two `settle` rows and no `clean_up` |
| AC-11 | the launch lock is held | two `end` at once | both wait; then one question, each resource returned once |

## Design

- `wiring/agents_end.rs`: `END` goes through `pilot(...)`. `Env` gets `unproven: Option<Reason>`, read by one helper (`merge_read`) for a pass on an `ended` or `outside_cycle` work item, and in `resources`. `Compose` answers it as its verdict; `Sessions` only where it would answer `Recoverable`.
- `agents/src/view.rs`: the row `clean_up` where the `settle` rows are built.
- `crates/web/ui/src/pilotWrites.ts`: the words the pilot confirms for `clean_up`. The page already sends the served verbs of `other_actions`.
- `crates/cli/tests/pilot_only/ST-240.txt` lists the name.

## Tests that lose their surface

Four tests of `crates/cli/tests/agents_chantier.rs` call `end` through the binary. What each protects is kept: the account of the forge read, and no read without an account, through `agents.chantier.resources` with a copy present; the launch lock of a write through `agents.chantier.review`; the lock of `end` and two ends at once in process, on two connections to one store.

## Tasks

- T-1 red tests (AC-1 to AC-8) and the four moved tests. Files: `agents_end_tests.rs`, `agents_end_real_tests.rs`, `crates/agents/tests/view.rs`, `tests/agents_chantier.rs`, `tests/pilot_only/ST-240.txt`, `pilotWrites.test.ts`.
- T-2 code. Files: `agents_end.rs`, `view.rs`, `pilotWrites.ts`. Reuse: `pilot`, `Env`, `copy_verdict`'s reasons, `session_verdict`.
- T-3 contract rows (`docs/contract/ST-240.md`), and the sentences of ST-197, ST-208, ST-217 and the lifecycle decision that say otherwise.
