# Implementation plan — ST-199: `line_map` and fixture `F-AB04`

## Traceability
- Inputs: `01_story.md` (AC-1..14), `02_specs.md` (RG-ST199-1..14, v3 with the pilot amendments of 2026-12-20), `03_archi.md`, `05_da_review.md` (O-1..O-11 folded, "Disposition"). Pending-pilot choices (Q-1..Q-4 and the list at the end of `02_specs.md`) are taken as the specs chose them.
- Zones: `zones.toml` declares `Full = ["crates/core/src/line_map.rs"]`; tests and fixtures are `Full` by omission (`Gen` is forbidden under `crates/core/`, checked in `scripts/lib/mutation.py`).
- Delivery: **one PR**, branch of worktree `st-199`, merge commit (never squash). Local checks before push: `cargo fmt --check`, `cargo clippy -p anvil-core --all-targets --all-features -- -D warnings`, `cargo nextest run -p anvil-core --all-features --status-level fail`, `cargo test --doc -p anvil-core`, `make graph`; then `anvil diff summarize`. Mutation suspended (v4.1); boundary tests written anyway, plus the manual "wrong case tried" in T-5.
- **Mandatory stop (T-6, `execution.md` §2 stop 1, O-6):** this unit changes a `Full` zone (a new file in `crates/core`), the frozen `crates/core` contract and `docs/contract/ST-199.md`. The unit stops before merge (hard stop, pilot's signature, reconfirmed 2026-12-20): the orchestrator shows the pilot the final public API and the contract entry and merges only on the pilot's own sign-off, wave delegation or a validated batch notwithstanding.

## Tests first, then a fresh coder (`docs/decisions/tests-first-coder.md`)
- T-1 is done by the story session: skeleton, fixture, red tests, all of them (including every fixture test). The placeholder makes the tests compile and **fail**: `LineMap::parse` returns `Err(LineMapError::Overflow)` and `LineMap::carry` returns `Err(LineMapError::Overflow)` (documented placeholder, no logic, no `todo!`); no test expects `Overflow` from `parse`, so no test passes by accident. T-1 lists in its report the tests that are green on the placeholder (expected: only the arbitrary-`String` no-panic proptest, vacuous until `parse` succeeds) and checks every other test is red.
- T-2 and T-3 are done by a **fresh mechanical coder** who makes the red tests green **without touching a test or a fixture file**; a test judged wrong is reported, not changed.
- The dispatching session runs `git diff --name-only <start>..HEAD` on return of T-2/T-3: only `crates/core/src/line_map.rs` may differ. T-4 edits docs only; no test file is edited after the coder.

## Tasks

### T-1 Skeleton, fixture and red tests (story session)
- **Rules:** RG-1..14 (tests for all; fixture RG-12), AC-1..14.
- **Files:** `crates/core/src/line_map.rs` (types `Anchor`, `Carried`, `LineMapError`, `LineMap` with derives, placeholder `parse`/`carry`), `crates/core/src/lib.rs` (`mod line_map;` and `pub use line_map::*;` between `item` and `merge`), `crates/core/tests/line_map.rs`, `crates/core/tests/fixtures/ab04/{base.rs,h1.patch,h2.patch,main_shift.patch,main_edit.patch,main_delete.patch,main_edit_804.patch,paths.patch,renames.patch,expected.json}`.
- **Reuse:** `hlc.rs` / `error.rs` layout for the module; `crates/agents/tests/claude_code.rs` fixture loading (`CARGO_MANIFEST_DIR`); `serde_json` and `proptest` already dev-dependencies. `base.rs` = `git show 225e5c23:crates/cli/src/wiring/agents_setup_tests.rs` verbatim, 2349 lines, then `cargo fmt --check` to confirm it is not touched. `expected.json` is written first (RG-12). **The patches are generated, not written**: scratch repository and the `CANON` command of RG-14, per the generation list of RG-12 (`renames.patch` from its own scratch repository: the rename cases are real git output, never written by hand; scratch under `$CLAUDE_JOB_DIR/tmp`, never a fixed `/tmp` name); then `git apply --unidiff-zero --check` of each patch on `base.rs`, result in the PR body. The copy (hand-fed, defence in depth) and typechange literals in tests are verbatim real git output, full text with the `similarity index` and `index` lines (`--find-copies-harder` with `diff.renames=copies`, a file turned symlink); the rename literals (pure 100% with no hunk, rename with edits, rename then edit, path with a space, quoted path) and the binary, mode-only and quoted empty-file deletion sections come from `renames.patch`. Its scratch repository gives every base file distinct contents (RG-12 list, R-5) and a committed `.gitattributes` (`bin.rs -diff`) for the binary case (R-1).
- **Tests:** one `#[test]` per case of the matrix and per example of RG-5..9 (literal diffs and anchors, git's real `+C`: `+12,0`, `+791,0`), error tests with exact line numbers (`BadHeader`, `BadHunk` incl. above `u32::MAX`, `HunkOrder` incl. touching = valid, `BadAnchor`, `Overflow`), real-git shapes (copy source identity and destination `Unmapped`, typechange, rename old and new path `Unmapped` incl. a pure rename with no hunk, an anchor far from the rename's hunk and a quoted pure rename, binary section `Unmapped`, mode-only identity, quoted empty-file deletion `Unmapped` (diff --git fallback with quoted halves), `carry` of old and new path of a rename with edits (R-2), quoted path, path with a space), a parse test for `similarity index`, `dissimilarity index`, `rename from|to`, `copy from|to` lines, two proptests (RG-10; the model computes `Σd` from literal-built hunks), fixture tests a-f (RG-12; five scenarios incl. `main_delete` and `main_edit_804`; no test compares two literals).
- **Done when:** crate compiles, clippy clean on tests, every test red on the placeholder except the one listed, fixture byte-equal to the commit, `git apply` check done.
- **Wrong case:** none here (red state is the proof).

### T-2 Parser and validation (fresh coder)
- **Rules:** RG-1, 2, 3, 4, 9 (anchor check), 11; AC-1, 7 (parse side), 8, 14.
- **Files:** `crates/core/src/line_map.rs` only.
- **Reuse:** `str::split('\n')`, `strip_prefix`, `trim_end_matches('\r')`, `u32::from_str` (digits-only check first); no new dependency, `alloc::{string::String, vec::Vec}` only. Private `Hunk`, `Section`, `path_of`, `unquote`, `hunk` as in `03_archi.md`. Path rule of RG-2 (tab cut, C-unquote, `copy from` / `new file mode` give no old path, `diff --git` fallback only without a `---` line, plain or two C-quoted halves: RG-2.a; `Binary files ` / `GIT binary patch` set `gone`: RG-2.b). No indexing, `unwrap`, `as` casts on diff numbers; two short `ponytail:` comments (body unchecked, `+C` unchecked).
- **Wrong case to break:** accept `@@ -0,2 +1 @@` or drop the `P(h2) >= P(h1) + B1` check (touching hunks must stay valid, overlapping ones `HunkOrder`); tests must go red.

### T-3 Carry algorithm (fresh coder)
- **Rules:** RG-5, 6, 7, 8, 9 (arithmetic); AC-2..7, 9, 10, 14.
- **Files:** `crates/core/src/line_map.rs` only.
- **Reuse:** `Hunk` and `Section` of T-2; one pass over ordered hunks, shift `S` in `i64` with `checked_add`, `u32::try_from` for the result (`Overflow`). Creation check (new path equals `path`, old path does not), section selection (none: identity; two: `Unmapped`; gone: `Unmapped`), then carry.
- **Wrong case to break:** change `a >= e` to `a > e` for an insertion after a `Range` end, or `a == n` to `a < n` in the `After` touch; the boundary tests (insertion after the end line, `-10,0` vs `After 10`) must fail. Also classify the `main_edit` touch as `before`: the fixture test must fail.

### T-4 Contract entry and doc (story session)
- **Rules:** RG-11 (doc), RG-13, RG-14; AC-11, 13.
- **Files:** `docs/contract/ST-199.md` (new, add-only, format of `docs/contract/ST-197.md`: signatures and variants, semantics pointer, fixture dir, the canonical `CANON` command, caller duties 1-5 of RG-14, amendment rule), the one-paragraph doc on `LineMap` in `line_map.rs` (```` ```text ```` block, no failing doctest). **No test file is touched** (O-7). The entry also carries the canonical command exactly as RG-14 (RB-B6's command plus the configuration protections, renames enabled), the rename, copy and binary rules (RG-8, RG-2.b), the anchor path = base (old) path sentence (caller duty 2, R-2) and caller duty 5: A's S-A1 shows that adopting the command makes no file disappear from the zone checks (pure Gen-to-Full rename with no hunk) and does not replace the command of `added_lines` mechanically.
- **Reuse:** `docs/contract/README.md` rules; no `CONTRIBUTING.md`, `glossary.md` or `scripts/` edit; no `pilot_only` file.
- **Wrong case:** none (docs).

### T-5 Local checks and "wrong case tried" (story session)
- **Rules:** RG-1, 10, 11; AC-8, 11.
- **Files:** none kept (breaks are reverted); `state.json` tasks updated.
- **Run:** the five checks of the Delivery list; `make graph` also confirms `#![no_std]` and an unchanged graph.
- **Wrong cases tried (listed in the PR body):** the breaks of T-2 and T-3 (each in `line_map.rs`), plus one in the carry sum (`S` ignoring negative deltas, AC-3 mixed hunks) and one on the path rule (no tab cut: `paths.patch` test must fail). Each must turn a named test red, then be reverted.
- **PR:** draft, ready when done; body states trade-offs (Q-1..Q-4, git-only format, `After` conservatism, `CANON` flags for A and B, renames enabled) and points to `02_specs.md`.

### T-6 Pilot stop before merge (orchestrator, mandatory)
- **Rules:** `execution.md` §2 stop 1.
- **Do:** after T-5 the orchestrator stops, shows the pilot the final public API (`LineMap::parse`, `LineMap::carry`, the three enums) and `docs/contract/ST-199.md`, notes the pending-pilot choices as chosen, and merges only on the pilot's sign-off. Cannot be satisfied by the batch validation of the plan alone.
- **State:** `state.json` task `T-6`, status `todo` until the sign-off, then `done` with the date.
