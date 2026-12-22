# ST-207 PR 2b: action, stores, display (v2, 2026-12-22, after its devil's advocate review)

Details RG-ST207-29, 31, 32, 42, 43, 45 and W2-E on top of PR 2a. Tasks T-13, T-16, W2-E. Authorization and contract: signed before merge. Review: `05_da_review.md`, "PR 2b".

## Which report is current (T-16)

- **S1** The forge says what the head is, never the caller and never ancestry. `prs.refresh` already keeps the head, base ref and base commit of each pull request in its snapshot; the wiring reads it and passes them to `diff.report` and `diff.interpret` (as `with_declared` does), replacing anything the caller sent under those names. No copy is stored. `<pr>` is `owner/repo#n` in lower case, in every key of this sheet.
- **S2** A report is *current-able* when its head is that of the snapshot and its base is either the snapshot's (ref and commit) or, when the caller names none, the clone's default branch, if that is the pull request's base ref (`origin/` left out). The clone may lag behind the forge: B.3 compares the base commit again before a merge. For any other `diff.report` (unknown pull request, older head, other base) nothing changes from today: composed without `carry`, returned, not stored.
- **S3** `report/<id>`: canonical body `{report, revisions: {decision id: evidence revision}, base_key, predecessor?, comparison?}`; `id` = sha256 of report key and predecessor id, so the same analysis after another predecessor is another record. Written once; `diff.report` answers its `id` when it is current. `base_key` is the report key the same comparison and sources would have without a run. `comparison` is there only when `diff.report` did not store it (an analyzer failed): `carry` needs it.
- **S4** `current/<pr>`: `report` (id of the current report) and `decided` (id of the last one with a decision list, C6). An `unavailable` report moves `report` only. Record, `current` and run record are written in one `apply`.
- **S5** `diff.report` on a current-able head: the current record has the same `base_key`: served as stored, an interpreted one included. Otherwise it is composed with `carry` from `decided`, stored, and becomes current. A head that comes back after another (reset) is composed again from the last decided report, so nothing decided in between is lost.
- **S6** One file lock, `diff-report.lock` in the directory of the store, which the same wiring hook passes (`data_dir`; without it nothing is stored and nothing runs), is held from the read of `current` to the write, never during a model call.
- **S7** (RB-R6) After a model call `current` is read again under the lock. If it changed, the report is stored and does not become current; the answer says so. A head that moved without a new report is caught by the next `diff.report`, which carries from this one. There is no superseded marker: superseded is "not the one `current` names".
- **S8** A body that does not decode: `report_unreadable`, naming the record; `current` does not move. `revalidate` reports it.

## Interpretation (T-13)

- **I1** `diff.interpret {pr, report, again?}`: `pilot_only`, mutating, `requires_network {Ai}`, in `AI_ACTIONS` and in the sandbox list. `report` is the id the pilot saw: not the current one, `report_not_current`, before any call. Other principals get the existing `pilot_only` refusal before the action runs.
- **I2** No other module action receives an `Ai` (`call.rs`: `ai_for_in(name, AI_ACTIONS)`; every other `Context` keeps `ai: None`). Agent sessions launch their own process and are not concerned.
- **I3** One run at a time on the machine (`diff-interpret.lock`, `try_lock`): `interpret_running`. A run holds a server worker for up to two minutes.
- **I4** Never paid twice without being told. A run already recorded for this `base_key`, whatever its outcome, refuses `already_interpreted` with its outcome and cost, unless `again` is true.
- **I5** Order: I1, I3, I4, then `candidates` without the lines of kept decisions a model wrote (facts are sent: a run may explain them), then `build_request`. No changed line left in the built request (all explained or all withheld): `nothing_to_interpret`. Over the cap: `request_too_large`. None of these calls the model or writes anything.
- **I6** A run record with outcome `started` is written before the process is spawned, then completed. Found `started` with the lock free, it reads `interrupted`, cost `unknown`, and counts for I4.
- **I7** The process started, then failed: the report is `enriched`, `partial`, with every decision (B11), and the answer is a success carrying it. No process started (`ai_not_configured`, `confinement_unsafe`): an error, no report, the run record removed.
- **I8** The port gives no attempt on an error: the record then holds one attempt, its duration measured by the action, cost `unknown`.
- **I9** `taken` is every decision id in the stored reports of the pull request, withdrawn ones included.

Known limit: if Anvil is killed during a run, the model process may finish alone; its cost is bounded by the soft budget, and I6 leaves the trace.

## Policy, record, purge (T-13, T-16)

- **P1** `policy/<owner/repo>`: `allow_cycle_docs`, off by default, set by `diff.policy.set {repo, allow_cycle_docs}` (`pilot_only`). Off means that no cycle document is sent as context or as a source; **changed lines under `.ctdd/` are part of the change and are sent**. The action's text says so.
- **P2** The bytes of the request are never in the store: its log only grows, so a deletion there hides and does not erase, and a backup copies it. They go to a private file, `interpretation/<run>.json` beside the store (0600), deleted for good by `diff.interpretation.purge {run}` (`pilot_only`; `interpret_not_found`) or at the first run after 30 days. The run record keeps the hash, the kinds, the size, the cost and the outcome.
- **P3** No read action returns the request. The report carries `{run, trigger, sent: [kinds], cost}`.

## Display (W2-E, `crates/web/ui`)

E1 to E3 of `02b_wave2.md`, plus: `declared` passages listed by role with their source, and "the pull request body is not read" said once there. No button to start a run here (stream C).

## Departures from the validated plan, for the pilot

| Id | Departure | Recommendation |
|---|---|---|
| L-1 | No automatic run under a project authorization (RG-43). It would send code to a model unattended at each push, at up to a soft budget of 1 USD per run, with no guaranteed cap | Ship the explicit run; add the authorization with its first caller |
| L-2 | Changed lines of cycle documents are sent even when the policy is off (P1) | Accept: withholding them would leave them unexplained |
| L-3 | Request bytes in a file, not in the store (RG-26, RG-45) | Accept: the only way a purge really erases |
| L-4 | A run needs a current report, hence a pull request seen by `prs.refresh` | Accept: otherwise a run can be paid for a head that no longer counts |
| L-5 | Smaller: refusal `pilot_only` instead of `interpret_not_authorized`; no superseded marker; no `allow_memory_notes` setter (nothing produces a note); title not sent; `ai_not_configured` is an error, not a partial report (RG-33) | Accept |

The profile a project requires (RB-R8) is decided and stored in B.3 (ST-223, D-2).

## Red tests

- Facts of the snapshot win over the caller's; same head re-read gives the same bytes; H1, H2, reset to H1 keeps what was decided at H2; an older head or another base moves nothing; `O/R#7` and `o/r#7` are one pull request.
- Two processes writing at once: one `current`, no lost decision. A head that moves during the call: stored aside.
- With a fake binary that counts its spawns: 0 for every other action, for each refusal of I1 to I5, for a second click, and on a sandbox store; 1 for a run. After a failed run, the decision ids are those of before.
- Killed between `started` and the end: the next run says `interrupted` and asks for `again`.
- After a purge, the request's text is found nowhere: file, store file, backup.
- Every new action refused to a session, to MCP and to the plain CLI.
