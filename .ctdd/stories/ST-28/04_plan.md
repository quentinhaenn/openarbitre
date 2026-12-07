# Implementation plan: ST-28, what changed between two iterations (v3)

v3 re-specs on ST-27's stored verdicts (T-2 and T-4, already in PR #249, are untouched); v2 folded the devil's advocate review (`05_da_review.md`, F-1 to F-14), marked `[DA F-n]`. Phases 1 to 5 applied by an agent; defaults pending Quentin in `arbitrations.md`. Size M, about 2.7 h of agent work (the sheet said about 2.5 h; the digest and the line are the difference); zones in `zones.toml`.

## Traceability
- Inputs: `01_story.md`, `01b_ux.md`, `02_specs.md` (RG-ST28-1 to 8, INV-ST28-1 to 8, cases 1 to 38), `03_archi.md`; frame `.ctdd/cadre/04_plan.md` v4.3 epic 3, order 8; sheet `.ctdd/cadre/history/04_plan_v3.md` § ST-28; `AGENTS.md`, `CONTRIBUTING.md`. While working: `cargo test -p arbitre-diff`, `cargo clippy -p arbitre-diff --all-targets`, `cargo fmt --check` (plus `-p arbitre` for the wiring); the PR's CI runs the rest.
- **Dependencies**, task by task:
  - **T-2, T-4: none.** They need only merged code (ST-26 PR 1, ST-64). May start now.
  - **T-1, T-3: wait for ST-27's code**, the PR that introduces `Review` and `Review::from_body` (`crates/diff/src/verdict.rs`). If it is not merged when T-1 starts, T-1 may start from ST-27's skeleton branch only with the orchestrator's go; it never defines its own `Review`.
  - **T-5: waits for ST-26 PR 4** (`decisions` in `diff.summarize`) only (the line). ST-26 PR 4 itself waits for ST-26's measured test split (A-6): this is the slowest link of the story [DA F-1].
  - **T-6: waits for T-1, T-3, T-4, T-5 and ST-27's reading helper** (the store records of a PR). T-7 last.
  - Merged and available: ST-64 (record, lookup, `summarize`, hook), ST-26 PR 1 (`extract`).

## Requirements placed on other stories [DA F-4, F-12]
- **Re-read gate** [DA F-12]: when ST-27's PR merges, its specs are compared with this list before T-1 starts; a gap changes this story's specs in PR 2's first commit.
- **ST-27** (merged contract, `02_specs.md` "Contract with ST-28"): verdicts are store records `diff/verdict/<owner/repo#n>/<decision id>`, body `{state, head, digest, summary, at, reason?}`, keyed by PR; never deleted (a revoke writes `to_review`); applies iff same id and same digest; decoder `Review::from_body` in `crates/diff/src/verdict.rs`. **Authenticity** [DA F-4]: settled by the store and the pilot-only writer; no branch file is a source. A-5 is superseded (`arbitrations.md`).
- **ST-26**: `Decision.digest`, and `decisions[].digest` in the stored summary (T-2, PR 1 of this story). ST-26's PR 2 to 4 touch `extract/mod.rs` too: T-2 is a one-field change plus the substance lines, rebased onto whichever of them merged last; **PR 3 of ST-26 (fixes from the measuring rounds) can change what a substance is**, so T-2 lands after it when it is open, and any later change to an extractor input that alters a substance bumps the digest version (below) [DA F-3].
- **ST-64 / ST-53**: unchanged contract; add-only keys.

## Completion (the sheet's three criteria, made checkable)
1. **A shift of lines alone does not change identity**: cases 7, 33, 34 (digest and delta unchanged; literal digests pinned).
2. **First iteration, all decisions new**: cases 1, 26, 27.
3. **Forced push keeps the verdicts and says which no longer apply**: cases 11 and 12 on `delta()`, case 25 end to end through the CLI on a temporary repository with a local bare remote and `git push --force` (verdicts survive; a changed decision reads `1 review no longer applies`).
Plus: the wrong cases below listed in the PR bodies; defaults A-1 to A-5 in the PR bodies; mutation catch-up files in the PR bodies.

## PR split (one owner of each path)
| PR | Content | Label | Constraint |
|---|---|---|---|
| **PR 1** | T-2, T-4: `extract/**` (digest), `rust/structure.rs`, `crates/diff/Cargo.toml` (`sha2`), `line.rs`, tests | none | rebase on ST-26 PR 2 to 4 as they merge; no `.github/` or `scripts/` path; if the dependency check refuses `sha2`, the fallback of `03_archi.md` |
| **PR 2** | T-1, T-3: `delta.rs`, `delta_render.rs`, tests | none | needs ST-27's `Review` merged |
| **PR 3** | T-5, T-6, T-7: `wiring/diff.rs`, `wiring/diff_delta.rs`, `docs/diff-check.md`, glossary | none | needs ST-26 PR 4, ST-27's reader, PR 1 and 2 |
Order PR 1, 2, 3, merge commits. This planning PR touches `.ctdd/` only. If ST-27 slips, PR 1 still merges; if ST-26 PR 4 slips, PR 1 and 2 are the library and only PR 3 waits.

## Tasks (state in `state.json` `tasks`, updated at start and end of each)

