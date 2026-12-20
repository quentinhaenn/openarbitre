# Architecture frame — ST-199: `line_map` and fixture `F-AB04`

Specs: `02_specs.md` (RG-ST199-1 to 14, v3: devil's advocate and pilot amendments 2026-12-20). Codebase read at `bcf84ac8`. Full cycle: new file in `crates/core` (`Full` by omission), shared contract A x B.

## Codebase scope

| Module | Impact | Action |
|---|---|---|
| `crates/core/src/line_map.rs` | parser + carry, pure | **new** |
| `crates/core/src/lib.rs` | `mod line_map;` between `item` and `merge`; `pub use line_map::*;` same place | 2 lines |
| `crates/core/tests/line_map.rs` | tests of RG-1 to 12 | **new** |
| `crates/core/tests/fixtures/ab04/` | `base.rs`, `h1.patch`, `h2.patch`, `main_shift.patch`, `main_edit.patch`, `main_delete.patch`, `main_edit_804.patch`, `paths.patch`, `renames.patch`, `expected.json` | **new** (data, patches from real git output) |
| `docs/contract/ST-199.md` | contract entry (RG-13) with the canonical command (RG-14) | **new** |
| `crates/core/Cargo.toml` | none: no new dependency, no `[[test]]` entry (the test needs no `sim` feature) | no change |
| `error.rs`, `ActionError` | none: `LineMapError` is a plain enum (variants carry a `usize` line), not an `ActionError`; consumers map it | no change |
| `crates/diff`, `crates/agents` | none. Both already depend on `anvil-core` (`diff`: allowed table lists core; `agents`: `anvil-core` only), so they can call `anvil_core::line_map` later. No edge added, `scripts/lib/graph.py` `ALLOWED` unchanged, `make graph` green | no change |

No new dependency (`alloc` + `core` only; `proptest` and `serde_json` are already dev-dependencies). A new dependency would be a foundation amendment: none needed.

## Existing patterns

| Pattern | Where | Respect |
|---|---|---|
| Small pure module, plain `pub enum`/`fn`, `use alloc::...`, short doc per public item | `hlc.rs`, `error.rs` | Yes |
| `pub use <mod>::*;` alphabetical in `lib.rs`, module private | `lib.rs` | Yes |
| Errors as a plain enum of `Debug, Clone, Copy, PartialEq, Eq` (cf. `ClockExhausted`) | `hlc.rs` | Yes; no `Display`, no `std::error::Error` (core is `no_std`) |
| One integration test file per topic, `use anvil_core::*;` | `crates/core/tests/*.rs` | Yes |
| Fixtures read from `CARGO_MANIFEST_DIR/tests/fixtures/<name>` | `crates/agents/tests/claude_code.rs` | Yes (see Tests) |

## `line_map.rs`

Imports: `alloc::{string::String, vec::Vec}`. Public items exactly as in the specs: `Anchor`, `Carried`, `LineMapError`, `LineMap` with `parse` and `carry`. Everything else private. No free function.

Private structure (about 200 lines):

```
struct Hunk { a: u32, b: u32, d: i64 }              // old start, old count, delta (D - B)
struct Section { old: Option<String>, new: Option<String>, gone: bool, hunks: Vec<Hunk> }
pub struct LineMap { sections: Vec<Section> }

fn path_of(x: &str) -> Option<String>               // `---`/`+++` value: /dev/null -> None, a/ b/ prefix, cut at first tab, C-unquote (RG-2)
fn unquote(s: &str) -> Option<String>               // "..." with \ " 	 
 
 and 3-digit octal, UTF-8 checked
fn hunk(line: &str, n: usize) -> Result<Hunk, LineMapError>   // RG-3: `@@ -A[,B] +C[,D] @@`, numbers digits-only, u32
impl LineMap { pub fn parse(diff) -> Result<LineMap, LineMapError>; pub fn carry(&self, path, anchor) -> Result<Carried, LineMapError> }
fn shift(a: Anchor, hunks: &[Hunk]) -> Result<Carried, LineMapError>   // RG-5, 6
```

`parse` (RG-1 to 4):

1. Split on `
`, `trim_end_matches('\r')` once per line, count lines for the error. State machine "before first section / in header / in hunks". Header lines read by `strip_prefix` (`--- `, `+++ `, `rename from `, `rename to `, `copy from `, `copy to `, `deleted file mode`, `new file mode`; `similarity index ` and `dissimilarity index ` lines are accepted and ignored; a rename section may have no `---`/`+++` line and no hunk); `--- /dev/null` and `+++ /dev/null` give `None`; a `---`/`+++` value without `a/`/`b/`, or a quoted value that does not decode, is `BadHeader{line}`. At section close, the old and new paths follow the rules of RG-2 (copy from or new file: no old path; rename from; `---`; `diff --git a/X b/X` fallback only when there is no `---` line).
2. Each `@@ ` line goes through `hunk()`; order checked against the previous hunk of the section (`P(h2) > P(h1)` and `P(h2) >= P(h1) + B1`, `P = if b > 0 { a } else { a + 1 }`, computed in `u64`/`i64`, no overflow after the `u32` parse): `HunkOrder{line}`. No duplicate-path check at parse (duplicates are `Unmapped` at carry, no O(n^2) scan).

`carry` (RG-8, 9, 5, 6, 7):

1. **Validate the anchor** (RG-9): `BadAnchor`.
2. **Created**: any section with `new == path` and `old != path` gives `Unmapped`.
3. **Select** sections with `old == path` (byte compare): none gives identity; more than one gives `Unmapped`; one with `gone` (rename, delete, binary) gives `Unmapped`; one with no hunk gives identity. The anchor path is the old path (RG-2, R-2). The `diff --git` fallback accepts plain `a/X b/X` and quoted `"a/X" "b/X"` halves (RG-2.a); a `Binary files ` / `GIT binary patch` line sets `gone` (RG-2.b).
4. **Shift** (RG-5/6): one pass over the section's hunks in order; classify as before / after / touch with the exact comparisons of the specs; `S` accumulated as `i64` with `checked_add`; result narrowed by `u32::try_from`, failure is `Overflow`. A touch returns `Unmapped` immediately (hunks ascend, so a touch is found before any later arithmetic could overflow; `Overflow` only if no touch occurs).

A consumer calls `parse` once per diff, then `carry` per anchor; `LineMap` is immutable after `parse`.

Error handling: only `Result<_, LineMapError>`, `?` propagation, no `unwrap`/`expect`/indexing/`as` casts on diff-derived numbers (clippy: add no `#[allow]`). `Unmapped` is a value, not an error. All arithmetic on diff numbers goes through `i64` or `u64` with `checked_*`; covered-line end `a + b - 1` cannot overflow in `i64` from two `u32`.

Comment policy (AGENTS.md): one line "what" + pointer to `.ctdd/stories/ST-199/02_specs.md` per rule; the two `ponytail:` comments of RG-2 and RG-3 (body unchecked, `+C` unchecked) stay, each short. Public items get one short doc; `LineMap` gets the one-paragraph doc of RG-11.

## Tests

`crates/core/tests/line_map.rs`, `use anvil_core::*;`, plain `cargo nextest` (no `sim`: **no** `[[test]]` entry, auto-discovered). `std` is available in integration tests (they link `std` themselves; `anvil_core` stays `no_std`). Layout, one `#[test]` per case of the matrix:

- one test per AC-1..AC-8 example of RG-5 to 9 (literal diffs and literal expected anchors, git's real `+C`; adjacency/boundary cases: `-793` vs Range 794, insertion after end, insertion before start, `After{0}`);
- error tests with the exact line number: `BadHeader{line}`, `BadHunk{line}` (incl. a number above `u32::MAX`), `HunkOrder{line}` (overlap, repeat, descending, touching = valid), `BadAnchor`, `Overflow` (needs a successful parse first);
- real-git shapes (RG-8, RG-2): copy section (source identity, target `Unmapped`), typechange (two sections, `Unmapped`, no error), rename (old and new path `Unmapped`: with edits, pure 100% with no hunk, with a space in the path, a quoted path, all from `renames.patch`), binary section `Unmapped`, mode-only identity, quoted empty-file deletion `Unmapped`, `carry` of the old and the new path of a rename with edits, copy under the canonical command seen as a plain creation (source identity), quoted path, path with a space (tab-terminated);
- two `proptest`s (RG-10): arbitrary `String` never panics (green on the T-1 placeholder by construction, only meaningful once `parse` succeeds, the model property and the Ok-path tests are the red ones); shifted-range model with literal-built hunks;
- fixture tests (RG-12 a to e), all complete in T-1.

Fixture loading: `fn fx(name: &str) -> String { std::fs::read_to_string(format!("{}/tests/fixtures/ab04/{name}", env!("CARGO_MANIFEST_DIR"))).unwrap() }`, the convention already used by `crates/agents/tests/claude_code.rs` (not `include_str!`, which would embed 80 KB of `base.rs` per use). `expected.json` is parsed with `serde_json` (existing dev-dependency, also used by `tests/value.rs`); `{"range":[s,e]}` / `{"after":n}` / `"unmapped"` map to `Carried` in a 10-line test helper. Consumers A and B read the same dir with the same convention (path stable).

## Zones: the real answer

The story/specs say fixtures and tests are `Gen`; the repo rule forbids it for `.rs` under `crates/core/`. Verified in `scripts/lib/mutation.py`: `NO_GEN = ("crates/core/", "crates/plan/")` and `gen_guard` is fed by `Path(d).rglob("*.rs")` for each prefix, i.e. every `.rs` file under `crates/core/`, `tests/` and `fixtures/` included, with no exemption. So:

- `crates/core/tests/line_map.rs` in `Gen` => `red`. **Do not declare it.**
- `crates/core/tests/fixtures/ab04/base.rs` is also picked up by `rglob("*.rs")`: in `Gen` => `red`. **Do not declare it.**
- Nothing needs `Gen`: uncovered files are `Full`; cargo-mutants mutates only compiled sources (`src/` of the package), never `tests/` or the uncompiled `base.rs`, so the "Full" label costs nothing. Other core tests (`hlc.rs`, ...) are in the same situation. `.patch`, `.json` are not `.rs`, not seen by the zone code.
- **`zones.toml` is therefore not written for ST-199** (an empty or absent file is valid: the zone of `line_map.rs` is `Full` by omission, no declaration to make). If the pilot wants an explicit `Full = ["crates/core/src/line_map.rs"]` (as `hlc.rs` does), it is harmless; I recommend it for readability, one line. Specs RG-12 ("marked `Gen` in `zones.toml`") and story Q-3 ("`Gen` zone") are wrong on this point: fix them.

## rustfmt

No `rustfmt.toml` exists and none is needed: `cargo fmt` formats only files reachable as modules from a target, and `tests/fixtures/ab04/base.rs` is not (cargo auto-discovers `tests/*.rs` and `tests/*/main.rs` only; `fixtures/ab04/` has no `main.rs`, and the file is never `mod`-declared or `include!`d). It is never formatted, compiled, or linted by clippy. No exclusion to add (and `scripts/` is judge-protected: touching it needs the `ci-change` label, which we avoid). Check by running `cargo fmt --check` after copying. If it ever lists it, do not add config: rename `base.rs` to `base.rs.txt` (the story names `base.rs`; keep unless the check fails). Also: gitleaks is the only pre-commit hook; no whitespace/EOL hook alters the copy (still verify `base.rs` is byte-equal to `git show 225e5c23:...`, 2349 lines, by test (a)).

## Contract entry `docs/contract/ST-199.md`

Add-only, per `docs/contract/README.md` and the `ST-197.md` format (title `# ST-199 contract additions`, bullet list): the function signature and the three types with their variants; semantics pointer to RG-ST199-2 to 9; fixture directory; amendment rule (A x B). Text is in RG-13 and RG-14 (canonical command with renames enabled, rename and copy rules, caller duty recorded for A: S-A1 shows no file disappears from the zone checks, pure Gen-to-Full rename with no hunk, and `added_lines` is not replaced mechanically). No change to `CONTRIBUTING.md` (entries after ST-89 go to `docs/contract/`), no `pilot_only` action, so no `pilot_only/ST-199.txt`. Glossary: `docs/glossary.md` has no entry for anchor/carried, and no gate checks it; add one line for `anchor` only if the pilot wants it (optional, not planned).

## Gates touched

`cargo fmt --check`, `clippy -p anvil-core --all-targets --all-features -D warnings`, `nextest -p anvil-core --all-features`, `cargo test --doc -p anvil-core` (the function's doc must not hold a failing example; prefer a ```` ```text ```` block or none), `make graph` (unchanged graph; also confirms `#![no_std]` in `lib.rs`), `anvil diff summarize` before push. Mutation suspended (v4.1); boundary tests written anyway. No change under `.github/`, `scripts/`, `.anvil/`.

## Out of scope (precise)

- No caller: neither `anvil-agents` nor `anvil-diff` nor `anvil-cli` calls `line_map` in this story (no wiring in S-A1, B.1, B.3).
- No anchor extraction from a submission patch, no public hunk parser or type (`Hunk`/`Section` stay private), no `-U0` generation, no git call.
- No `Display`, serde, trait, builder, `ActionError` mapping.
- No fuzzy/similarity matching (git detects renames, `line_map` only invalidates), no rename following, no content comparison, no plain (non-git) unified diff, no `a/`/`b/` normalisation of the caller's `path` (quoted paths in the diff are decoded, RG-2), no shared `anchors()` extraction function.
- No body-count validation, no `+C` cross-check (both `ponytail:`).
- No `CONTRIBUTING.md`, `zones.toml` `Gen` entry, `scripts/`, `Cargo.toml` edit.

## Conflicts between specs and repo reality

1. **Zones (blocking if followed literally)**: RG-12 and Q-3 put tests/fixtures in `Gen`; `gen_guard` makes any `Gen` `.rs` under `crates/core/` red, `tests/` and `base.rs` included. Resolution above: no `Gen`, no `zones.toml` needed.
2. rustfmt exclusion: not needed, nothing excludes anything in the repo (no `rustfmt.toml`); unreachable file is skipped.
3. Minor: RG-9 example says a `u32::MAX` after/range overflows when shifted; consistent. RG-1 says "no indexing": a streaming parse with `strip_prefix`/`split` satisfies it (`Vec<Hunk>` and `Vec<Section>` are only iterated).
5. Mandatory stop (`execution.md` §2, stop 1): Full zone, frozen `crates/core` contract and `docs/contract/ST-199.md`: the unit stops before merge for the pilot's sign-off, even inside a validated wave (T-6 of the plan).
4. `docs/glossary.md` has no gate; RG-13 needs no glossary entry.
