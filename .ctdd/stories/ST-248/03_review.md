# ST-248 — phase 8_review — independent review of the full diff `499cd43a..1aa0610d`

Session: independent reviewer (mandate E), worktree `st-248-review`, branch
`story/st-248-shown-extraction`. **Static only**: no Cargo command, no compilation, no test
execution (AGENTS.md verification policy B — no repeated verification; the code phase already
ran the suites green on this exact tree). Every proof below is a file:line read, a grep, or a
git command output reproduced in this document.

Setup verified at session start: `git fetch origin` then `origin/main` = `499cd43a` ✓; previous
worktree `st-248-code` clean (`status --porcelain` empty) and fully pushed (HEAD =
`1aa0610dc316354c70167c235c4448e0560e40c2` = `origin/story/st-248-shown-extraction`) ✓; removed,
then `st-248-review` added at `1aa0610d` — tip had **not** advanced ✓. Reviewed diff:
`499cd43a..1aa0610d` (tip = seal `efb8b078` + code `01192d94` + validation records).

## Verdict

**PASS** — all 9 checklist items green, AC-1..AC-7 satisfied (AC-7's PR-body sub-criterion
pending at merge time by construction, recorded as minor finding F-1). Findings: 3, all
**minor** → deferred per the pilot rule of 2026-12-29 (findings below medium are ignored for
now). No critical, no major, no medium finding. Nothing was modified in code or tests.

## Checklist

### 1. Behavior strictly preserved — PASS

- Kernel byte-identity: `git show 499cd43a:crates/cli/src/wiring/agents_shown.rs | sed -n '10,59p'`
  (base kernel: `SILENT_MS`, `Shown`+`as_str`, `Ask`, `shown()`) compared against
  `sed -n '6,55p' crates/agents/src/shown.rs` after normalizing only the visibility keywords
  (`pub(super) ` / `pub ` stripped on both sides): `diff` empty, 50 lines each →
  **byte-identical modulo visibility**. Only the visibility changed, per T-vis:
  `crates/agents/src/shown.rs:7` (`const SILENT_MS`, private), `:10` (`pub enum Shown`),
  `:22` (`pub fn as_str`), `:38` (`pub enum Ask`), `:44` (`pub fn shown`); derives verbatim
  (`Shown`: Debug, Clone, Copy, PartialEq, Eq at `:9`; `Ask`: + PartialOrd, Ord at `:37`);
  all `as_str` match arms and all `shown()` match arms identical, including the threshold arm
  `:51` `(State::Active, None) if age_ms.is_some_and(|a| a > SILENT_MS) => Shown::Silent`.
- `asks()` untouched: `crates/cli/src/wiring/agents_shown.rs:11` — appears in
  `git diff 499cd43a..HEAD -- crates/cli/src/wiring/agents_shown.rs` only as context lines
  (no `+`/`-` inside its body); its body verified byte-verbatim vs base (see item 2 proof).
- `crates/cli/src/wiring/agents_session.rs` **not in the diff**
  (`git diff --name-only 499cd43a..HEAD | grep agents_session` → empty); its line 41 import
  `use super::shown::{Shown, asks, shown};` (`crates/cli/src/wiring/agents_session.rs:41`)
  is intact and keeps compiling through the `pub(super)` re-export (mechanism per DA H4:
  `mod shown;` is private in `modules::agents`, so a `pub(super) use` in
  `modules::agents::shown` is visible to all descendants of `modules::agents`).

### 2. No assertion modified since the seal — PASS

- SHA-256 recomputed at HEAD with the seal commands:
  - `sed -n '/\[cfg(test)\]/,$p' crates/agents/src/shown.rs | shasum -a 256` →
    `70382de631b3a3cc041ca8cf1e7518338e747bd989bc93ae227c37592f9d13fa` — byte-identical to the
    fingerprint recorded in `state.json` phase `6_skeleton`.note ✓
  - `sed -n '/\[cfg(test)\]/,$p' crates/cli/src/wiring/agents_shown.rs | shasum -a 256` →
    `6b411388b887cf5cc8ac00ef9568049c5189dce962d72e6d399a37ad85530bef` — byte-identical ✓
