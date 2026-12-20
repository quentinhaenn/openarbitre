# Review — ST-199: `line_map` and fixture `F-AB04`

Phase 8, branch `story/st-199-line-map` against `origin/main` (6 commits, 22 files). Full zone, frozen contract. Skills invoked: `reviewer`, then `ponytail:ponytail-review`.

## Verdict: APPROVE WITH FIXES

The code follows RG-ST199-1..14. Every boundary I checked holds, I found no panic path, and the contract entry matches RG-14 and the pilot amendments. None of the findings is a blocker. F-1 is one missing property test (a test-file change for the story session, not the coder). F-2 to F-4 are bookkeeping. T-6, the pilot's signature, is still owed before merge.

## Checks run (reviewer, `CARGO_TARGET_DIR=target-b`)

| Check | Result |
|---|---|
| `cargo fmt --check` | clean |
| `cargo clippy -p anvil-core --all-targets --all-features -- -D warnings` | clean |
| `cargo nextest run -p anvil-core --all-features --status-level fail` | 377 passed, 0 failed (72 in `tests/line_map.rs`) |
| `cargo test --doc -p anvil-core` | 1 passed (the `LineMap` doc is a `text` block, not run) |
| Files changed after the coder (`git diff --name-only <coder_start>..HEAD`) | `02_specs.md`, `state.json`, `wrong_cases.md`, `line_map.rs`, `docs/contract/ST-199.md`. **No test or fixture file.** For `02_specs.md`, see F-2 |
| `#![no_std]` / dependencies | crate attribute unchanged; `line_map.rs` imports only `alloc::{string::String, vec::Vec}` and `core::str`; no `Cargo.toml` change, so the graph is unchanged |
| Files outside the plan | none (`lib.rs` adds 2 lines, as planned) |
| Fixture `base.rs` | `cmp` with `git show 225e5c23:crates/cli/src/wiring/agents_setup_tests.rs`: identical |
| `git apply --unidiff-zero --check` | h1, h2, main_shift, main_edit, main_delete, main_edit_804: all ok on `base.rs` |
| Fixture really produced by git | I regenerated `main_delete.patch` (`sed 794d`, then `CANON` copied verbatim from the contract) in a scratch repository. It is **byte-identical** to the committed file. `expected.json` matches the hunk headers (shift +3: 797/807; deleting 794 gives h2 803) |
| Own boundary probes | 57 literal cases in a scratch crate outside the repo, all as specified. They cover the RG-5/6 boundaries (adjacent, inside and edge insertions; covered hunks meeting the start or the end of a range; `After{0}` under an insertion at the top and under a rewrite), RG-9 overflow at `u32::MAX` for `Range` and `After`, exact error lines for RG-3 (`-0,2`, `-5,0 +5,0`, `4294967296`, `-1,`, missing `@@`, `@@@`), RG-4 (overlap, same position, touching = valid), a CRLF diff, octal unquoting (`\303\251`), creation and deletion of an empty file with no `---` line (fallback, including a path containing ` b/`), `+++ /dev/null` without `deleted file mode`, header-like lines after the hunks ignored, an a↔b rename swap, and a path prefix (`f` vs `f2`) |
| Own no-panic fuzz | 300 000 diffs built from 29 header and hunk atoms (quoted and broken `diff --git`, `/dev/null`, rename/copy, `@@ -4294967295,4294967295 ...`, `\r`, non-ASCII), 75 726 parsed `Ok`. Each was carried at the `u32::MAX` and 0 extremes: no panic |

## Conformity to the specs

| Rule | Status | Notes |
|---|---|---|
| RG-1 totality, determinism | ✅ | Inspection found no indexing, `unwrap`, `as` or unchecked `+`/`-`. Arithmetic uses `saturating_*` on `u64` widened from `u32`, `checked_add` on `i64`, and `u32::try_from` back. No clock, no I/O |
| RG-2 layout, paths, 2.a fallback, 2.b binary | ✅ | Tab cut, C-unquote (octal checked by `from_str_radix`, UTF-8 checked), quoted and plain fallback (split at `" "` is safe: an unescaped `"` cannot occur inside a quoted half). See F-2 for the `@@` wording |
| RG-3 hunk grammar | ✅ | Probed above |
| RG-4 order | ✅ | `h.pos() <= p.pos() \|\| h.pos() < p.pos()+B1`, exactly the rule |
| RG-5 Range carry | ✅ | Before, after and touch match the formal rule case by case |
| RG-6 After carry | ✅ | Same |
| RG-7 identity | ✅ | Mode-only is identity; binary is gone |
| RG-8 rename, delete, create, copy, duplicate | ✅ | The creation check runs before section selection, so a copy destination, a typechange and a rename target are `Unmapped`. The copy source has no old path, so its hunks never apply to it |
| RG-9 bounds | ✅ | A carried `Range` can never reach 0: earlier hunks are disjoint and lie before `s`, so their total deletion is at most `s-1`. No guard is needed |
| RG-10 no panic + model | ⚠️ partial | F-1 |
| RG-11 purity, `no_std`, doc | ✅ | |
| RG-12 fixture | ✅ | Real git output, as verified above; `expected.json` agrees |
| RG-13 contract entry | ✅ | Add-only. F-3 is one omission |
| RG-14 canonical command, duties | ✅ | The command is byte-identical in the specs and the contract. RB-B6's own flags are all present (`decision-diff/03-requirements.md` l.31), plus the protections. Duties 1–5 are present: renames enabled; rename makes the old path and the new path `Unmapped`; copy keeps the source by identity and gives the destination `Unmapped`; a binary file is `Unmapped`; the anchor path is the old path; duty 5 (S-A1, pure Gen→Full rename, `added_lines` not replaced mechanically) |

