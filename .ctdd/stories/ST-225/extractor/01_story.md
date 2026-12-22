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

## Known gap, not in this change

A decision whose wording changes puts its review in `stale_reviews`, which the merge gate ignores (signed, ST-27). If an extractor change rewords a rejected decision, the rejection stops blocking. AC-3 covers a decision whose text does not change. To the pilot.
