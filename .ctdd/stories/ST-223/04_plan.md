# ST-223 plan (v4, validated by the pilot on 2026-12-22 with the conditions of `02_specs.md`)

Waits: PR 1 on ST-207 PR 2a; PR 2 on ST-207 PR 2b (report store); PR 3 on ST-208 PR 2 (`cycle_gate`, not merged on 2026-12-22). **ST-208 PR 2 is prioritised** (pilot, D-6): it is taken before PR 1 of this story, so that PR 3 waits as little as possible. Architecture: `decision-diff/04-architecture.md`, plus the files below.

| PR | Task | Rules | Files | Stop |
|---|---|---|---|---|
| 1 pure | T-1 revision, state, changed, checks | RG-1 to 4 | `crates/diff/src/review.rs` new | plan validation |
| 1 | T-2 rejections, lineage and old objections | RG-7 to 11, 24 | `crates/diff/src/lineage.rs` new; `carry.rs`: a withdrawn entry says which former blocks are followed, gone or unmapped | |
| 1 | T-3 requests, allowed actions | RG-12 to 15 | `crates/diff/src/request.rs` new | |
| 1 | T-4 merge table and override | RG-19, 21 | `crates/diff/src/merge.rs` new | |
| 2 store and actions | T-5 lock, records, `CURRENT` and predecessor | RG-5 to 7, 17 | `crates/cli/src/wiring/diff_review.rs` new; the `CURRENT` writer and its lock are those of ST-207 PR 2b, extended with the lineage | contract rows, authorization |
| 2 | T-6 actions, `pilot_only/ST-223.txt` | RG-15, 16, 25, table D | same | |
| 2 | T-6a content put back: a hash per block in the record, the five conditions of `02_specs.md` "Conditions before the merge gate goes live" | principle, RG-9 | `carry.rs`, `lineage.rs`, `compose.rs` | contract row; blocks the merge of PR 2 |
| 2 | T-7 PR body and base: GitHub reads, storage, base fetched with the pull request | D-1, RG-22 | `wiring/{pulls,prs,diff}.rs`, `crates/prs/src/model.rs` | |
| 3 merge | T-8 facts function; hooks in `call::execute` and `envelope_run` | RG-19, 20, 23 | `wiring/merge_verdict.rs` new, `call.rs`, `wiring/agents_exec.rs` (with A) | merge gate |
| 3 | T-9 `prs.merge` inputs, end of the injection | RG-20 to 22 | `wiring/prs.rs`, `crates/prs/src/rules.rs`, `serve/gate.rs` | merge gate, contract |
| 3 | T-10 Review screen on the new actions, objections to re-examine listed, `diff.review` removed | RG-18, 24, 25 | `crates/web/ui/src/{screens/Review.tsx,prs.ts}` (with C), `wiring/diff.rs`, `crates/diff/src/{verdict,summary}.rs` | |
| 3 | T-11 path tests | AC-7 | `crates/cli/tests/merge_paths.rs` new | |

New files under `src/` are Full, tests Gen. `scripts/full-paths.toml` gains the six new files and `call.rs`, `wiring/prs.rs`, `crates/prs/src/rules.rs` (needs the pilot's label). T-1 to T-4 run in parallel; then T-5, T-6, T-7; then T-8 to T-11. About 700, 750 and 900 changed lines.

Red tests first:
- State, `changed` and allowed-action tables; Accept absent on a line; `acknowledge` allowed on a withdrawn carrier and only there.
- Rejections: AB-05, 06, 07, S4-V14; rejected, asked, new head; rejection written while a report is being computed (RG-6); a successor that covers only part of the change (RG-9); the identical change back after an acknowledgement (RG-11); two reports computed from one predecessor.
- One successor accepted, another block unmapped or uncited: still owed; the withdrawn one acknowledged: its successors still owe (RG-8, 9). A late report of an older head never becomes current.
- A gesture with two pull requests, one refused; `production` with another object first; a refusal after 10 s is found in the gesture's outcome.
- The full matrix once on the pure function, with one override attempt on every reason that does not allow it.
- Per real path (`prs.merge` over HTTP, gesture grant, gesture run by an agent): one refusal, one pass, one override. CLI and MCP: `prs.merge` refused as `pilot_only`, `diff.gate` gives the same rows.
- A new head between grant and run; base retargeted or body edited on the forge before the merge; module `diff` off; override voided by a later rejection.
- Every write refused to a non-pilot principal.
- An old rejection whose decision changed, disappeared or is unreadable: owed, or `unknown`, never lost; `moved` to a decision without a rejection refused; the gate refuses while one is open, whatever the override.
- `unavailable` report with a rejection: the override alone does not merge, the acknowledgement alone does not merge, both do.
- Before PR 3, `diff.gate` says `enforced: false` and a merge is judged exactly as today.
