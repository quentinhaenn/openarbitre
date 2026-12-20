# Functional specifications — ST-199: `line_map` and fixture `F-AB04`

## Traceability
- Source: `01_story.md` (AC-1 to AC-14); framing `cycle/03-requirements.md` "Change anchors (DA-AB01)"; `decision-diff/03-requirements.md` RB-V5, RB-B6; `decision-diff/04-architecture.md` "Identity, correspondence and revisions"; `cross-review-ab.md` DA-AB01; `05_da_review.md` (O-1 to O-11, folded; its `CANON` wording of that time is superseded by the pilot amendments, see its closing note).
- Rule ids: `RG-ST199-n`. Status: DRAFT v4 (after the devil's advocate and its second pass R-1..R-5; pilot amendments 2026-12-20 applied: RB-B6's command is canonical for segmentation and carry, renames enabled; rename invalidates the old path, copy keeps its source and carries nothing to its destination).
- Items marked **(pending pilot)** are my recommendation; each is reversible and is repeated in the last section.

## Glossary

| Term | Definition |
|---|---|
| diff | `-U0` unified diff text of old base to new base, produced by the canonical command (RG-14, renames enabled), possibly several files. Git format only (`diff --git` sections). |
| old side | the `-A[,B]` part of a hunk header: base lines. |
| hunk position `P(h)` | first old line the hunk covers: `A` if `B > 0`, else `A + 1` (the line an insertion goes before). `A = 0, B = 0` gives 1. |
| covered lines | `[A, A+B-1]` when `B > 0`; none when `B = 0` (pure insertion after old line `A`). |
| delta `d(h)` | `D - B` (new count minus old count), signed. |
| anchor | `Range{start,end}` (1-based, inclusive, `1 <= start <= end`) or `After{line}` (`line >= 0`, 0 = top of file). |
| carried | the anchor on the new base, or `Unmapped`. |
| path | repository-root relative, `/`-separated, unquoted, no `a/`/`b/` prefix, no trailing tab: the form `line_map` gives a section after reading its headers (RG-2). **The anchor path is the base (old) path** of the consumer's section: `rename from`, else the `---` path; a created file has no base anchor: any anchor on its path is `Unmapped`, `After{0}` included (R-2, RG-8). |

## Public API (frozen at merge)

File `crates/core/src/line_map.rs`, `pub use line_map::*;` in `lib.rs` (alphabetical, between `item` and `merge`).

```rust
pub enum Anchor { Range { start: u32, end: u32 }, After { line: u32 } }   // Debug, Clone, Copy, PartialEq, Eq, Hash
pub enum Carried { Mapped(Anchor), Unmapped }                             // same derives
pub enum LineMapError {                                                   // Debug, Clone, Copy, PartialEq, Eq, Hash
    BadHeader { line: usize }, BadHunk { line: usize }, HunkOrder { line: usize },  // from parse; line = 1-based diff line
    BadAnchor, Overflow,                                                  // from carry
}
pub struct LineMap { /* private: sections of one parsed diff */ }          // Debug, Clone
impl LineMap {
    pub fn parse(diff: &str) -> Result<LineMap, LineMapError>;
    pub fn carry(&self, path: &str, anchor: Anchor) -> Result<Carried, LineMapError>; // pure, no re-parse
}
```

Parse once, carry many (O-5): a gate carries every anchor of a submission, B carries every block of every report; the parse and its validation are paid once per diff. No free-function wrapper (YAGNI), no `Display`, no serde, no trait, no builder, no public parser type (`Hunk`/`Section` stay private; consumers extract anchors from their own patches with their own scan, but follow the path rule of the glossary and RG-14). `path` is compared byte for byte with the section's path.

## Rules

**RG-ST199-1: Totality and determinism** `@Invariant`
- **Ref AC:** AC-8
- **Formal:** `parse` and `carry` return `Ok` or `Err` for every input; neither panics (no indexing, `unwrap`, or unchecked arithmetic), reads a clock or the filesystem; same input, same result. `parse` reads and validates the whole diff, whatever the anchors' paths: a structural fault in any section (bad header line, bad hunk header, hunk order) is an `Err` carrying its diff line. Legitimate git output never gives an `Err`: quoted paths (also in a `diff --git` line), copy, rename, delete, create, typechange, mode-only and binary sections parse (RG-2, RG-8). `carry` checks the anchor (RG-9) first, then carries.
- **Example:** `LineMap::parse("garbage")` is `Err(BadHeader{line:1})`; `LineMap::parse("")` is `Ok`, and `carry("f", Range 1..=1)` on it is `Ok(Mapped(Range 1..=1))`.

