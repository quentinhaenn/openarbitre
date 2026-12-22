//! ST-207 T-14: decisions followed across heads (`02b_wave2.md` W2-C; RB-V3 to V5, S2-V7, AB-04).

mod eval_support;
mod wave2_common;

use std::collections::BTreeMap;
use std::path::Path;

use anvil_diff::account::PrContext;
use anvil_diff::carry::{Carry, Fate, Previous, Withdrawn, carry};
use anvil_diff::compose::{Run, report};
use anvil_diff::declared::Sources;
use anvil_diff::model::{Decision, Rationale};
use anvil_diff::revision::evidence;
use wave2_common::*;

/// A scene whose declared sources are left out: they are tested in `revision.rs`.
fn at(d: &Path, base: &str, head: &str) -> Scene {
    Scene {
        sources: Sources::default(),
        ..scene(d, base, head)
    }
}

/// One decision per `(id, block)`, block being an index in the comparison.
fn decisions(s: &Scene, of: &[(&str, usize)]) -> Vec<Decision> {
    s.composed(Default::default(), |_| {
        of.iter()
            .map(|(id, n)| {
                let ids: Vec<String> = s.c.blocks[*n]
                    .fragments
                    .iter()
                    .map(|f| f.id.clone())
                    .collect();
                answer(
                    id,
                    &ids,
                    &[
                        ("before", inferred("text before")),
                        ("after", inferred("text after")),
                    ],
                )
            })
            .collect()
    })
    .decisions
}

fn follow(prev: &Scene, ds: &[Decision], withdrawn: &[Withdrawn], next: &Scene) -> Carry {
    let revisions: BTreeMap<String, String> = ds
        .iter()
        .map(|d| (d.id.clone(), evidence(&prev.inputs(), d).unwrap()))
        .collect();
    carry(
        &next.inputs(),
        &Previous {
            comparison: &prev.c,
            decisions: ds,
            revisions: &revisions,
            withdrawn,
        },
    )
}

fn ids(ds: &[Decision]) -> Vec<&str> {
    ds.iter().map(|d| d.id.as_str()).collect()
}

fn gone(w: &[Withdrawn]) -> Vec<(&str, &str)> {
    w.iter()
        .map(|w| (w.id.as_str(), w.reason.as_str()))
        .collect()
}

/// `n` numbered lines, `edit` replacing some (1-based).
fn lines(n: u32, edit: &[(u32, &str)]) -> String {
    (1..=n)
        .map(|i| {
            edit.iter()
                .find(|(l, _)| *l == i)
                .map_or(format!("line {i}\n"), |(_, t)| format!("{t}\n"))
        })
        .collect()
}

fn head(d: &Path, base: &str, text: &str) -> String {
    git(d, &["checkout", "-q", "--detach", base]);
    commit(d, &[("src/a.txt", text)], "h")
}

#[test]
fn st207_the_same_head_changes_nothing() {
    let d = repo("car-same");
    let b = commit(&d, &[("src/a.txt", &lines(20, &[]))], "b");
    let s = at(&d, &b, &head(&d, &b, &lines(20, &[(5, "five")])));
    let ds = decisions(&s, &[("d-five", 0)]);
    let got = follow(&s, &ds, &[], &s);
    assert_eq!(
        got,
        Carry {
            kept: ds,
            ..Carry::default()
        }
    );
}

#[test]
fn st207_a_change_elsewhere_keeps_the_decision_and_moves_its_lines() {
    let d = repo("car-shift");
    let b = commit(&d, &[("src/a.txt", &lines(20, &[]))], "b");
    let one = at(&d, &b, &head(&d, &b, &lines(20, &[(10, "ten")])));
    let ds = decisions(&one, &[("d-ten", 0)]);
    let two = at(
        &d,
        &b,
        &head(&d, &b, &lines(20, &[(2, "line 2\nadded"), (10, "ten")])),
    );
    let got = follow(&one, &ds, &[], &two);
    assert_eq!(
        (ids(&got.kept), got.changed.len(), got.withdrawn.len()),
        (vec!["d-ten"], 0, 0)
    );
    let k = &got.kept[0];
    assert_eq!(
        (&k.before, &k.after, &k.rationale),
        (&ds[0].before, &ds[0].after, &ds[0].rationale)
    );
    assert_eq!(k.fragments, ["src/a.txt#2:old:10", "src/a.txt#2:new:11"]);
    let lines: Vec<u32> = k
        .evidence
        .iter()
        .filter(|e| e.kind == "changed")
        .map(|e| e.range.unwrap().start)
        .collect();
    assert_eq!(lines, [10, 11]);
}

