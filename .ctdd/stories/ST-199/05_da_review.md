# Devil's advocate review — ST-199: `line_map` and fixture `F-AB04`

Reviewer: devil's advocate (Opus, phase 4), on `01_story.md`, `02_specs.md`, `03_archi.md`, `04_plan.md`, `state.json`, `zones.toml` at worktree `st-199` (`f60f1243`), against `cross-review-ab.md` DA-AB01, `decision-diff/03-requirements.md` RB-V5, `decision-diff/04-architecture.md` "Identity, correspondence and revisions", `cycle/03-requirements.md` "Change anchors", `execution.md` §2. Git experiments run with git 2.56.1 in a scratch repo (commands and outputs quoted below).

## Verdict

**No-go as written; go once O-1 to O-5 are amended in the specs and plan** (all are small text changes plus a few tests; none reopens the framing). O-1 is a silent wrong carry in the frozen function itself. O-2 to O-5 are frozen-contract gaps that would otherwise need a contract amendment after A and B wire it.

What holds, checked: the line arithmetic of RG-5/6/9 and the matrix (all examples recomputed, see O-10 for the two `+C` slips); the AB-04 facts (`git show 225e5c23:crates/cli/src/wiring/agents_setup_tests.rs`: 2349 lines, 80 029 bytes, LF only, l.794 and l.804 both `    assert_eq!(f.ids_of(), ["e1"]);`, exactly 2 occurrences); AC-10 expected values (`-793,0 +794,3` gives 797/807; `-794 +794` gives h1 Unmapped, h2 804); the "touch" semantics for Range anchors straddling a hunk, for adjacent deletions (`-793` before `Range 794` shifts by -1, `-795` after does nothing) and for an insertion strictly inside a range; the Q-2 choice is sound for both consumers (A: a same-site insertion by main is a real ambiguity, `Unmapped` → `pr_patch_changed` is a safe false positive; B: `moved` already handles "same insertion point" on its side). The zone finding of `03_archi.md` is right (`scripts/lib/mutation.py:19` `NO_GEN`, `:174` `rglob("*.rs")`). No name collision for `Anchor`/`Carried`/`LineMapError` in the workspace today (31 files glob-import `anvil_core::*`).

## Objections

### O-1 [BLOCKER] `copy from` sections carry an unchanged file silently
- **Source:** RG-ST199-2 ("All other header lines ... are ignored"; old path = `rename from`, else the `---` path); story Contract "Never a guess".
- **Evidence:** a copy section names the *source* as its `---` path and carries the copy's hunks:
  ```
  $ seq 1 40 > src.rs; commit; (seq 1 5; echo X; seq 6 40) > dup.rs; commit
  $ git -c diff.renames=copies diff -U0 --find-copies-harder HEAD~1 HEAD
  diff --git a/src.rs b/dup.rs
  copy from src.rs
  copy to dup.rs
  --- a/src.rs
  +++ b/dup.rs
  @@ -5,0 +6 @@
  ```
  `src.rs` is unchanged, yet by RG-2/5 `line_map(diff, "src.rs", Range 10..=10)` returns `Mapped(Range 11..=11)`: a wrong line, not `Unmapped`. When the source is also modified, the same path appears twice and the whole diff is `DuplicateFile` (confirmed with `diff.renames=copies` alone). Copy detection is turned on by repo-local config (`diff.renames=copies`), which B's `git()` wrapper (`crates/diff/src/repo.rs:16`, drops only global/system config) does not neutralise.
- **Change requested:** RG-2 must read `copy from`/`copy to`: a copy section has no old path for carrying (it affects only its new path, i.e. creation, RG-8). Add a test with the exact section above: anchor on `src.rs` → identity; on `dup.rs` → `Unmapped`. `--no-renames` disables copies too (checked), see O-2.

