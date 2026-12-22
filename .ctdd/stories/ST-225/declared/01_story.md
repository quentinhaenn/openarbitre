# ST-225: a stored report opens without one git process per file

Light cycle, step A of `docs/decisions/review-precompute.md`. No contract change.

## Need

Opening a report that is already stored still collects its declared sources (comments, story sheets). Each file cost about three git processes, whatever the comparison store held: on the largest report most of the opening went there.

## Acceptance criteria

- AC-1 The number of git processes of a build and its declared sources does not depend on the number of files that can be read. A file or a sheet that is missing, too large or not text still costs its single reads.
- AC-2 What is collected does not change: same items, same limits, a missing sheet is not an unreadable one.

## Task

- T-11 `declared::collect` reads through `Blobs`; a file it has no text for is read alone, to know why.