**RG-ST199-2: Diff layout and path reading** `@Invariant`
- **Ref AC:** AC-1, AC-7, AC-8, AC-14
- **Formal:** lines split on `\n`; one trailing `\r` per line is dropped. A section starts at a line `diff --git `. Lines before the first section must be blank, else `BadHeader`. In a section, before its first hunk line, these lines are read (any line starting `@@` is a hunk line, so a malformed one is `BadHunk`, never a header): `--- <X>`, `+++ <X>` (`<X>` is `/dev/null`, `a/<P>` / `b/<P>`, or a C-quoted `"a/<P>"` / `"b/<P>"`); `rename from <P>`, `rename to <P>`, `copy from <P>`, `copy to <P>` (`<P>` unprefixed, plain or C-quoted); `deleted file mode`; `new file mode`; `Binary files ` (any text after) and `GIT binary patch` set the section's **binary** flag (RG-2.b). `similarity index N%` and `dissimilarity index N%` are accepted and ignored (the value is not checked; no similarity threshold lives in `line_map`). All other header lines (`index`, `old mode`, `new mode`, ...) are ignored. A rename, copy or binary section may have no `---`/`+++` lines and no hunk (a pure 100% rename: `similarity index 100%`, `rename from`, `rename to`). **Path rule (git's):** a plain `---`/`+++` path ends at its first tab (git appends a tab when the path holds a space; `--- a/my file.rs<TAB>`); a quoted path is C-unquoted (`\\`, `\"`, `\t`, `\n`, `\a\b\f\r\v`, three-digit octal bytes; the bytes must be valid UTF-8). A `---`/`+++` value that is none of the forms above, or a quoted value that does not decode, is `BadHeader{line}`. From the first `@@ ` line of a section on, only lines starting `@@ ` (a hunk) or `diff --git ` (next section) are read; everything else is body or noise and ignored (a removed line `-- x` shown `--- x` is never a header). A line starting `@@ ` before any section, or a non-blank line outside a section, is `BadHeader`. Hunk body is not checked against the counts (`ponytail:` body unchecked; ceiling: a lying header; upgrade: count the body lines).
- **Section old path** (the path its hunks are about): none if the section has `copy from` (a copy leaves its source unchanged: its hunks are the destination's, never applied to the source) or `new file mode`; else `rename from`; else the `---` path (none for `/dev/null`); else, when there is no `---` line, the **`diff --git` fallback** (RG-2.a).
- **Section new path:** the `+++` path (none for `/dev/null`); else `rename to` / `copy to`; else the same `diff --git` fallback.
- **RG-2.a `diff --git` fallback (R-3):** the line is `diff --git <H1> <H2>`. Plain form: `a/X b/X` with the same `X` on both sides (`X` may hold spaces; split where the text after `a/` equals the text after ` b/`). Quoted form: two C-quoted halves `"a/X" "b/X"`, each decoded by the same unquote as `---`/`+++` paths (RG-2 path rule), the two decoded `X` equal. Mixed or unequal halves, or a quoted half that does not decode: no fallback path (the section has none), never an error (a rename or copy section carries its own `rename`/`copy` lines). Real example: deleting an empty file `"q".rs` gives `diff --git "a/\"q\".rs" "b/\"q\".rs"`, `deleted file mode 100644`, `index e69de29..0000000`, no `---`: old path `"q".rs`, gone.
- **RG-2.b Binary (R-1):** a section with a `Binary files ` line or a `GIT binary patch` line is **binary**. Its content changed but git shows no hunk, so its old lines cannot be located: a binary section is **gone** for its old path (`Unmapped`), like a rename. A section with only `old mode`/`new mode` (no `Binary files`, no hunk) is not binary and stays identity (RG-7). Real example, a text file marked `-diff` in a committed `.gitattributes`, one line inserted at the top: `diff --git a/bin.rs b/bin.rs`, `index f00c965..b033488 100644`, `Binary files a/bin.rs and b/bin.rs differ`.
- **Gone** flag: the section has `rename from`, `deleted file mode`, `+++ /dev/null`, or is binary (RG-2.b).
- **Examples:** `"\n\ndiff --git a/f b/f\n--- a/f\n+++ b/f\n@@ -5,0 +6,3 @@\n+x\n+y\n+z\n"` is one section, old and new path `f`, one hunk. `"diff --git a/my file.rs b/my file.rs\n--- a/my file.rs\t\n+++ b/my file.rs\t\n@@ -1,0 +2 @@\n+x\n"` has old path `my file.rs`. `--- "a/quo\"te.rs"` gives `quo"te.rs`. `"diff --git a/f b/g\nsimilarity index 100%\nrename from f\nrename to g\n"` is one section, old path `f`, new path `g`, gone, no hunk. `"hello\ndiff --git a/f b/f\n"` is `Err(BadHeader{line:1})`; `"@@ -1 +1 @@\n"` is `Err(BadHeader{line:1})`; `--- f` (no prefix) is `BadHeader` (a repository with `diff.noprefix` is outside RG-14).

**RG-ST199-3: Hunk header grammar** `@Invariant`
- **Ref AC:** AC-3, AC-5, AC-8
- **Formal:** `@@ -A[,B] +C[,D] @@` then anything (git's function context, `@@ -2 +2 @@ fn x`, is accepted). `A,B,C,D` are decimal digits only (no sign, no space, no empty); `,B` or `,D` omitted means 1. Any other shape (missing `@@`, no `+` part, letters, `-A,` with no count, combined `@@@`), or a number that does not fit `u32`, is `BadHunk{line}`. `A = 0` is allowed only with `B = 0` (insertion at the top); `A = 0` with `B > 0` is `BadHunk`. `B = 0` and `D = 0` together is `BadHunk` (an empty hunk). `C` is parsed and checked for syntax only, never used (`ponytail:` new side not cross-checked; ceiling: an inconsistent `+C`; upgrade: check `C` against the running delta; every literal in tests and docs uses git's real `+C`).
- **Examples:** `@@ -794 +794 @@` is old side 794..=794, delta 0. `@@ -5,0 +6,2 @@` is a pure insertion after old line 5, delta +2. `@@ -0,0 +1,3 @@` is an insertion at the top (`P = 1`). `@@ -0,2 +1 @@` is `BadHunk`. `@@ -5,0 +5,0 @@` is `BadHunk`. `@@ -4294967296 +1 @@` is `BadHunk`. `@@ -a +1 @@` is `BadHunk`.

**RG-ST199-4: Hunk order inside a file section** `@Invariant`
- **Ref AC:** AC-8
- **Formal:** for consecutive hunks `h1, h2` of one section: `P(h2) > P(h1)` and `P(h2) >= P(h1) + B1`. Otherwise `HunkOrder{line}` (line of `h2`). Hunks of different sections are not compared.
- **Examples:** `@@ -10,2 +9,0 @@` then `@@ -11 +10 @@` is `HunkOrder` (overlap). `@@ -10 +10 @@` then `@@ -5,0 +5,1 @@` is `HunkOrder`. `@@ -5,0 +6,1 @@` then `@@ -5,0 +7,1 @@` is `HunkOrder` (same position). `@@ -10,2 +9,0 @@` then `@@ -12 +10 @@` is valid (touching, not overlapping).

**RG-ST199-5: Range carry** `@Invariant`
- **Ref AC:** AC-1 to AC-5
- **Formal:** anchor `Range{s,e}`, section hunks in order. A hunk is **before** when it has covered lines `[a,b]` with `b < s`, or is an insertion after `a` with `a < s`; **after** when covered `a > e`, or insertion with `a >= e`; **touch** otherwise (covered lines meet `[s,e]`, or an insertion strictly inside: `s <= a < e`). Any touch gives `Unmapped`. Otherwise `Range{s+S, e+S}`, `S` the sum of `d` of the *before* hunks. Insertions adjacent to the range (after `s-1`, after `e`) do not touch (Q-2, **pending pilot**: conservative = also touch them; reversible, flip two comparisons). The result depends on how the supplied diff aligns repeated lines (RG-14).
- **Examples (anchor path `f`):**
  - `@@ -5,0 +6,3 @@`, `Range 794..=794` → `Mapped(Range 797..=797)`.
  - `@@ -10,2 +9,0 @@`, `Range 20..=22` → `Mapped(Range 18..=20)`.
  - `@@ -5,0 +6,3 @@` + `@@ -10,2 +12,0 @@`, `Range 20..=22` → `Mapped(Range 21..=23)` (shift = +3 - 2 = +1).
  - `@@ -900,0 +901,2 @@`, `Range 794..=794` → unchanged. `@@ -794 +794 @@`, `Range 804..=804` → unchanged.
  - `@@ -794 +794 @@`, `Range 794..=794` → `Unmapped`. `@@ -792,5 +791,0 @@` (covers 792..=796), `Range 794..=794` → `Unmapped`. `@@ -795,0 +796,1 @@`, `Range 794..=797` → `Unmapped` (inside). `@@ -795,0 +796,1 @@`, `Range 794..=795` → `Mapped(Range 794..=795)` (after the end).
  - Boundary: `@@ -793 +793 @@`, `Range 794..=794` → unchanged (adjacent). `@@ -794,0 +795,1 @@`, `Range 794..=794` → unchanged (insertion after the end line). `@@ -793,0 +794,1 @@`, `Range 794..=794` → `Mapped(Range 795..=795)` (insertion before the start line).
  - Bound: `@@ -1,0 +2,1 @@`, `Range 1..=1` → unchanged (`a = 1 >= e = 1`: after).

**RG-ST199-6: After carry** `@Invariant`
- **Ref AC:** AC-2, AC-3, AC-6
- **Formal:** anchor `After{n}`. Hunk with covered lines `[a,b]`: **before** when `b < n`, **after** when `a > n`, **touch** when `a <= n <= b`. Insertion after `a`: **before** when `a < n`, **after** when `a > n`, **touch** when `a = n` (the insertion site is ambiguous). A touch gives `Unmapped`; otherwise `After{n + S}`. A hunk starting at `n+1` does not touch (**pending pilot**, with Q-2; conservative alternative = it touches). `After{0}` is touched only by an insertion at the top (`@@ -0,0 ...`), never by a covered line.
- **Examples:** `@@ -10 +10 @@`, `After 10` → `Unmapped`. `@@ -10,0 +11,1 @@`, `After 10` → `Unmapped`. `@@ -5,0 +6,3 @@`, `After 794` → `Mapped(After 797)`. `@@ -10,2 +9,0 @@`, `After 20` → `Mapped(After 18)`. `@@ -11 +11 @@`, `After 10` → `Mapped(After 10)`. `@@ -0,0 +1,2 @@`, `After 0` → `Unmapped`; same hunk, `After 3` → `Mapped(After 5)`.

**RG-ST199-7: Identity** `@Invariant`
- **Ref AC:** AC-1
- **Formal:** if no section has the anchor's path as old path (and none creates it, RG-8), or its only section has no hunk and is not gone (mode change only; a binary section is gone, RG-2.b), the result is `Mapped(anchor)` unchanged.
- **Examples:** empty diff, `Range 794..=794` → `Mapped(Range 794..=794)`. A diff touching only `g`, path `f`, `After 10` → `Mapped(After 10)`. A mode-only section for `f` (`old mode 100644`/`new mode 100755`, no hunk) → identity. A `Binary files a/f and b/f differ` section for `f`, any anchor → `Unmapped` (RG-8 rule 2).

**RG-ST199-8: Rename, delete, create, copy, duplicate, rewrite** `@Invariant`
- **Ref AC:** AC-7, AC-14
- **Formal:** `carry(path, anchor)`, after the anchor check:
  1. **Created:** a section whose new path is `path` and whose old path is not `path` (`new file mode`, `--- /dev/null`, `rename to path`, `copy to path`, the second section of a typechange): `Unmapped`. The anchor cannot be about a file that did not exist at that name. A copy therefore carries nothing to its destination.
  2. Sections whose old path is `path` (RG-2): none gives identity (RG-7); **more than one** (a path twice) gives `Unmapped` (ambiguous, never an error); exactly one that is *gone* (rename, delete, binary) gives `Unmapped`; otherwise RG-5/6 on its hunks. **A rename invalidates the anchors of its old path**: `rename from path` makes the section gone, so `Unmapped` with or without hunks and at any similarity, including a pure 100% rename with no hunk (the new path is `Unmapped` by rule 1).
  3. **Copy** (`copy from S`, `copy to D`): the section has no old path for carrying (RG-2), so it never selects `S`: the anchors of the unchanged source `S` map by identity, or through `S`'s own modification section if there is one (its hunks only); `D` is created (rule 1). The canonical command has no copy detection (no `-C`, `diff.renames=true` is renames only), so a copy appears there as a plain creation of `D` and `S` stays untouched: the copy rule is defence in depth for a hand-fed or differently produced diff.
  The old file length is not known, so a rewrite is not detected as such: a hunk covering the whole old file overlaps every `Range` and every `After{n >= 1}` by RG-5/6, hence `Unmapped`; only `After{0}` survives a rewrite starting at line 1 (**pending pilot**, one extra clause to make it `Unmapped`). Another file's rename, copy or deletion changes nothing.
- **Examples** (git output below is real, from the canonical command in a scratch repository, RG-12):
  - Pure rename, 100%, no hunk (real): `diff --git a/f.rs b/g.rs\nsimilarity index 100%\nrename from f.rs\nrename to g.rs\n`: path `f.rs`, any anchor, even `Range 3..=3` → `Unmapped`; path `g.rs` → `Unmapped`; path `h.rs` → identity.
  - Rename with an edit (real): `diff --git a/a.rs b/a2.rs\nsimilarity index 93%\nrename from a.rs\nrename to a2.rs\nindex b53ec02..2913402 100644\n--- a/a.rs\n+++ b/a2.rs\n@@ -5 +5 @@\n-205\n+EDIT\n`: `a.rs`, `Range 10..=10` → `Unmapped` (the hunk at line 5 does not touch line 10: the rename alone invalidates); `a2.rs`, `Range 10..=10` → `Unmapped`. Same for `b.rs` to `b2.rs` (two hunks, `@@ -3 +3 @@`, `@@ -12 +12 @@`).
  - Rename then edit, a path with a space (real): `similarity index 97%`, `rename from my file.rs`, `rename to my new.rs`, `--- a/my file.rs<TAB>`, `+++ b/my new.rs<TAB>`, `@@ -5 +4,0 @@`: `my file.rs` and `my new.rs`, any anchor → `Unmapped`.
  - Quoted pure rename (real): `diff --git "a/quo\"te.rs" "b/quo\"te2.rs"\nsimilarity index 100%\nrename from "quo\"te.rs"\nrename to "quo\"te2.rs"\n`: paths `quo"te.rs` and `quo"te2.rs`, any anchor → `Unmapped` (the `rename from`/`rename to` values are unquoted by the path rule).
  - Binary (real, R-1): the section of RG-2.b: path `bin.rs`, `Range 10..=10` or `After 0` → `Unmapped` (without the rule it would be identity while the line moved to 11). Quoted empty-file deletion (real, R-3): path `"q".rs`, `After 0` → `Unmapped`. Mode-only (real): `diff --git a/mode.rs b/mode.rs\nold mode 100644\nnew mode 100755\n`, path `mode.rs` → identity.
  - Anchor side (R-2): in the rename-with-edit section above, `carry("a.rs", …)` is `Unmapped` (old path) and `carry("a2.rs", …)` is `Unmapped` (created, rule 1). A consumer that records the new path of a file that existed at the old one selects no section of its own and gets `Unmapped` here; it records the old path to get its section's real outcome.
  - An unrelated file in the same diff (real): `sub/s.rs` with `@@ -2 +2 @@`: `Range 10..=10` → `Mapped(Range 10..=10)`, `Range 2..=2` → `Unmapped`.
  - Plain creation, what a copy looks like under the canonical command (real): `dup.rs` as `new file mode 100644`, `--- /dev/null`, `@@ -0,0 +1,31 @@` while `keep.rs` is unchanged: `dup.rs` → `Unmapped`; `keep.rs`, `Range 10..=10` → `Mapped(Range 10..=10)`.
  - Copy section, hand-fed as defence (real output of `git diff --find-copies-harder` with `diff.renames=copies`, which the canonical command never produces; **abridged here**: the real text also has `similarity index NN%` before `copy from` and `index <a>..<b> 100644` before `---`, and the test uses the full text produced in T-1, so those two skips are exercised): `diff --git a/src.rs b/dup.rs\n[similarity index NN%\n]copy from src.rs\ncopy to dup.rs\n[index <a>..<b> 100644\n]--- a/src.rs\n+++ b/dup.rs\n@@ -5,0 +6 @@\n+X\n`, path `src.rs`, `Range 10..=10` → `Mapped(Range 10..=10)` (source unchanged, hunk not applied to it); path `dup.rs` → `Unmapped`. The same diff followed by an ordinary section of `src.rs` (composed from two real shapes) (`@@ -2 +2 @@`): `src.rs`, `Range 10..=10` → `Mapped(Range 10..=10)` through the modification section only, no duplicate, no error.
  - Deleted: `diff --git a/f b/f\ndeleted file mode 100644\n--- a/f\n+++ /dev/null\n@@ -1,3 +0,0 @@`, `After 0` → `Unmapped`. Rewrite: `@@ -1,40 +1,45 @@` over a 40-line file, `Range 7..=7` → `Unmapped`. Typechange (two sections for `f`: `deleted file mode` then `new file mode 120000`, `--- /dev/null`) → `Unmapped` for `f`, identity for any other path, no error.

**RG-ST199-9: Anchor validity and bounds** `@Invariant`
- **Ref AC:** AC-8
- **Formal:** invalid anchors: `Range` with `start = 0` or `end < start`: `BadAnchor`. `After{0}` is valid. A carried line outside `1..=u32::MAX` (Range) or `0..=u32::MAX` (After) is `Overflow`. All sums use `i64` with `checked_add` / `checked_sub`; narrowing back with `u32::try_from`. A diff cannot make a valid anchor negative, but an inconsistent one (RG-4 passes) still maps by arithmetic, never wraps.
- **Examples:** `Range{start:0,end:3}` → `Err(BadAnchor)`; `Range{start:5,end:4}` → `Err(BadAnchor)`. `@@ -1,0 +2,4294967295 @@` (delta +4294967295), `Range 5..=5`: `a=1 < s` so before; `5 + 4294967295` does not fit → `Err(Overflow)`. `Range{start:4294967295,end:4294967295}` with `@@ -1,0 +2 @@` → `Err(Overflow)`. `@@ -4294967295,0 +1 @@`, `After 4294967295` → `Unmapped` (touch, no arithmetic needed).

**RG-ST199-10: No panic on any input, and a model** `@Invariant`
- **Ref AC:** AC-8
- **Formal:** property test over arbitrary `String` (proptest, already a dev-dependency) and over generated diffs made of valid and mutated header lines: `parse`, then `carry` when `parse` is `Ok`, returns. A second property: for a diff of valid, ordered, disjoint hunks on the anchor's path and a `Range` far above every hunk, the result is `Mapped(Range{s+Σd, e+Σd})` (model computed in the test with literal-built hunks, not by the code under test).

**RG-ST199-11: Purity, `no_std`, export** `@Invariant`
- **Ref AC:** AC-11
- **Formal:** `line_map.rs` uses `core` and `alloc` (`Vec`, `String`) only, no new dependency, `no_std` build still passes (the crate attribute is unchanged), no `anvil graph` edge change. Root re-export; one-paragraph doc on `LineMap` (what it carries, `Unmapped` is never a guess, `Err` is never "unchanged", canonical git `-U0` only, pointer to `docs/contract/ST-199.md`). A comment states only what and points to this file.

**RG-ST199-12: Fixture `F-AB04`** `@Invariant`
- **Ref AC:** AC-9, AC-10, AC-12, AC-14
- **Formal:** directory `crates/core/tests/fixtures/ab04/`, plain text, `Full` by omission (no `Gen` under `crates/core/`, `03_archi.md` "Zones"). Files:
  - `base.rs`: `git show 225e5c23:crates/cli/src/wiring/agents_setup_tests.rs` verbatim (2349 lines); lines 794 and 804 are `    assert_eq!(f.ids_of(), ["e1"]);`. The full copy (Q-3, **pending pilot**) is justified because a consumer applies the patches to it: `git apply --unidiff-zero` (patches are `-U0`, plain `git apply` refuses them) rebuilds H1, H2 and the main variants; otherwise a 20-line synthetic base would do. Reversible by a `git show` of `225e5c23`.
  - `h1.patch`, `h2.patch`: edits of l.794 and l.804 to `    assert_eq!(f.ids_of(), ["e1", "e2"]);`: `@@ -794 +794 @@`, `@@ -804 +804 @@`, identical body lines.
  - `main_shift.patch`: 3 lines inserted before l.794 (`@@ -793,0 +794,3 @@`). `main_edit.patch`: edit of l.794. `main_delete.patch`: l.794 deleted. `main_edit_804.patch`: edit of l.804.
  - `paths.patch`: two sections, `my file.rs` (space, tab-terminated headers) and `quo"te.rs` (quoted headers), each one line inserted after line 1 (`@@ -1,0 +2 @@`).
  - `renames.patch`: real output of the canonical command (RG-14) for a second scratch repository: pure 100% rename `f.rs` to `g.rs` (no hunk), `a.rs` to `a2.rs` (edit of l.5, similarity 93%), `b.rs` to `b2.rs` (edits of l.3 and l.12, 90%), `my file.rs` to `my new.rs` (l.5 deleted, 97%, tab-terminated headers), pure 100% rename of the quoted path `quo"te.rs` to `quo"te2.rs` (`rename from "quo\"te.rs"`, no hunk), `dup.rs` (a copy of `keep.rs` with one inserted line, seen as a plain creation), `sub/s.rs` (edit of l.2), `bin.rs` (binary: marked `-diff` by a committed `.gitattributes`, one line inserted at the top: `Binary files a/bin.rs and b/bin.rs differ`), the empty file `"q".rs` deleted (quoted `diff --git`, no `---`), `mode.rs` (mode 100644 to 100755 only). **Distinct contents per base file (R-5), so git never has to break a tie between rename sources:** `f.rs` `seq 101 140`, `sub/s.rs` `seq 501 540`, `my file.rs` `seq 301 340`, `a.rs` `seq 201 220`, `b.rs` `seq 601 620`, `keep.rs` `seq 701 730`, `quo"te.rs` `seq 401 420`, `bin.rs` `seq 1 10`, `mode.rs` `seq 801 810`, `"q".rs` empty; `.gitattributes` = `bin.rs -diff`, committed in the base. Similarity percentages are whatever git prints (the values above are those of git 2.56.1). Its cases are literal in `expected.json` under `renames`.
  - `expected.json`, written before the code:
    ```json
    { "path": "crates/cli/src/wiring/agents_setup_tests.rs",
      "anchors": { "h1": {"range": [794, 794]}, "h2": {"range": [804, 804]} },
      "carried": {
        "same_base":    { "h1": {"range": [794, 794]}, "h2": {"range": [804, 804]} },
        "main_shift":   { "h1": {"range": [797, 797]}, "h2": {"range": [807, 807]} },
        "main_edit":    { "h1": "unmapped",            "h2": {"range": [804, 804]} },
        "main_delete":  { "h1": "unmapped",            "h2": {"range": [803, 803]} },
        "main_edit_804":{ "h1": {"range": [794, 794]}, "h2": "unmapped" } },
      "renames": [
        {"path": "f.rs",       "anchor": {"range": [3, 3]},   "carried": "unmapped"},
        {"path": "g.rs",       "anchor": {"range": [3, 3]},   "carried": "unmapped"},
        {"path": "a.rs",       "anchor": {"range": [10, 10]}, "carried": "unmapped"},
        {"path": "a2.rs",      "anchor": {"range": [10, 10]}, "carried": "unmapped"},
        {"path": "b.rs",       "anchor": {"range": [15, 15]}, "carried": "unmapped"},
        {"path": "my file.rs", "anchor": {"after": 20},       "carried": "unmapped"},
        {"path": "my new.rs",  "anchor": {"range": [3, 3]},   "carried": "unmapped"},
        {"path": "dup.rs",     "anchor": {"range": [10, 10]}, "carried": "unmapped"},
        {"path": "keep.rs",    "anchor": {"range": [10, 10]}, "carried": {"range": [10, 10]}},
        {"path": "sub/s.rs",   "anchor": {"range": [10, 10]}, "carried": {"range": [10, 10]}},
        {"path": "sub/s.rs",   "anchor": {"range": [2, 2]},   "carried": "unmapped"},
        {"path": "quo\"te.rs",  "anchor": {"range": [3, 3]},   "carried": "unmapped"},
        {"path": "quo\"te2.rs", "anchor": {"range": [3, 3]},   "carried": "unmapped"},
        {"path": "bin.rs",     "anchor": {"range": [10, 10]}, "carried": "unmapped"},
        {"path": "\"q\".rs",    "anchor": {"after": 0},       "carried": "unmapped"},
        {"path": "mode.rs",    "anchor": {"range": [5, 5]},   "carried": {"range": [5, 5]}} ] }
    ```
    (`{"after": n}` for an After anchor; `"unmapped"` for `Unmapped`.) `same_base` is the result of an empty diff.
- **Generation (not by hand):** every patch comes from real git output, produced once with the canonical command of RG-14 (`CANON`) in a scratch repository: `git init R; mkdir -p R/crates/cli/src/wiring; git show 225e5c23:<path> > R/<path>; commit base`; for each variant a commit from `base` with one `sed` (`h1`: `794s/.*/    assert_eq!(f.ids_of(), ["e1", "e2"]);/`; `h2`: same on 804; `main_shift`: three comment lines inserted after 793; `main_edit`: `794s/.*/    assert_eq!(f.ids_of(), ["main"]);/`; `main_delete`: `794d`; `main_edit_804`: same as `main_edit` on 804), then `git diff` with `CANON <base> <variant> -- > <name>.patch`. `paths.patch`: scratch repo with `my file.rs` and `quo"te.rs` (`a\nb\nc\n`), second commit inserting `x` after line 1 in both, same command. `renames.patch`: second scratch repository with the base files of the list above (distinct `seq` ranges, `.gitattributes`), committed; then `git mv f.rs g.rs`, `git mv a.rs a2.rs` and `5s/.*/EDIT/`, `git mv b.rs b2.rs` and `3s/.*/E/`, `12s/.*/E2/`, `git mv "my file.rs" "my new.rs"` and `5d`, `cp keep.rs dup.rs` with a line `X` inserted after line 5, `sub/s.rs` `2s/.*/K/`, `git mv 'quo"te.rs' 'quo"te2.rs'`, `bin.rs` rewritten with a line `0` added at the top, `git rm '"q".rs'`, `chmod 755 mode.rs`; second commit; same command, `<base> <head>`. Git detects the renames itself (`diff.renames=true`, `--find-renames=50%`); the result was checked identical in a clean repository and in one with `diff.renames=copies`, `diff.noprefix`, `diff.relative`, `diff.algorithm=patience`, `diff.interHunkContext=4` run from a subdirectory. T-1 then runs `git apply --unidiff-zero --check` of each patch on `base.rs` (path-mapped) to show base and patches agree, and notes the result in the PR. Expected values were recomputed by hand from the headers (RG-5), not from `line_map`. **Regenerated under `canon-2` (amendment A1, `--full-index`) on 2026-12-20**: the recipe command is the contract's; `bin.rs` now carries a real NUL byte (canon-2 ignores `.gitattributes`, which is dropped); only the `index` lines changed.
- **Tests that read it** (all complete in T-1, they run the code): (a) `base.rs` lines 794 and 804 equal the assert text; (b) `h1.patch` and `h2.patch` have the same body lines and old sides `-794` and `-804` (ties the expected anchors to the patches; anchor extraction itself is out of scope); (c) for each of `same_base`, `main_shift`, `main_edit`, `main_delete`, `main_edit_804`, `LineMap::parse(patch)` then `carry` of both anchors equals the JSON entry, `Err` fails the test (AC-9, AC-10); (d) after `main_shift` both anchors are `Mapped` and still different (the carry of two distinct anchors never merges them); (e) `paths.patch`: `carry("my file.rs", Range 3..=3)` and `carry("quo\"te.rs", Range 3..=3)` give `Mapped(Range 4..=4)` (not identity: this pins the tab rule and the unquoting), another path is identity; (f) `renames.patch`: every entry of `expected.json` `renames` (the old path of a rename is `Unmapped` even where no hunk touches the anchor, the new path is `Unmapped`, the pure rename with no hunk is `Unmapped`, a copy seen as a creation leaves its source in identity, a binary section and a quoted empty-file deletion are `Unmapped`, a mode-only section is identity, a quoted pure rename is `Unmapped` on both paths, an unrelated file is carried normally); (g) `carry` of both the old and the new path of the rename-with-edit section (R-2) and the hand-fed copy with its full real text (R-4). Tests of A and B read `expected.json` and the patches as is. The earlier test "anchors of h1 and h2 differ" is dropped (it compared two literals and could not fail).

**RG-ST199-13: Frozen-contract consequence** `@Invariant`
- **Ref AC:** AC-11, AC-13
- **Formal:** new file `docs/contract/ST-199.md`, add-only, in the `ST-197.md` format: the signatures of `LineMap::parse`, `LineMap::carry` and the types `Anchor`, `Carried`, `LineMapError` (variants listed above); semantics pointer to RG-ST199-2 to 9 and 14 (rename: old path and new path `Unmapped`; copy: source identity, destination `Unmapped`; binary section: old path `Unmapped`; the anchor path is the base (old) path, the new path only for a created file, R-2); fixture directory; the canonical command (RG-14); the caller duty recorded for A (RG-14, duty 5); the amendment rule ("after merge a change to a signature, a variant, or a rule goes through a contract amendment A x B"). No existing contract entry changes.

**RG-ST199-14: Canonical diff command and caller duties** `@Invariant`
- **Ref AC:** AC-13
- **Formal:** B's RB-B6 command is canonical for BOTH segmentation and anchor carry (pilot amendment 2026-12-20). The diff passed to `LineMap::parse` is produced, from the repository root, with the system and global Git configuration ignored and the repository configuration neutralised, by exactly (`CANON`):
  `GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1 git -c core.quotepath=off -c diff.renames=true -c diff.relative= -c diff.noprefix=false -c diff.external= -c diff.mnemonicPrefix=false diff -U0 --inter-hunk-context=0 --no-ext-diff --no-textconv --no-color --diff-algorithm=histogram --indent-heuristic --find-renames=50% --no-relative --src-prefix=a/ --dst-prefix=b/ <old> <new> --`
  RB-B6's own flags are `-U0 --inter-hunk-context=0 --no-ext-diff --no-textconv --no-color --diff-algorithm=histogram --indent-heuristic --find-renames=50% --src-prefix=a/ --dst-prefix=b/`; the rest (`-c` pins, `--no-relative`, trailing `--`, the two environment variables) are the protections against a divergent Git configuration and stay. Renames are enabled: a rename is a section with `similarity index`, `rename from`, `rename to`, with or without hunks. There is no `-C` and `diff.renames=true` means renames only, so copies cannot appear (RG-8 rule 3 is defence in depth).
  Verified with git 2.56.1: the output of this command in a scratch repository whose local config sets `diff.renames=copies`, `diff.noprefix=true`, `diff.relative=true`, `diff.algorithm=patience`, `diff.interHunkContext=4`, `diff.mnemonicPrefix=true`, `core.quotepath=true`, `diff.context=5`, `color.ui=always`, `diff.external=/bin/false`, run from a subdirectory, is byte-identical to the output in a clean repository (same commits, renames with and without hunks, a path with a space, an edit in a subdirectory); without the protections the same repository gives other prefixes and paths relative to the subdirectory. It is written once, in `docs/contract/ST-199.md`; the doc of `LineMap` points to it.
  Caller duties, in the contract: (1) `Err` is **never** read as "unchanged"; it means the anchors are not carried and is handled like `Unmapped` (ambiguous); (2) the anchor path follows the path rule of the glossary and is the **base (old) path** of the consumer's section (`rename from`, else the `---` path; the new path only for a created file): recording the new path of a renamed file selects no section of its own and is `Unmapped` (R-2); (3) `Unmapped` and the carried line are relative to the supplied diff's alignment of repeated lines (`X X` to `X` may drop either), so A and B use the same algorithm; (4) rename: the old path is `Unmapped`, so is the new one; copy: the source is carried by identity, the destination is `Unmapped`; if git skips or fails rename detection, the file is a deletion plus a creation, both `Unmapped` (RG-8), never a wrong line; a binary or `-diff` file has no hunk and is `Unmapped` (RG-2.b); (5) **recorded for A (S-A1, follow-up, not a scope change):** adopting this command for the base-move diff must not make any file disappear from the zone checks; S-A1 demonstrates it, in particular with a pure rename Gen to Full with no hunk (a section with no `---`/`+++` line and no hunk); the command of `added_lines` is **not** replaced mechanically by this one.
- **Consistency with the consumers (flag, no edit here):** A's current submission command (`crates/cli/src/wiring/agents_chantier.rs:1239`) pins renames off and lacks the prefix and algorithm pins; S-A1 uses `CANON` for the base-move diff it hands to `line_map` and decides separately, with its own test, whether `added_lines` can move to it (duty 5). B uses `CANON` for its base-move call and for its segmentation (RB-B6, one command for both). Both streams adopt `CANON` at their wiring unit (S-A1, B.1).
- **Whether to ship `CANON` as a `pub const`** in `line_map.rs` (cheapest way to keep A and B identical) is **pending pilot**: not planned (YAGNI, the contract text is the single source).

## Case matrix (summary)

| # | Input | Expected | Rule |
|---|---|---|---|
| 1 | empty diff | identity | 7 |
| 2 | `@@ -5,0 +6,3 @@`, Range 794 | Range 797 | 5 |
| 3 | `@@ -10,2 +9,0 @@`, Range 20..=22 | Range 18..=20 | 5 |
| 4 | `@@ -794 +794 @@`, Range 794 | Unmapped | 5 |
| 5 | `@@ -793 +793 @@`, Range 794 | Range 794 | 5 |
| 6 | `@@ -10,0 +11,1 @@`, After 10 | Unmapped | 6 |
| 7 | pure rename 100% no hunk: path f (and path g) | Unmapped | 8 |
| 7b | rename with edits (real): old path (anchor away from the hunk), new path | Unmapped, Unmapped | 8 |
| 7c | rename of a path with a space, tab-terminated headers | Unmapped | 2, 8 |
| 8 | `@@ -10,2 +9,0 @@` then `@@ -11 +10 @@` | `HunkOrder{line}` | 4 |
| 9 | `@@ -5,0 +5,0 @@` | `BadHunk{line}` | 3 |
| 10 | Range 0..=3 | `BadAnchor` | 9 |
| 11 | huge delta | `Overflow` | 9 |
| 12 | arbitrary text | no panic | 10 |
| 13 | F-AB04 main_edit / main_delete / main_edit_804 | per `expected.json` | 12 |
| 7d | binary section (`Binary files ... differ`), any anchor | Unmapped | 2.b, 8 |
| 7e | mode-only section | identity | 7 |
| 7f | quoted pure rename `quo"te.rs` to `quo"te2.rs`, both paths | Unmapped | 2, 8 |
| 7g | rename with edit: `carry(old path)` / `carry(new path)` | Unmapped / Unmapped | 8 |
| 7h | quoted empty-file deletion (`diff --git "a/..." "b/..."`, no `---`) | Unmapped | 2.a, 8 |
| 14 | copy section (hand-fed), source path / copy path | identity / Unmapped | 8 |
| 14b | copy under CANON = plain creation, source path / copy path | identity / Unmapped | 8 |
| 14c | `similarity index`, `dissimilarity index`, `rename from/to`, `copy from/to` lines | parse, no error | 2 |
| 15 | typechange (two sections, one path) | Unmapped, no error | 8 |
| 16 | `my file.rs<TAB>` and quoted `quo"te.rs` headers | carried, not identity | 2, 12 |
| 17 | `renames.patch` entries of `expected.json` | per file | 8, 12 |

## Coverage: AC to rule

| AC | Rules |
|---|---|
| AC-1 | 2, 7 |
| AC-2 | 5, 6 |
| AC-3 | 3, 5, 6 |
| AC-4 | 5 |
| AC-5 | 3, 5 |
| AC-6 | 6 |
| AC-7 | 2 (incl. 2.a, 2.b), 8, 12 |
| AC-8 | 1, 2, 3, 4, 9, 10 |
| AC-9 | 12 |
| AC-10 | 12 |
| AC-11 | 11, 13 |
| AC-12 | 12 |
| AC-13 | 13, 14 |
| AC-14 | 2 (incl. 2.a, 2.b), 8, 12 |

## Pending pilot (reversible choices)

- **Q-1 diff text input**: chosen. `line_map` owns the one `-U0` header parser; consumers extract anchors with their own scan but follow the path rule (RG-2, RG-14). The shape is now parse-once (`LineMap`), no shared `anchors()` function (O-4, cheapest form).
- **Q-2 insertion touching**: chosen as the story recommends (RG-5, RG-6): `After{n}` touched by an insertion at `n`, by an edit or deletion of `n`; a `Range` not touched by an adjacent insertion; a hunk starting at `n+1` does not touch `After{n}`; `After{0}` survives a whole-file rewrite. Conservative alternatives are listed in the rules.
- **Q-3 fixture copy**: chosen, full `base.rs` copy, now justified by `git apply --unidiff-zero` (RG-12).
- **Added by this phase, also pending**: git-format only (a plain `---`/`+++` diff is `BadHeader`); quoted C-style paths are decoded; a path in two sections, a typechange, a rename (old and new path), a copy destination: `Unmapped`, never an error; a copy source: identity (O-1, O-3); the canonical command `CANON` is part of the contract (O-1, O-2), renames enabled and equal to RB-B6 plus config protections (pilot amendment 2026-12-20); `Err` never means unchanged (O-2); parse-once API `LineMap::parse` / `carry` (O-5); errors carry the diff line (O-9); `CANON` as a `pub const`: not planned (RG-14); `DuplicateFile` removed (duplicates are `Unmapped`).

## Fixes to the story text

- **Amendment (plan phase, kept)**: the earlier text of RG-12 and Q-3 said the fixture and tests were `Gen`; `scripts/lib/mutation.py` (`NO_GEN`, `gen_guard` on `rglob("*.rs")`) forbids `Gen` under `crates/core/`, so there is no `Gen` entry: tests and fixture are `Full` by omission (see `03_archi.md`, "Zones"). RG-12 above and `01_story.md` Q-3 are corrected accordingly.
- Hunk headers written in git's convention (the new side of a deletion names the line before): AC-3 `@@ -10,2 +12,0 @@` after `@@ -5,0 +6,3 @@` (was `+13,0`), AC-5 `@@ -792,5 +791,0 @@` (was `+792,0`) (O-10). `+C` is still not checked (RG-3), so the old forms parse too.
- AC-7 "one hunk covering the whole old file" needs no separate detection (RG-8).

## Pilot amendments 2026-12-20 (binding)

1. RB-B6's pinned command is canonical for segmentation and anchor carry (RG-14); the earlier separate canonical command for carry is dropped. Renames are enabled; every protection against a divergent configuration is kept and was re-verified (RG-14).
2. A rename invalidates the anchors of the old path (`Unmapped`), including a pure 100% rename with no hunk; the new path is `Unmapped`. A copy keeps its source's anchors (identity) and carries nothing to its destination (`Unmapped`); copies cannot appear under the canonical command (defence in depth). RG-2 (header lines, no old path for `copy from`), RG-8, RG-12 (`renames.patch`), the matrix and AC-7, AC-12, AC-14 follow.
3. Consumer duty recorded for A, not a scope change: S-A1 shows that adopting the command removes no file from the zone checks (pure Gen-to-Full rename, no hunk) and does not replace the command of `added_lines` mechanically (RG-14, duty 5; contract entry RG-13).
4. T-6 stays a hard stop for the pilot's signature before merge.


## Story-session amendments, pending pilot ratification at T-6

1. RG-2 wording (made by the coder at T-2, not by the pilot): any line starting `@@` inside a section is a hunk line, so a malformed one such as `@@@ -1 -1 +1 @@@` is `BadHunk` (it is never read as a header). Consistent with RG-3 (combined `@@@` is `BadHunk`).

## Second-review folds (R-1..R-5)

R-1 binary section is gone (RG-2.b, RG-7, RG-8, matrix 7d); R-2 the anchor path is the old path (glossary, duty 2, RG-13, RG-8 example, matrix 7g); R-3 quoted `diff --git` fallback (RG-2.a, matrix 7h); R-4 full real copy text, abridged literal marked (RG-8, test g); R-5 distinct base contents and a quoted rename in `renames.patch` (RG-12). Numbering unchanged; sub-rules added. See `05_da_review.md`, "Disposition 2".