### O-2 [MAJOR] The diff invocation is not part of the frozen contract; two config-driven silent failures
- **Source:** story "No git invocation; the diff text is supplied by the caller"; RG-13 (contract text); RG-7 (identity when no section has the path).
- **Evidence:**
  - `diff.relative=true` (repo-local config), run from `sub/`: `diff --git a/s.rs b/s.rs ... @@ -0,0 +1 @@`. The anchor path `sub/s.rs` is absent, so RG-7 returns identity while the file shifted by +1: **silent wrong**.
  - `diff.noprefix=true`: `--- f` / `+++ f` → `BadHeader` for every diff of that repository.
  - Default `core.quotePath`: `--- "a/caf\303\251.rs"` → `BadHeader` (see O-3).
  - `color.ui=always`, `diff.external`, `diff.srcPrefix`, `diff.algorithm` are also repo-local and change the text or the alignment. A and B must get the same answer for one PR (B's gate composes A's cycle row, RA-B5), so they must also use the same algorithm.
  - A already has a pinned form: `crates/cli/src/wiring/agents_chantier.rs:1239-1248` (`-c core.quotepath=off diff --unified=0 --no-renames --no-color --no-ext-diff`).
- **Change requested:** the contract (`docs/contract/ST-199.md`, RG-13) and the doc of `line_map` name the one canonical invocation both consumers must use, e.g. `git -c core.quotepath=off diff --unified=0 --no-renames --no-relative --no-color --no-ext-diff --no-textconv --src-prefix=a/ --dst-prefix=b/ --diff-algorithm=<one> <old> <new> --`, run from the repository root; and say that `Err` must never be read as identity by a caller. Single source of truth: one `pub const` of these arguments in `line_map.rs` is the cheapest way to keep A and B identical (pilot's call; the requirement is that it is written once). The fixture patches are generated with that command (O-8).

### O-3 [MAJOR] Wholesale rejection turns legitimate git output for an unrelated file into an error for every anchor
- **Source:** RG-ST199-1 ("a malformed section of another file is an `Err` too"); RG-2 (`---` path without `a/` → `BadHeader`); spec "quoted C-style paths are compared raw".
- **Evidence:** even with `core.quotepath=off`, git quotes paths holding `"`, `\`, tab or newline:
  ```
  diff --git "a/quo\"te.rs" "b/quo\"te.rs"
  --- "a/quo\"te.rs"
  ```
  The spec's own text contradicts itself: paths are "compared raw" but a `---` path starting with `"` is `BadHeader`. One such file anywhere in a main move makes every carry of the repository fail until the base moves past it. Second case, a typechange (file → symlink, `--no-renames`) emits two sections for one path:
  ```
  diff --git a/f b/f / deleted file mode 100644 / --- a/f / +++ /dev/null / @@ -1,20 +0,0 @@
  diff --git a/f b/f / new file mode 120000 / --- /dev/null / +++ b/f / @@ -0,0 +1 @@
  ```
  Whether the second section has old path `f` (fallback on equal `diff --git` halves, RG-2) or none (`--- /dev/null`) is not defined: one reading gives `DuplicateFile` for the whole diff, the other `Unmapped` for `f` and identity elsewhere. A frozen contract cannot leave this to the coder.
- **Change requested:** decide and write (a) quoted paths: either C-unquote (`"a/…"`, octal escapes) or accept the quoted form as an opaque path compared raw, but never `BadHeader` for valid git output; (b) `--- /dev/null` means "no old path", the `diff --git` fallback applies only when no `---` line exists (mode-only, binary, empty files); (c) typechange: `Unmapped` for that path, the rest of the diff unaffected. Keep wholesale `Err` for structural faults (bad hunk header, order, garbage), which is right for a fail-closed gate. Tests for each of the three real git outputs above.

### O-4 [MAJOR] Path agreement between three parsers is unprotected, and its failure mode is silent identity
- **Source:** Q-1 / story Out of scope ("consumers parse their own patches for anchors"); RG-7 (absent path → identity).
- **Evidence:** a path with a space gets a trailing tab on `---`/`+++` lines (`--- a/my file.rs\t`, checked with `cat -A`). `line_map` cuts at the tab (RG-2); A's existing parser does not (`agents_chantier.rs`: `path.strip_prefix("b/").unwrap_or(path)`, no tab cut). A consumer anchor `"my file.rs\t"` is never found, so `line_map` returns identity while main shifted the file: **silent wrong**, not `Unmapped`. Every divergence between line_map's path parser and A's or B's (tab, quoting, prefix, rename side) lands on identity.
- **Change requested:** one parser for both directions. Either the story ships the extraction (`anchors(diff) -> Result<Vec<(path, Anchor)>, LineMapError>` over the same private parser, a few lines: `-A,B` with `B > 0` → `Range{A, A+B-1}`, `-A,0` → `After{A}`), or the contract states the exact path rule and the fixture includes a space path and a quoted path that A's and B's tests must round-trip. The first removes a third parser (AGENTS.md DRY); the second only detects the drift. Either way it must be fixed before freezing.

### O-5 [MAJOR] One anchor per call: the frozen signature re-parses the whole diff for every anchor
- **Source:** Public API (`line_map(diff, path, anchor)`); RG-1 (whole diff parsed and validated on every call); `03_archi.md` step 2 (`DuplicateFile` by linear scan, O(files²) per call).
- **Evidence:** A carries every anchor of a submission at each gate check; B carries every block of every previous report (RB-V5). A main move of a few thousand files and a PR of a few hundred blocks gives hundreds of full parses plus O(files²) duplicate scans per gate evaluation. Changing the signature after A and B wire it is a contract amendment (README "Integrators of shared files").
- **Change requested:** freeze a batch form now (`&[(&str, Anchor)] -> Result<Vec<Carried>, LineMapError>`, or one parse returning a value with a `carry` method); the single-anchor call can stay as a one-line wrapper. Q-1's "no public parser type" is compatible with a batch function.

### O-6 [MAJOR] The mandatory stop is not in the plan
- **Source:** `execution.md` §2, mandatory stop 1 ("A change to a Full zone ... or `docs/contract/`" stops the unit even inside a validated wave); `04_plan.md` Delivery and T-4.
- **Evidence:** ST-199 creates a Full-zone file (`zones.toml`: `Full = ["crates/core/src/line_map.rs"]`) and `docs/contract/ST-199.md`. The plan runs T-1 to T-5 and merges without naming the stop.
- **Change requested:** the plan states where the unit stops for the pilot (at the latest before merge, showing the contract entry and the final public API), and `state.json` gets a task or phase status for it, so the orchestrator does not merge on the wave's delegation alone.

### O-7 [MINOR] Tests-first split: T-4 edits the test file after the coder; T-4's "wrong case" breaks data, not code; stub-green tests
- **Source:** `docs/decisions/tests-first-coder.md`; AGENTS.md "Tests must be able to fail"; `04_plan.md` T-1, T-4.
- **Evidence:** T-4 may touch `crates/core/tests/line_map.rs` "if a fixture test was left to finish": a test written after the implementation is not tests-first. T-4's wrong case edits `main_edit.patch`, which proves the test reads the fixture, not that it catches a code fault. The T-1 placeholder `Err(BadHeader)` makes every `BadHeader` test and the no-panic proptest green from the start, contradicting "tests listed red".
- **Change requested:** all fixture tests complete in T-1; T-4 touches only docs and the doc comment. T-1 lists the tests expected green on the stub. Wrong cases break `line_map.rs` (e.g. carry the `main_edit` touch as `before`).

### O-8 [MINOR] Fixture patches are hand-written; the fixture misses the real header shapes and two AB-04 cases
- **Source:** RG-12; AC-12 ("A and B reuse them as is").
- **Evidence:** real `-U0` headers carry function context (`@@ -2 +2 @@ c`), `index` lines, and tab-terminated space paths; hand-written patches with an unchecked `+C` can be wrong and still pass (O-10 shows two such slips already). `git apply` needs `--unidiff-zero` for these patches: a consumer that builds H1/H2 from `base.rs` must know it.
- **Change requested:** generate `h1.patch`, `h2.patch`, `main_*.patch` from real commits with the O-2 command and record the command in the contract or a one-line note next to the fixture; add `main_delete.patch` (delete l.794: h1 `Unmapped`, h2 `Range 803..=803`) and the symmetric edit of l.804, which are the cases B's table ("Merge of main editing the anchored base lines") and A's gate meet. The 80 KB `base.rs` is justified only if a consumer applies the patches to it; say so in RG-12, else a 20-line synthetic base with two identical lines carries the same counterexample.

### O-9 [MINOR] Hollow test and opaque errors
- **Source:** RG-12 test (c); AGENTS.md ("repeating the tested constant" rejected); public `LineMapError`.
- **Evidence:** test (c) asserts `Range 794 != Range 804`, two literals: it cannot fail on any code change. `LineMapError` variants carry no line number, so a consumer reporting `BadHeader` on a 5 MB diff cannot say where; adding a field later changes a frozen variant.
- **Change requested:** drop (c) or fold it into (d)/(e), which run the code. Decide now whether errors carry the diff line number (`BadHeader { line: u32 }`), since it cannot be added later without an amendment.

### O-10 [MINOR] Two hunk headers in the examples have a wrong new side
- **Source:** story AC-3 and RG-5 example 3 (`@@ -10,2 +13,0 @@` after `@@ -5,0 +6,3 @@`); story AC-5 (`@@ -792,5 +792,0 @@`, already noted by the specs).
- **Evidence:** git names the line before a deletion on the new side: real output `@@ -10,2 +11,0 @@` for a lone deletion of lines 10-11 after a +2 insertion (scratch repo, file `f`). After `+3`, the deletion of old 10-11 is `+12,0`, not `+13,0`. Harmless while `+C` is unchecked, but the `ponytail:` upgrade of RG-3 (check `+C`) would then break the frozen tests.
- **Change requested:** write the git form in every literal (`+12,0`, `+791,0`).

### O-11 [MINOR] Diff alignment on repeated lines is git's choice, not line_map's
- **Source:** story "Never a guess"; AB-04 is precisely a case of identical lines.
- **Evidence:** `a X b X c` → `a X c` is reported `@@ -3,2 +2,0 @@` by every algorithm here, but the alternative `-2,2` is equally valid; `X X` → `X` is `@@ -2 +1,0 @@`. Which occurrence survives is decided by the diff, and merge-ort's own diff may disagree with the caller's `git diff`. Outcomes are a false `Unmapped` (safe) or a carry consistent with the PR's new diff, so no silent wrong was found, but A and B must use the same algorithm (O-2).
- **Change requested:** one sentence in the contract: "`Unmapped` and the carried line are relative to the supplied diff's alignment"; covered by O-2's pinned algorithm.

## Axes without findings

- **Arithmetic and overflow (RG-9):** RAS. `i64` + `checked_*` + `u32::try_from` is sufficient; a valid anchor cannot go below 1 (deleted lines before `s` are at most `s-1`), checked by hand.
- **Hunk order (RG-4):** RAS. Git never emits overlapping or out-of-order `-U0` hunks; touching hunks (`-10,2` then `-12`) stay valid.
- **Body noise:** RAS. Once in hunks only `@@ ` and `diff --git ` are read; body lines start with ` `, `+`, `-` or `\` (incl. `\ No newline at end of file`, checked), so no body line can be taken for a header; CRLF bodies (`-d\r`) are ignored; binary and mode-only sections give identity (checked outputs match RG-2/7).
- **Purity and dependencies:** RAS. `no_std` (`crates/core/src/lib.rs:5`), no new dependency, no graph edge; `proptest` and `serde_json` are existing dev-dependencies.
- **Over-engineering:** RAS. No trait, no builder, private parser, two justified `ponytail:` comments.

## Recommendation

Back to the specs and plan for O-1 to O-6 before the skeleton; O-7 to O-11 in the same pass (text only). Re-review needed only on O-1, O-3 and O-4, the three that change behaviour.

## Disposition

All eleven objections accepted; each is a recommendation, **pending pilot** until the batch validation. Rejected: none. Dissent: none.

| Obj | Decision | Folded in |
|---|---|---|
| O-1 | accepted. Canonical command `CANON` (verified with git 2.56.1 under hostile repo config, from a subdirectory), written once in the contract; `copy from` section has no old path (source unchanged, hunks never applied to it); `rename from` makes the old path `Unmapped`. A `pub const` for `CANON` not planned (pilot's call, YAGNI) | `02_specs` RG-2, RG-8, RG-14; `01_story` AC-7, AC-13; plan T-4 |
| O-2 | accepted. `Err` is never "unchanged", it is treated as ambiguous; `CANON` flagged for A (S-A1, `agents_chantier.rs:1239` form lacks prefix/algorithm pins) and B (RB-B6 differs on renames only) | RG-14, RG-13; AC-13 |
| O-3 | accepted. Quoted paths C-unquoted; foreign sections fail the call only on a structural fault; typechange and a path in two sections give `Unmapped`, `DuplicateFile` removed, `--- /dev/null` means no old path, `diff --git` fallback only without a `---` line | RG-2, RG-4, RG-8; AC-7, AC-8, AC-14; `03_archi` parse/carry |
| O-4 | accepted, cheapest form: git's tab-terminated path rule fixed in the glossary/RG-2, fixture `paths.patch` (space, quote) and tests pin it; no shared `anchors()` function (pilot may upgrade to the DA's first option) | glossary, RG-2, RG-12 (e); AC-14 |
| O-5 | accepted. `LineMap::parse(diff)` once, `carry(&self, path, Anchor)` per anchor; no free-function wrapper | Public API, RG-1, RG-9; AC-1, AC-11; `03_archi`; plan T-1..T-3 |
| O-6 | accepted. Mandatory stop stated (Full zone, frozen contract, `docs/contract/`), task T-6 in the plan and `state.json` | `04_plan` Delivery and T-6; `03_archi` conflicts 5; `state.json` |
| O-7 | accepted. All fixture tests in T-1; T-4 docs only; the placeholder returns `Err(Overflow)` so no test is green by accident, the one vacuous green (no-panic proptest) is listed; wrong cases break `line_map.rs` | `04_plan` T-1, T-3, T-4 |
| O-8 | accepted. Patches generated from real git output by the command list; `main_delete` and `main_edit_804` added; `git apply --unidiff-zero --check` run once, which justifies the full `base.rs` | RG-12; AC-9, AC-10, AC-12 |
| O-9 | accepted. Test (c) dropped (the carry tests run the code); errors carry a `usize` diff line; parse numbers above `u32::MAX` are `BadHunk{line}`, `Overflow` is carry-only and unit | Public API, RG-3, RG-12; AC-8 |
| O-10 | accepted. `+12,0` and `+791,0` in AC-3, AC-5, RG-5 | `01_story`, RG-5, "Fixes to the story text" |
| O-11 | accepted. Sentence in RG-5 and the contract caller duties; pinned algorithm in `CANON` | RG-5, RG-14; AC-13 |

Also fixed: the stale `Gen` text of RG-12 and Q-3 (no `Gen` under `crates/core/`).

## Note, pilot amendments 2026-12-20

The `CANON` of this review and of the first disposition (a command with renames disabled) is superseded: the pilot made RB-B6's pinned command canonical for segmentation and carry, renames enabled, every protection against a divergent configuration kept (see `02_specs.md` RG-14 and "Pilot amendments"). Under it a rename invalidates the old path's anchors and a copy keeps its source and carries nothing to its destination (RG-8); O-1's evidence stays valid as the defence-in-depth case. The objections above are left as written.

## Re-review 2

Scope: behaviour changes since the first pass (O-1, O-3, O-4) and the pilot amendments of 2026-12-20 (RG-14 canonical command with renames, rename and copy rules), on worktree `st-199` at `141b0278`. Git 2.56.1, `GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1`, `CANON` verbatim from RG-14, scratch repositories with hostile local config (`diff.renames=copies`, `diff.noprefix`, `diff.relative`, `diff.algorithm=patience`, `diff.interHunkContext=4`, `diff.mnemonicPrefix`, `core.quotepath=true`, `diff.context=5`, `color.ui=always`), run from a subdirectory.

### Verdict

**Go with amendments.** O-1, O-3 and O-4 are closed as written, except R-1 (binary sections, a silent wrong of the same class as O-1) and R-2 (which side of a renamed section the anchor path names), both one-clause text changes plus a test, to fold before the skeleton. R-3 to R-5 are text or fixture fixes.

### Checked and holding

- RG-12 `renames.patch` recipe reproduced exactly: output byte-identical in a clean repository and in the hostile one from `sub/`; every RG-8 example matches the real text (`a.rs`→`a2.rs` 90% `@@ -5 +5 @@`; `b.rs`→`b2.rs` `@@ -3 +3 @@`, `@@ -12 +12 @@`; `f.rs`→`g.rs` 100% with no `---`/`+++` and no hunk; `my file.rs`→`my new.rs` 98%, both headers tab-terminated, `@@ -5 +4,0 @@`; `dup.rs` plain creation `@@ -0,0 +1,31 @@`; `sub/s.rs` `@@ -2 +2 @@`). The `expected.json` `renames` values follow from RG-8.
- Copies: with `diff.renames=copies` set locally, `CANON` gives `dup.rs` as `new file mode` and no `copy from` line (RG-14 claim holds). Hand-fed copy: `copy from` gives no old path, so source identity, destination `Unmapped`, no duplicate with the source's own modification section: right.
- Rename with edits: hunks sit under `--- a/<old>` / `+++ b/<new>` and their old side numbers lines of the OLD path. RG-2 makes `rename from` the old path and the section gone, so the side never matters for the carry: right.
- Rename chains, swaps, another file taking the old path: without `-B`/`-C`, git takes rename sources only from deleted paths and destinations only from created paths, so `b→c, c→d`, `swap1↔swap2` and `old.rs` re-created come out as whole-file modifications plus creations/deletions (checked), all `Unmapped` by RG-5/RG-8; no rename section with a destination already in the old tree appears.
- Typechange under `CANON` (renames on): still two sections for `t.rs` (`deleted file mode`, then `new file mode 120000`), the moved content as a plain creation `t2.rs`: `Unmapped` for `t.rs`, no error. Mode-only (`old mode`/`new mode`, no hunk): identity, right. Quoted rename: `rename from "quo\"te.rs"` / `rename to "quo\"te2.rs"`, covered by RG-2's "plain or C-quoted". Plain `rename from sp ace.rs` carries no tab (the tab rule is `---`/`+++` only): RG-2 is right.
- Trailing `--`: accepted after the two revisions, no path filter. Renamed-to path `Unmapped`: right for B (RB-V5 anchors on the base path; a path created by the base move has no base anchor, so `Unmapped` is vacuous and never hides a carry).
- Consumer duty 5: confirmed that a pure rename section has neither `---` nor `+++` line nor hunk, so a zone check keyed on `+++ b/` lines would drop a Gen-to-Full rename; `added_lines` (`crates/cli/src/wiring/agents_chantier.rs:1246`) runs `--no-renames`. The duty is correctly worded and correctly left to S-A1.
- Cross-file grep (`copy|rename|--no-renames|CANON|DuplicateFile`) over story, specs, archi, plan, `state.json`: consistent. The only `--no-renames` left in the frame is A's patch identity command (`cycle/03-requirements.md` l.41), a different hash, not a `line_map` input.

### Findings

#### R-1 [BLOCKER] A binary section is identity: a changed file is reported unchanged
- **Source:** RG-7 ("its only section has no hunk and is not gone (mode change, binary) → identity"), RG-2 (`Binary files` ignored); against RB-V5 ("unmapped when that diff ... rewrites the file") and the story's "never a guess".
- **Evidence:** a text file marked `-diff` in a committed `.gitattributes` (repository content, not config: no `-c` pin neutralises it), one line inserted at the top:
  ```
  diff --git a/t.rs b/t.rs
  index 1c99002..3cb4631 100644
  Binary files a/t.rs and b/t.rs differ
  ```
  `carry("t.rs", Range 10..=10)` gives `Mapped(Range 10..=10)`; the line is now 11. Same for a real binary change (`Binary files a/x.bin and b/x.bin differ`), which B segments as one block (RB-B6).
- **Change requested:** a section with a `Binary files ` line (and, for safety, `GIT binary patch`) is gone for its old path, so `Unmapped`; mode-only stays identity. RG-2, RG-7 example, RG-8 list, AC-7/AC-8, matrix; one test with the verbatim output above.

#### R-2 [MAJOR] The anchor path's side is not stated; the wrong side is silent identity
- **Source:** glossary "path" (form only), caller duty (2), RG-13; RB-V5 says "base path", the contract does not.
- **Evidence:** with renames on, B's segmentation of a PR that renames and edits a file yields `--- a/old.rs` / `+++ b/new.rs` (real output above). If a consumer records `new.rs` (the natural display path) and main shifted `old.rs`, no section has old path `new.rs` and none creates it: RG-7 returns identity, a wrong line. Before the amendment (`--no-renames`) both sides were equal except for creations, so this is new.
- **Change requested:** one sentence in the glossary, duty (2) and the contract: "the anchor path is the base (old) path of the consumer's section: `rename from`, else the `---` path; the new path only for a created file (`After{0}`)". Optionally one test: rename-with-edit section, `carry(new path)` vs `carry(old path)`.

#### R-3 [MINOR] `diff --git` fallback on quoted halves is undefined
- **Source:** RG-2 "`X` for a line `diff --git a/X b/X` with the same unquoted `X` on both sides".
- **Evidence:** deleting an empty file named `"q".rs`: `diff --git "a/\"q\".rs" "b/\"q\".rs"` / `deleted file mode 100644` / `index e69de29..0000000`, no `---`. Read literally, no old path, so `After{0}` on it is identity instead of `Unmapped`. With R-1 the same gap hits a quoted binary file.
- **Change requested:** the fallback also accepts two C-quoted halves `"a/X"` `"b/X"` decoded by the same unquote, and a test with this output.

#### R-4 [MINOR] The hand-fed copy literal is called verbatim but is not
- **Source:** RG-8 copy example, `04_plan.md` T-1 ("verbatim real git output").
- **Evidence:** real `git -c diff.renames=copies diff -U0 --find-copies-harder` prints `similarity index 98%` before `copy from` and `index 1c99002..bb3ce98 100644` before `---`; the spec's literal drops both (copied from O-1's abridged quote).
- **Change requested:** use the full real text in RG-8 and the test (it also exercises the `similarity index` and `index` skips on a copy section).

#### R-5 [MINOR] `renames.patch` recipe leans on git's tie-break; quoted rename unpinned
- **Source:** RG-12 generation (`f.rs`, `sub/s.rs`, `my file.rs` all `seq 1 40`; `a.rs`, `b.rs` both `seq 1 20`).
- **Evidence:** identical source blobs, so `f.rs` and `my file.rs` (and `a.rs`, `b.rs`) are interchangeable rename sources; git 2.56.1 pairs them by name as the spec shows, a different git may cross them. `expected.json` stays right either way (all `Unmapped`), but the RG-8 example texts would not match. No fixture covers a quoted `rename from "…"` line.
- **Change requested:** distinct contents per base file (e.g. `seq 101 140`, `seq 201 220`); add a quoted-path rename (`quo"te.rs` → `quo"te2.rs`) to `renames.patch` with an `unmapped` entry for each side.

### Recommendation

Fold R-1 and R-2 in the specs (and the contract text of T-4) before the skeleton; R-3 to R-5 in the same pass. No further re-review needed: the changes are one clause each with a verbatim test.

## Disposition 2

All five findings of "Re-review 2" accepted; each reproduced with real git 2.56.1 (`GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1`, `CANON` verbatim) before writing. Rule numbering is unchanged: sub-rules were appended.

| # | Verdict | Folded in |
|---|---|---|
| R-1 | accepted, reproduced (`bin.rs -diff` in a committed `.gitattributes`, line inserted at top: `Binary files a/bin.rs and b/bin.rs differ`, no hunk) | `02_specs.md` RG-2.b (binary flag; `Binary files ` and `GIT binary patch` are read, section is gone), RG-2 ignored list (no longer `Binary files`), RG-7 (mode-only identity, binary not), RG-8 rule 2 and example, matrix 7d/7e, `renames.patch` + `expected.json` (`bin.rs` `Unmapped`, `mode.rs` identity), AC-7/AC-8/AC-14 text in `01_story.md` |
| R-2 | accepted | glossary "path" (anchor path = base/old path, new path only for a created file), caller duty 2 and RG-13 contract-entry draft, RG-8 anchor-side example, matrix 7g, test (g), T-4 brief |
| R-3 | accepted, reproduced (empty `"q".rs` deleted: `diff --git "a/\"q\".rs" "b/\"q\".rs"`, no `---`) | RG-2.a: fallback decodes plain `a/X b/X` or two C-quoted halves, equal `X`, else no fallback path and never an error; matrix 7h; `expected.json` `"q".rs` `Unmapped`; T-2 brief |
| R-4 | accepted | RG-8 copy example marked "abridged here" with the `similarity index` and `index` lines shown; the test uses the full real text; plan T-1 reuse and test list |
| R-5 | accepted | RG-12: distinct `seq` range per base file (the printed similarities change: `a.rs` 93%, `my file.rs` 97%, `b.rs` 90%; RG-8 examples updated from a real re-run), quoted pure rename `quo"te.rs` to `quo"te2.rs` (`rename from "quo\"te.rs"`) with an `unmapped` entry per side; generation recipe updated |

Files touched: `01_story.md` (AC-7, AC-14, fixture list), `02_specs.md` (v4), `03_archi.md` (select, tests), `04_plan.md` (T-1, T-2, T-4 briefs). No code, no test, no change to `.ctdd/cadre/mvp/*`, no scope change.