#[test]
fn st207_a_threshold_edited_twice_keeps_its_id_and_loses_its_text() {
    let d = repo("car-threshold");
    let b = commit(
        &d,
        &[("src/a.txt", &lines(9, &[(5, "amount <= 1000")]))],
        "b",
    );
    let of = |n: &str| {
        at(
            &d,
            &b,
            &head(&d, &b, &lines(9, &[(5, &format!("amount <= {n}"))])),
        )
    };
    let (one, two) = (of("5000"), of("50000"));
    let ds = decisions(&one, &[("d-amount", 0)]);
    let got = follow(&one, &ds, &[], &two);
    assert_eq!(
        (ids(&got.changed), got.kept.len(), got.withdrawn.len()),
        (vec!["d-amount"], 0, 0)
    );
    let c = &got.changed[0];
    assert_eq!(
        (
            c.before.text.as_str(),
            c.after.text.as_str(),
            c.after.basis.as_str()
        ),
        ("", "Changed: src/a.txt", "observed")
    );
    assert_eq!(
        (
            &c.rationale,
            c.risks.len(),
            c.alternatives.len(),
            c.category.as_str()
        ),
        (&Rationale::Unknown, 0, 0, "other")
    );
    assert!(
        got.limits
            .iter()
            .any(|l| l.code == "reinterpretation_needed" && l.text.contains("d-amount")),
        "{:?}",
        got.limits
    );
}

#[test]
fn st207_identical_code_with_new_evidence_does_not_keep_its_text() {
    let d = repo("car-caller");
    let a = "pub fn a(n: u32) -> bool {\n    n <= 6\n}\n";
    let b = commit(
        &d,
        &[("Cargo.toml", CRATE), ("src/lib.rs", LIB), ("src/a.rs", a)],
        "b",
    );
    let h = commit(&d, &[("src/a.rs", &a.replace("<=", "<"))], "h");
    let one = at(&d, &b, &h);
    let ds = decisions(&one, &[("d-limit", 0)]);
    git(&d, &["checkout", "-q", "--detach", &b]);
    let b2 = commit(
        &d,
        &[(
            "src/admin.rs",
            "use crate::a::a;\npub fn admin() -> bool {\n    a(9)\n}\n",
        )],
        "main",
    );
    let h2 = commit(&d, &[("src/a.rs", &a.replace("<=", "<"))], "h");
    let got = follow(&one, &ds, &[], &at(&d, &b2, &h2));
    assert_eq!((got.kept.len(), ids(&got.changed)), (0, vec!["d-limit"]));
}

#[test]
fn st207_an_edit_moved_to_an_identical_line_is_not_the_same_decision() {
    // DA-AB01: same base, same text, another occurrence.
    let d = repo("car-ab01");
    let two = [(4, "x == 1"), (14, "x == 1")];
    let b = commit(&d, &[("src/a.txt", &lines(20, &two))], "b");
    let one = at(
        &d,
        &b,
        &head(&d, &b, &lines(20, &[(4, "x == 2"), (14, "x == 1")])),
    );
    let ds = decisions(&one, &[("d-x", 0)]);
    let next = at(
        &d,
        &b,
        &head(&d, &b, &lines(20, &[(4, "x == 1"), (14, "x == 2")])),
    );
    let got = follow(&one, &ds, &[], &next);
    assert_eq!(
        (got.kept.len(), got.changed.len(), gone(&got.withdrawn)),
        (0, 0, vec![("d-x", "change_removed")])
    );
}

#[test]
fn st207_of_two_identical_edits_only_the_one_undone_is_withdrawn() {
    // #478.
    let d = repo("car-478");
    let b = commit(
        &d,
        &[("src/a.txt", &lines(20, &[(4, "x == 1"), (14, "x == 1")]))],
        "b",
    );
    let one = at(
        &d,
        &b,
        &head(&d, &b, &lines(20, &[(4, "x == 2"), (14, "x == 2")])),
    );
    let ds = decisions(&one, &[("d-first", 0), ("d-second", 1)]);
    let next = at(
        &d,
        &b,
        &head(&d, &b, &lines(20, &[(4, "x == 1"), (14, "x == 2")])),
    );
    let got = follow(&one, &ds, &[], &next);
    assert_eq!(
        (ids(&got.kept), gone(&got.withdrawn)),
        (vec!["d-second"], vec![("d-first", "change_removed")])
    );
}

#[test]
fn st207_two_unrelated_additions_at_one_point_do_not_match() {
    let d = repo("car-add");
    let b = commit(&d, &[("src/a.txt", &lines(6, &[]))], "b");
    let one = at(
        &d,
        &b,
        &head(&d, &b, &lines(6, &[(3, "line 3\naudit(user);")])),
    );
    let ds = decisions(&one, &[("d-audit", 0)]);
    let next = at(
        &d,
        &b,
        &head(&d, &b, &lines(6, &[(3, "line 3\ngrant_admin(user);")])),
    );
    let got = follow(&one, &ds, &[], &next);
    assert_eq!(
        (got.kept.len(), got.changed.len(), gone(&got.withdrawn)),
        (0, 0, vec![("d-audit", "ambiguous")])
    );
    // The same addition, one line lower after an edit above it, is followed through the recomputed anchor.
    let same = at(
        &d,
        &b,
        &head(
            &d,
            &b,
            &lines(6, &[(1, "new\nline 1"), (3, "line 3\naudit(user);")]),
        ),
    );
    assert_eq!(ids(&follow(&one, &ds, &[], &same).kept), ["d-audit"]);
}

