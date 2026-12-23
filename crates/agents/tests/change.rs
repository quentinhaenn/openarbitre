//! ST-208 T-12 to T-15, pure half: patch text, anchors, validated change, cycle gate, `rebind`,
//! `end_with` (RG-208-27, 30, 32 to 36, 40, 42). The diffs are literal `CANON` output.

use anvil_agents::change::{
    AnchorRec, Change, LineMove, NOT_REQUIRED_YET, PrChange, cycle_gate, lines_between, normalise,
    validated_change,
};
use anvil_agents::chantier::{
    Actor, Applied, Call, Chantier, End, PilotEvent, State, Step, builtin_light,
};
use anvil_agents::refusal::*;
use anvil_core::{Anchor, Carried, LineMap};
use proptest::prelude::*;

const PR: &str = "acme/app#33";
const HASH: &str = "1111111111111111111111111111111111111111111111111111111111111111";

const EDIT: &str = "\
diff --git a/f.rs b/f.rs
index 1111111111111111111111111111111111111111..2222222222222222222222222222222222222222 100644
--- a/f.rs
+++ b/f.rs
@@ -42 +42 @@ fn main() {
-a b
+ab
";

fn text(diff: &str) -> Vec<u8> {
    normalise(diff.as_bytes()).unwrap().text
}

fn at(path: &str, start: u32, end: u32) -> AnchorRec {
    AnchorRec {
        path: path.into(),
        anchor: Anchor::Range { start, end },
    }
}

fn after(path: &str, line: u32) -> AnchorRec {
    AnchorRec {
        path: path.into(),
        anchor: Anchor::After { line },
    }
}

// ---- T-12: patch text ----

#[test]
fn normalised_text_of_a_one_line_edit() {
    let want = "diff --git a/f.rs b/f.rs\n--- a/f.rs\n+++ b/f.rs\n@@\n-a b\n+ab\n";
    let got = normalise(EDIT.as_bytes()).unwrap();
    assert_eq!(String::from_utf8(got.text).unwrap(), want);
    assert_eq!(got.anchors, [at("f.rs", 42, 42)]);
}

#[test]
fn index_and_hunk_numbers_do_not_change_the_text() {
    let moved = EDIT
        .replace("@@ -42 +42 @@ fn main() {", "@@ -44 +44 @@ fn other() {")
        .replace("2222222222", "3333333333");
    assert_ne!(moved, EDIT);
    assert_eq!(text(&moved), text(EDIT));
    let anchors = normalise(moved.as_bytes()).unwrap().anchors;
    assert_eq!(anchors, [at("f.rs", 44, 44)]);
}

#[test]
fn every_byte_the_pr_brings_counts() {
    let base = text(EDIT);
    let other = [
        ("one byte", EDIT.replace("+ab", "+ac")),
        ("whitespace", EDIT.replace("+ab", "+a  b")),
        ("trailing space", EDIT.replace("+ab", "+ab ")),
        ("crlf", EDIT.replace("+ab\n", "+ab\r\n")),
        ("path", EDIT.replace("f.rs", "g.rs")),
        ("tab suffix", EDIT.replace("--- a/f.rs\n", "--- a/f.rs\t\n")),
        (
            "no newline",
            format!("{EDIT}\\ No newline at end of file\n"),
        ),
        (
            "mode",
            EDIT.replace("index", "old mode 100644\nnew mode 100755\nindex"),
        ),
        (
            "split hunk",
            EDIT.replace("+ab\n", "@@ -42,0 +42 @@\n+ab\n"),
        ),
    ];
    for (what, diff) in other {
        assert_ne!(text(&diff), base, "{what}");
    }
}

/// A removed line `index x`, `-- x` or `@@ x` is content, not a header.
#[test]
fn content_that_looks_like_a_header_is_kept() {
    let diff = "\
diff --git a/f.rs b/f.rs
--- a/f.rs
+++ b/f.rs
@@ -1,3 +1,2 @@
-index 1
--- a/other.rs
-@@ -9 +9 @@
+similarity index 3%
+++ b/other.rs
";
    let got = normalise(diff.as_bytes()).unwrap();
    let want = diff.replace("@@ -1,3 +1,2 @@", "@@");
    assert_eq!(String::from_utf8(got.text).unwrap(), want);
    assert_eq!(got.anchors, [at("f.rs", 1, 3)]);
}

#[test]
fn non_utf8_byte_change_changes_the_text() {
    let with = |b: u8| {
        let mut d = EDIT.replace("+ab\n", "+a").into_bytes();
        d.extend([b, b'\n']);
        normalise(&d).unwrap()
    };
    assert_ne!(with(0xe9).text, with(0xe8).text);
    assert!(with(0xe9).text.ends_with(b"+a\xe9\n"));
    assert_eq!(with(0xe9).anchors, [at("f.rs", 42, 42)]);
}

#[test]
fn empty_diff_is_empty() {
    let got = normalise(b"").unwrap();
    assert_eq!((got.text, got.anchors), (vec![], vec![]));
}

#[test]
fn empty_file_added_is_in_the_text_without_an_anchor() {
    let diff = "\
diff --git a/e b/e
new file mode 100644
index 0000000000000000000000000000000000000000..e69de29bb2d1d6434b8b29ae775ad8c2e48c5391
";
    let got = normalise(diff.as_bytes()).unwrap();
    assert_eq!(
        String::from_utf8(got.text).unwrap(),
        "diff --git a/e b/e\nnew file mode 100644\n"
    );
    assert_eq!(got.anchors, []);
}

#[test]
fn rename_keeps_rename_lines_drops_similarity_and_anchors_the_old_path() {
    let diff = "\
diff --git a/f.rs b/g.rs
similarity index 90%
rename from f.rs
rename to g.rs
index 1111111111111111111111111111111111111111..2222222222222222222222222222222222222222 100644
--- a/f.rs
+++ b/g.rs
@@ -5 +5 @@
-x
+y
";
    let got = normalise(diff.as_bytes()).unwrap();
    assert_eq!(
        String::from_utf8(got.text).unwrap(),
        "diff --git a/f.rs b/g.rs\nrename from f.rs\nrename to g.rs\n--- a/f.rs\n+++ b/g.rs\n@@\n-x\n+y\n"
    );
    assert_eq!(got.anchors, [at("f.rs", 5, 5)]);
}

#[test]
fn anchors_of_two_hunks_are_in_diff_order() {
    let diff = EDIT.to_string() + "@@ -51,0 +52 @@\n+z\n";
    let got = normalise(diff.as_bytes()).unwrap().anchors;
    assert_eq!(got, [at("f.rs", 42, 42), after("f.rs", 51)]);
}

#[test]
fn a_diff_that_does_not_parse_is_an_error() {
    assert!(normalise(b"fatal: bad object\n").is_err());
    // the last one parses, but its end does not fit in a line number
    for hunk in [
        "@@ -x +42 @@",
        "@@ -4294967296 +42 @@",
        "@@ -4294967295,2 +42 @@",
    ] {
        let bad = EDIT.replace("@@ -42 +42 @@", hunk);
        assert!(normalise(bad.as_bytes()).is_err(), "{hunk}");
    }
}

/// Two paths that differ by a non-UTF-8 byte must not share an anchor path.
#[test]
fn non_utf8_path_with_an_anchor_is_an_error() {
    let raw = |d: &str| -> Vec<u8> {
        let parts: Vec<&[u8]> = d.split("f.rs").map(str::as_bytes).collect();
        parts.join(&b"f\xff.rs"[..])
    };
    assert!(normalise(&raw(EDIT)).is_err());
}

// ---- T-13: binary sections ----

const BINARY: &str = "\
diff --git a/i.png b/i.png
index 1111111111111111111111111111111111111111..2222222222222222222222222222222222222222 100644
Binary files a/i.png and b/i.png differ
";

#[test]
fn binary_change_changes_the_text_via_blob_ids() {
    assert_eq!(String::from_utf8(text(BINARY)).unwrap(), BINARY);
    assert_ne!(text(&BINARY.replace("2222", "3333")), text(BINARY));
    assert_eq!(normalise(BINARY.as_bytes()).unwrap().anchors, []);
}

/// The kept `index` line is the one of the binary section only.
#[test]
fn a_text_section_beside_a_binary_one_still_drops_its_index_line() {
    let both = format!("{EDIT}{BINARY}{}", EDIT.replace("f.rs", "z.rs"));
    let got = String::from_utf8(text(&both)).unwrap();
    assert_eq!(got.matches("index ").count(), 1);
    assert!(got.contains(BINARY));
}

// ---- T-14: the validated change and the gate ----

fn change(patch: &str, anchors: Vec<AnchorRec>) -> Change {
    Change {
        merge_base: "m0".into(),
        patch: patch.into(),
        anchors,
        target: "main".into(),
    }
}

/// Every phase validated, PR set; the last submission carries `p1` on `f.rs:42`.
fn validated() -> Chantier {
    let mut c = Chantier::create(&builtin_light(), "system", 1);
    c.review = PR.into();
    for (role, patch) in [("planner", "p0"), ("codeur", "p0"), ("reviewer", "p1")] {
        c = c.submit(role, "s-1", 2).unwrap().next;
        c.history.last_mut().unwrap().change = Some(change(patch, vec![at("f.rs", 42, 42)]));
        c = c.decide("validate", 3).unwrap().next;
    }
    c
}

/// The PR at head `h2`: `patch`, its anchors now, and where the validated ones were carried.
fn pr(patch: &str, now: Vec<AnchorRec>, carried: Vec<Carried>) -> PrChange {
    PrChange {
        head: "h2".into(),
        change: Change {
            merge_base: "m1".into(),
            ..change(patch, now)
        },
        carried,
    }
}

fn to(start: u32) -> Carried {
    Carried::Mapped(Anchor::Range { start, end: start })
}

fn same() -> PrChange {
    pr("p1", vec![at("f.rs", 42, 42)], vec![to(42)])
}

fn gate(c: &Chantier, pr: Option<&PrChange>) -> Result<Option<String>, Vec<(String, String)>> {
    cycle_gate(c, "st-1", pr, NOT_REQUIRED_YET)
        .map(|h| h.map(String::from))
        .map_err(|r| r.into_iter().map(|r| (r.id.into(), r.field)).collect())
}

fn changed(detail: &str) -> Result<Option<String>, Vec<(String, String)>> {
    Err(vec![("pr_patch_changed".into(), detail.into())])
}

#[test]
fn the_same_change_passes_and_names_the_head() {
    assert_eq!(gate(&validated(), Some(&same())), Ok(Some("h2".into())));
}

#[test]
fn line_shift_from_main_keeps_validation() {
    let p = pr("p1", vec![at("f.rs", 44, 44)], vec![to(44)]);
    assert_eq!(gate(&validated(), Some(&p)), Ok(Some("h2".into())));
}

#[test]
fn gate_refuses_when_a_phase_is_not_validated_and_says_nothing_else() {
    let c = validated().reopen("code", 9).unwrap().next;
    let p = pr("other", vec![], vec![]);
    let failed = [Refusal::new("tests_failed", "tests", "red")];
    let got = cycle_gate(&c, "st-1", Some(&p), &failed).unwrap_err();
    let ids: Vec<_> = got.iter().map(|r| (r.id, r.field.as_str())).collect();
    assert_eq!(ids, [("phase_not_validated", "chantier")]);
}

#[test]
fn gate_refuses_changed_patch() {
    let p = pr("p2", vec![at("f.rs", 42, 42)], vec![to(42)]);
    assert_eq!(gate(&validated(), Some(&p)), changed("patch"));
}

#[test]
fn gate_refuses_anchors_that_do_not_land_on_the_current_ones() {
    let now = || vec![at("f.rs", 42, 42)];
    let cases = [
        (
            "AB-04, same edit at line 46",
            vec![at("f.rs", 46, 46)],
            vec![to(42)],
        ),
        ("unmapped", now(), vec![Carried::Unmapped]),
        ("other path", vec![at("g.rs", 42, 42)], vec![to(42)]),
        ("other kind", vec![after("f.rs", 42)], vec![to(42)]),
        ("nothing carried", now(), vec![]),
        ("one more carried", now(), vec![to(42), to(50)]),
        (
            "one more now",
            vec![at("f.rs", 42, 42), at("f.rs", 50, 50)],
            vec![to(42)],
        ),
        (
            "one more on both",
            vec![at("f.rs", 42, 42), at("f.rs", 50, 50)],
            vec![to(42), to(50)],
        ),
        ("none left", vec![], vec![]),
    ];
    for (what, now, carried) in cases {
        let got = gate(&validated(), Some(&pr("p1", now, carried)));
        assert_eq!(got, changed("anchors"), "{what}");
    }
}

#[test]
fn unreadable_is_never_unchanged() {
    assert_eq!(gate(&validated(), None), changed("unreadable"));
}

/// An old work item recorded no change: its PR cannot be compared.
#[test]
fn a_pr_without_a_recorded_change_is_unreadable() {
    let mut c = validated();
    c.history.iter_mut().for_each(|e| e.change = None);
    assert_eq!(validated_change(&c), None);
    assert_eq!(gate(&c, Some(&same())), changed("unreadable"));
}

#[test]
fn a_work_item_without_a_pr_has_no_change_to_check() {
    let mut c = validated();
    c.review = String::new();
    assert_eq!(gate(&c, None), Ok(None));
    // a PR found another way is compared all the same
    assert_eq!(gate(&c, Some(&same())), Ok(Some("h2".into())));
    let other = pr("p2", vec![at("f.rs", 42, 42)], vec![to(42)]);
    assert_eq!(gate(&c, Some(&other)), changed("patch"));
}

/// `amend []` drops the phases left, so "all validated" does not say the last submission was
/// accepted (review F1).
#[test]
fn a_submission_the_pilot_did_not_accept_is_never_the_validated_change() {
    let resubmitted = |phase: &str, role: &str| {
        let c = validated().reopen(phase, 9).unwrap().next;
        let mut c = c.submit(role, "s-2", 10).unwrap().next;
        c.history.last_mut().unwrap().change = Some(change("p2", vec![at("f.rs", 42, 42)]));
        c
    };
    let waiting = resubmitted("review", "reviewer");
    let rejected = waiting.decide("resume", 11).unwrap().next;
    let code = resubmitted("code", "codeur");
    let bad = pr("p2", vec![at("f.rs", 42, 42)], vec![to(42)]);
    for (what, c) in [("waiting", waiting), ("rejected", rejected), ("code", code)] {
        let c = c.amend(&[], 12).unwrap().next;
        assert!(c.all_validated(), "{what}");
        assert_eq!(validated_change(&c).unwrap().patch, "p0", "{what}");
        assert_eq!(gate(&c, Some(&bad)), changed("patch"), "{what}");
    }
}

#[test]
fn a_submission_accepted_after_a_rebind_replaces_it() {
    let c = validated();
    let p = pr("p2", vec![], vec![]);
    let c = stepped(rebind(&c, c.rev(), "h2", Some(&p))).next;
    assert_eq!(validated_change(&c).unwrap().patch, "p2");
    let c = c.reopen("review", 21).unwrap().next;
    let mut c = c.submit("reviewer", "s-2", 22).unwrap().next;
    c.history.last_mut().unwrap().change = Some(change("p3", vec![]));
    let c = c.decide("validate", 23).unwrap().next;
    assert_eq!(validated_change(&c).unwrap().patch, "p3");
}

/// `main` and `release` at one commit: head, merge base and patch are the same for both.
#[test]
fn a_pull_request_moved_to_another_branch_is_not_the_validated_change() {
    let detail = |c: &Chantier, p: &PrChange| {
        let r = cycle_gate(c, "st-1", Some(p), NOT_REQUIRED_YET).unwrap_err();
        assert_eq!((r.len(), r[0].id), (1, "pr_patch_changed"));
        r[0].field.clone()
    };
    let c = validated();
    let mut moved = same();
    moved.change.target = "release".into();
    assert_eq!(detail(&c, &moved), "target");
    // a target that is not known, now or when it was validated, never reads as the same
    let mut unknown = same();
    unknown.change.target = String::new();
    assert_eq!(detail(&c, &unknown), "unreadable");
    let mut old = validated();
    let changes = old.history.iter_mut().filter_map(|e| e.change.as_mut());
    changes.for_each(|x| x.target = String::new());
    assert_eq!(detail(&old, &same()), "unreadable");
    assert_eq!(detail(&old, &unknown), "unreadable");
}

#[test]
fn check_refusals_are_forwarded_after_the_change() {
    let failed = [Refusal::new("tests_failed", "tests", "red")];
    let p = pr("p2", vec![], vec![]);
    let ids = |r: Vec<Refusal>| r.into_iter().map(|r| r.id).collect::<Vec<_>>();
    let c = validated();
    let got = cycle_gate(&c, "st-1", Some(&same()), &failed).unwrap_err();
    assert_eq!(ids(got), ["tests_failed"]);
    let got = cycle_gate(&c, "st-1", Some(&p), &failed).unwrap_err();
    assert_eq!(ids(got), ["pr_patch_changed", "tests_failed"]);
}

#[test]
fn the_validated_change_is_the_latest_recorded_one() {
    let mut c = validated();
    assert_eq!(validated_change(&c).unwrap().patch, "p1");
    // kinds other than `submitted` and `rebound` never carry the validated change
    c.history.last_mut().unwrap().change = Some(change("p9", vec![]));
    assert_eq!(validated_change(&c).unwrap().patch, "p1");
}

proptest! {
    /// RG-208-40: the gate passes on one combination only, and a check never opens it.
    #[test]
    fn the_gate_passes_only_when_everything_holds(
        done in any::<bool>(), has_pr in any::<bool>(), read in any::<bool>(),
        patch in any::<bool>(), line in 41u32..44, mapped in any::<bool>(), check in any::<bool>(),
    ) {
        let mut c = validated();
        if !done { c = c.reopen("review", 9).unwrap().next; }
        if !has_pr { c.review = String::new(); }
        let p = pr(
            if patch { "p1" } else { "p2" },
            vec![at("f.rs", 42, 42)],
            vec![if mapped { to(line) } else { Carried::Unmapped }],
        );
        let failed = [Refusal::new("tests_failed", "tests", "red")];
        let checks = if check { NOT_REQUIRED_YET } else { &failed[..] };
        let ok = cycle_gate(&c, "st-1", read.then_some(&p), checks).is_ok();
        let holds = patch && mapped && line == 42;
        prop_assert_eq!(ok, done && check && if read { holds } else { !has_pr });
    }
}

// ---- T-14: stored fields ----

fn roundtrip(c: &Chantier) -> Chantier {
    let f = c.fields();
    let get = |k: &str| f.iter().find(|(n, _)| *n == k).map(|(_, v)| v.clone());
    Chantier::decode(get).unwrap().unwrap()
}

#[test]
fn the_change_survives_the_store() {
    let mut c = validated();
    let e = c
        .history
        .iter_mut()
        .rfind(|e| e.kind == "submitted")
        .unwrap();
    e.change = Some(change("p1", vec![at("f.rs", 40, 44), after("a b.rs", 0)]));
    assert_eq!(roundtrip(&c), c);
    let e = c
        .history
        .iter_mut()
        .rfind(|e| e.kind == "submitted")
        .unwrap();
    e.change = Some(change("empty", vec![]));
    assert_eq!(roundtrip(&c), c);
}

/// The stored names are the contract's (RG-208-33); a half-written change is malformed.
#[test]
fn stored_change_shape() {
    let entry = |extra: &str| {
        let h = format!(r#"[{{"at":1,"kind":"submitted","phase":"sheet","by":"s-1"{extra}}}]"#);
        let c = Chantier::create(&builtin_light(), "system", 1);
        let f = c.fields();
        Chantier::decode(move |k| match k {
            "history" => Some(h.clone()),
            _ => f.iter().find(|(n, _)| *n == k).map(|(_, v)| v.clone()),
        })
        .map(|c| c.unwrap().history[0].change.clone())
    };
    let full = r#","merge_base":"m0","target":"main","patch":"p1","anchors":[{"path":"f.rs","kind":"range","start":40,"end":44},{"path":"g.rs","kind":"after","line":0}]"#;
    let want = change("p1", vec![at("f.rs", 40, 44), after("g.rs", 0)]);
    assert_eq!(entry(full), Ok(Some(want)));
    assert_eq!(entry(""), Ok(None));
    assert_eq!(
        entry(r#","merge_base":"m0","patch":"empty""#),
        Ok(Some(Change {
            target: String::new(),
            ..change("empty", vec![])
        })),
        "no target: readable, and refused at the gate"
    );
    for bad in [
        r#","patch":"p1""#,
        r#","merge_base":"m0""#,
        r#","target":"main""#,
        r#","merge_base":"m0","patch":"p1","target":7"#,
        r#","merge_base":"m0","patch":"""#,
        r#","merge_base":"m0","patch":"p1","anchors":[{"path":"f.rs","kind":"line","line":1}]"#,
        r#","merge_base":"m0","patch":"p1","anchors":[{"path":"f.rs","kind":"after","line":4294967296}]"#,
    ] {
        assert!(entry(bad).is_err(), "{bad}");
    }
}

// ---- T-17b: what the pilot reads before `rebind` ----

fn moved(path: &str, added: bool, text: &str) -> LineMove {
    LineMove {
        path: path.into(),
        added,
        text: text.into(),
    }
}

// CTDD: RG-208-43
#[test]
fn the_lines_only_one_of_two_changes_has() {
    let of = |file: &str, body: &str| {
        format!("diff --git a/{file} b/{file}\n--- a/{file}\n+++ b/{file}\n@@\n{body}")
    };
    let old = of("f.rs", "-a\n+b\n+b\n") + &of("g.rs", "+same\n");
    let new = of("f.rs", "-a\n+b\n+c\n") + &of("g.rs", "+same\n+++ b/no path\n");
    let (got, more) = lines_between(old.as_bytes(), new.as_bytes(), 10);
    let want = [
        moved("f.rs", false, "+b"),
        moved("f.rs", true, "+c"),
        moved("g.rs", true, "+++ b/no path"),
    ];
    assert_eq!((got.as_slice(), more), (&want[..], false));
    let (got, more) = lines_between(old.as_bytes(), new.as_bytes(), 2);
    assert_eq!((got.as_slice(), more), (&want[..2], true));
    let (got, more) = lines_between(old.as_bytes(), new.as_bytes(), 3);
    assert_eq!((got.len(), more), (3, false));
    // the same line in another file is another line; a deleted file keeps its name
    let gone =
        "diff --git a/f.rs b/f.rs\ndeleted file mode 100644\n--- a/f.rs\n+++ /dev/null\n@@\n-x\n";
    let (got, _) = lines_between(gone.as_bytes(), of("h.rs", "-x\n").as_bytes(), 9);
    assert_eq!(got, [moved("f.rs", false, "-x"), moved("h.rs", true, "-x")]);
    assert_eq!(lines_between(b"", b"", 9), (vec![], false));
}

// ---- T-14: rebind ----

fn rebind(c: &Chantier, rev: u64, head: &str, pr: Option<&PrChange>) -> Result<Applied, Refusal> {
    let call = Call {
        actor: Actor::Pilot,
        rev,
        payload: HASH,
        lazy_digest: "",
        now: 20,
    };
    let (base, target) = ("m1", "main");
    let ev = PilotEvent::Rebind {
        head,
        base,
        target,
        pr,
    };
    c.apply(&ev, &call)
}

fn stepped(r: Result<Applied, Refusal>) -> Step {
    match r.unwrap() {
        Applied::Step(s) => s,
        Applied::Replay { at } => panic!("replay at {at}"),
    }
}

#[test]
fn rebind_changes_no_phase_starts_nothing_and_reopens_the_gate() {
    let c = validated();
    let p = pr("p2", vec![at("f.rs", 50, 50)], vec![to(42)]);
    let s = stepped(rebind(&c, c.rev(), "h2", Some(&p)));
    assert_eq!(s.open, None);
    assert_eq!(s.next.phases, c.phases);
    assert!(s.next.phases.iter().all(|p| p.state == State::Validated));
    assert_eq!(s.next.rev(), c.rev() + 1);
    let e = s.next.history.last().unwrap();
    assert_eq!((e.kind.as_str(), e.by.as_str()), ("rebound", "pilot"));
    assert_eq!((e.head.as_str(), e.attempt), ("h2", 0));
    assert_eq!(e.event, format!("{}:rebind:{HASH}", c.rev()));
    assert_eq!(e.change.as_ref(), Some(&p.change));
    assert_eq!(
        anvil_agents::machine::next_launch(&s.next, "st-1", None),
        None
    );
    // the wiring now carries the rebound anchors
    let now = pr("p2", vec![at("f.rs", 50, 50)], vec![to(50)]);
    assert_eq!(gate(&s.next, Some(&now)), Ok(Some("h2".into())));
}

#[test]
fn rebind_with_same_patch_is_patch_unchanged() {
    let c = validated();
    let e = rebind(&c, c.rev(), "h2", Some(&same())).unwrap_err();
    assert_eq!(e.id, "patch_unchanged");
}

#[test]
fn rebind_accepts_moved_anchors_and_an_item_with_no_recorded_change() {
    let c = validated();
    let p = pr("p1", vec![at("f.rs", 46, 46)], vec![to(42)]);
    assert_eq!(stepped(rebind(&c, c.rev(), "h2", Some(&p))).next.rev(), 8);
    let mut old = validated();
    old.history.iter_mut().for_each(|e| e.change = None);
    let s = stepped(rebind(&old, old.rev(), "h2", Some(&same())));
    assert_eq!(validated_change(&s.next), Some(&same().change));
}

#[test]
fn rebind_refusals() {
    let c = validated();
    let p = pr("p2", vec![], vec![]);
    let id = |r: Result<Applied, Refusal>| r.unwrap_err().id;
    assert_eq!(id(rebind(&c, c.rev() - 1, "h2", Some(&p))), "rev_stale");
    assert_eq!(id(rebind(&c, c.rev(), "h1", Some(&p))), "phase_changed");
    assert_eq!(id(rebind(&c, c.rev(), "h2", None)), "patch_unreadable");
    let open = c.reopen("review", 9).unwrap().next;
    let r = rebind(&open, open.rev(), "h2", Some(&p));
    assert_eq!(id(r), "phase_transition_refused");
    // stored, an empty hash or base would make the whole record unreadable
    let (mut no_hash, mut no_base) = (p.clone(), p.clone());
    no_hash.change.patch = String::new();
    no_base.change.merge_base = String::new();
    for p in [no_hash, no_base] {
        assert_eq!(id(rebind(&c, c.rev(), "h2", Some(&p))), "patch_unreadable");
    }
    let mut no_pr = validated();
    no_pr.review = String::new();
    let r = rebind(&no_pr, no_pr.rev(), "h2", Some(&p));
    assert_eq!(id(r), "patch_unreadable");
}

/// The pilot accepts the head, the merge base and the target it saw, each on its own.
#[test]
fn rebind_is_refused_when_any_of_what_the_pilot_saw_moved() {
    let c = validated();
    let mut p = pr("p1", vec![at("f.rs", 42, 42)], vec![to(42)]);
    p.change.target = "release".into();
    let base = p.change.merge_base.clone();
    let try_ = |head, base, target, pr| {
        let call = Call {
            actor: Actor::Pilot,
            rev: c.rev(),
            payload: HASH,
            lazy_digest: "",
            now: 20,
        };
        let ev = PilotEvent::Rebind {
            head,
            base,
            target,
            pr: Some(pr),
        };
        c.apply(&ev, &call).map_err(|r| (r.id, r.field))
    };
    let moved = |f: &str| Err(("phase_changed", f.to_string()));
    assert_eq!(try_("h1", &base, "release", &p), moved("head"));
    assert_eq!(try_("h2", "m9", "release", &p), moved("base"));
    assert_eq!(try_("h2", &base, "main", &p), moved("target"));
    // only the target differs from the validated change: accepted, then it is the validated one
    let next = match try_("h2", &base, "release", &p) {
        Ok(Applied::Step(s)) => s.next,
        other => panic!("{other:?}"),
    };
    assert_eq!(validated_change(&next).unwrap().target, "release");
    assert_eq!(gate(&next, Some(&p)), Ok(Some("h2".into())));
    let mut back = p.clone();
    back.change.target = "main".into();
    assert!(
        gate(&next, Some(&back)).is_err(),
        "main is no longer accepted"
    );
}

#[test]
fn a_second_rebind_with_the_same_key_is_a_replay() {
    let c = validated();
    let p = pr("p2", vec![], vec![]);
    let next = stepped(rebind(&c, c.rev(), "h2", Some(&p))).next;
    let again = rebind(&next, c.rev(), "h2", Some(&p)).unwrap();
    assert_eq!(again, Applied::Replay { at: next.rev() });
}

// ---- T-14: the end of a merged work item ----

#[test]
fn end_reads_the_merged_patch() {
    let all = validated();
    let open = all.reopen("review", 9).unwrap().next;
    // (record, merged, patch_ok) -> end
    let cases = [
        (&all, Some(true), true, Some(End::Ended)),
        (&all, Some(true), false, Some(End::OutsideCycle)),
        (&all, None, false, Some(End::Ended)),
        (&all, Some(false), true, None),
        (&all, Some(false), false, None),
        (&open, Some(true), true, Some(End::OutsideCycle)),
        (&open, Some(true), false, Some(End::OutsideCycle)),
        (&open, None, true, None),
    ];
    for (i, (c, merged, ok, want)) in cases.into_iter().enumerate() {
        assert_eq!(c.end_with(merged, ok), want, "case {i}");
    }
}

// ---- T-15, pure half: rename and copy in main ----

/// The gate's answer for a PR on `f.rs:42` once main moved by `main_diff`.
fn after_main(main_diff: &str, now: u32) -> Result<Option<String>, Vec<(String, String)>> {
    let map = LineMap::parse(main_diff).unwrap();
    let c = validated();
    let carried = validated_change(&c)
        .unwrap()
        .anchors
        .iter()
        .map(|a| map.carry(&a.path, a.anchor).unwrap())
        .collect();
    gate(&c, Some(&pr("p1", vec![at("f.rs", now, now)], carried)))
}

#[test]
fn main_inserting_above_keeps_the_validation() {
    let d = "diff --git a/f.rs b/f.rs\n--- a/f.rs\n+++ b/f.rs\n@@ -10,0 +11,2 @@\n+x\n+y\n";
    assert_eq!(after_main(d, 44), Ok(Some("h2".into())));
    assert_eq!(after_main(d, 42), changed("anchors"));
}

#[test]
fn a_pure_rename_in_main_invalidates() {
    let d = "diff --git a/f.rs b/g.rs\nsimilarity index 100%\nrename from f.rs\nrename to g.rs\n";
    assert_eq!(after_main(d, 42), changed("anchors"));
}

/// `CANON` never prints a copy; the section is written by hand (RG-208-35).
#[test]
fn a_copy_in_main_keeps_the_source_and_carries_nothing_to_the_destination() {
    let d = "diff --git a/f.rs b/g.rs\nsimilarity index 100%\ncopy from f.rs\ncopy to g.rs\n";
    assert_eq!(after_main(d, 42), Ok(Some("h2".into())));
    let map = LineMap::parse(d).unwrap();
    let dest = map.carry("g.rs", Anchor::Range { start: 42, end: 42 });
    assert_eq!(dest, Ok(Carried::Unmapped));
}
