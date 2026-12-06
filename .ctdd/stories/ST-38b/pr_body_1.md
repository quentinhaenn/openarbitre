## ST-38b: roles, one model per role, inherited sandbox (PR 1 of 3: T-1 to T-4)

Branch `st-38b/story` (this PR also carries phases 1 to 5, Quentin's answers of 2026-12-06 and the A-2 documentation check). Plan: `.ctdd/stories/ST-38b/04_plan.md`. Stacked: PR 2 on `st-38b/pr2` (resume, attach, pushed reply), PR 3 on `st-38b/pr3` (`where`, restart test, live cases, decision document).

### What changes
- **T-1** `crates/agents/src/role.rs`: validation (role word, model, effort), `assigned`, `effort_of`, `model_matches`, `gap`, `gap_alert`. Pure.
- **T-2/T-3 (the part this PR needs)**: `Observation.session_id/cwd`, `Launcher::effective_model`, `SimLauncher::set_model`; the Claude Code adapter reads `sessionId`, `cwd` and the model of the last own turn from the transcript tail (`model_from_transcript`, `effective_model_in`), and declares `ModelEffective`.
- **T-4** `agents_role.rs` (`agents.role.set` pilot only, `agents.role.list`); launch takes the role's model and effort, loses `model`, refuses a role or effort that is not a word of the list, inherits the sandbox of a proven caller, stores `model_source` and `parent`, alerts `role undeclared`; the poll writes `tool_session`, `model_effective`, `gap` and the `model gap` alert; `session list` gains `model_source`, `model_gap`, `parent`.

### Slicing change (reversible, still three PRs)
The plan put the port's `resume`, `wake.rs` and the adapter's resume parse in PR 1. They have no caller before PR 2, and declaring `Resume` in the adapter would drop a watched row for a feature that does not exist yet. They move to PR 2 with their callers; this PR is green and complete on its own.

### Trade-offs and where to find them
- A launch with `--model` fails the input schema (A-3). Callers in the repository: one test and the ignored live run of ST-38a (`agents_session_live.rs`), which now writes the role declaration straight into its scratch store.
- `agents.session.launch` keeps `effort` a free string checked in code, so the refusal id is `effort_invalid` (matrix row 9), not a schema error.
- The effective model is read from an undocumented transcript, fail-soft (`ponytail:` in `claude_code.rs`): a miss keeps the last value and never raises a gap. Fixture: `crates/agents/tests/fixtures/transcript_tail.jsonl`.
- Poll writes stay in `agents_session.rs` (`Pending`, `model_pass`) rather than widening `plan_poll`: the gap needs the launcher and the stored record, the pure part is `role::gap`.

### Wrong cases tried
Each broken once, the named behaviour's test fails. `role.rs`: model charset without `.:_`; model length 65 accepted; the full-name arm removed; hyphen boundary dropped; gap on a tool-default source; gap alert on every poll; declaration effort ignored. Adapter: subagent line counted; `<synthetic>` counted; non-assistant line counted; first instead of last line (a survivor until the fixture got two own lines); no 64 KB bound; id with `/` accepted (a survivor until a test climbed out of the project directory); `sessionId` dropped. Wiring: role model dropped at launch; per-launch effort ignored; role word unchecked; effort word unchecked; sandbox not inherited; `parent` not stored; no `role undeclared` alert; gap never computed; effective model never stored; last value not kept; only `active` sessions read; "tool default" label lost; old session read as role-sourced; role list unsorted; role.set effort unchecked; stored model unchecked. (Results in the 07 review.)

### Mutation catch-up (suspended this sprint)
`crates/agents/src/role.rs`, `crates/agents/src/adapters/claude_code.rs` (`model_from_transcript`, `effective_model_in`), `crates/cli/src/wiring/agents_role.rs`, and the edits to `agents_session.rs` (`model_pass`, `Pending`, launch).

### Checks
`scripts/ci.sh` green on this head. A-2: no supported push into a running session (`.ctdd/stories/ST-38b/arbitrations.md`, "A-2 documentation check").