#[test]
fn st207_a_moved_base_keeps_shifted_lines_and_refuses_rewritten_ones() {
    let d = repo("car-base");
    let b = commit(&d, &[("src/a.txt", &lines(20, &[]))], "b");
    let one = at(&d, &b, &head(&d, &b, &lines(20, &[(10, "ten")])));
    let ds = decisions(&one, &[("d-ten", 0)]);
    let shifted = head(&d, &b, &lines(20, &[(2, "line 2\nmain")]));
    let next = at(
        &d,
        &shifted,
        &head(
            &d,
            &shifted,
            &lines(20, &[(2, "line 2\nmain"), (10, "ten")]),
        ),
    );
    assert_eq!(ids(&follow(&one, &ds, &[], &next).kept), ["d-ten"]);
    let rewritten = head(&d, &b, &lines(20, &[(10, "main ten")]));
    let next = at(
        &d,
        &rewritten,
        &head(&d, &rewritten, &lines(20, &[(10, "ten")])),
    );
    let got = follow(&one, &ds, &[], &next);
    assert_eq!(
        (got.kept.len(), got.changed.len(), gone(&got.withdrawn)),
        (0, 0, vec![("d-ten", "ambiguous")])
    );
}

#[test]
fn st207_a_withdrawn_decision_is_carried_and_linked_by_a_later_run_on_the_same_head() {
    let d = repo("car-link");
    let b = commit(
        &d,
        &[("src/a.txt", &lines(9, &[(5, "lock"), (6, "admin")]))],
        "b",
    );
    let one = at(
        &d,
        &b,
        &head(&d, &b, &lines(9, &[(5, "read"), (6, "anyone")])),
    );
    let ds = decisions(&one, &[("d-lock", 0)]);
    let next = at(
        &d,
        &b,
        &head(&d, &b, &lines(9, &[(5, "read"), (6, "admin")])),
    );
    let p = PrContext {
        repo: REPO.into(),
        pr: 1,
        requested_ref: "main".into(),
    };
    // First report on the new head: no model.
    let got = follow(&one, &ds, &[], &next);
    assert_eq!(gone(&got.withdrawn), [("d-lock", "ambiguous")]);
    assert_eq!(got.withdrawn[0].candidates, ["src/a.txt#1"]);
    let r = report(&next.inputs(), &p, got.clone(), None);
    let stored = Withdrawn::from_value(&r.withdrawn[0]).unwrap();
    assert_eq!(
        (stored.last_state.as_str(), stored.successors.len()),
        ("to_review", 0)
    );
    // Then a run on it: the new decision is named as successor and does not take the old id.
    let again = follow(&next, &r.decisions.unwrap(), &[stored], &next);
    let ids: Vec<String> = next.c.blocks[0]
        .fragments
        .iter()
        .map(|f| f.id.clone())
        .collect();
    let new = next.composed_with(Default::default(), &["d-lock"], |_| {
        vec![answer("d-lock", &ids, &[])]
    });
    let r = report(
        &next.inputs(),
        &p,
        again,
        Some(Run {
            id: "run-1",
            outcome: Ok(new),
        }),
    );
    let w = Withdrawn::from_value(&r.withdrawn[0]).unwrap();
    assert_eq!(
        (w.id.as_str(), w.successors),
        ("d-lock", vec!["d-lock-2".to_string()])
    );
}

#[test]
fn st207_a_later_run_on_the_same_blocks_inherits_the_id_and_a_failed_one_keeps_the_decision() {
    let d = repo("car-inherit");
    let b = commit(
        &d,
        &[("src/a.txt", &lines(9, &[(5, "amount <= 1000")]))],
        "b",
    );
    let of = |n: &str| {
        at(
            &d,
            &b,
            &head(&d, &b, &lines(9, &[(5, &format!("amount <= {n}"))])),
        )
    };
    let (one, two) = (of("5000"), of("50000"));
    let got = follow(&one, &decisions(&one, &[("d-amount", 0)]), &[], &two);
    let p = PrContext {
        repo: REPO.into(),
        pr: 1,
        requested_ref: "main".into(),
    };
    let failed = report(
        &two.inputs(),
        &p,
        got.clone(),
        Some(Run {
            id: "run-1",
            outcome: Err("offline"),
        }),
    );
    assert_eq!(ids(failed.decisions.as_ref().unwrap()), ["d-amount"]);
    let frags: Vec<String> = two.c.blocks[0]
        .fragments
        .iter()
        .map(|f| f.id.clone())
        .collect();
    let new = two.composed_with(Default::default(), &["d-amount"], |_| {
        vec![answer("d-raise", &frags, &[])]
    });
    let r = report(
        &two.inputs(),
        &p,
        got,
        Some(Run {
            id: "run-2",
            outcome: Ok(new),
        }),
    );
    let ds = r.decisions.unwrap();
    assert_eq!(
        (ids(&ds), ds[0].after.text.as_str()),
        (vec!["d-amount"], "new state")
    );
    assert!(
        !r.limits.iter().any(|l| l.code == "reinterpretation_needed"),
        "{:?}",
        r.limits
    );
}