### T-1: the comparison (Core / Full, 0.5 h, deps: ST-27's `Review`)
`delta.rs`: `Entry`, `Iteration`, `Iteration::from_summary_body` (refusals of RG-ST28-2 with their reasons), `Delta`, `delta(previous, current, reviews)` per RG-ST28-3, `Delta::to_value`. Digest versions: a digest not starting with the same `<n>:` prefix on both sides is a refusal `decisions_unavailable` (reason `digest_format`) [DA F-3].
- Completion: cases 1 to 22 as unit tests with literal expected values; properties: partition, `stale ⊆ Dc`, determinism, no panic on arbitrary iterations (cases 35, INV-ST28-1, -4, -5); mirrored `added`/`removed` (INV-ST28-6).
- Wrong case tried: compare `summary` instead of `digest` (cases 5 and 6 must fail); settle on `accepted` without comparing digests (case 4 must fail); count a revoke (`to_review` record) as stale (case 14); settle a verdict whose digest differs (case 16); put `reappeared` in `to_review` unconditionally (case 9).

### T-2: substance and digest (Std, 0.5 h, deps: none)
`Decision.digest` = `1:` + hex SHA-256 of the substance (RG-ST28-1), filled in `extract`; `sha2` inherited; the substance builders next to the facts they read; `ponytail:` comment on the SHA choice (no collision handling needed, upgrade path: the version prefix).
- Completion: case 33 with **literal digest strings** pinned for dependency, public API, module, migration, config fixtures (a change of extractor input that moves any of them fails the test and forces a conscious bump [DA F-3]); a shift of lines and cosmetic noise leave every digest equal (case 34 property); every ST-26 case still green (the field is additive).
- Wrong case tried: include the line numbers in the substance (case 7 and the property must fail); build the substance from the summary text (case 5's inputs must fail); use head facts for a removal (the digest of a removal must come from base).

### T-3: the text (Std, 0.3 h, deps: T-1)
`delta_render.rs`: `render` per RG-ST28-4 and `01b_ux.md`: markers, alert line first, wording `N reviews no longer apply` / `1 review no longer applies`, "no earlier iteration on record" suffix when the first iteration comes from a missing line [DA F-6].
- Completion: the UX's example reproduced byte for byte from a fixed `Delta`; cases 12, 13 (wording), 20, 21; deterministic.
- Wrong case tried: plural `1 reviews no longer apply`; list settled rows; the alert line below the rows; show `+` for a stale row.

### T-4: the line (Std, 0.3 h, deps: none)
`line.rs`: `Line`, decode/encode of `heads`, `append` (dedupe, move-to-end, `LINE_MAX = 50`), the key builders. Id characters tested through the store with `/`, `:`, `#` (an in-memory store test; the fallback of `03_archi.md` if refused).
- Completion: cases 28, 36, 37 as unit tests; `append` idempotent for the last head.
- Wrong case tried: append the same head twice (case 36); drop the newest instead of the oldest (case 28); keep a head moved to the end in its old place.

### T-5: `summarize` stores the line (Gen, 0.4 h, deps: ST-26 PR 4, T-2, T-4)
`wiring/diff.rs`: one `apply` for the summary and the line; `revalidate` reports `line_unreadable`. No `reviews`, no decisions file read (RG-ST28-7; [DA F-5] falls with the file).
- Completion: cases 25 (storage half), 26, 29, 31 (no `reviews` key), 36, 37 through the store on temporary repositories; `summarize` on the same head twice leaves bytes identical (INV-ST64-1 still holds); an existing summary test unchanged.
- Wrong case tried: store a `reviews` key in the summary (case 31 must fail); write the line for `--head <other>` (case 29); write the line when `--base` is given.

### T-6: `diff.delta` (Gen, 0.5 h, deps: T-1, T-3, T-4, T-5, ST-27's reading helper)
`wiring/diff_delta.rs`: input checks, the shared summary lookup, line selection, the PR's reviews from the store (`Review::from_body`, RG-ST28-5 step 5), refusals with their ids, `text`; registered in `diff.rs`; CLI, MCP and GET route through the catalogue.
- Completion: cases 22 (wiring half), 23, 24, 25 end to end (forced push on a bare remote), 27, 29a, 30, 32, 38; CLI and MCP give the same bytes (ST-64's conformance rows); store, log and clone objects unchanged (INV-ST28-7).
- Wrong case tried: let `--since` fall back silently to the line when its summary is missing (case 23 must fail); fetch for the previous head; write a record from the handler (case 32 must fail); match the prefix without its trailing `/` (case 29a: `#71` must not be read); read the branch's decisions file (case 38).

### T-7: docs (doc, 0.2 h, deps: T-6)
`docs/diff-check.md` "What changed between two iterations" (command, line, the loss alert, limits: verdicts are the store's state at the call, not historical; none without `--pr`; base moves not reported, line bounded, concurrent `summarize`); glossary rows in `CONTRIBUTING.md`; state file closed.
- Completion: the doc's commands run as written on a temporary repository (copy of case 25).

## Execution order
T-2 ∥ T-4 → PR 1; T-1 → T-3 → PR 2 once ST-27's type is on `main`; T-5 → T-6 → T-7 → PR 3 once ST-26 PR 4 and ST-27's reading helper are on `main`. T-2 and T-4 may start now.

## Cut line (size M, about 2.8 h)
If T-1 to T-4 pass 1.8 h, cut in this order, each to a named follow-up: (1) the `LINE_MAX` bound (an unbounded list, ceiling stated); (2) `delta_render.rs` wording for the first iteration from a missing line; **Never cut**: the digest, valid-verdict settling, the stale rule, the line, the pure read, the literal digests, the wrong cases.