- `git diff --name-only efb8b078..HEAD` → exactly `.ctdd/stories/ST-248/state.json`,
  `crates/agents/src/shown.rs`, `crates/cli/src/wiring/agents_shown.rs` — **no dedicated test
  file** (`agents_shown_tests.rs`, `agents_wake_tests.rs`, `agents_session.rs`,
  `crates/*/tests/**` all absent). Since the hashed block runs from `#[cfg(test)]` to EOF,
  byte-identical hashes prove the sealed test blocks are untouched; the code-phase changes are
  strictly above the block (implementation in `shown.rs`, kernel removal + re-export +
  import removal in wiring).
- Stronger, base-to-HEAD proof (the seal only covers changes *since* the seal): each test
  function extracted from base `499cd43a` wiring and from HEAD and compared byte-for-byte —
  `each_row_gives_its_word`, `an_ended_session_shows_no_wait_even_with_an_ask`,
  `the_word_is_a_pure_function_in_the_closed_list` (proptest), 
  `asks_by_form_and_only_when_verified_pending_and_named`,
  `two_asks_of_one_session_give_the_answer_whatever_the_order`, the `fact()` helper and the
  `ALL` constant: **all VERBATIM**. The full line-multiset diff of the base test block vs the
  two HEAD test blocks shows only the structural duplication of the `#[cfg(test)] mod tests {`
  wrapper (4 lines: second `#[cfg(test)]`, `mod tests {`, `use super::*;`, `}`) — every content
  line present with an identical multiset; the assertion-line multiset is identical.

### 3. Minimal visibility — PASS

- `SILENT_MS` private: `crates/agents/src/shown.rs:7` `const SILENT_MS: u64 = 1_800_000;`
  (no `pub`); referenced only inside `shown.rs` (`:51` in `shown()`, `:126` in the proptest) —
  repo-wide grep: no reference outside `crates/agents/src/shown.rs`.
- Re-export list exactly `{Ask, Shown, shown}`:
  `crates/cli/src/wiring/agents_shown.rs:8` `pub(super) use anvil_agents::shown::{Ask, Shown, shown};`
  — the only `anvil_agents::shown` reference in `crates/cli/src/` (grep); `SILENT_MS` not
  re-exported. All three re-exported names are consumed (`Ask` by `asks()`'s signature
  `wiring/agents_shown.rs:11`; `Shown` and `shown` by `agents_session.rs:41`) — minimal-sufficient.

### 4. Scope — PASS

`git diff --name-only 499cd43a..HEAD` lists exactly:
`.ctdd/stories/ST-248/01_sheet.md`, `.ctdd/stories/ST-248/02_da.md`,
`.ctdd/stories/ST-248/state.json`, `.ctdd/stories/ST-248/zones.toml`,
`crates/agents/src/lib.rs`, `crates/agents/src/shown.rs`,
`crates/cli/src/wiring/agents_shown.rs` — i.e. only the three code files plus
`.ctdd/stories/ST-248/**`. **No `Cargo.toml` anywhere in the diff** (grep → empty). The
`lib.rs` change is exactly one line: `+pub mod shown;` between `pub mod sheet;` (`:35`) and
`pub mod story;` (`:37`) — `crates/agents/src/lib.rs:36`.

### 5. Zones honest — PASS

- `.ctdd/stories/ST-248/zones.toml` declares `Full = ["crates/agents/src/lib.rs",
  "crates/agents/src/shown.rs"]` (lines 9-12) with a header comment stating the actual
  `docs/ci.md` rule (amendment A-4).
- Rule verified at `docs/ci.md:34`: "All declarations of all stories are read. A file's zone is
  the strictest that covers it (`Full > Std > Gen`); an uncovered file gets `Full`."
- `crates/cli/src/wiring/agents_shown.rs`: only declaration repo-wide is **Std** in
  `.ctdd/stories/ST-70/zones.toml:7`; ST-248 does not list it → keeps Std ✓ (strictest
  covering = Std; not listing it in ST-248 does not raise it).