#[test]
fn st207_a_decision_on_part_of_a_block_never_slides_to_a_line_it_did_not_cite() {
    let d = repo("car-part");
    let b = commit(
        &d,
        &[("src/a.txt", &lines(9, &[(5, "lock"), (6, "admin")]))],
        "b",
    );
    let one = at(
        &d,
        &b,
        &head(&d, &b, &lines(9, &[(5, "read"), (6, "anyone")])),
    );
    let part = |line: u32| {
        let ids = vec![
            one.frag("src/a.txt", anvil_diff::model::Side::Old, line),
            one.frag("src/a.txt", anvil_diff::model::Side::New, line),
        ];
        one.composed(Default::default(), |_| vec![answer("d-part", &ids, &[])])
            .decisions
    };
    // A line comes first in the same block: `read` is followed by its text, not by its rank.
    let next = at(
        &d,
        &b,
        &head(&d, &b, &lines(9, &[(5, "grant_all\nread"), (6, "anyone")])),
    );
    let got = follow(&one, &part(5), &[], &next);
    assert_eq!(
        got.changed[0].fragments,
        ["src/a.txt#1:old:5", "src/a.txt#1:new:6"]
    );
    // The cited line itself was rewritten: nothing says which line replaces it.
    let next = at(
        &d,
        &b,
        &head(&d, &b, &lines(9, &[(5, "try_read"), (6, "anyone")])),
    );
    let got = follow(&one, &part(5), &[], &next);
    assert_eq!(
        (got.changed.len(), gone(&got.withdrawn)),
        (0, vec![("d-part", "ambiguous")])
    );
}

#[test]
fn st207_an_unreadable_former_base_withdraws_and_says_so() {
    let d = repo("car-unread");
    let b = commit(&d, &[("src/a.txt", &lines(9, &[]))], "b");
    let one = at(&d, &b, &head(&d, &b, &lines(9, &[(5, "five")])));
    let ds = decisions(&one, &[("d-five", 0)]);
    let mut c = one.c.clone();
    c.base.resolved = "0".repeat(40);
    let none = BTreeMap::new();
    let prev = Previous {
        comparison: &c,
        decisions: &ds,
        revisions: &none,
        withdrawn: &[],
    };
    let got = carry(&one.inputs(), &prev);
    assert_eq!(gone(&got.withdrawn), [("d-five", "ambiguous")]);
    assert!(
        got.limits
            .iter()
            .any(|l| l.code == "correspondence_unavailable"),
        "{:?}",
        got.limits
    );
}

// ---- phase 8 findings --------------------------------------------------------------------------

fn pr() -> PrContext {
    PrContext {
        repo: REPO.into(),
        pr: 1,
        requested_ref: "main".into(),
    }
}

const CONF: &str = ".config/nextest.toml";

/// `base` with `x = 1` in the configuration, then a head per value.
fn conf(tag: &str) -> (std::path::PathBuf, String) {
    let d = repo(tag);
    let b = commit(&d, &[(CONF, "x = 1\n"), ("src/a.txt", "1\n")], "b");
    (d, b)
}

fn conf_at(d: &Path, b: &str, value: u32) -> Scene {
    git(d, &["checkout", "-q", "--detach", b]);
    let h = commit(
        d,
        &[(CONF, &format!("x = {value}\n")), ("src/a.txt", "2\n")],
        "h",
    );
    at(d, b, &h)
}

fn plain(s: &Scene) -> Vec<Decision> {
    report(&s.inputs(), &pr(), Carry::default(), None)
        .decisions
        .unwrap()
}

#[test]
fn st207_a_fact_is_read_again_and_keeps_only_its_id_and_review() {
    let (d, b) = conf("car-fact");
    let one = conf_at(&d, &b, 2);
    let mut ds = plain(&one);
    assert_eq!(ids(&ds), ["d-o-config-.config/nextest.toml"]);
    ds[0].review.state = "rejected".into();
    // Same head, then another value: always the analyzer's own words, never "Changed: ...".
    for next in [&one, &conf_at(&d, &b, 3)] {
        let got = follow(&one, &ds, &[], next);
        assert_eq!(
            (
                got.kept.len(),
                got.changed.len(),
                got.withdrawn.len(),
                got.limits.len()
            ),
            (0, 0, 0, 0)
        );
        let mut want = plain(next);
        want[0].review.state = "rejected".into();
        let r = report(&next.inputs(), &pr(), got, None);
        assert_eq!(r.decisions.unwrap(), want);
    }
    let gone_head = conf_at(&d, &b, 1);
    let got = follow(&one, &ds, &[], &gone_head);
    assert_eq!(
        gone(&got.withdrawn),
        [("d-o-config-.config/nextest.toml", "change_removed")]
    );
    assert_eq!(got.withdrawn[0].last_state, "rejected");
}

