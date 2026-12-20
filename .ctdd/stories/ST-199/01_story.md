# ST-199 — `line_map`: carry a base-side anchor across a base move, plus fixture `F-AB04` (full cycle)

Full cycle: a new file in `crates/core` (merge-engine zone, `Full` by omission) and a shared contract (A × B). Once merged, `line_map` is frozen; changes go through a contract amendment (`.ctdd/cadre/mvp/README.md`, "Integrators of shared files"). Unit K0.1 of wave 0 (`execution.md`), owner B.

## Origin

A × B cross-review, DA-AB01 (`cross-review-ab.md`): a patch says *what* changed, not *where*. An edit moved between the two identical assertions `assert_eq!(f.ids_of(), ["e1"]);` of `crates/cli/src/wiring/agents_setup_tests.rs` (l.794 and l.804 at base `225e5c23`, checked: both present) gives the same normalised `-U0` patch, so A's validated change and B's verdict stay on the wrong occurrence. Agreed fix (next action 3): anchor each change in the base, carry the anchor across base moves with one pure function, built first, before S-A1 and B.1.

## Need

- **Stream A** (S-A1, `cycle/03-requirements.md` "Change anchors (DA-AB01)"): at the cycle gate, the anchors recorded at submission are carried to the current merge-base; the validated change holds only if every anchor is carried exactly. A line shift after merging main stays valid.
- **Stream B** (B.1, RB-V5, `decision-diff/04-architecture.md` "Identity, correspondence and revisions"): `same` = same content and carried anchor equal; an edit moved to another identical line must not keep a verdict; anchored lines touched by main give `ambiguous`.
- Both depend on `anvil-core` only (`anvil-agents` and `anvil-diff` may not depend on each other), so the function lives there: pure, `no_std` + `alloc`, no I/O.

## Contract (proposed, frozen at merge)

