# ST-118: specs (crosses diff and cli)

`diff.summarize` / `diff.summary` output gains, add-only on top of today's keys:

- `decisions`: list of `{ id, category, summary, files, locations, risk, coverage }` (the shape `crates/web/ui/src/prs.ts` `toDecisions` already reads; `category` in `dependency|public_api|module|migration|config`, `risk` in `high|medium|low|unrated`, `coverage` in `respects|violates|uncovered`). Absent when not computed.
- `decisions_error`: `change_too_large` (more than `MAX_CHANGED_FILES` = 300 (pilot, 2026-12-09), `extract/mod.rs:13`) or `decisions_unreadable`; exclusive with `decisions`.
- `impact`: `{ untouched_callers: [{ symbol, file }], tests: [...] }`: callers and tests of changed symbols that the PR does not change (ST-113 `impact` minus changed files). Absent when the head has no readable Rust.

The stored summary body (`Summary::to_body`) carries the same keys; a stored body without them still decodes (older records). The verdict (pass/fail) is unchanged by decisions: they inform; `coverage = violates` is already counted through rules. Decision review state (`verdict.rs` accepted/rejected) is NOT part of this story (no action writes a `Review` today).