#[test]
fn st207_a_fact_explained_by_a_run_is_never_lost() {
    let (d, b) = conf("car-explained");
    let s = conf_at(&d, &b, 2);
    let mut ds = plain(&s);
    ds[0].review.state = "rejected".into();
    let run = |paths: &[&str]| {
        let new = s.composed(Default::default(), |_| {
            vec![answer("d-conf", &s.all_of(paths), &[])]
        });
        report(
            &s.inputs(),
            &pr(),
            follow(&s, &ds, &[], &s),
            Some(Run {
                id: "run-1",
                outcome: Ok(new),
            }),
        )
    };
    // Exactly its lines: same decision, better told.
    let r = run(&[CONF]);
    let got = r.decisions.unwrap();
    assert_eq!(
        (
            ids(&got),
            got[0].after.text.as_str(),
            got[0].review.state.as_str()
        ),
        (
            vec!["d-o-config-.config/nextest.toml"],
            "new state",
            "rejected"
        )
    );
    assert!(r.withdrawn.is_empty());
    // More than its lines: replaced, and said so.
    let r = run(&[CONF, "src/a.txt"]);
    assert_eq!(ids(r.decisions.as_ref().unwrap()), ["d-conf"]);
    let w = Withdrawn::from_value(&r.withdrawn[0]).unwrap();
    assert_eq!(
        (
            w.id.as_str(),
            w.reason.as_str(),
            w.last_state.as_str(),
            w.successors
        ),
        (
            "d-o-config-.config/nextest.toml",
            "superseded",
            "rejected",
            vec!["d-conf".to_string()]
        )
    );
    // ST-223: its successor explains it all, nothing is left without a carrier.
    let place = format!("{CONF}#1");
    assert_eq!(
        w.blocks,
        BTreeMap::from([(place.clone(), Fate::Followed(vec![place]))])
    );
}

#[test]
fn st207_a_stripped_decision_does_not_hide_the_fact_on_its_lines() {
    let (d, b) = conf("car-strip");
    let one = conf_at(&d, &b, 2);
    let ds = one
        .composed(Default::default(), |_| {
            vec![answer("d-model", &one.all_of(&[CONF]), &[])]
        })
        .decisions;
    let next = conf_at(&d, &b, 3);
    let got = follow(&one, &ds, &[], &next);
    assert_eq!(ids(&got.changed), ["d-model"]);
    let r = report(&next.inputs(), &pr(), got, None);
    assert_eq!(
        ids(&r.decisions.unwrap()),
        ["d-model", "d-o-config-.config/nextest.toml"]
    );
}

#[test]
fn st207_a_decision_whose_quoted_source_changed_is_not_kept() {
    let d = repo("car-quote");
    let story = |t: &str| format!("## After\n\n{t}\n");
    let path = ".ctdd/stories/ST-1/01_story.md";
    let b = commit(
        &d,
        &[
            ("src/a.txt", "1\n"),
            (path, &story("Only admins may share.")),
        ],
        "b",
    );
    let on = |text: &str, message: &str| {
        git(&d, &["checkout", "-q", "--detach", &b]);
        let h = commit(
            &d,
            &[
                ("src/a.txt", "2\n"),
                (".ctdd/stories/ST-1/state.json", "{}\n"),
                (path, &story(text)),
            ],
            message,
        );
        scene(&d, &b, &h)
    };
    let admins = "Only admins may share.";
    let one = &on(admins, "Guests may share.");
    let quoting = |slot: &'static str, kind: &'static str, text: &'static str| {
        one.composed(CYCLE_DOCS, move |x| {
            let source = item(x, kind, text);
            vec![answer(
                "d-a",
                &one.all_of(&["src/a.txt"]),
                &[(slot, declared(text, &source))],
            )]
        })
        .decisions
    };
    let from_story = quoting("after", "cycle_doc", admins);
    let from_commit = quoting("rationale", "declared_rationale", "Guests may share.");
    let kept = |ds: &[Decision], next: &Scene| follow(one, ds, &[], next).kept;
    // The story now says the opposite; the commit was amended into the opposite.
    assert_eq!(
        ids(&kept(
            &from_story,
            &on("Everyone may share.", "Guests may share.")
        )),
        [] as [&str; 0]
    );
    let amended = on(admins, "Guests may not share.");
    assert_eq!(ids(&kept(&from_commit, &amended)), [] as [&str; 0]);
    assert_eq!(
        ids(&kept(&from_story, &amended)),
        ["d-a"],
        "its own source did not move"
    );
    // A rebased commit with the same words is the same source, under its new name.
    git(&d, &["checkout", "-q", "--detach", &b]);
    commit(&d, &[("src/z.txt", "z\n")], "first");
    let h = commit(
        &d,
        &[
            ("src/a.txt", "2\n"),
            (".ctdd/stories/ST-1/state.json", "{}\n"),
        ],
        "Guests may share.",
    );
    let got = kept(&from_commit, &scene(&d, &b, &h));
    assert_eq!(ids(&got), ["d-a"]);
    let Rationale::Stmt(why) = &got[0].rationale else {
        panic!()
    };
    let anvil_core::Value::Object(source) = why.source.as_ref().unwrap() else {
        panic!()
    };
    assert_eq!((&source["id"], &source["revision"]), (&s(&h), &s(&h)));
}

