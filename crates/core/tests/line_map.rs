//! ST-199 red tests (`.ctdd/stories/ST-199/02_specs.md`, RG-ST199-1..14).
//! Every literal diff is git's real `-U0` output shape (real `+C`); fixture tests read `fixtures/ab04/`.

use anvil_core::{Anchor, Carried, LineMap, LineMapError};
use anvil_core::{Carried::Mapped, Carried::Unmapped};
use proptest::prelude::*;

const R: fn(u32, u32) -> Anchor = |start, end| Anchor::Range { start, end };
const A: fn(u32) -> Anchor = |line| Anchor::After { line };
type Res = Result<Carried, LineMapError>;

fn parsed(d: &str) -> LineMap {
    let m = LineMap::parse(d);
    assert!(m.is_ok(), "parse failed: {:?}", m.as_ref().err());
    m.unwrap()
}
fn carry(d: &str, path: &str, a: Anchor) -> Res {
    parsed(d).carry(path, a)
}
fn perr(d: &str) -> Option<LineMapError> {
    LineMap::parse(d).err()
}
/// Diff of file `f` with the given hunk header lines.
fn file(hunks: &str) -> String {
    format!("diff --git a/f b/f\n--- a/f\n+++ b/f\n{hunks}")
}
fn fx(name: &str) -> String {
    let p = format!("{}/tests/fixtures/ab04/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(p).unwrap()
}

// ---- RG-1, RG-7: totality, identity ----

#[test]
fn empty_diff_is_identity() {
    assert_eq!(carry("", "f", R(1, 1)), Ok(Mapped(R(1, 1))));
    assert_eq!(carry("", "f", R(794, 794)), Ok(Mapped(R(794, 794))));
    assert_eq!(carry("", "f", A(0)), Ok(Mapped(A(0))));
}

#[test]
fn garbage_is_bad_header_line_1() {
    assert_eq!(perr("garbage"), Some(LineMapError::BadHeader { line: 1 }));
}

#[test]
fn other_file_is_identity() {
    let d = "diff --git a/g b/g\n--- a/g\n+++ b/g\n@@ -5 +5 @@\n-x\n+y\n";
    assert_eq!(carry(d, "f", A(10)), Ok(Mapped(A(10))));
}

#[test]
fn mode_only_section_is_identity() {
    let d = "diff --git a/mode.rs b/mode.rs\nold mode 100644\nnew mode 100755\n";
    assert_eq!(carry(d, "mode.rs", R(5, 5)), Ok(Mapped(R(5, 5))));
}

// ---- RG-2: layout and paths ----

#[test]
fn leading_blank_lines_and_one_section() {
    let d = "\n\ndiff --git a/f b/f\n--- a/f\n+++ b/f\n@@ -5,0 +6,3 @@\n+x\n+y\n+z\n";
    assert_eq!(carry(d, "f", R(794, 794)), Ok(Mapped(R(797, 797))));
}

#[test]
fn text_before_first_section_is_bad_header() {
    assert_eq!(
        perr("hello\ndiff --git a/f b/f\n"),
        Some(LineMapError::BadHeader { line: 1 })
    );
}

#[test]
fn hunk_before_any_section_is_bad_header() {
    assert_eq!(
        perr("@@ -1 +1 @@\n"),
        Some(LineMapError::BadHeader { line: 1 })
    );
}

#[test]
fn path_without_prefix_is_bad_header_with_its_line() {
    let d = "diff --git a/f b/f\n--- f\n+++ f\n@@ -1 +1 @@\n";
    assert_eq!(perr(d), Some(LineMapError::BadHeader { line: 2 }));
}

#[test]
fn undecodable_quoted_path_is_bad_header() {
    let d = "diff --git a/f b/f\n--- \"a/bad\\q\"\n+++ b/f\n@@ -1 +1 @@\n";
    assert_eq!(perr(d), Some(LineMapError::BadHeader { line: 2 }));
}

#[test]
fn structural_fault_in_a_later_section_is_found_whatever_the_path() {
    let d = format!(
        "{}diff --git a/g b/g\n--- a/g\n+++ b/g\n@@ -x +1 @@\n",
        file("@@ -1 +1 @@\n")
    );
    assert_eq!(perr(&d), Some(LineMapError::BadHunk { line: 8 }));
}

#[test]
fn path_with_a_space_ends_at_the_tab() {
    let d = "diff --git a/my file.rs b/my file.rs\n--- a/my file.rs\t\n+++ b/my file.rs\t\n@@ -1,0 +2 @@\n+x\n";
    assert_eq!(carry(d, "my file.rs", R(3, 3)), Ok(Mapped(R(4, 4))));
    assert_eq!(carry(d, "my file.rs\t", R(3, 3)), Ok(Mapped(R(3, 3))));
}

#[test]
fn quoted_path_is_unquoted() {
    let d = "diff --git \"a/quo\\\"te.rs\" \"b/quo\\\"te.rs\"\n--- \"a/quo\\\"te.rs\"\n+++ \"b/quo\\\"te.rs\"\n@@ -1,0 +2 @@\n+x\n";
    assert_eq!(carry(d, "quo\"te.rs", R(3, 3)), Ok(Mapped(R(4, 4))));
    assert_eq!(carry(d, "\"quo\\\"te.rs\"", R(3, 3)), Ok(Mapped(R(3, 3))));
}

#[test]
fn quoted_octal_escape_decodes_to_utf8() {
    // \303\251 = e acute
    let d = "diff --git \"a/caf\\303\\251.rs\" \"b/caf\\303\\251.rs\"\n--- \"a/caf\\303\\251.rs\"\n+++ \"b/caf\\303\\251.rs\"\n@@ -1,0 +2 @@\n+x\n";
    assert_eq!(carry(d, "caf\u{e9}.rs", R(3, 3)), Ok(Mapped(R(4, 4))));
}

#[test]
fn function_context_after_hunk_header_is_accepted() {
    let d = file("@@ -2 +2 @@ fn x\n-a\n+b\n");
    assert_eq!(carry(&d, "f", R(5, 5)), Ok(Mapped(R(5, 5))));
}

#[test]
fn removed_line_shown_as_triple_dash_after_a_hunk_is_body() {
    let d = file("@@ -2,2 +2 @@\n--- x\n-y\n+z\n");
    assert_eq!(carry(&d, "f", R(5, 5)), Ok(Mapped(R(4, 4))));
}

#[test]
fn crlf_lines_are_read() {
    let d = "diff --git a/f b/f\r\n--- a/f\r\n+++ b/f\r\n@@ -5,0 +6,3 @@\r\n+x\r\n";
    assert_eq!(carry(d, "f", R(9, 9)), Ok(Mapped(R(12, 12))));
}

#[test]
fn header_only_lines_parse_and_a_rename_is_gone() {
    let d = "diff --git a/f b/g\ndissimilarity index 12%\nrename from f\nrename to g\n";
    assert_eq!(carry(d, "f", R(3, 3)), Ok(Unmapped));
    let c = "diff --git a/f b/g\nsimilarity index 50%\ncopy from f\ncopy to g\n";
    assert_eq!(carry(c, "f", R(3, 3)), Ok(Mapped(R(3, 3))));
    assert_eq!(carry(c, "g", R(3, 3)), Ok(Unmapped));
}

// ---- RG-3: hunk header grammar ----

#[test]
fn bad_hunk_headers_carry_their_line() {
    for h in [
        "@@ -0,2 +1 @@",
        "@@ -5,0 +5,0 @@",
        "@@ -4294967296 +1 @@",
        "@@ -a +1 @@",
        "@@ -1, +1 @@",
        "@@ -1 @@",
        "@@@ -1 -1 +1 @@@",
        "@@ -+1 +1 @@",
        "@@ -1 +1,4294967296 @@",
    ] {
        let d = file(&format!("{h}\n"));
        assert_eq!(perr(&d), Some(LineMapError::BadHunk { line: 4 }), "{h}");
    }
}

#[test]
fn insertion_at_top_is_valid_and_has_position_1() {
    assert_eq!(
        carry(&file("@@ -0,0 +1,3 @@\n"), "f", R(1, 2)),
        Ok(Mapped(R(4, 5)))
    );
}

// ---- RG-4: hunk order ----

#[test]
fn overlapping_hunks_are_hunk_order() {
    let d = file("@@ -10,2 +9,0 @@\n@@ -11 +10 @@\n");
    assert_eq!(perr(&d), Some(LineMapError::HunkOrder { line: 5 }));
}

#[test]
fn descending_hunks_are_hunk_order() {
    let d = file("@@ -10 +10 @@\n@@ -5,0 +5,1 @@\n");
    assert_eq!(perr(&d), Some(LineMapError::HunkOrder { line: 5 }));
}

#[test]
fn same_position_hunks_are_hunk_order() {
    let d = file("@@ -5,0 +6,1 @@\n@@ -5,0 +7,1 @@\n");
    assert_eq!(perr(&d), Some(LineMapError::HunkOrder { line: 5 }));
}

#[test]
fn touching_hunks_are_valid() {
    let d = file("@@ -10,2 +9,0 @@\n@@ -12 +10 @@\n");
    assert_eq!(carry(&d, "f", R(20, 20)), Ok(Mapped(R(18, 18))));
}

#[test]
fn hunks_of_different_sections_are_not_compared() {
    let d = format!(
        "{}diff --git a/g b/g\n--- a/g\n+++ b/g\n@@ -1 +1 @@\n",
        file("@@ -10 +10 @@\n")
    );
    assert_eq!(carry(&d, "f", R(20, 20)), Ok(Mapped(R(20, 20))));
}

// ---- RG-5: range carry ----

#[test]
fn range_after_an_insertion_shifts() {
    assert_eq!(
        carry(&file("@@ -5,0 +6,3 @@\n"), "f", R(794, 794)),
        Ok(Mapped(R(797, 797)))
    );
}

#[test]
fn range_after_a_deletion_shifts_back() {
    assert_eq!(
        carry(&file("@@ -10,2 +9,0 @@\n"), "f", R(20, 22)),
        Ok(Mapped(R(18, 20)))
    );
}

#[test]
fn range_sums_mixed_hunks() {
    let d = file("@@ -5,0 +6,3 @@\n@@ -10,2 +12,0 @@\n");
    assert_eq!(carry(&d, "f", R(20, 22)), Ok(Mapped(R(21, 23))));
}

#[test]
fn range_before_every_hunk_is_unchanged() {
    assert_eq!(
        carry(&file("@@ -900,0 +901,2 @@\n"), "f", R(794, 794)),
        Ok(Mapped(R(794, 794)))
    );
    assert_eq!(
        carry(&file("@@ -794 +794 @@\n"), "f", R(804, 804)),
        Ok(Mapped(R(804, 804)))
    );
}

#[test]
fn range_edited_is_unmapped() {
    assert_eq!(
        carry(&file("@@ -794 +794 @@\n"), "f", R(794, 794)),
        Ok(Unmapped)
    );
}

#[test]
fn range_inside_a_deleted_block_is_unmapped() {
    assert_eq!(
        carry(&file("@@ -792,5 +791,0 @@\n"), "f", R(794, 794)),
        Ok(Unmapped)
    );
}

#[test]
fn insertion_strictly_inside_a_range_is_unmapped() {
    assert_eq!(
        carry(&file("@@ -795,0 +796,1 @@\n"), "f", R(794, 797)),
        Ok(Unmapped)
    );
}

#[test]
fn insertion_after_the_end_line_does_not_touch() {
    assert_eq!(
        carry(&file("@@ -795,0 +796,1 @@\n"), "f", R(794, 795)),
        Ok(Mapped(R(794, 795)))
    );
    assert_eq!(
        carry(&file("@@ -794,0 +795,1 @@\n"), "f", R(794, 794)),
        Ok(Mapped(R(794, 794)))
    );
}

#[test]
fn insertion_before_the_start_line_shifts() {
    assert_eq!(
        carry(&file("@@ -793,0 +794,1 @@\n"), "f", R(794, 794)),
        Ok(Mapped(R(795, 795)))
    );
}

#[test]
fn adjacent_edit_before_the_range_does_not_touch() {
    assert_eq!(
        carry(&file("@@ -793 +793 @@\n"), "f", R(794, 794)),
        Ok(Mapped(R(794, 794)))
    );
}

#[test]
fn insertion_after_line_1_with_range_1_1_is_after() {
    assert_eq!(
        carry(&file("@@ -1,0 +2,1 @@\n"), "f", R(1, 1)),
        Ok(Mapped(R(1, 1)))
    );
}

#[test]
fn insertion_at_top_shifts_a_range_starting_at_1() {
    assert_eq!(
        carry(&file("@@ -0,0 +1,2 @@\n"), "f", R(1, 1)),
        Ok(Mapped(R(3, 3)))
    );
}

// ---- RG-6: After carry ----

#[test]
fn after_touched_by_edit_of_its_line_is_unmapped() {
    assert_eq!(carry(&file("@@ -10 +10 @@\n"), "f", A(10)), Ok(Unmapped));
}

#[test]
fn after_touched_by_insertion_at_its_line_is_unmapped() {
    assert_eq!(
        carry(&file("@@ -10,0 +11,1 @@\n"), "f", A(10)),
        Ok(Unmapped)
    );
}

#[test]
fn after_shifts_with_hunks_before_it() {
    assert_eq!(
        carry(&file("@@ -5,0 +6,3 @@\n"), "f", A(794)),
        Ok(Mapped(A(797)))
    );
    assert_eq!(
        carry(&file("@@ -10,2 +9,0 @@\n"), "f", A(20)),
        Ok(Mapped(A(18)))
    );
}

#[test]
fn hunk_starting_right_after_the_line_does_not_touch_after() {
    assert_eq!(
        carry(&file("@@ -11 +11 @@\n"), "f", A(10)),
        Ok(Mapped(A(10)))
    );
}

#[test]
fn after_inside_a_deleted_block_is_unmapped() {
    assert_eq!(carry(&file("@@ -8,5 +7,0 @@\n"), "f", A(10)), Ok(Unmapped));
}

#[test]
fn after_zero_only_touched_by_an_insertion_at_the_top() {
    assert_eq!(carry(&file("@@ -0,0 +1,2 @@\n"), "f", A(0)), Ok(Unmapped));
    assert_eq!(
        carry(&file("@@ -0,0 +1,2 @@\n"), "f", A(3)),
        Ok(Mapped(A(5)))
    );
    assert_eq!(
        carry(&file("@@ -1,3 +0,0 @@\n"), "f", A(0)),
        Ok(Mapped(A(0)))
    );
}

// ---- RG-7, RG-8: identity, rename, delete, create, copy, typechange ----

#[test]
fn deleted_file_is_unmapped() {
    let d =
        "diff --git a/f b/f\ndeleted file mode 100644\n--- a/f\n+++ /dev/null\n@@ -1,3 +0,0 @@\n";
    assert_eq!(carry(d, "f", A(0)), Ok(Unmapped));
}

#[test]
fn whole_file_rewrite_is_unmapped() {
    assert_eq!(
        carry(&file("@@ -1,40 +1,45 @@\n"), "f", R(7, 7)),
        Ok(Unmapped)
    );
}

#[test]
fn created_file_is_unmapped() {
    let d = "diff --git a/n b/n\nnew file mode 100644\n--- /dev/null\n+++ b/n\n@@ -0,0 +1,2 @@\n";
    assert_eq!(carry(d, "n", A(0)), Ok(Unmapped));
    assert_eq!(carry(d, "f", A(0)), Ok(Mapped(A(0))));
}

#[test]
fn same_path_in_two_sections_is_unmapped_not_an_error() {
    let d = format!("{0}{0}", file("@@ -2 +2 @@\n"));
    assert_eq!(carry(&d, "f", R(9, 9)), Ok(Unmapped));
}

const PURE_RENAME: &str =
    "diff --git a/f.rs b/g.rs\nsimilarity index 100%\nrename from f.rs\nrename to g.rs\n";

#[test]
fn pure_rename_without_hunk_old_and_new_path_are_unmapped() {
    assert_eq!(carry(PURE_RENAME, "f.rs", R(3, 3)), Ok(Unmapped));
    assert_eq!(carry(PURE_RENAME, "f.rs", A(0)), Ok(Unmapped));
    assert_eq!(carry(PURE_RENAME, "g.rs", R(3, 3)), Ok(Unmapped));
    assert_eq!(carry(PURE_RENAME, "h.rs", R(3, 3)), Ok(Mapped(R(3, 3))));
}

const RENAME_EDIT: &str = "diff --git a/a.rs b/a2.rs\nsimilarity index 93%\nrename from a.rs\nrename to a2.rs\nindex b53ec02..2913402 100644\n--- a/a.rs\n+++ b/a2.rs\n@@ -5 +5 @@\n-205\n+EDIT\n";

#[test]
fn rename_with_edit_old_path_far_from_the_hunk_is_unmapped() {
    assert_eq!(carry(RENAME_EDIT, "a.rs", R(10, 10)), Ok(Unmapped));
}

#[test]
fn rename_with_edit_new_path_is_unmapped() {
    assert_eq!(carry(RENAME_EDIT, "a2.rs", R(10, 10)), Ok(Unmapped));
}

#[test]
fn rename_then_edit_with_a_space_in_the_path() {
    let d = "diff --git a/my file.rs b/my new.rs\nsimilarity index 97%\nrename from my file.rs\nrename to my new.rs\nindex 65065b0..b2cf813 100644\n--- a/my file.rs\t\n+++ b/my new.rs\t\n@@ -5 +4,0 @@\n-305\n";
    assert_eq!(carry(d, "my file.rs", A(20)), Ok(Unmapped));
    assert_eq!(carry(d, "my new.rs", R(3, 3)), Ok(Unmapped));
}

#[test]
fn quoted_pure_rename_is_unmapped_on_both_paths() {
    let d = "diff --git \"a/quo\\\"te.rs\" \"b/quo\\\"te2.rs\"\nsimilarity index 100%\nrename from \"quo\\\"te.rs\"\nrename to \"quo\\\"te2.rs\"\n";
    assert_eq!(carry(d, "quo\"te.rs", R(3, 3)), Ok(Unmapped));
    assert_eq!(carry(d, "quo\"te2.rs", R(3, 3)), Ok(Unmapped));
}

#[test]
fn binary_section_is_unmapped() {
    let d = "diff --git a/bin.rs b/bin.rs\nindex f00c965..b033488 100644\nBinary files a/bin.rs and b/bin.rs differ\n";
    assert_eq!(carry(d, "bin.rs", R(10, 10)), Ok(Unmapped));
    assert_eq!(carry(d, "bin.rs", A(0)), Ok(Unmapped));
    assert_eq!(carry(d, "other.rs", A(0)), Ok(Mapped(A(0))));
}

#[test]
fn git_binary_patch_section_is_unmapped() {
    let d = "diff --git a/b.bin b/b.bin\nindex 1111111..2222222 100644\nGIT binary patch\nliteral 1\nIcmZ\n\nliteral 0\nHcmV?d00001\n\n";
    assert_eq!(carry(d, "b.bin", R(1, 1)), Ok(Unmapped));
}

#[test]
fn quoted_empty_file_deletion_without_dashes_is_unmapped() {
    let d = "diff --git \"a/\\\"q\\\".rs\" \"b/\\\"q\\\".rs\"\ndeleted file mode 100644\nindex e69de29..0000000\n";
    assert_eq!(carry(d, "\"q\".rs", A(0)), Ok(Unmapped));
    assert_eq!(carry(d, "other.rs", A(0)), Ok(Mapped(A(0))));
}

#[test]
fn plain_empty_file_deletion_without_dashes_is_unmapped() {
    let d = "diff --git a/e.rs b/e.rs\ndeleted file mode 100644\nindex e69de29..0000000\n";
    assert_eq!(carry(d, "e.rs", A(0)), Ok(Unmapped));
}

/// Real `git diff --find-copies-harder` (diff.renames=copies) output: a copy section then a typechange.
const COPY_TYPECHANGE: &str = "diff --git a/src.rs b/dup.rs\nsimilarity index 98%\ncopy from src.rs\ncopy to dup.rs\nindex 1c99002..bb3ce98 100644\n--- a/src.rs\n+++ b/dup.rs\n@@ -5,0 +6 @@\n+X\ndiff --git a/tc.rs b/tc.rs\ndeleted file mode 100644\nindex 718f4d2..0000000\n--- a/tc.rs\n+++ /dev/null\n@@ -1 +0,0 @@\n-t\ndiff --git a/tc.rs b/tc.rs\nnew file mode 120000\nindex 0000000..fc9dfa1\n--- /dev/null\n+++ b/tc.rs\n@@ -0,0 +1 @@\n+src.rs\n\\ No newline at end of file\n";

#[test]
fn copy_source_is_identity_and_destination_unmapped() {
    assert_eq!(
        carry(COPY_TYPECHANGE, "src.rs", R(10, 10)),
        Ok(Mapped(R(10, 10)))
    );
    assert_eq!(carry(COPY_TYPECHANGE, "dup.rs", R(10, 10)), Ok(Unmapped));
}

#[test]
fn copy_source_with_its_own_modification_uses_that_section_only() {
    let d = format!(
        "{COPY_TYPECHANGE}diff --git a/src.rs b/src.rs\n--- a/src.rs\n+++ b/src.rs\n@@ -2 +2 @@\n-2\n+K\n"
    );
    assert_eq!(carry(&d, "src.rs", R(10, 10)), Ok(Mapped(R(10, 10))));
    assert_eq!(carry(&d, "src.rs", R(2, 2)), Ok(Unmapped));
}

#[test]
fn typechange_is_unmapped_for_the_path_and_identity_for_others() {
    assert_eq!(carry(COPY_TYPECHANGE, "tc.rs", A(0)), Ok(Unmapped));
    assert_eq!(carry(COPY_TYPECHANGE, "tc.rs", R(1, 1)), Ok(Unmapped));
    assert_eq!(
        carry(COPY_TYPECHANGE, "other.rs", R(1, 1)),
        Ok(Mapped(R(1, 1)))
    );
}

// ---- RG-9: anchors and bounds ----

#[test]
fn invalid_anchors_are_bad_anchor() {
    let m = parsed("");
    assert_eq!(m.carry("f", R(0, 3)), Err(LineMapError::BadAnchor));
    assert_eq!(m.carry("f", R(5, 4)), Err(LineMapError::BadAnchor));
    assert_eq!(m.carry("f", R(0, 0)), Err(LineMapError::BadAnchor));
}

#[test]
fn bad_anchor_wins_even_when_the_path_has_no_section() {
    assert_eq!(
        carry(&file("@@ -2 +2 @@\n"), "zzz", R(0, 3)),
        Err(LineMapError::BadAnchor)
    );
}

#[test]
fn carry_beyond_u32_is_overflow() {
    let d = file("@@ -1,0 +2,4294967295 @@\n");
    assert_eq!(carry(&d, "f", R(5, 5)), Err(LineMapError::Overflow));
    let e = file("@@ -1,0 +2 @@\n");
    assert_eq!(
        carry(&e, "f", R(u32::MAX, u32::MAX)),
        Err(LineMapError::Overflow)
    );
    assert_eq!(carry(&e, "f", A(u32::MAX)), Err(LineMapError::Overflow));
}

#[test]
fn touch_at_u32_max_needs_no_arithmetic() {
    assert_eq!(
        carry(&file("@@ -4294967295,0 +1 @@\n"), "f", A(u32::MAX)),
        Ok(Unmapped)
    );
}

#[test]
fn shift_ending_exactly_at_u32_max_is_fine() {
    let d = file("@@ -1,0 +2,4 @@\n");
    assert_eq!(
        carry(&d, "f", R(u32::MAX - 4, u32::MAX - 4)),
        Ok(Mapped(R(u32::MAX, u32::MAX)))
    );
}

// ---- RG-10: properties ----

/// Header and hunk atoms for `generated_diffs_never_panic`: valid, quoted, broken and extreme variants.
const ATOMS: &[&str] = &[
    "diff --git a/f b/f\n",
    "diff --git \"a/f\" \"b/f\"\n",
    "diff --git a/f\n",
    "diff --git a/g b/g\n",
    "--- a/f\n",
    "+++ b/f\n",
    "--- /dev/null\n",
    "+++ /dev/null\n",
    "--- a/f\t\n",
    "rename from f\n",
    "rename to g\n",
    "copy from f\n",
    "copy to g\n",
    "new file mode 100644\n",
    "deleted file mode 100644\n",
    "Binary files a/f and b/f differ\n",
    "GIT binary patch\n",
    "@@ -1 +1 @@\n",
    "@@ -5,0 +6,3 @@\n",
    "@@ -10,2 +9,0 @@\n",
    "@@ -0,0 +1 @@\n",
    "@@ -0,2 +1 @@\n",
    "@@ -4294967295,4294967295 +1 @@\n",
    "@@ -1,4294967296 +1 @@\n",
    "@@@ -1 -1 +1 @@@\n",
    "@@ -1,\n",
    "@@ -3 +3 @@ ctx\n",
    "@@ -1,0 +2,4294967295 @@\n",
    "@@ -2 +2,4294967295 @@\n",
    "-x\n",
    "+y\n",
    "\r\n",
    "\n",
    "garbage\n",
    "caf\u{e9} \\303\\251\n",
];

proptest! {
    #[test]
    fn arbitrary_text_never_panics(s in any::<String>(), p in any::<String>()) {
        if let Ok(m) = LineMap::parse(&s) {
            let _ = m.carry(&p, R(1, 3));
            let _ = m.carry("f", A(0));
        }
    }

    // RG-10: generated mixes of valid and mutated header/hunk lines; parse then carry at the extremes.
    #[test]
    fn generated_diffs_never_panic(idx in prop::collection::vec(0..ATOMS.len(), 0..10)) {
        let d: String = idx.iter().map(|&i| ATOMS[i]).collect();
        if let Ok(m) = LineMap::parse(&d) {
            for p in ["f", "g", "f2", "a b"] {
                for a in [R(1, 1), R(u32::MAX, u32::MAX), R(1, u32::MAX), A(0), A(u32::MAX)] {
                    let _ = m.carry(p, a);
                }
            }
        }
    }

    // Model computed here from literal-built hunks: (gap, old count, new count).
    #[test]
    fn range_above_all_hunks_shifts_by_the_summed_delta(
        hs in prop::collection::vec((1u32..50, 0u32..5, 0u32..5), 0..8),
        off in 1u32..100,
        len in 0u32..4,
    ) {
        let (mut diff, mut cur, mut sum) = (String::new(), 0u32, 0i64);
        for (gap, b, d) in hs {
            if b == 0 && d == 0 { continue; }
            let a = cur + gap;
            let start = if b > 0 { a } else { a + 1 };
            let c = i64::from(start) + sum - i64::from(d == 0);
            let oc = if b == 1 { String::new() } else { format!(",{b}") };
            let nc = if d == 1 { String::new() } else { format!(",{d}") };
            diff.push_str(&format!("@@ -{a}{oc} +{c}{nc} @@\n"));
            sum += i64::from(d) - i64::from(b);
            cur = start + b;
        }
        let s = cur + off;
        let want = u32::try_from(i64::from(s) + sum).unwrap();
        let got = carry(&file(&diff), "f", R(s, s + len));
        prop_assert_eq!(got, Ok(Mapped(R(want, want + len))));
    }
}

// ---- RG-12: fixture F-AB04 ----

fn json_anchor(v: &serde_json::Value) -> Anchor {
    match (v.get("range"), v.get("after")) {
        (Some(r), None) => R(r[0].as_u64().unwrap() as u32, r[1].as_u64().unwrap() as u32),
        (None, Some(n)) => A(n.as_u64().unwrap() as u32),
        _ => panic!("bad anchor json {v}"),
    }
}
fn json_carried(v: &serde_json::Value) -> Carried {
    if v == "unmapped" {
        Unmapped
    } else {
        Mapped(json_anchor(v))
    }
}
fn expected() -> serde_json::Value {
    serde_json::from_str(&fx("expected.json")).unwrap()
}

#[test]
fn fixture_base_lines_794_and_804_are_the_asserts() {
    let base = fx("base.rs");
    let lines: Vec<&str> = base.lines().collect();
    assert_eq!(lines.len(), 2349);
    assert_eq!(lines[793], "    assert_eq!(f.ids_of(), [\"e1\"]);");
    assert_eq!(lines[803], "    assert_eq!(f.ids_of(), [\"e1\"]);");
    // the labelled anchors are the ones of expected.json
    let e = expected();
    assert_eq!(json_anchor(&e["anchors"]["h1"]), R(794, 794));
    assert_eq!(json_anchor(&e["anchors"]["h2"]), R(804, 804));
    assert_eq!(
        carry("", e["path"].as_str().unwrap(), R(794, 794)),
        Ok(Mapped(R(794, 794)))
    );
}

fn body(patch: &str) -> Vec<&str> {
    patch
        .lines()
        .filter(|l| {
            (l.starts_with('+') || l.starts_with('-'))
                && !l.starts_with("+++")
                && !l.starts_with("---")
        })
        .collect()
}

#[test]
fn fixture_h1_and_h2_have_the_same_body_and_their_old_sides() {
    let (h1, h2) = (fx("h1.patch"), fx("h2.patch"));
    assert_eq!(
        body(&h1),
        [
            "-    assert_eq!(f.ids_of(), [\"e1\"]);",
            "+    assert_eq!(f.ids_of(), [\"e1\", \"e2\"]);"
        ]
    );
    assert_eq!(body(&h1), body(&h2));
    assert!(h1.lines().any(|l| l.starts_with("@@ -794 +794 @@")));
    assert!(h2.lines().any(|l| l.starts_with("@@ -804 +804 @@")));
    let p = expected()["path"].as_str().unwrap().to_owned();
    assert_eq!(carry(&h1, &p, R(794, 794)), Ok(Unmapped));
    assert_eq!(carry(&h2, &p, R(804, 804)), Ok(Unmapped));
}

#[test]
fn fixture_carried_anchors_per_scenario() {
    let e = expected();
    let path = e["path"].as_str().unwrap();
    let diffs = [
        ("same_base", String::new()),
        ("main_shift", fx("main_shift.patch")),
        ("main_edit", fx("main_edit.patch")),
        ("main_delete", fx("main_delete.patch")),
        ("main_edit_804", fx("main_edit_804.patch")),
    ];
    for (name, diff) in diffs {
        for h in ["h1", "h2"] {
            let got = carry(&diff, path, json_anchor(&e["anchors"][h]));
            assert_eq!(got, Ok(json_carried(&e["carried"][name][h])), "{name} {h}");
        }
    }
}

#[test]
fn fixture_main_shift_keeps_the_two_anchors_distinct() {
    let e = expected();
    let path = e["path"].as_str().unwrap();
    let d = fx("main_shift.patch");
    let c1 = carry(&d, path, json_anchor(&e["anchors"]["h1"]));
    let c2 = carry(&d, path, json_anchor(&e["anchors"]["h2"]));
    assert!(matches!(c1, Ok(Mapped(_))) && matches!(c2, Ok(Mapped(_))));
    assert_ne!(c1, c2);
}

#[test]
fn fixture_paths_patch_pins_the_tab_rule_and_unquoting() {
    let d = fx("paths.patch");
    assert_eq!(carry(&d, "my file.rs", R(3, 3)), Ok(Mapped(R(4, 4))));
    assert_eq!(carry(&d, "quo\"te.rs", R(3, 3)), Ok(Mapped(R(4, 4))));
    assert_eq!(carry(&d, "other.rs", R(3, 3)), Ok(Mapped(R(3, 3))));
}

#[test]
fn fixture_renames_patch_matches_expected_json() {
    let d = fx("renames.patch");
    let m = parsed(&d);
    let e = expected();
    let list = e["renames"].as_array().unwrap();
    assert_eq!(list.len(), 16);
    for c in list {
        let (path, a) = (c["path"].as_str().unwrap(), json_anchor(&c["anchor"]));
        assert_eq!(
            m.carry(path, a),
            Ok(json_carried(&c["carried"])),
            "{path} {a:?}"
        );
    }
}

#[test]
fn fixture_rename_with_edit_old_and_new_paths_both_unmapped() {
    let m = parsed(&fx("renames.patch"));
    for (p, a) in [
        ("a.rs", R(10, 10)),
        ("a2.rs", R(10, 10)),
        ("b.rs", R(15, 15)),
        ("b2.rs", R(15, 15)),
        ("b.rs", R(3, 3)),
    ] {
        assert_eq!(m.carry(p, a), Ok(Unmapped), "{p}");
    }
}

// ---- ST-208 T-12: the anchors of a diff (RG-208-33) ----

#[test]
fn anchors_lists_each_hunk_on_its_base_path() {
    let diff = "\
diff --git a/x.rs b/x.rs
--- a/x.rs
+++ b/x.rs
@@ -0,0 +1,2 @@
+a
+b
@@ -5,0 +8,3 @@ fn f() {
+c
+d
+e
@@ -794 +800 @@
-x
+y
@@ -800,5 +805,0 @@
-1
-2
-3
-4
-5
diff --git a/f.rs b/g.rs
similarity index 90%
rename from f.rs
rename to g.rs
--- a/f.rs
+++ b/g.rs
@@ -5 +5 @@
-x
+y
diff --git \"a/q\\\"t.rs\" \"b/q\\\"t.rs\"
--- \"a/q\\\"t.rs\"
+++ \"b/q\\\"t.rs\"
@@ -1 +1 @@
-x
+y
diff --git a/dead.rs b/dead.rs
deleted file mode 100644
--- a/dead.rs
+++ /dev/null
@@ -1,2 +0,0 @@
-x
-y
";
    let map = LineMap::parse(diff).unwrap();
    let got: Vec<_> = map.anchors().collect();
    let range = |start, end| Anchor::Range { start, end };
    assert_eq!(
        got,
        [
            ("x.rs", Anchor::After { line: 0 }),
            ("x.rs", Anchor::After { line: 5 }),
            ("x.rs", range(794, 794)),
            ("x.rs", range(800, 804)),
            ("f.rs", range(5, 5)),
            ("q\"t.rs", range(1, 1)),
            ("dead.rs", range(1, 2)),
        ]
    );
}

#[test]
fn anchors_skips_created_binary_and_mode_only_sections() {
    let diff = "\
diff --git a/new.rs b/new.rs
new file mode 100644
--- /dev/null
+++ b/new.rs
@@ -0,0 +1 @@
+a
diff --git a/i.png b/i.png
index 1111111111111111111111111111111111111111..2222222222222222222222222222222222222222 100644
Binary files a/i.png and b/i.png differ
diff --git a/run.sh b/run.sh
old mode 100644
new mode 100755
diff --git a/k.rs b/k.rs
--- a/k.rs
+++ b/k.rs
@@ -3 +3 @@
-a
+b
";
    let map = LineMap::parse(diff).unwrap();
    let got: Vec<_> = map.anchors().collect();
    assert_eq!(got, [("k.rs", Anchor::Range { start: 3, end: 3 })]);
}

/// An end over `u32::MAX` is never rounded to a real line: `carry` refuses it.
#[test]
fn anchors_marks_a_range_that_does_not_fit() {
    let max = u32::MAX;
    let at = |hunk: &str| parsed(&file(hunk)).anchors().next().unwrap().1;
    assert_eq!(at("@@ -4294967295 +1 @@\n"), R(max, max));
    assert_eq!(at("@@ -4294967294,2 +1 @@\n"), R(max - 1, max));
    let over = at("@@ -4294967295,2 +1 @@\n");
    assert_eq!(over, R(max, 0));
    assert_eq!(carry("", "f", over), Err(LineMapError::BadAnchor));
}
