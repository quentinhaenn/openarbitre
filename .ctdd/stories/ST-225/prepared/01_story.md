# ST-225 step B: one comparison per merge base

Decision, conditions and figures: `docs/decisions/review-precompute.md`, step B (Q-1, signed by the pilot, 2026-12-22). No contract row changes: `diff.report` answers the same bytes.

## Need

The signed key of a comparison holds the tip of `main`. Each merge into `main` makes the next opening of every pull request analyse again, 0.9 to 13.5 s, for the same bytes.

## Acceptance criteria

- AC-1 `main` moves and the merge base does not: no analysis. The comparison comes from the file, with the requested base and the key of today. **Known limit (orchestrator, 2026-12-23):** a report first opened on a new head before the list shows that head is stored under its signed key only; the next move of `main` costs one analysis, then the file serves.
- AC-2 It is byte for byte the comparison a fresh build gives. Permanent test; on the eight pull requests of the decision, one difference drops the step.
- AC-3 Another merge base, head, analyzer version, segmentation or extractor version is a new analysis.
- AC-4 Only a sound result is kept: every analyzer succeeded and no git read failed. The signal stays out of the comparison.
- AC-5 The git guards, and the lookup under the signed key, come first. Only the head the last list gives for an open pull request, against the local default base, is read or kept: a call that names its own base does neither.
- AC-6 Each entry has a fingerprint over its key and its text. An entry that does not hold together is dropped.
- AC-7 One entry per pull request. A write drops the entries of other versions, of a head the list replaced and, on a whole list, of a pull request it no longer has open.
- AC-8 At 256 MiB of content nothing more is kept and nothing kept is evicted.
- AC-9 The file can be deleted or damaged at any time: no verdict, decision, stored report or stored comparison changes.
- AC-10 The file names the store it belongs to (its file name) and is ignored for any other. A healthy database that is not this file is never deleted, a store of the same name included.

## Tasks

- T-21 `crates/sqlite/src/prepared.rs`: the file. It knows no comparison.
- T-22 `anvil-diff`: `comparison::build_checked`; the reads that swallow a git failure (`blobs.rs`, the batch reader of `checkout.rs`) raise a flag held by `Blobs`.
- T-23 `wiring/diff_prepared.rs`, and its use in `diff_read::report` and `diff_current::with_forge`.
- T-24 Byte identity and times on the eight pull requests, one pass, on throwaway stores.

## Out of scope

Step C (preparing ahead of the click, and what the page shows of it).