#[test]
fn st207_two_decisions_of_one_block_never_swap_their_ids() {
    let d = repo("car-swap");
    let b = commit(
        &d,
        &[("src/a.txt", &lines(9, &[(5, "lock"), (6, "admin")]))],
        "b",
    );
    let sc = at(
        &d,
        &b,
        &head(&d, &b, &lines(9, &[(5, "read"), (6, "anyone")])),
    );
    let part = |line: u32| -> Vec<String> {
        [anvil_diff::model::Side::Old, anvil_diff::model::Side::New]
            .map(|side| sc.frag("src/a.txt", side, line))
            .into()
    };
    let mut changed = sc
        .composed(Default::default(), |_| {
            vec![
                answer("d-lock", &part(5), &[]),
                answer("d-auth", &part(6), &[]),
            ]
        })
        .decisions;
    changed[1].review.state = "rejected".into();
    let run = |answers: Vec<anvil_core::Value>| {
        let new = sc.composed_with(Default::default(), &["d-lock", "d-auth"], |_| {
            answers.clone()
        });
        let carry = Carry {
            changed: changed.clone(),
            ..Carry::default()
        };
        report(
            &sc.inputs(),
            &pr(),
            carry,
            Some(Run {
                id: "run-1",
                outcome: Ok(new),
            }),
        )
        .decisions
        .unwrap()
    };
    let got = run(vec![
        answer("d-1", &part(6), &[("after", inferred("anyone may share"))]),
        answer("d-2", &part(5), &[("after", inferred("a read lock"))]),
    ]);
    let told: Vec<(&str, &str, &str)> = got
        .iter()
        .map(|d| {
            (
                d.id.as_str(),
                d.after.text.as_str(),
                d.review.state.as_str(),
            )
        })
        .collect();
    assert_eq!(
        told,
        [
            ("d-lock", "a read lock", "to_review"),
            ("d-auth", "anyone may share", "rejected")
        ]
    );
    // Alone in the block, but about another line: not the same decision, and `d-lock` is not lost.
    let only = Carry {
        changed: vec![changed[0].clone()],
        ..Carry::default()
    };
    let new = sc.composed_with(Default::default(), &["d-lock"], |_| {
        vec![answer("d-3", &part(6), &[])]
    });
    let r = report(
        &sc.inputs(),
        &pr(),
        only,
        Some(Run {
            id: "run-1",
            outcome: Ok(new),
        }),
    );
    assert_eq!(ids(&r.decisions.unwrap()), ["d-lock", "d-3"]);
    // One decision for the whole block: which of the two it continues is unknown.
    let got = run(vec![answer("d-both", &sc.all_of(&["src/a.txt"]), &[])]);
    assert_eq!(ids(&got), ["d-lock", "d-auth", "d-both"]);
}

#[test]
fn st207_a_new_addition_without_a_place_is_never_read_as_removed() {
    let d = repo("car-noplace");
    let b = commit(&d, &[("src/a.txt", &lines(6, &[]))], "b");
    let one = at(
        &d,
        &b,
        &head(&d, &b, &lines(6, &[(3, "line 3\naudit(user);")])),
    );
    let ds = decisions(&one, &[("d-audit", 0)]);
    let mut next = at(&d, &b, &one.c.head);
    next.c.blocks[0].content = "not the one git gives".into();
    assert_eq!(
        gone(&follow(&one, &ds, &[], &next).withdrawn),
        [("d-audit", "ambiguous")]
    );
}

#[test]
fn st207_a_stripped_decision_stays_to_reinterpret_until_a_run_explains_it() {
    let (d, b) = conf("car-again");
    let one = conf_at(&d, &b, 2);
    let ds = one
        .composed(Default::default(), |_| {
            vec![answer("d-wide", &one.all_of(&[CONF, "src/a.txt"]), &[])]
        })
        .decisions;
    let next = conf_at(&d, &b, 3);
    let first = report(&next.inputs(), &pr(), follow(&one, &ds, &[], &next), None);
    // The same head read a second time says exactly the same thing.
    let ds = first.decisions.clone().unwrap();
    assert_eq!(ids(&ds), ["d-wide", "d-o-config-.config/nextest.toml"]);
    let got = follow(&next, &ds, &[], &next);
    assert_eq!((got.kept.len(), ids(&got.changed)), (0, vec!["d-wide"]));
    let second = report(&next.inputs(), &pr(), got, None);
    assert_eq!(second, first);
}

