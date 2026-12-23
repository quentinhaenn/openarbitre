# ST-240 review

Independent (Opus, by reading, at `716eb2f7`), 2026-12-22: **go after fixes**. No authorization hole; no path frees a container or an ended session of an `ended` or `outside_cycle` work item when its review does not read.

| Finding | Answer |
|---|---|
| A test helper without a caller fails the lint | deleted |
| No test of an unread review on `outside_cycle` | the test runs on both ends |
| No test that the first `end` frees without a named review | added to the test of row 38 |
| The words the pilot confirms are false for an abandoned work item | reworded |
| Contract: the plain HTTP route answers `presence_required`; a review "no longer there" may be a lost access | both written |
| A work item of before the projects, never adopted: `clean_up` is served and refused `legacy_unscoped`, as `settle` | left as it is |
| `end_run` computed a value `merge_read` already gives | simplified |

These answers were not reviewed again. The Rust code had not been compiled when it was read.
