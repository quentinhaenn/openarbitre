# ST-207 PR 2b: action, stores, display (2026-12-22)

Details RG-ST207-29, 31, 32, 42, 43, 45 and W2-E on top of PR 2a. Tasks T-13, T-16, W2-E. Authorization and contract: signed before merge.

## Report store (T-16)

- **S1** `report/<owner/repo#n>/<report key>`: canonical body `{report, revisions: {decision id: evidence revision}, base_key, predecessor?}`. Written once, never changed. `base_key` is the key the same comparison and sources would have without a run.
- **S2** `current/<owner/repo#n>`: fields `report` (last report of the PR's head) and `decided` (last report with a decision list, ST-207 C6). An `unavailable` report moves `report` only.
- **S3** `diff.report` first looks at the current report: same `base_key`, it is served as stored, an enriched one included. Else a stored report whose key is `base_key` is served. Else it is composed with `carry` from `decided`, stored, and becomes current.
- **S4** (RB-R6) A report never becomes current when its head is an ancestor of the current report's head: reading H1 after H2 returns H1 and moves nothing. After a force push the new head is not an ancestor, so it becomes current. A result of a run whose `base_key` is no longer the current one is stored and stays aside. "Superseded" is read as "not the one `current` names"; there is no marker to keep in step.
- **S5** One file lock, `diff-report.lock` beside the store, is held from the read of `current` to the write (the store has no conditional write). It is not held during a model call: after the call, `current` is read again under it.
- **S6** A stored body that does not decode is the tool error `report_unreadable`; `current` is not moved and nothing is recomputed over it. `revalidate` reports it.

## Interpretation (T-13)

- **I1** `diff.interpret {pr, head, base?, base_ref?}`: `pilot_only`, mutating, `requires_network {Ai}`, in `AI_ACTIONS`, in the sandbox list. Any other principal gets the existing `pilot_only` refusal before the store opens; no separate `interpret_not_authorized`.
- **I2** `call.rs`: `ai` is `Some(&ClaudeAi)` only when `ai_for_in(name, AI_ACTIONS)`. No other action, `diff.report` included, can reach a model.
- **I3** Order: input, clone, comparison, then the run lock of the PR (`try_lock`; held by another run: `interpret_running`; a dead process frees it), then the current report under S5, `candidates` without the lines of kept decisions a model wrote (facts are sent: a run may explain them), `build_request` with the project's policy. Nothing left to explain: refusal `nothing_to_interpret`, no call. Over the size cap: `request_too_large`, no call.
- **I4** Then one call. Success and failure both store a run record and a report with profile `enriched`; a failure keeps every decision (B11) and answers success with the report, whose status is `partial`. The pilot sees the failure in the report, never an empty screen.
- **I5** A retry on the same head starts from the last decided report: carried decisions keep their text, and only what is still unexplained is sent.
- **I6** `taken` is every decision id found in the stored reports of the PR, withdrawn ones included.
- **I7** The PR title is not stored where the module can read it, so it is not sent.

## Policy, record, purge (T-13, T-16)

- **P1** `policy/<owner/repo>`: `allow_cycle_docs`, default off, set by `diff.policy.set {repo, allow_cycle_docs}` (`pilot_only`). `allow_memory_notes` has no source that produces a note, so it has no setter and stays off.
- **P2** Run record of RG-ST207-25 under `interpretation-run/<run>`, trigger `explicit`. Records past `expires_ms` are deleted at the start of the next run. `diff.interpretation.purge {run}` (`pilot_only`) deletes one; reports built from it stay.
- **P3** No read action returns the request. The report carries `{run, trigger, sent: [kinds], cost}`.
- **P4** Deleting removes the record from every read; whether earlier values stay in the append-only log is checked in the code and said in the contract row, not assumed.

## Display (W2-E, `crates/web/ui`)

E1 to E3 of `02b_wave2.md`, plus: `declared` passages listed by role with their source, and "the pull request body is not read" said once there, since `renderDecision.ts` no longer lists that limit. No button to start a run here (stream C).

## Left out of the validated plan, for the pilot

**L-1** RG-ST207-43 also asks for automatic runs under a recorded project authorization. Nothing calls it: the refresh path would have to send code to a model unattended, at up to the soft budget per pull request. Recommendation: ship the explicit run only, and add the authorization with its first caller.