- `crates/agents/src/lib.rs`: declared Std by ST-196/ST-60/ST-78 and **Full** by ST-217
  (`.ctdd/stories/ST-217/zones.toml:12`) and ST-248 → strictest covering = Full; ST-248
  declaring Full is honest, no downgrade ✓.
- `crates/agents/src/shown.rs`: new file, uncovered except by ST-248's explicit Full ✓.

### 6. state.json at HEAD — PASS

- Valid JSON (`python3 -m json.tool` ✓); phase keys all numbered (`4_plan`, `5_da`,
  `6_skeleton`, `7_implementation`, `8_review`) → readable per `read_state`
  (`crates/cli/src/wiring/agents_progress.rs:157-213`; all-unnumbered would be `None`).
- Words per `docs/contract/ST-233.md`: phase status words used = `validated` (with
  `"by": "pilot"` → served `validated`), `todo`; task status words = `done`, `todo`
  (all accepted by `TaskStatus::parse`, `crates/agents/src/work.rs:25-37`:
  `todo`/`in_progress`/`done`/`blocked`).
- Simulation of `read_state`/`step_of`/`open_step`/`row` (logic transcribed from
  `agents_progress.rs:157-330`) on the **HEAD** state: readable; steps served in order
  `plan(validated) → da(validated) → skeleton(validated) → implementation(validated) →
  review(in_progress)` (status `todo` + `current_phase = "8_review"` → `in_progress` per
  `step_of`); served **current = `review`** (first open step per `row`, `open_step` accepts
  `closed|in_progress|to_validate|unknown`); `waiting` badge empty (gate `plan` is not
  `to_validate` — the O-1 observation from the DA, not a blocker). Tasks served:
  T-1/T-2/T-3 `done`, T-4 `todo`.

### 7. Commit hygiene — PASS

`git log 499cd43a..HEAD`: 11 commits (`e165b58c` sheet → `1aa0610d` validation record), all
authored by Quentin Haenn, clear conventional messages (`docs(ST-248): …`, `feat(ST-248): …`,
`chore(ST-248): seal …`, `code(ST-248): …`). Trailer scan over all commit bodies
(`grep -iE "co-authored-by|generated with|chatgpt|claude|anthropic|copilot|ai-assisted"`):
**no AI/attribution trailer found**. Seal commit `efb8b078` ("chore(ST-248): seal the skeleton
commit bfb909a0 (T-seal)") is distinct from skeleton commit
`bfb909a0a666ca0c251681bf425efbbf32e79c63` and both are ancestors of HEAD in the correct order
(`git merge-base --is-ancestor` checks pass) — the two-commit seal of RG-ST-248-7 holds.

### 8. Wrong-case proof and test results — as REPORTED (not re-run); artifacts consistent — PASS

Reported by the code phase (commit `01192d94` body and `state.json` `7_implementation`.note):
3 + 2 + 11 + agents_session (26) green; clippy (`-D warnings` on the touched targets) and
`cargo fmt --check` clean; wrong case tried on `shown()` then reverted (2 failed then 3
passed); seal re-verified byte-identical. Per AGENTS.md policy B these were **not** re-run
here. Static consistency checks of the committed artifacts:

- No `todo!()`/`unimplemented!()` left in `crates/agents/src/shown.rs`,
  `crates/cli/src/wiring/agents_shown.rs`, `crates/agents/src/lib.rs` (grep → none) — the
  skeleton bodies were replaced.
- Threshold condition is `a > SILENT_MS` (strictly greater):
  `crates/agents/src/shown.rs:51` (and `:126` in the proptest) — identical to base.
- Counts at HEAD (static grep): `shown.rs` = 3 test functions (2 `#[test]` + 1 inside the
  `proptest!` block, `:73`, `:103`, `:115-117`); wiring `agents_shown.rs` = 2 `#[test]`
  (`:45`, `:65`) + `fact()` (`:32`); `agents_shown_tests.rs` = 11 `#[test]`, mounted at
  `agents_wake_tests.rs:1380-1381`; `crates/cli/tests/agents_session.rs` = 25 `#[test]` lines
  + 1 `#[test]` in the mounted `support::conformance`
  (`crates/cli/tests/support/conformance.rs:137`, mounted via `support/mod.rs` `pub mod
  conformance;`) = **26 tests in the program** — this reconciles the DA's "25 `#[test]` lines
  at base" (T-cmd) with the code phase's reported "agents_session 26 green": consistent, not
  a discrepancy.
- Dedicated test files unchanged since base: `git diff --name-only 499cd43a..HEAD --
  crates/cli/src/wiring/agents_shown_tests.rs crates/cli/src/wiring/agents_wake_tests.rs
  crates/cli/tests/ crates/agents/tests/` → empty (0 files).

### 9. Acceptance criteria AC-1..AC-7 — verdicts

- **AC-1** (behavior of `agents.session.list` identical on existing fixtures and tests) —
  **PASS**. Statically proven: kernel byte-identical modulo visibility (item 1); the only
  behavioral consumer `agents_session.rs` and the 11 integration tests untouched (item 2/8);
  dynamic results as reported (3+2+11+26 green), not re-run per policy B.
- **AC-2** (no test assertion modified anywhere; CLI integration tests stay in the CLI layer,
  untouched, with their `W` harness) — **PASS**. All 5 test functions + `fact()` + `ALL`
  byte-verbatim vs base; both seal fingerprints byte-identical at HEAD; no test file in
  `git diff --name-only efb8b078..HEAD` nor in `499cd43a..HEAD` under `crates/*/tests/` or
  `agents_shown_tests.rs`/`agents_wake_tests.rs` (items 2, 8).
- **AC-3** (moved pure tests inline in `crates/agents/src/shown.rs` with auxiliary constants
  and imports, sealed at skeleton by content hash in a distinct seal commit) — **PASS**.
  Inline tests mod at `crates/agents/src/shown.rs:57-130` with `use proptest::prelude::*;`)
  (`:59`), `use super::*;` (`:61`), `ALL` (`:63-70`), the 3 tests (`:73`, `:103`, `:115`);
  seal commit `efb8b078` distinct from skeleton `bfb909a0`, fingerprints recorded in
  `state.json` `6_skeleton`.note and recomputed byte-identical at HEAD (items 2, 7).