Input: the `-U0` unified diff text of old base to new base (possibly several files), produced by one canonical git command written in the contract (RG-14), parsed once into a `LineMap` (`LineMap::parse(diff)`); then, per anchor, `LineMap::carry(path, anchor)`. Anchor = `Range{start,end}` (1-based inclusive, base line range of a hunk's old side) or `After{line}` (a pure addition: the base line it follows, 0 = top of file), with its path. Output: the carried anchor on the new base, or `Unmapped`. Never a guess. An `Err` is never read as "unchanged" by a caller: it is treated like `Unmapped`. Parse once, carry many, so a gate pays one parse per diff (A carries every anchor of a submission, B every block of every report).

## Acceptance criteria

- [ ] AC-1 Identity: empty diff, or a diff that does not mention the anchor's path: `carry` of `Range(794..=794)` returns `Range(794..=794)`; `After(10)` returns `After(10)`.
- [ ] AC-2 Shift by an insertion before: diff `@@ -5,0 +6,3 @@` on the path, `Range(794..=794)` returns `Range(797..=797)`; `After(794)` returns `After(797)`.
- [ ] AC-3 Shift by a deletion before: diff `@@ -10,2 +9,0 @@`, `Range(20..=22)` returns `Range(18..=20)`. Mixed hunks add up: `@@ -5,0 +6,3 @@` then `@@ -10,2 +12,0 @@` (git's form) carry `Range(20..=22)` to `Range(21..=23)`.
- [ ] AC-4 A hunk after the anchor does not move it: diff `@@ -900,0 +901,2 @@`, `Range(794..=794)` returns `Range(794..=794)`. A hunk of equal size on another line (`@@ -794 +794 @@`) leaves `Range(804..=804)` at `Range(804..=804)`.
- [ ] AC-5 Unmapped when the diff touches the anchored lines: `@@ -794 +794 @@` with `Range(794..=794)`; `@@ -792,5 +791,0 @@` (git's form) with `Range(794..=794)`; a pure insertion inside the range, `@@ -795,0 +796,1 @@` with `Range(794..=797)`. Each returns `Unmapped`. A hunk adjacent but outside (`@@ -793 +793 @@` with `Range(794..=794)`) is not a touch: returns `Range(794..=794)`.
- [ ] AC-6 Pure-addition anchor (`After(n)`): unmapped when the line it follows is deleted or edited (`@@ -10 +10 @@` with `After(10)`), or when main inserts right after it (`@@ -10,0 +11,1 @@` with `After(10)`: the insertion site is ambiguous); shifted when the change is elsewhere (AC-2, AC-3).
- [ ] AC-7 Unmapped on rename, delete, create, copy target, duplicate or rewrite: a section with `rename from <path>` / `rename to <path>`, `deleted file` or `+++ /dev/null`, `new file`, `--- /dev/null` creating the path, `copy to <path>`, or one hunk covering the whole old file returns `Unmapped`, even for a 100% similar rename. A path present in two sections (typechange) is `Unmapped`, not an error. A `copy from <path>` section leaves `<path>` unchanged (identity; its hunks are never applied to the source). Another file's rename or copy does not affect the anchor.
- [ ] AC-8 Malformed diff (bad header line, bad hunk header, counts that do not fit `u32`, hunks out of order) returns an explicit error carrying the 1-based diff line (`BadHeader{line}`, `BadHunk{line}`, `HunkOrder{line}`), not `Unmapped` and not identity; an invalid anchor is `BadAnchor`, an arithmetic overflow `Overflow`. Legitimate git output (quoted paths, copy, rename, typechange, mode-only, binary) never errors. Total: no panic on any input (a fuzz-style property test).
- [ ] AC-9 AB-04, same base: `F-AB04` holds base `agents_setup_tests.rs` at `225e5c23`, head `H1` editing l.794 and head `H2` editing l.804 (identical normalised patches). Their anchors are `Range(794..=794)` and `Range(804..=804)`; carried over an empty diff they stay different (a test that runs the code, not a comparison of two literals).
- [ ] AC-10 AB-04, carried: with a main-side diff inserting 3 lines before l.794 the anchors become `Range(797..=797)` and `Range(807..=807)` (still different, still valid: a shift is not a conflict); with a main-side diff editing l.794, `H1`'s anchor is `Unmapped` (ambiguous) and `H2`'s is `Range(804..=804)`; deleting l.794: `H1` `Unmapped`, `H2` `Range(803..=803)`; editing l.804: `H1` `Range(794..=794)`, `H2` `Unmapped`.
- [ ] AC-11 Purity: `crates/core` still builds `no_std`; no new dependency; `anvil graph` rules unchanged. `LineMap`, `Anchor`, `Carried`, `LineMapError` are re-exported from the crate root with a one-paragraph doc on `LineMap`.
- [ ] AC-12 Fixture published: `F-AB04` files (below) are in the repository, patches produced from real git output by the documented commands (not by hand), `git apply --unidiff-zero --check` of each patch on `base.rs` run once, expected outputs written as JSON before the code (`scenarios/README.md`, Fixtures), and read by the tests of AC-9/10 so A and B reuse them as is.
- [ ] AC-13 Contract: `docs/contract/ST-199.md` writes once the canonical diff command (RG-14), the path rule, "`Err` is never read as unchanged", and "results depend on how the supplied diff aligns repeated lines".
- [ ] AC-14 Real git path shapes: a path with a space (tab-terminated headers) and a quoted path carry correctly (not identity); a copy section and a typechange (verbatim real git output) behave as AC-7.

## Fixture `F-AB04` content

Under `crates/core/tests/fixtures/ab04/` (a plain-text dir, readable by A and B tests): `base.rs` (copy of `crates/cli/src/wiring/agents_setup_tests.rs` at `225e5c23`, 2349 lines, 80 KB; l.794 and l.804 are both `    assert_eq!(f.ids_of(), ["e1"]);`, l.790-806 checked with `git show`), `h1.patch` and `h2.patch` (`-U0`, same normalised hunk body, headers `-794` vs `-804`), `main_shift.patch` (3 lines inserted before l.794), `main_edit.patch` (edit of l.794), `main_delete.patch` (l.794 deleted), `main_edit_804.patch` (edit of l.804), `paths.patch` (a path with a space and a quoted path), `expected.json` (the anchors of AC-9/10). All patches come from the canonical command in a scratch repository (commands in `02_specs.md` RG-12). The full `base.rs` copy is justified because a consumer applies the patches to it (`git apply --unidiff-zero`). Commit `225e5c23` is available in this clone.

## Out of scope

- No wiring in A (S-A1) or B (B.1, B.3): neither consumer calls `line_map` in this story.
- No extraction of anchors from a submission patch. The framing needs it elsewhere: A "reads the anchor from the same `-U0` diff" (`cycle/03` Change anchors) and B computes `anchor(p)` (`decision-diff/04`); each stream builds it on its side. This story only shares the carry function and the fixture. (Shared hunk-header parsing is the one overlap: see Q-1; the path rule is fixed in the contract so the three parsers agree.)
- No fuzzy or similarity matching, no rename following, no content comparison: anything uncertain is `Unmapped`.
- No git invocation; the diff text is supplied by the caller, produced by the canonical command of the contract.

## Size

M (about 150-250 lines of Rust plus 60-100 lines of tests, one fixture directory, about 30 tests). Zone `Full` (new core file); mutation gate suspended in v4.1, boundary tests written anyway (AC-5, AC-6 adjacency).

## Open questions for the pilot

- Q-1 Input as diff text or pre-parsed hunks? Recommendation: diff text, `line_map` owns the one `-U0` hunk-header parser (A and B then do not write two); consumers parse their own patches for anchors only.
- Q-2 Pure-insertion touching: an insertion right after a `After(n)` anchor, or right before/after a `Range` end? Recommendation as written: `After(n)` insertion at n is `Unmapped` (ambiguous), insertions adjacent to a `Range` are not touches (AC-5, AC-6). Conservative on the pure addition, exact on ranges.
- Q-3 Fixture holds a full copy of `base.rs` (80 KB) because anchors are absolute line numbers and consumers apply the patches to it. Recommendation: accept the copy as plain test data (`Full` by omission: `Gen` is forbidden under `crates/core/`; rustfmt never reaches it), rather than depend on a git commit being present.
- Q-4 (new, DA) Canonical command in the contract, `Err` never read as unchanged, parse-once `LineMap` API, copy/duplicate/typechange `Unmapped`, errors with line: recommended, see `02_specs.md` "Pending pilot".
