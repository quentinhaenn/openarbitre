# Implementation plan: ST-27, accept or reject each decision (v2)

v2 folds the devil's advocate review (`05_da_review.md`, F-1 to F-11), marked `[DA F-n]`. Phases 1 to 5 applied by an agent; defaults pending Quentin in `arbitrations.md`. Size M, about 2.4 h of agent work; zones in `zones.toml`.

## Traceability
- Inputs: `01_story.md`, `01b_ux.md`, `02_specs.md` (RG-ST27-1 to 8, INV-ST27-1 to 7, cases 1 to 34, D-1 to D-6), `03_archi.md`; frame `.ctdd/cadre/04_plan.md` v4.3 epic 3, order 7; sheet `.ctdd/cadre/history/04_plan_v3.md` § ST-27; `AGENTS.md`, `CONTRIBUTING.md`. Never run the whole `scripts/ci.sh` while working: `cargo test -p arbitre-diff`, `cargo test -p arbitre --bin arbitre serve::`, `cargo test -p arbitre --test diff_verdict`, `cargo clippy --all-targets`, `cargo fmt --check`; the PR's CI runs the rest.
- **Dependencies**:
  - **ST-64** (merged): the summary read and the store helpers of `wiring/diff.rs`; all tasks.
  - **ST-44, ST-36, ST-35** (merged): the pilot route, the gate, the presence window; nothing to change, T-3 tests through them.
  - **ST-26 PR 4** (T-8 of ST-26: `diff.summarize` stores `decisions`, `diff.summary` returns it) **with ST-28's `digest`** on each entry (ST-28 T-1 adds it to `Decision`; if PR 4 merges without it, ST-28 adds it before T-2 ends): **T-2 and T-3 end to end**. ST-26 PR 4 waits for G-3 and an accepted `test` result. Until then T-2 and T-3 run on a **fixture**: a summary record written by the test with a `decisions` array of RG-ST26-7's shape (only `id`, `digest` and `summary` are read). T-1 and the library PR depend on nothing.
- **Not a dependency**: ST-28, ST-29, ST-53, the interface control. They read `diff.verdict.list`.

## Requirements placed on other stories [DA F-4, F-9]
- **ST-26 PR 4**: the summary's `decisions` items keep `id` and `summary` as strings, and `decisions_error` as a string key; add-only. Written into ST-26's PR 4 body when it opens.
- **ST-28** (to re-spec its RG-ST28-7 and A-5, see `02_specs.md` "Contract with ST-28"): reads a `reviews` snapshot no more, but `stale` and the `reviewed_head` of `diff.verdict.list`; tells a forced push by whether the new head descends from a stale verdict's `head` (git ancestry, its own business); never re-implements `applies`.
- **ST-29**: decides what a CI Action shows of verdicts (nothing, or an export pushed by the pilot) with A-2 in front of it.
- **ST-53**: `state` is a signal (A-3); if its merge gate wants to read it, it calls `diff.verdict.list`.
- **Interface**: Quentin's frame and words (A-5); the control posts `diff.verdict.set` through `api.ts::pilot` and reads `diff.verdict.list` through GET; it must render `stale`.

## Completion (the sheet's two criteria, made checkable, with what changed flagged)
1. **"TOML round trip without loss"** becomes **record round trip**: for every verdict, `to_body` then `from_body` gives the same verdict, and `from_body` then `to_body` gives the same bytes (cases 1, 2, 5, 22; a property over states, reasons, ids with `/`, `#`, `:`). The file is gone by A-2; this is the criterion for the record that replaces it.
2. **"Acceptance identical by CLI and MCP"** becomes: `diff.verdict.list` returns the same document on CLI, MCP and `GET /api/diff.verdict.list` (case 31); `diff.verdict.set` is refused with the same `pilot_only` on CLI and MCP (cases 8, 9), refused `presence_required` from the generic route and from the pilot route with the window closed (cases 7, 10), and written from the pilot route with the window open (cases 1 to 5). Both changes follow A-1 and A-2 and are named in the PR bodies.
3. Plus: the forced-push rows (25 to 29) and the file-is-not-a-verdict row (32); the wrong cases below listed in the PR bodies; the mutation catch-up files.