- **AC-4** (exposed API minimal: `Shown`, `Ask`, `shown`, `Shown::as_str` public; `SILENT_MS`
  private) — **PASS** (`crates/agents/src/shown.rs:10`, `:22`, `:38`, `:44` pub; `:7`
  private; re-export exactly `{Ask, Shown, shown}`, item 3).
- **AC-5** (no `Cargo.toml` change, no new dependency; `proptest` already a dev-dependency;
  `autotests = false` so no new file under `tests/`) — **PASS**: no `Cargo.toml` in the diff
  (item 4); `crates/agents/Cargo.toml:14` `proptest = { workspace = true }` (pre-existing,
  unchanged) and `:7` `autotests = false`; no new file under any `tests/` directory in the
  diff.
- **AC-6** (zones declared honestly (Full); full cycle applies; no artificial downgrade) —
  **PASS** (item 5: Full declared for `lib.rs` and `shown.rs`; wiring keeps its ST-70 Std;
  strictest-covering rule of `docs/ci.md:34` verified).
- **AC-7** (verification proportionate and not repeated; PR body names the tree) — **PASS**
  with one pending sub-criterion. Proportionate: targeted runs only (3 moved + 2 kept + 11
  integration + the `agents_session` consumer program + clippy/fmt on touched targets), as
  reported; not repeated: this review runs no Cargo (policy B). PR body: **no PR exists yet**
  for `story/st-248-shown-extraction` (`gh pr list --head story/st-248-shown-extraction
  --state all` → `[]`), so the "PR body names the tree" sub-criterion is dischargeable only at
  PR creation (merge time) — recorded as minor finding F-1. For the pilot's use: tree of the
  reviewed HEAD `1aa0610d` = `2a4f3fe18a8fef1d0fe9fcb359a0ff98c102afc4`
  (`git rev-parse HEAD^{tree}`); the merge-candidate tree will differ once this review commit
  lands, and the PR body must name the tree its checks actually passed on.

