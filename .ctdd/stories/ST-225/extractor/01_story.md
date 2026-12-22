# ST-225: another extractor version is another analysis

Signed amendment: `docs/contract/ST-206.md`, "Amendment ST-225" (pilot, 2026-12-22).

## Need

`EXTRACTOR_VERSION` was in no comparison key. After an extractor change, with the same head and base, `diff.report` served the old analysis as current, and `diff.interpret` could be paid on it.

## Acceptance criteria

- AC-1 Same head, same base, another extractor version: `diff.report` builds a new analysis and makes it current. The old one stays readable by its key and by the reports that cite it.
- AC-2 The symbols of the blocks are built again, not only the observations.
- AC-3 Decisions are carried to the new analysis; an active rejection still blocks the merge gate.
- AC-4 `diff.interpret` on a report of other analyzer versions is refused `report_not_current`, before any request, run or model call, `again` included.
- AC-5 Same versions: nothing is built or written again.
- AC-6 One source of the versions: `diff_read::shipped_versions`, for the report, the interpretation and the prepared comparisons of step B.

## Tasks

- T-12 `analyzers::indexed_version` for `structural`, `impact` and `tests`.
- T-13 `shipped_versions`, and the refusal in `diff_interpret::target`.
- T-14 Fixtures and literal keys that hold the old versions, regenerated; nothing else in them may change.

- T-18 `verdict.rs`, `summary.rs`: `Review.analysis`, `Review::holds`, the unreadable reviews and the rows of `stale_reviews`.
- T-19 `wiring/diff.rs`: unreadable records are passed on, `diff.review` records the analysis and takes a rejection back; `serve/gate.rs` reads the rows that block.
- T-20 The page: `review.ts`, `gateReads.ts`, `GateReads.tsx`, `Review.tsx`, `ReviewG3.tsx`.

## A rejection outlives the analysis (pilot, 2026-12-22, evening)

"A rejection stays active until the pilot explicitly decides. A change of the analyser must never silently lift a human decision." Rows: `docs/contract/ST-118.md`, last amendment. They amend ST-27 and ST-149, whose gate ignored a rejection that no longer matched a decision.

- AC-7 Another analysis rewords, splits or drops a rejected decision: the merge stays blocked.
- AC-8 A recorded review that cannot be read blocks too: it is never "no rejection".
- AC-9 Review shows the old rejection with its own words, its reason and its head, next to what the new analysis says under the same id, or that it lists nothing there.
- AC-10 Only the pilot ends it: by taking it back, by a verdict on the new words, or by the written override of the merge.

## Not covered

- A push that really changes the code, read by the same analysis, still ends the rejection (ST-27).
- After an upgrade, a rejection that a push had already ended blocks again if it matches nothing: Anvil cannot tell the two causes apart, and blocks.
- A change of the words of a decision that raises no version is seen only at the same head. Whoever changes `crates/diff/src/extract` bumps the version of `analyzers::indexed_version`.
- The rejections of the report's own decisions are not recorded yet (ST-223).