## PR split (one owner of each path)
| PR | Content | Label | Constraint |
|---|---|---|---|
| **PR 1** | T-1: `crates/diff/{src/verdict.rs, src/lib.rs, tests/verdict.rs}`, glossary rows | none | pure library; no path under `.github/` or `scripts/`; state file |
| **PR 2** | T-2, T-3, T-4: `crates/cli/src/wiring/{diff.rs, diff_verdict.rs}`, `crates/cli/src/serve/tests_verdict.rs` (and the test fixture visibility in `tests_go.rs`), `crates/cli/tests/diff_verdict.rs`, docs, `CONTRIBUTING.md` | none | opens as draft; marked ready when ST-26 PR 4 is merged and the fixture is replaced by a real `diff.summarize` in one end-to-end test |
Order PR 1, PR 2, merge commits. This planning PR touches `.ctdd/` only. If G-3 slips, PR 1 ships alone and ST-28 can start from `verdict.rs`.

## Tasks (state in `state.json` `tasks`, updated at start and end of each)

### T-1: the verdict rule and record (Full, library, 0.7 h, deps: none)
`crates/diff/src/verdict.rs`: `State`, `Review`, `pr_key` (lower-case owner and repo), `key(pr, decision)`, `prefix(pr)` (with the trailing `/`), `parse_key`, `valid_reason` (200 characters, no control characters, not empty), `to_body`/`from_body` (canonical `encode`; exactly the keys of RG-ST27-1; `reason` only for `accepted`/`rejected`), `applies`, `resolve` (RG-ST27-3). `ponytail:` comments only for: linear scan in `resolve` (quadratic in decisions × verdicts; fine to hundreds, upgrade path a map by id).
- Completion: cases 1, 2, 5, 18, 19, 21 to 23 and 24 to 29, 30 (decode side), 34 at library level with literal expected bodies and literal id strings; property: for any decisions and verdicts, `|applied| + |stale| = |verdicts|` and `stale` is sorted (INV-ST27-1); `from_body` rejects each of: a missing key, an extra key, `state` outside the three, `head` of 39 or 41 characters or uppercase, a `to_review` body carrying a `reason`, an id with no decision part.
- Wrong case tried: `applies` on id only (case 26 must fail); `applies` on the summary instead of the digest (case 35 must fail); on the digest only, ignoring the id (two decisions sharing a digest); prefix without the trailing slash (case 23 must fail); `valid_reason` accepting 201 (case 18); keep the reason on `to_review` (case 5); sort `stale` by state instead of id (case 29); drop `to_review` verdicts from `stale` (case 29).

### T-2: `diff.verdict.set` and `.list` (Std, wiring, 0.9 h, deps: T-1; end to end after ST-26 PR 4)
`wiring/diff_verdict.rs`: descriptors (`set`: `pilot_only: true`, `mutating: true`; `list`: read) with schemas (`state` an enum, `decision` and `reason` strings, no key named `id` [DA F-2]); `set` in the order of RG-ST27-4 (steps 3 and 4 through `summary(...)`, never a second computation); the verdict built from the **stored** summary of the decision, never from input; the equality check without `at`, then one `apply` of `body`; `list` reads `records("verdict")` filtered by `prefix(pr)`, decodes, ignores invalid, `resolve`; the verdict records join `revalidate` as `verdict_unreadable`; `wiring/diff.rs`: the `#[path]` module line, descriptors in `actions()`, two arms in `execute`, helpers made `pub(super)`.
- Completion: cases 1 to 6, 11 to 17, 20 to 22, 24 to 30, 32 through the module's `execute` on a temporary store with a fixture summary record (literal bodies; the store compared byte for byte before and after every refusal, INV-ST27-4); `revalidate` reports each damaged record of case 30; `list` leaves the store byte-identical (INV-ST27-5).
- Wrong case tried: take `summary` from the input instead of the stored summary (case 20, 26); compare `at` in the idempotence check (case 3 must fail); write before checking the decision exists (case 11 must fail on the store comparison); filter by `starts_with("acme/app#1")` (case 23); read the `.arbitre/decisions` file in `list` (case 32).