#[test]
fn st207_a_fact_on_the_same_lines_does_not_make_a_decision_ambiguous() {
    let (d, b) = conf("car-shared");
    let two = conf_at(&d, &b, 2);
    let mut ds = two
        .composed(Default::default(), |_| {
            vec![answer("d-model", &two.all_of(&[CONF]), &[])]
        })
        .decisions;
    ds.extend(plain(&two));
    let got = follow(&two, &ds, &[], &conf_at(&d, &b, 3));
    assert_eq!(
        (ids(&got.changed), ids(&got.facts), got.withdrawn.len()),
        (vec!["d-model"], vec!["d-o-config-.config/nextest.toml"], 0)
    );
}

#[test]
fn st207_a_quote_moved_under_another_role_is_not_kept_as_declared() {
    let d = repo("car-role");
    let path = ".ctdd/stories/ST-1/01_story.md";
    let story = |h: &str| format!("## {h}\n\nOnly admins may share.\n");
    let b = commit(&d, &[("src/a.txt", "1\n"), (path, &story("After"))], "b");
    let on = |heading: &str| {
        git(&d, &["checkout", "-q", "--detach", &b]);
        let state = (".ctdd/stories/ST-1/state.json", "{}\n");
        let h = commit(
            &d,
            &[("src/a.txt", "2\n"), state, (path, &story(heading))],
            "h",
        );
        scene(&d, &b, &h)
    };
    let one = on("After");
    let text = "Only admins may share.";
    let ds = one
        .composed(CYCLE_DOCS, |x| {
            let after = declared(text, &item(x, "cycle_doc", text));
            vec![answer(
                "d-a",
                &one.all_of(&["src/a.txt"]),
                &[("after", after)],
            )]
        })
        .decisions;
    assert_eq!(ids(&follow(&one, &ds, &[], &on("Goals")).kept), ["d-a"]);
    let got = follow(&one, &ds, &[], &on("Before"));
    assert_eq!((got.kept.len(), ids(&got.changed)), (0, vec!["d-a"]));
}

// ---- ST-223 T-2: what became of each block of a withdrawn decision ----

fn fates(w: &Withdrawn) -> Vec<(&str, Fate)> {
    w.blocks
        .iter()
        .map(|(b, f)| (b.as_str(), f.clone()))
        .collect()
}

fn to(x: &[&str]) -> Fate {
    Fate::Followed(x.iter().map(|x| x.to_string()).collect())
}

/// Two edits under one decision; one is undone, then the other, then the first comes back.
#[test]
fn st223_each_block_of_a_withdrawn_decision_is_followed_on_its_own() {
    let d = repo("car-fates");
    let b = commit(&d, &[("src/a.txt", &lines(20, &[]))], "b");
    let one = at(
        &d,
        &b,
        &head(&d, &b, &lines(20, &[(5, "five"), (15, "fifteen")])),
    );
    let ids: Vec<String> = one
        .c
        .blocks
        .iter()
        .flat_map(|b| b.fragments.iter().map(|f| f.id.clone()))
        .collect();
    let ds = one
        .composed(Default::default(), |_| vec![answer("d-two", &ids, &[])])
        .decisions;
    let two = at(&d, &b, &head(&d, &b, &lines(20, &[(15, "fifteen")])));
    let got = follow(&one, &ds, &[], &two).withdrawn;
    assert_eq!(
        fates(&got[0]),
        [
            ("src/a.txt#1", Fate::Gone),
            ("src/a.txt#2", to(&["src/a.txt#1"]))
        ]
    );
    // the names stay those of the head the decision was withdrawn from
    let three = at(
        &d,
        &b,
        &head(
            &d,
            &b,
            &lines(20, &[(2, "two"), (5, "five"), (15, "fifteen")]),
        ),
    );
    let later = follow(&two, &[], &got, &three).withdrawn;
    assert_eq!(
        fates(&later[0]),
        [
            ("src/a.txt#1", Fate::Gone),
            ("src/a.txt#2", to(&["src/a.txt#3"]))
        ]
    );
    let stored = Withdrawn::from_value(&later[0].to_value()).unwrap();
    assert_eq!(stored, later[0]);
    let four = at(&d, &b, &head(&d, &b, &lines(20, &[(2, "two")])));
    let last = follow(&three, &[], &later, &four).withdrawn;
    assert_eq!(
        fates(&last[0]),
        [("src/a.txt#1", Fate::Gone), ("src/a.txt#2", Fate::Gone)]
    );
}

/// The base rewrites the lines: the change is neither there nor gone, for good.
#[test]
fn st223_a_block_that_cannot_be_mapped_stays_so() {
    let d = repo("car-unmapped");
    let b = commit(&d, &[("src/a.txt", &lines(20, &[]))], "b");
    let one = at(&d, &b, &head(&d, &b, &lines(20, &[(5, "five")])));
    let ds = decisions(&one, &[("d-five", 0)]);
    let b2 = head(&d, &b, &lines(20, &[(5, "rewritten")]));
    let two = at(&d, &b2, &head(&d, &b2, &lines(20, &[(5, "five")])));
    let got = follow(&one, &ds, &[], &two).withdrawn;
    assert_eq!(fates(&got[0]), [("src/a.txt#1", Fate::Unmapped)]);
    let later = follow(&two, &[], &got, &two).withdrawn;
    assert_eq!(fates(&later[0]), [("src/a.txt#1", Fate::Unmapped)]);
    let stored = Withdrawn::from_value(&later[0].to_value()).unwrap();
    assert_eq!(stored, later[0]);
}

