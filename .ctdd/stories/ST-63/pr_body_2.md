## Epics and roadmap in the tool: progress of each story (2/3)

Story ST-63, T-4 (`.ctdd/stories/ST-63/04_plan.md`). Needs ST-52 PR 1 (`agents.progress.list` core, merged). PR 3 (the page) follows.

### What changes
- `crates/cli/src/wiring/agents_epic.rs`: `agents.epic.list` makes one call to ST-52's `progress::rows` with the distinct epic repos, indexes the rows by lowercase story name and embeds each match verbatim as `progress` on the story. Per story `finished` (at least one step, all `validated` or `skipped`); per epic `stories_finished` and `finished`. The `0` / `false` placeholders are gone. A story with no row is listed without `progress`.
- `docs/decisions/ST-63-epics.md`, `state.json` (T-4 done), `07_review.md` (PR 2 section).

### Trade-offs and where
- **Cap**: at most 20 distinct repos go to the reader (its own limit), in epic order. Beyond that, those epics keep store rows only and `list` returns `reason: "progress not read for N repositories beyond the first 20"` (`read_progress`).
- **Reader failure**: no `progress` anywhere, `reason` says why, epics still returned (RG-ST63-3.4). Not covered by a test (the store cannot be made to fail from the fixture).
- **Schema**: the output is checked key for key, so `progress` reuses the row schema of `agents.progress.list` (`progress_row()`); ST-52 PR 2's new fields (`kind`, `title`, `repo`, `plan`) pass with no change here. The code reads only `steps[].state`.
- Rows match by story name, not by repo (ST-52's own ceiling).
- `crates/agents/`, `scripts/`, `.github/`, `agents_progress.rs` untouched.

### Wrong cases tried (each broken once, tests failed, restored)
Case-sensitive match; `finished` ignoring `skipped`; no-steps counted finished; repo dedup off. A fifth, dropping the unreadable check, failed nothing: the clause was dead and was deleted.

### Mutation catch-up (suspended this sprint)
`crates/cli/src/wiring/agents_epic.rs` (Std zone).

### Checks
`cargo fmt --check`, `cargo clippy -p arbitre --all-targets --all-features -- -D warnings`, `cargo test -p arbitre --all-features --bin arbitre --test agents_epic` green; conformance, pilot and codes tests green. Not the full `scripts/ci.sh` locally (#173).
