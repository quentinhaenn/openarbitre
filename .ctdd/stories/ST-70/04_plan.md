# Implementation plan: ST-70, Session states as the wireframe lists them (v2)

## Traceability
- Inputs: `01_story.md`, `02_specs.md` (RG-ST70-*, INV-ST70-*, PROP-ST70-*, matrix rows 1 to 14), `03_archi.md`.
- Mutation testing is suspended this sprint (`AGENTS.md`); every test asserts literal values and boundaries, and each task is tried against one broken variant ("wrong case tried" in the PR).
- **Task status**: `state.json` holds the `tasks` map, updated at the start and end of each task.
- Estimates are human scale; the sum is 230 min, about 1.5 h as agents work.

## Slicing and the crate #212 holds
- **PR 1, server** (T-1 to T-4). Touches `crates/agents/src/launcher.rs` (Full, port method and Sim answer) and `adapters/claude_code.rs` (Gen), plus `agents.rs`, `agents_session.rs`, `CONTRIBUTING.md`. #212 is the first PR of a three-PR stack (ST-43): its PR 1 edits `launcher.rs`, `agents.rs`, `agents_session.rs`, `CONTRIBUTING.md`; its PR 3 edits `launcher.rs` (`limit_event`), `claude_code.rs` and `session_list` (`limit` column) (DA F-9). **Open PR 1 after #212's PR 1 is merged**, re-read those four files first, and agree the shared transcript-path helper with ST-43 T-6 (first to merge defines `transcript_file`). T-1 can be written before. If ST-43 PR 3 merges first, rebase onto it.
- **PR 2, interface** (T-5, T-6). `crates/web/ui` and `crates/web/dist` only. Independent of #212 and of PR 1 at merge time (AC-4.3 fallback); it can go first, and its Waiting-for-answer and Silent tabs read 0 until PR 1 is in. Lane U.
- No other story may hold `agents_session.rs`, `agents.rs` or `launcher.rs` while PR 1 is open (v4.3 one-writer rule); ST-43 PR 3 is the known one.

## Tasks

### T-1 : Pure derivation · PR 1
- **Zone**: Std. **Refs**: RG-ST70-1.1, INV-ST70-1, 2, 4; PROP-ST70-1, 2; rows 1 to 7.
- **Deliverable**: `crates/cli/src/wiring/agents_shown.rs`: `Shown` (nine words, `as_str`), `Ask`, `SILENT_MS` (1 800 000), `shown(State, Option<Ask>, Option<u64> /* age ms */) -> Shown`; one `mod` line.
- **Completion**: unit tests with literal words: each row, age 1 800 000 against 1 800 001 ms, no last sign, `stopped` with an ask; a proptest over `(state, ask, age_ms)` for PROP-ST70-1. Wrong cases: `>=` instead of `>` (row 2 fails), rows 4 and 5 swapped (row 6 fails), rows 1 to 3 after 5 (row 5 fails).
- **Effort**: S (40).

### T-2 : Last sign, behind the port · PR 1
- **Zone**: Full (`launcher.rs`, by omission), Gen (`adapters/claude_code.rs`). **Refs**: RG-ST70-3.1; rows 11, 11c, 11d; A-6.
- **Deliverable**: `Launcher::last_sign(&self, tool_session: &str) -> Option<u64>` (ms; default body `None`); `SimLauncher` scripted answers (as its `models`); `adapters/claude_code.rs`: `last_sign_in(home, tool_session)` = latest mtime over `<home>/projects/<slug>/<id>.jsonl` and `<slug>/<id>/subagents/*.jsonl`, with the id guard and the file lookup shared with `effective_model_in` (one private helper, no copy; the `transcript_file` shared with ST-43 T-6) and `ClaudeCode::last_sign` using `claude_home()`.
- **Completion**: tests on a temp home with `set_modified`: main only, sub-agent newer than main, sub-agent older, absent, id with `/`, `..` and empty (absent), future time (the function returns the raw time; age 0 is the caller's rule); a `SimLauncher` test that the scripted value comes back. Wrong cases: the lookup skips the id guard (traversal test fails); the sub-agent folder is ignored (row 11c fails).
- **Effort**: M (50).

### T-3 : Asks and the list fields · PR 1
- **Zone**: Std. **Refs**: RG-ST70-2.1, 1.2, 3.1; INV-ST70-3; rows 8 to 12, 9b.
- **Dependencies**: T-1, T-2; #212's PR 1 merged.
- **Deliverable**: `agents_shown.rs` `asks(&[RequestFact]) -> BTreeMap<String, Ask>`, a fold of `agents.rs` `waiting()` whose `RequestFact` gains `form` and `authorized` (no second reader of the records, DA F-8; the ST-49 callers keep compiling); `session_list` in `agents_session.rs`: compute `shown` and, when silent, `silent_secs` for each row, read `Launcher::last_sign` only for `active` sessions with a stored `tool_session` (no tool-name test in the wiring); two properties added to `list_rows()` (`shown`, `silent_secs`, add-only); the clock is the context's, not the system's.
- **Completion**: binary tests on a real store with `SimLauncher`: decision pending then answered, authorize pending then authorized, sent back, done; empty depositor, and a claimed id with `verified` 0 (DA F-1); two asks; `SimLauncher` scripted last signs 31 and 29 minutes old (no env var, no disk), plus a critical request whose run failed (row 9b); the list twice with equal rows and an unchanged generation; the existing `state` column byte for byte. The scripted last signs are dated from the context clock (DA F-3). Wrong cases: count `authorized` requests (row 9 fails); read recipient `agent` as pending (row 9 fails); ignore `verified` (row 10 fails). Name: `asks`/`ask`, never `waiting` (taken in `session_list`, DA F-5).
- **Effort**: M (50).

### T-4 : Contract line and decision · PR 1
- **Zone**: docs. **Refs**: `03_archi.md` "Contract".
- **Deliverable**: `CONTRIBUTING.md`: a line in the agents table for the two add-only fields and the port method, glossary (`shown state`, `ask`, `last sign`); `docs/decisions/ST-70-session-states.md` (the why: derived not stored, transcript as source with the sub-agent folders and its undocumented-format ceiling, the long-command false positive, nine words, A-1 to A-5 outcomes, what the notification story reads).
- **Completion**: `scripts/ci.sh` green. Effort: S (20).

### T-5 : Read model and screen · PR 2
- **Zone**: not Rust. **Refs**: RG-ST70-4.1; rows 13, 14.
- **Deliverable**: `model.ts` (`Session.shown`, `silentSecs`, `SHOWN` words, `shownOf(s)` with the fallback); `Sessions.tsx` (five filters with counts, badge and dot from `shown`, "No sign of activity for N min" line); no `Project.tsx` change (its list is the shared `SessionRow`; no chip strip exists, DA F-11); the `model.ts` comment on server states updated; tests `model.test.ts` with the wireframe's fixture (counts 5, 3, 1, 1, 0; the Working one is the orchestrator row).
- **Completion**: `npm test` and `npm run build`; wrong case: `waiting_answer` left out of "Waiting for you", the count test fails. Effort: M (50).

### T-6 : Rebuild and check by eye · PR 2
- **Deliverable**: `crates/web/dist` rebuilt (`scripts/ci.d/63-st46-web-build.sh`); screenshot of the panel against a scratch store in the PR body. Effort: S (20).

## Over-engineering not built
A new `State` variant, a stored flag or "since" field, a setting for 30 minutes, a notification, a history of states, the orchestrator line's new words.