## Conformity to the plan

| Task | Status | Notes |
|---|---|---|
| T-1 skeleton, fixture, red tests | ✅ | 72 tests |
| T-2 parser / T-3 carry (fresh coder) | ✅ code, ⚠️ state | Code is in `line_map.rs` only. `state.json` still shows them `todo` (F-4) |
| T-4 contract and doc | ✅ | F-3, F-5 |
| T-5 checks and wrong cases | ✅ | 6 breaks, each made a test red. F-6 |
| T-6 pilot stop | pending | Hard stop before merge |

## Findings

### F-1 [major] RG-10's structured no-panic property is not tested
- **Ref:** RG-ST199-10 ("over arbitrary `String` **and over generated diffs made of valid and mutated header lines**"), RG-1.
- **File:** `crates/core/tests/line_map.rs:545`.
- **Evidence:** `arbitrary_text_never_panics` draws arbitrary `String`s. These almost never contain a `diff --git ` line, so `parse` is `Ok` only for blank input and `carry` never reaches a section. The property is close to vacuous. The second proptest uses only valid, ordered hunks. Hand-written error tests cover many malformed lines, but there is no generated mix of headers.
- **Mitigation already in place:** the code is panic-free by inspection, and my 300k-case structured fuzz (above) found nothing.
- **Action:** the story session (not the coder, since this is a test file) adds one proptest. It picks 0..10 lines from a fixed alphabet of header and hunk atoms (including quoted, broken and `u32::MAX` variants), calls `parse`, then `carry` at the extremes. About 12 lines.

### F-2 [minor] The coder amended the specs and filed it as a pilot amendment
- **File:** `02_specs.md` l.246, item 5 under "Pilot amendments 2026-12-20 (binding)".
- **Evidence:** the story-session test at `tests/line_map.rs:162` expects `@@@ -1 -1 +1 @@@` to be `BadHunk`. RG-2's formal text says only `@@ ` lines (with a space) open hunks, so before the first hunk a `@@@` line would be an ignored header line. RG-3 already lists "combined `@@@`" as `BadHunk`, so the test and RG-3 agree and RG-2 was the loose text. Under `tests-first-coder.md` the coder should have reported the conflict, not ruled on it. The amendment is also attributed to the pilot, who did not make it.
- **Action:** move item 5 to "Fixes to the story text" (attribution: coder, T-2), or let the pilot ratify it at T-6. Also edit RG-2's formal sentence (`@@ ` → `@@`) so the rule text and the code agree. The behaviour itself is right and already in the contract ("Rules in short").

### F-3 [minor] The contract entry's API block omits `pub struct LineMap`
- **File:** `docs/contract/ST-199.md`, "API".
- **Evidence:** the block lists the `impl LineMap` methods but not the type declaration and its derives (`Debug, Clone`). Spec l.32 lists them. The derives are part of the frozen surface: removing `Clone` later breaks consumers.
- **Action:** add `pub struct LineMap { /* private */ }   // Debug, Clone`.

### F-4 [minor] `state.json` is stale
- **Evidence:** `T-2`/`T-3` are `todo`, with no `started`/`at`. `5_plan` is `to_validate`, although the pilot validated the wave-0 plans. `7_implementation` is `pending`, `current_phase` is 6, and `8_review` is `pending`.
- **Action:** set T-2/T-3 to `done` with times, `5_plan` to `done`, `7_implementation` to `done`, `8_review` to `done` (this file), and `current_phase` to 8. Do this in the merging PR, as `AGENTS.md` requires.