### T-3: the surfaces (Std tests, 0.5 h, deps: T-2)
`crates/cli/tests/diff_verdict.rs`: CLI (`arbitre diff verdict list` output and `--json`; `arbitre diff verdict set` not in `--help`, refused `pilot_only`, store unchanged), MCP (`tools/list` lacks `diff.verdict.set`, has `diff.verdict.list`; `tools/call` by name refused, store unchanged), same `list` document on both (cases 8, 9, 31); the conformance test picks the pilot-only action up (check 7) and `arbitre.test.pilot-actions` lists it. `crates/cli/src/serve/tests_verdict.rs` through `routes::handle` with `Fx` of `tests_go.rs` and the **real** dispatcher (not the spy): window closed `presence_required` and nothing written; window open: written, `written: false` on repeat; generic `POST` and `GET` of the pilot-only action refused; `GET /api/diff.verdict.list` writes nothing; input with a key `id` refused by the schema and no gesture read; a gesture whose id equals the decision id does not trip `gesture_changed` (cases 7, 10, 31, 33).
- Completion: every row named above passes; the existing `tests_go.rs` tests unchanged (only fixture visibility moved).
- Wrong case tried: flip `pilot_only` to false (cases 8, 9, 10 and the conformance check must fail); name the input field `id` (case 33 must fail); register `set` as a read (the `GET` refusal).

### T-4: docs and contract lines (doc, 0.3 h, deps: T-2)
`docs/diff-check.md` section "Accept or reject a decision" (the two actions, the reading, the example of `01b_ux.md`, that a verdict is a signal, that the reason is data for agents); `docs/decisions/ST-27-verdicts.md` (store not file and why, pilot-only and what it costs, the key, AMB-19, CONFLIT-13 answered, what ST-29 must decide); `CONTRIBUTING.md`: glossary rows (verdict, applies, lost, the two actions), error ids line (`decision_unknown`, `decisions_unavailable`, `verdict_invalid`, problem `verdict_unreadable`), the pilot action list gains `diff.verdict.set`.
- Completion: the glossary check of the repo (`crates/cli/tests/docs.rs`) passes; the doc example is the one `list` prints in a test (the sample is asserted against the real output, not retyped).
- Wrong case tried: none applicable (documentation); the doc test fails when the sample drifts.

## Execution order
T-1 → PR 1; T-2 → T-3, T-4 → PR 2 (draft until ST-26 PR 4 and the end-to-end swap). T-1 may start now; T-2 may start on the fixture.

## Cut line (size M, about 2.4 h)
If T-1 and T-2 pass 1.9 h, cut in this order, each to a named follow-up: (1) the `GET`/generic-route refusal rows of T-3 beyond one (the gate's own tests cover the route); (2) `revalidate` for verdict records (damaged ones are still ignored); (3) `stale` for `to_review` verdicts (D-5: filter to accepted and rejected). **Never cut**: `pilot_only`, the `decision` field name, the binding to `id` and `summary`, the membership check, no write on any refusal, `stale`, the record round trip.

## Mutation (suspended during sprint v4.1)
Not run in CI or locally. Catch-up files: `crates/diff/src/verdict.rs` (Full, 85 %), `crates/cli/src/wiring/diff_verdict.rs` (Std, 70 %). Kill survivors with exact-value tests: the 200/201 reason boundary, the prefix slash, `applies` on each half, the `stale` sort, `written` ignoring `at`, a reset clearing the reason, `to_review` in `stale`. `cargo mutants --copy-vcs=true --jobs 1 -f crates/diff/src/verdict.rs -f crates/cli/src/wiring/diff_verdict.rs`.

## Follow-ups named (not in this story)
1. The interface control and its frame (A-5), a Gen React follow-up. 2. The iteration delta, "N acceptances lost", "a rejected one is back" (ST-28). 3. What the PR page shows of verdicts, and an export file if wanted (ST-29, A-2). 4. A merge gate that reads rejections (ST-53, A-3). 5. A verdict for a branch with no PR yet. 6. Several reviewers sharing verdicts (a sync story, with the file export). 7. Cut-line items, if any.

## Risks
| # | Risk | Mitigation |
|---|---|---|
| R-1 | ST-26 PR 4 is late (G-3) | PR 1 ships alone; T-2 and T-3 run on a fixture; PR 2 stays draft; one end-to-end test swapped in before ready |
| R-2 | Quentin answers A-1 (b) or A-2 (c) | the library survives; the wiring changes by a flag (b) or becomes another story (c); arbitrations placed first in the report |
| R-3 | The gate reads an `id` input as a gesture | field named `decision`; case 33 |
| R-4 | An accept covers a changed decision | binding to `summary`; wrong cases in T-1 and T-2 |
| R-5 | The panel calls `list` often and the head is not stored | the summarize hook makes the stored path normal; the recompute cost is ST-64's named ceiling |
| R-6 | No interface control yet | said in the PR; the route works by hand; the control is a follow-up awaiting A-5 |
