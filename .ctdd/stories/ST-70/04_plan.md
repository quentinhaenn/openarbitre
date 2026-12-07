# Implementation plan: ST-70, Session states as the wireframe lists them (v1)

## Traceability
- Inputs: `01_story.md`, `02_specs.md` (RG-ST70-*, INV-ST70-*, PROP-ST70-*, matrix rows 1 to 14), `03_archi.md`.
- Mutation testing is suspended this sprint (`AGENTS.md`); every test asserts literal values and boundaries, and each task is tried against one broken variant ("wrong case tried" in the PR).
- **Task status**: `state.json` holds the `tasks` map, updated at the start and end of each task.
- Estimates are human scale; the sum is 230 min, about 1.5 h as agents work.

## Slicing and the crate #212 holds
- **PR 1, server** (T-1 to T-4). The only PR that touches `crates/agents/`, and only one file: `crates/agents/src/adapters/claude_code.rs` (Gen). It touches none of `session.rs`, `launcher.rs`, `lib.rs`, `limit.rs`, `refusal.rs`, which #212 (ST-43) holds. It also edits `crates/cli/src/wiring/agents_session.rs` and `CONTRIBUTING.md`, both edited by #212: **open PR 1 after #212 is merged** (rebase, re-read `session_list` first). T-1 and T-2 can be written before.
- **PR 2, interface** (T-5, T-6). `crates/web/ui` and `crates/web/dist` only. Independent of #212 and of PR 1 at merge time (AC-4.3 fallback), but it only shows its point once PR 1 is in. Lane U.
- No other story may hold `agents_session.rs` or `crates/agents/` while PR 1 is open (v4.3 one-writer rule).

## Tasks

### T-1 : Pure derivation · PR 1
- **Zone**: Std. **Refs**: RG-ST70-1.1, INV-ST70-1, 2, 4; PROP-ST70-1, 2; rows 1 to 7.
- **Deliverable**: `crates/cli/src/wiring/agents_shown.rs`: `Shown` (nine words, `as_str`), `Ask`, `SILENT_SECS`, `shown(State, Option<Ask>, Option<u64>) -> Shown`; one `mod` line.
- **Completion**: unit tests with literal words: each row, age 1800 against 1801, no last sign, `stopped` with an ask; a proptest over `(state, ask, age)` for PROP-ST70-1. Wrong cases: `>=` instead of `>` (row 2 fails), rows 4 and 5 swapped (row 6 fails), rows 1 to 3 after 5 (row 5 fails).
- **Effort**: S (40).

### T-2 : Last sign · PR 1
- **Zone**: Gen. **Refs**: RG-ST70-3.1; row 11.
- **Deliverable**: `adapters/claude_code.rs`: `pub fn last_sign_in(home: &Path, tool_session: &str) -> Option<u64>` (ms), same id guard and file lookup as `effective_model_in` (shared private helper for the path, no copy); `pub fn last_sign(tool_session)` using `claude_home()`.
- **Completion**: tests on a temp home with `set_modified`: present, absent, id with `/`, future time (age 0 is the caller's rule, the function returns the raw time). Wrong case: the lookup skips the id guard, the traversal test fails.
- **Effort**: S (30).

### T-3 : Asks and the list fields · PR 1
- **Zone**: Std. **Refs**: RG-ST70-2.1, 1.2, 3.1; INV-ST70-3; rows 8 to 12.
- **Dependencies**: T-1, T-2; #212 merged.
- **Deliverable**: `agents_shown.rs` `asks(view) -> BTreeMap<String, Ask>` (one pass over `gesture` records and items); `session_list` in `agents_session.rs`: compute `shown` and, when silent, `silent_secs` for each row, read `last_sign` only for `active` sessions of tool `claude`; two properties added to `list_rows()` (`shown`, `silent_secs`, add-only); the clock is the context's, not the system's.
- **Completion**: binary tests on a real store with `SimLauncher`: decision pending then answered, authorize pending then authorized, sent back, done; empty depositor, and a claimed id with `verified` 0 (DA F-1); two asks; a transcript fixture under `ARBITRE_CLAUDE_HOME` 31 and 29 minutes old; the list twice with equal rows and an unchanged generation; the existing `state` column byte for byte. The transcript fixture is dated from the context clock (`set_modified` relative to the pinned now, DA F-3). Wrong cases: count `authorized` requests (row 9 fails); read recipient `agent` as pending (row 9 fails); ignore `verified` (row 10 fails). Name: `asks`/`ask`, never `waiting` (taken in `session_list`, DA F-5).
- **Effort**: M (60).

### T-4 : Contract line and decision · PR 1
- **Zone**: docs. **Refs**: `03_archi.md` "Contract".
- **Deliverable**: `CONTRIBUTING.md`: frozen-contract line for the two add-only fields, glossary (`shown state`, `ask`, `last sign`); `docs/decisions/ST-70-session-states.md` (the why: derived not stored, transcript as source and its undocumented-format ceiling, nine words, A-1 to A-5 outcomes, what the notification story reads).
- **Completion**: `scripts/ci.sh` green. Effort: S (20).

### T-5 : Read model and screen · PR 2
- **Zone**: not Rust. **Refs**: RG-ST70-4.1; rows 13, 14.
- **Deliverable**: `model.ts` (`Session.shown`, `silentSecs`, `SHOWN` words, `shownOf(s)` with the fallback); `Sessions.tsx` (five filters with counts, badge and dot from `shown`, "No sign of activity for N min" line); `Project.tsx` chips; the `model.ts` comment on server states updated; tests `model.test.ts` with the wireframe's fixture (counts 5, 3, 1, 1, 0).
- **Completion**: `npm test` and `npm run build`; wrong case: `waiting_answer` left out of "Waiting for you", the count test fails. Effort: M (60).

### T-6 : Rebuild and check by eye · PR 2
- **Deliverable**: `crates/web/dist` rebuilt (`scripts/ci.d/63-st46-web-build.sh`); screenshot of the panel against a scratch store in the PR body. Effort: S (20).

## Over-engineering not built
A new `State` variant, a `Launcher` method, a stored flag or "since" field, a setting for 30 minutes, a notification, a history of states, the orchestrator line's new words.
