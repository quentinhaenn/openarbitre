# ST-215 review (phase 8)

Fresh reviewer (general-purpose, Sonnet) plus a ponytail pass. Verdict: approve, non-blocking changes.

Applied: `use` lines moved to the top of `mod tests`; `state.json` style restored; test for an unwritable temp root added (`SpawnFailed`).

Accepted residuals (also in the PR body):
- `stop`: a process that exits 0 with over-cap output returns `Err` (only the status matters there). Cheapest fix later: `/dev/null` for `stop`.
- `launch`/`resume` with over-cap output: the session is already started, the caller gets `Err` without an id. A 1 MiB answer from `claude --bg` is implausible.
- fstat-bounded versus read-to-EOF is not distinguishable by a test (see `wrong_cases.md`).
- Not applied: `Fake::with` re-read hack in the writer test (test-only awkwardness).

Ponytail: nothing structural to delete; the `run`/`run_in` split is the test seam.