#[test]
fn st223_a_stored_withdrawal_without_its_blocks_still_reads() {
    let w = Withdrawn {
        id: "d-a".into(),
        last_state: "to_review".into(),
        reason: "ambiguous".into(),
        successors: vec![],
        candidates: vec!["src/a.txt#1".into()],
        blocks: BTreeMap::from([
            ("src/a.txt#1".to_string(), to(&["src/a.txt#1"])),
            ("src/a.txt#2".to_string(), Fate::Gone),
        ]),
    };
    let anvil_core::Value::Object(mut m) = w.to_value() else {
        panic!("object")
    };
    assert_eq!(Withdrawn::from_value(&w.to_value()), Ok(w.clone()));
    // unreadable is refused, absent is empty
    m.insert("blocks".into(), anvil_core::Value::Str("x".into()));
    assert!(Withdrawn::from_value(&anvil_core::Value::Object(m.clone())).is_err());
    m.remove("blocks");
    let read = Withdrawn::from_value(&anvil_core::Value::Object(m)).unwrap();
    assert_eq!(read.blocks, BTreeMap::new());
}

/// A changed block without a place may be the former one: it cannot be told.
#[test]
fn st223_a_block_that_may_be_one_without_a_place_is_unmapped() {
    let d = repo("car-fate-noplace");
    let b = commit(&d, &[("src/a.txt", &lines(6, &[]))], "b");
    let one = at(
        &d,
        &b,
        &head(&d, &b, &lines(6, &[(3, "line 3\naudit(user);")])),
    );
    let ds = decisions(&one, &[("d-audit", 0)]);
    let mut next = at(&d, &b, &one.c.head);
    next.c.blocks[0].content = "not the one git gives".into();
    let got = follow(&one, &ds, &[], &next).withdrawn;
    assert_eq!(fates(&got[0]), [("src/a.txt#1", Fate::Unmapped)]);
}

/// Followed on one head, then the base rewrites its lines: no longer told, never read as gone.
#[test]
fn st223_a_followed_block_can_become_unmapped() {
    let d = repo("car-later-unmapped");
    let b = commit(&d, &[("src/a.txt", &lines(20, &[]))], "b");
    let one = at(
        &d,
        &b,
        &head(&d, &b, &lines(20, &[(5, "five"), (15, "fifteen")])),
    );
    let ds = one
        .composed(Default::default(), |_| {
            vec![answer("d-two", &one.all_of(&["src/a.txt"]), &[])]
        })
        .decisions;
    let two = at(&d, &b, &head(&d, &b, &lines(20, &[(15, "fifteen")])));
    let got = follow(&one, &ds, &[], &two).withdrawn;
    let b2 = head(&d, &b, &lines(20, &[(15, "rewritten")]));
    let three = at(&d, &b2, &head(&d, &b2, &lines(20, &[(15, "fifteen")])));
    let later = follow(&two, &[], &got, &three).withdrawn;
    assert_eq!(
        fates(&later[0]),
        [("src/a.txt#1", Fate::Gone), ("src/a.txt#2", Fate::Unmapped)]
    );
}

/// Same text changed elsewhere in the file: the block may have moved there. The twin of another
/// former block is not that.
#[test]
fn st223_a_hunk_moved_along_the_same_base_is_unmapped_and_a_known_twin_is_not() {
    let d = repo("car-moved-hunk");
    let body = |edit: &[(u32, &str)]| {
        let mut all = vec![(8, "dup"), (15, "dup")];
        all.retain(|(l, _)| edit.iter().all(|(e, _)| e != l));
        all.extend(edit);
        lines(20, &all)
    };
    let b = commit(&d, &[("src/a.txt", &body(&[]))], "b");
    let first = at(&d, &b, &head(&d, &b, &body(&[(8, "new")])));
    let ds = decisions(&first, &[("d-dup", 0)]);
    let moved = at(&d, &b, &head(&d, &b, &body(&[(15, "new")])));
    let got = follow(&first, &ds, &[], &moved).withdrawn;
    assert_eq!(fates(&got[0]), [("src/a.txt#1", Fate::Unmapped)]);
    // both were changed already, the first is undone
    let both = at(&d, &b, &head(&d, &b, &body(&[(8, "new"), (15, "new")])));
    let ds = decisions(&both, &[("d-one", 0), ("d-two", 1)]);
    let got = follow(&both, &ds, &[], &moved);
    assert_eq!(ids(&got.kept), ["d-two"]);
    assert_eq!(fates(&got.withdrawn[0]), [("src/a.txt#1", Fate::Gone)]);
}