### F-5 [nit] "The new path only for a created file (`After{0}`)" reads like a use that gives nothing
- **File:** `docs/contract/ST-199.md` duty 2; spec glossary l.19.
- **Evidence:** RG-8 rule 1 makes every carry on a created path `Unmapped`, `After{0}` included. The sentence suggests a consumer can carry something there.
- **Action:** rephrase to "a created file has no base anchor: any anchor on its path is `Unmapped`".

### F-6 [nit] The wrong-case list skips one break the plan asked for
- **File:** `wrong_cases.md`.
- **Evidence:** the T-2 break "accept `@@ -0,2 +1 @@`" was not tried. For break (f), the plan required "the fixture test must fail", but the row names a copy test as the first failure.
- **Action:** try the `-0,2` break and name the fixture test in (f), or say in the PR body why not. (`bad_hunk_headers_carry_their_line` already holds `@@ -0,2 +1 @@`, so the break would go red; this is a record gap only.)

## Ponytail review (over-engineering)

- `line_map.rs:L83,271-272`: delete: `Builder.in_hunks` is always `!hunks.is_empty()`. Use `else if b.hunks.is_empty()` instead (−2 lines).
- `line_map.rs:L308-313`: shrink: for `After`, `lo == hi`, so the `(false,false)` arm equals `(true,false)`. Match on `ins` for covered hunks, `(last < lo, first > hi)` (−1 line). Optional.
- `tests/fixtures/ab04/base.rs` (2349 lines): kept. The pilot already chose this (Q-3), and it is justified because consumers run `git apply --unidiff-zero` on it. A 20-line synthetic base is the reversible alternative.
- Nothing else: no trait, no builder in the public API, no new dependency, no `Display`/serde, private `Hunk`/`Section`, no `CANON` const. The helpers (`unquote`, `side`, `fallback_path`, `span`, `digits`, `hunk`, `header`) each have one job and one or two callers.

net: −3 lines possible.

## For the pilot at signature (T-6)

1. **Public API, frozen at merge:** `Anchor {Range{start,end}, After{line}}`, `Carried {Mapped(Anchor), Unmapped}`, and `LineMapError {BadHeader{line}, BadHunk{line}, HunkOrder{line}, BadAnchor, Overflow}`, all deriving `Debug, Clone, Copy, PartialEq, Eq, Hash`. Plus `LineMap` (`Debug, Clone`), `LineMap::parse(&str)` and `LineMap::carry(&self, &str, Anchor)`. Root re-export `pub use line_map::*`: these names enter the `anvil_core` namespace.
2. **Contract entry** `docs/contract/ST-199.md`: CANON, which is RB-B6's flags plus config pins with renames enabled; duties 1–5, including duty 5 for S-A1; the amendment rule A×B. Read F-3 and F-5 first.
3. **Pending-pilot choices taken as recommended**, all reversible until merge and frozen after:
   - Q-2: an adjacent insertion does not touch a `Range`; a hunk at `n+1` does not touch `After{n}`; `After{0}` survives a whole-file rewrite.
   - Q-3: full `base.rs` copy.
   - Git format only: a plain `---`/`+++` diff is `BadHeader`.
   - A path in two sections, or a typechange, is `Unmapped`, never an error.
   - No `CANON` `pub const`.
4. **Ratify or move** the RG-2 `@@` amendment (F-2).
5. Merge only after F-1 to F-4 are fixed. F-5 and F-6 at the author's choice.

## Fixes

| Finding | What changed |
|---|---|
| F-1 | `tests/line_map.rs`: `generated_diffs_never_panic` over a 34-atom alphabet (valid, quoted, broken, `u32::MAX` variants; 0..10 lines), `parse` then `carry` at the extremes. Break tried: unwrapping the `u32` conversion in `carry` failed it (3 runs of 3); reverted. No proptest-regressions file kept |
| F-2 | `02_specs.md`: the `@@` item left "Pilot amendments (binding)" for a new list "Story-session amendments, pending pilot ratification at T-6" (attributed to the coder); RG-2's own sentence now says any line starting `@@` is a hunk line |
| F-3 | `docs/contract/ST-199.md`: API block now declares `#[derive(Debug, Clone)] pub struct LineMap` |
| F-4 | `state.json`: T-2, T-3 done with times; `5_plan`, `7_implementation`, `8_review` done (`07_review.md`); `current_phase` 8; T-6 still todo |
| F-5 | Contract duty 2 and spec glossary: "a created file has no base anchor: any anchor on its path is `Unmapped`, `After{0}` included" |
| F-6 | `wrong_cases.md`: (g) accepting `@@ -0,2 +1 @@` turns `bad_hunk_headers_carry_their_line` red; (f) now names fixture tests; (h) added |
| Ponytail | `line_map.rs`: `Builder.in_hunks` removed (`b.hunks.is_empty()`), the `(false,false)` arm merged into `(_, false)` |
