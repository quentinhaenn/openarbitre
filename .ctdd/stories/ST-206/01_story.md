# ST-206 — B.1 Facts and evidence: segmentation, observations, comparison, reads for C (full cycle)

Full cycle (plan v2, devil's advocate folded): Full paths (`crates/diff/src/checkout.rs`, `lib.rs`, `crates/cli/src/serve/gate.rs`), a new module and new actions. Unit B.1 of wave 1 (`execution.md`), owner B, plan validated in the wave-1 batch. Nothing is implemented here.

## Origin

`.ctdd/cadre/mvp/decision-diff/` (revision 2.5, frozen): requirements RB-R1–R7, R9, RB-B*, RB-E*, RB-D3–D4, RB-G*, RB-X1, RB-X5, RB-M2 (deterministic part); report contract v1 and "Outputs for C" in `04-architecture.md`; scenarios S2 (B example 6), S3 (#476). Consumes K0.1 (ST-199: `anvil_core::LineMap`, `CANON` command, fixture `F-AB04`, PR #500) and K0.2 (ST-200: `F-476`, `forge.json`, `expected.json`, PR #499). Both are **open, not merged** at this writing.

## Need

A reviewer (C, then B.2's interpreter) must get facts that depend on no model: the PR cut into blocks (hunks) and fragments (changed lines), each block with an occurrence id, content hash and base anchor; observations from six analyzers; every reference verified before it is published; excerpts and repository files readable at a revision; one comparison per `(base, head)` pair, reusable by several reports; a deterministic report that runs with no AI. C also needs the JSON fixtures of the report contract **before** the engine exists.

## What exists today (checked on `c94c4998`; the framing is from `225e5c23`)

- Present: `diff.check`, `diff.summarize`, `diff.summary`, `diff.review`, `diff.hook.install` (`crates/cli/src/wiring/diff.rs`); structural decisions (`extract/`) and a change-level radius (`radius.rs`, not per symbol); `checkout::{tree_files, blob_at, has_commit, commit_sha, read_tree}`; hermetic `repo::git` (system and global config off, `GIT_*` removed; the **repository's own** `diff.*` config still applies, hence RB-B6 flags); `needs_declared_repo` in `serve/gate.rs` (two actions, input `repo` = absolute path, refusal id `repo_not_declared`); `review.ts` reads `diff.summary` only.
- Absent: blocks, occurrences, fragments, anchors, comparison store, evidence verifiers, `repo.*`, `diff.excerpt`, any module `repo`, any action that serves a comparison or report.
- Verified traps: (1) `blob_at` passes the path to `git ls-tree` as a pathspec: `:/AGENTS.md` resolves, `crates/` lists children and `.pop()` takes the last one, so a new exact-entry reader is needed, not a reuse. (2) `Value` has no bytes variant: RB-X5's `{mime, bytes}` needs an encoding. (3) `repo.rs::list/read_file` read the disk; F-476's scratch repository has an empty working tree, so B.1 must read git objects only (as ST-200 warned). (4) ST-199's `CANON` supersedes RB-B6's flag list (adds `-c` pins, `--no-relative`, trailing `--`; renames on): segmentation uses `CANON` verbatim.

## Acceptance criteria

Literal values from `expected.json` (F-476) and `ab04/expected.json` (ST-199); tests read them, never repeat them.

- AC-1 **#476 segmentation.** `87f4fefe..2ee6b939` gives 8 blocks and 39 fragments (17 new side, 22 old side): occurrences `.config/nextest.toml#1`, `AGENTS.md#1`, `AGENTS.md#2`, `Makefile#1`, `Makefile#2`, `crates/cli/tests/conformance.rs#1`, `crates/cli/tests/support/conformance.rs#1`, `#2` with fragment counts 6, 2, 2, 2, 2, 12, 4, 9; a fragment id reads `crates/cli/tests/support/conformance.rs#2:old:71`.
- AC-2 **Hostile configuration.** With `diff.interHunkContext=4`, `diff.algorithm=patience`, `diff.renames=false`, `diff.noprefix=true` in the repository (F-476 `make_hostile`): still 8 and 39, and the serialised comparison is byte-identical to the plain one.
- AC-3 **Rule observation.** `o-rule-removed-RG-ST04-5.2` is attached to fragment `crates/cli/tests/support/conformance.rs#1:old:68`, with evidence `contradicts` at `.ctdd/stories/ST-04/02_specs.md`, side new, range 199–205, support `observed`. The same claim cited as 204–204 or 205–205 is dropped and recorded as a limit (RB-E6). The block is not `mechanical`.
- AC-4 **#478.** built from `ab04`'s `h1.patch` and `h2.patch` (not from the host repository's history, which a shallow clone lacks): the same two-hunk change as `3d25983b^1..3d25983b` holds two blocks at `agents_setup_tests.rs` l.794 and l.804: two occurrence ids, **one** content hash. Their anchors are `Range(794..=794)` and `Range(804..=804)` (`ab04/expected.json`), carried by `LineMap` over `main_shift.patch` to 797 and 807.
- AC-5 **Two reports, one comparison.** The deterministic and the enriched report of #476 (fixtures) are stored in both orders: the comparison bytes are identical; the enriched one keeps residuals `{total 39, cited 39, uncited 0}` and blocks `{explained 8}`; the deterministic one keeps its own, with `o-rule-removed-RG-ST04-5.2` listed `unaddressed`.
- AC-6 **Keys and statuses.** Same pair for two PRs gives one comparison key; a changed analyzer version or segmentation version gives another. One analyzer `failed` gives `partial` naming it; more than 300 changed files gives `unavailable`, `reason: change_too_large`, no decision list; a binary file is one block and degrades only itself (`unreadable`).
- AC-7 **Mechanical last.** Whitespace-only change outside an indentation-sensitive file is `mechanical`; the #476 comment change is not; a `Cargo.lock` change is an observation, never mechanical; in doubt, unexplained.
- AC-8 **Verifiers.** One test per reference type (`git_blob`, `git_commit`, `pr_revision`, `knowledge_revision`, `cycle_doc_revision`, `test_run`, `law_verdict`); a range past the end of file is dropped and recorded.
- AC-9 **`repo.file`.** `rev` `-x` and `0000000000000000000000000000000000000000`: `invalid_rev`; `no/such.rs`, `:/AGENTS.md`, `crates/`, `../x`, a file that exists only in the working tree: `path_absent`; a file of exactly 1 048 576 bytes is returned, one byte more is `too_large`; `.png` returns `mime` `image/png` and `bytes`; a repository outside every project: `repo_not_declared` on **every** caller path (serve, MCP without a session, CLI; P-10); a declared directory that is not a repository top level: `not_a_repository`; a missing blob in a partial clone: `object_not_local`, no network; more than 20 000 files: `list_too_large`. No session role lists the action.
- AC-10 **`diff.excerpt`.** `2ee6b939`, `crates/cli/tests/support/conformance.rs`, side new, range 68–72, context 0: five lines, the first `/// Subsets of \`n\` modules checked by check 5: each module alone (pilot, 2026-12-13; was every`; at `87f4fefe`, range 68–69, the first line ends `(RG-ST04-5.2 item 5): all non-empty ones up to`; range 1–1 with context 5 returns lines 1–6; a range past the end is refused `range_invalid`; for `old` the read uses `comparison.base.resolved`, shown by a test where requested != resolved.
- AC-11 **Fixtures for C.** `crates/diff/tests/fixtures/report/` holds examples 1–6 of `04-architecture.md` (two reports on one comparison included), written before the engine; the normative part (RG-44: shape, ids, counts, ranges, statuses) of the comparison of examples 1 and 2 is reproduced byte for byte (canonical re-encoding) by the engine; informative parts (texts, hashes, impact sets, symbol id form) are regenerated by the engine at PR 3b with C notified; a normative mismatch is reported, neither side bent.
- AC-12 `review.ts`, `npm test` and `tsc` pass; no `diff.summary` key changes; every new action schema accepts its sample inputs (Rust schema test); `inputs.cases.ts` is not edited (RG-43).
- AC-13 **Hostile configuration, the thirteen holes (canon-2).** One hostile test per row of the 13-row table of RG-47 (submodule ignore in `.gitmodules` and config, `diff.submodule=diff|log`, `bigFileThreshold`, checkout `.gitattributes`, `attributesFile` and the XDG file, system attributes (by hand), `info/attributes` refusal, `orderFile`, inexact `renameLimit`, partial clone without fetch, replace refs, `core.abbrev`, `GIT_DIFF_OPTS`), plus the git floor (`git_unsupported` on 2.44, accepted on 2.45.0), the git-binary diagnostic, and a real git 2.45.0 run of the suite (RG-56); `CANON_ARGS` equals the fenced command of the amended `docs/contract/ST-199.md` (`canon-2`; A1 signed 2026-12-20). All tests are real, none `#[ignore]` for the amendment.
- AC-14 **Bytes and budgets.** A Latin-1 file and a normal file: `complete`, raw-byte hash; a non-UTF-8 path degrades only its block; 20 000/20 001 files and fragments, 8 388 608 bytes of comparison, 300/301 sections each at its boundary; a rename pair sorted on opposite sides of another file keeps the order of RG-24; fragment ids of paths containing `#` and `:` parse from the right.

## Tasks and split: four PRs (the framing says one; not reviewable; DA O-12 split PR 3)

Estimate 2 500-3 500 changed lines over about 12 modules and 3 Full files: one PR exceeds a reviewable diff. Merge order **1, 2, 3a, 3b**. `pr` field in `state.json`; detail, sizes and stops in `04_plan.md`.

| PR | Tasks | Content | Size |
|---|---|---|---|
| 1 | T-2 to T-6 (5) | reads: `checkout` exact-entry reads, `reads.rs`, module `repo` and declared-repo on every path, `diff.excerpt`, contract | L |
| 2 | T-1, T-7 to T-10 (5) | C fixtures, report types, `blocks.rs` (segmentation under hostile config, bytes), `comparison.rs` (key, statuses, caps, pin), contract | XL |
| 3a | T-11, T-12, T-16 (3) | capped trees, six analyzers, contract section | L |
| 3b | T-13, T-14, T-17, T-15 (4) | `evidence.rs`, mechanical, account, deterministic profile, comparison store, `diff.report`, regenerated fixtures, contract | L |

## Out of scope

Interpretation, adapter, grouping, correspondence, report store (`CURRENT/<pr>`, superseded marker), review log, verdicts, gate changes (B.2, B.3). Reference execution (`executed` qualification, test or law runs: S-A5, B.2). Guarantee results (RB-G1: P-12). Symbols beyond Rust. No new dependency. Freezing or amending `CANON` (ST-199 owns it; A1 is signed; B.1 consumes `canon-2`, RG-47).

## Provides

`CANON_ARGS` (`crates/diff/src/blocks.rs`) reaches `main` with **ST-206 PR 2** (T-8), merge order 2: ST-208 PR 2 starts after that merge, not after PR 1.

## Dependencies

K0.1 and K0.2 merged on `main` (graph row B.1). T-1 needs the F-476 pin tags and heads; T-8 needs `LineMap` and the **amended** `CANON` (`canon-2`, Amendment A1 of ST-199, signed 2026-12-20, on `main` once #500 merges: RG-47). PR 1 needs neither and may start before K0 only with P-11 signed; PR 2 waits; the orchestrator never copies their files.

## Open questions for the pilot (P-1..P-12, table with stops in `02_specs.md`)

**Pilot validation 2026-12-20: P-1..P-5, P-7..P-10, P-12 accepted; P-10 authorization granted; P-11 still pending.** Remaining stops: the contract signatures (P-5 report contract v1 amendments at the T-1 publish and T-7, and the other sign-off rows) and one green real-git-2.45.0 run before PR 2 merges. `requested_ref`: no v1 consumer exists in code (RG-57). Git 2.45.0 is built from a verified official archive, no system install (RG-56).

1. **No action serves the comparison or report** (P-1): recommend `diff.report {pr, head, base?, base_ref?}`, add-only read, deterministic profile.
2. **Refusal id** (P-2): amend RB-X5 `not_declared` to the existing `repo_not_declared`.
3. **Non-UTF-8 non-image file, images** (P-3): `not_text`; images by extension only (`png jpg jpeg svg`).
4. **`bytes` encoding** (P-4): padded base64, cap 1 048 576 for text and images.
5. **`diff.excerpt` sides**: `ref` is the commit read, `side` a label; `old` reads `comparison.base.resolved` (RG-10).
6. **Declared-repo check** (P-10, authorization): on every caller path, recommendation yes (changed from "serve route only").
7. **Split** (P-8): four PRs above; fallback one PR with T-2/T-3 first.
8. P-5 report contract amendments listed breaking/additive; (P-6, the `CANON` amendment, is decided: A1 signed 2026-12-20, `canon-2`); P-7 pure rename; P-9 `context_revision`; P-11 PR 1 before K0; P-12 RB-G1 deferral.

## Mandatory-stop forecast

Stop 1: Full zones (`checkout.rs`, `lib.rs`, `serve/gate.rs`; new engine files `Full` by omission), authorization (P-10, before PR 1's skeleton), `docs/contract/ST-206.md`. Stop 3: P-1, P-2, P-3, P-4, P-5, P-9, P-12 (P-6 decided). Stop 5: P-11 (graph), K0 late, size over twice L. Stop 2: none expected. P-7 and P-8 are not stops.