Rules RG-ST-248-1..10 cross-checked: RG-1 (verbatim move, `use crate::session::State;` at
`shown.rs:4`, only dependency) ✓; RG-2 (`asks()` + `RequestFact` stay in wiring —
`wiring/agents_shown.rs:11`, `crates/cli/src/wiring/agents.rs:1239`, `agents.rs` not in diff) ✓;
RG-3 (`agents_session.rs` unmodified, re-export keeps its `:41` import, `SILENT_MS` not
re-exported) ✓; RG-4 (3 pure tests + `ALL` + proptest import moved inline, 2 `asks()` tests +
`fact()` stay — import adaptation R-4/R-7 visible in the wiring diff) ✓; RG-5 (11 integration
tests + mount untouched) ✓; RG-6 (no behavior change, no invented requirement; red came from
`todo!()` at skeleton, now replaced) ✓; RG-7 (two-commit content seal, both controls
re-verified) ✓; RG-8 (no `Cargo.toml`, tests inline in `src/`) ✓; RG-9 (targeted verification
only, machine rules respected — see Measures) ✓; RG-10 (this review: static only) ✓.

## Findings

Pilot rule 2026-12-29: findings below medium are ignored for now → all findings below are
**minor / deferred**. No critical, major or medium finding.

- **F-1 (minor, deferred)** — AC-7's "PR body names the tree" sub-criterion is not yet
  verifiable: no PR exists for the branch (`gh pr list --head story/st-248-shown-extraction
  --state all` → `[]`). Proof: command output above; sheet `01_sheet.md` AC-7. Action for the
  pilot at PR creation: name `git rev-parse HEAD^{tree}` of the merge candidate in the PR body.
- **F-2 (minor, deferred)** — leftover worktree `st-248-prep` (detached HEAD `9b7228a2`)
  from the prep phase is still registered. Proof: `git worktree list` output (Machines
  section). Hygiene only; outside this review's mandate to remove (the setup removed only
  `st-248-code`).
- **F-3 (minor, deferred, self-reported process deviation)** — during checklist item 1 this
  reviewer briefly wrote fixed-name scratch files in the shared `/tmp`
  (`/tmp/st248_base_kernel.txt`, `/tmp/st248_new_kernel.txt`), contrary to AGENTS.md:44
  ("never under a fixed name in the shared `/tmp`"); they were removed in the same command
  and all later scratch lived inside the review worktree (and was cleaned). No effect on the
  reviewed tree; recorded for transparency.

## Measures

- Duration: ~5 min wall clock per the machine clock (session start 2026-12-29T12:05+01:00 —
  fetch + base verification; submit 2026-12-29T12:09+01:00), single session, no interruption.
- Files/lines written: `.ctdd/stories/ST-248/03_review.md` (new, this document) +
  `.ctdd/stories/ST-248/state.json` (T-4 `in_progress` at start in the working tree, then
  submit state: T-4 `done`, `8_review` → `to_validate` with the submit note appended — all
  existing notes preserved verbatim). Diff scope of the review commit:
  `.ctdd/stories/ST-248/**` only. No code or test file touched.
- Machine state at review: no `cargo-nextest` running (`pgrep -x cargo-nextest` → exit 1);
  **4 worktrees hold a `target/` outside the main checkout** (limit 6, AGENTS.md policy D) —
  within limit; 29 worktrees registered in total; this review worktree created **no**
  `target/` (no Cargo run); `st-248-code` removed per setup, `st-248-prep` still present
  (F-2). One heavy-suite rule never engaged (no suite run).
- Verifications not run (policy B, reported as not run, never as passed): all Cargo
  commands, all test suites, clippy, fmt — the code phase's green results on this exact tree
  (`1aa0610d`) are taken as reported.

## Exit state

- `03_review.md` (this document) + `state.json` (T-4 `done`, `8_review` `to_validate`,
  `current_phase` stays `8_review`) committed in ONE commit on
  `story/st-248-shown-extraction` and pushed with the explicit refspec
  `HEAD:refs/heads/story/st-248-shown-extraction`. **Awaiting pilot validation** — stop here.
