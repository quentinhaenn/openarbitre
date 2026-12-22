//! ST-207 T-11, T-12: a validated answer becomes report decisions (`02b_wave2.md` W2-B). No model is run.

mod eval_support;
mod f476_support;
mod wave2_common;

use std::collections::BTreeSet;

use anvil_diff::account::PrContext;
use anvil_diff::carry::Carry;
use anvil_diff::compose::{Run, candidates, report};
use anvil_diff::interpret::{Kind, Policy};
use anvil_diff::model::{Range, Rationale, Report, Side, Stmt};
use wave2_common::*;

const NO: Policy = Policy {
    allow_memory_notes: false,
    allow_cycle_docs: false,
};

const SHARE: &str = "fn can_share(user: &User, doc: &Doc) -> bool {\n    let shares = doc.shares.lock();\n    user.is_admin && shares.len() < MAX_SHARES\n}\n";

fn share_after() -> String {
    SHARE
        .replace(".lock()", ".read()")
        .replace("is_admin", "is_authenticated")
}

fn context() -> PrContext {
    PrContext {
        repo: REPO.into(),
        pr: 1,
        requested_ref: "main".into(),
    }
}

fn published(s: &Scene, run: Option<Run>) -> Report {
    report(&s.inputs(), &context(), Carry::default(), run)
}

fn quote(st: &Stmt) -> String {
    match &st.source {
        Some(anvil_core::Value::Object(m)) => match &m["quote"] {
            anvil_core::Value::Str(q) => q.clone(),
            other => panic!("{other:?}"),
        },
        other => panic!("no source: {other:?}"),
    }
}

fn support(st: &Stmt) -> Vec<(String, String)> {
    st.support
        .iter()
        .map(|q| (q.kind.clone(), q.scope.clone()))
        .collect()
}

fn pair(a: &str, b: &str) -> (String, String) {
    (a.into(), b.into())
}

fn codes(limits: &[anvil_diff::model::ReportLimit]) -> Vec<&str> {
    limits.iter().map(|l| l.code.as_str()).collect()
}

// ---- F-476: grouping (B2, B7, B8) --------------------------------------------------------------

#[test]
fn st207_f476_two_decisions_cite_every_line_and_the_removed_test_stays_unaddressed() {
    let f = f476_support::build("compose476");
    let s = scene(&f.dir, &f.base, &f.heads[0]);
    let tests = [
        "crates/cli/tests/conformance.rs",
        "crates/cli/tests/support/conformance.rs",
    ];
    let other = [".config/nextest.toml", "AGENTS.md", "Makefile"];
    let got = s.composed(NO, |_| {
        vec![
            answer(
                "d-subsets",
                &s.all_of(&tests),
                &[
                    ("category", wave2_common::s("test")),
                    ("importance", wave2_common::s("high")),
                ],
            ),
            answer(
                "d-nextest",
                &s.all_of(&other),
                &[("category", wave2_common::s("operational"))],
            ),
        ]
    });
    let r = published(
        &s,
        Some(Run {
            id: "run-1",
            outcome: Ok(got),
        }),
    );
    let ds = r.decisions.as_ref().unwrap();
    let ids: Vec<(&str, &str)> = ds
        .iter()
        .map(|d| (d.id.as_str(), d.category.as_str()))
        .collect();
    assert_eq!(ids, [("d-subsets", "test"), ("d-nextest", "operational")]);
    let res = r.residuals.unwrap();
    assert_eq!(
        (
            res.fragments.total,
            res.fragments.cited,
            res.blocks.explained
        ),
        (39, 39, 8)
    );
    let removed =
        "o-test-removed-crates/cli/tests/conformance.rs::subsets_all_up_to_six_then_pairs";
    assert!(
        r.unaddressed.iter().any(|o| o == removed),
        "{:?}",
        r.unaddressed
    );
    // The spec that contradicts the change is shown although nothing was allowed to be sent.
    let spec: Vec<_> = ds[0]
        .evidence
        .iter()
        .filter(|e| e.role == "contradicts")
        .collect();
    assert!(!spec.is_empty());
    assert_eq!(
        spec[0].path.as_deref(),
        Some(".ctdd/stories/ST-04/02_specs.md")
    );
    assert_eq!(
        spec[0].range,
        Some(Range {
            start: 199,
            end: 205
        })
    );
    assert!(
        r.unaddressed
            .iter()
            .any(|o| o == "o-rule-removed-RG-ST04-5.2"),
        "{:?}",
        r.unaddressed
    );
    assert_eq!(
        (r.profile.as_str(), r.status.as_str()),
        ("enriched", "complete")
    );
    let _ = std::fs::remove_dir_all(&f.dir);
}

#[test]
fn st207_citing_the_contradicting_text_addresses_the_observation() {
    let d = repo("cmp-rule");
    let spec = "# S\n\n**RG-ST1-1**: admins only.\n\nend\n";
    let b = commit(
        &d,
        &[
            (".ctdd/stories/ST-1/02_specs.md", spec),
            ("src/a.rs", "// RG-ST1-1\nfn a() {}\n"),
        ],
        "b",
    );
    let h = commit(&d, &[("src/a.rs", "fn a() {}\n")], "h");
    let mut s = scene(&d, &b, &h);
    let f = [s.frag("src/a.rs", Side::Old, 1)];
    let run = |s: &Scene| {
        s.composed(CYCLE_DOCS, |b| {
            let x = item(b, "cycle_doc", "admins only");
            vec![answer(
                "d-a",
                &f,
                &[(
                    "evidence",
                    anvil_core::Value::List(vec![cite(
                        &x,
                        "contradicts",
                        "RG-ST1-1 still applies",
                    )]),
                )],
            )]
        })
    };
    let got = run(&s);
    let r = published(
        &s,
        Some(Run {
            id: "run-1",
            outcome: Ok(got),
        }),
    );
    assert_eq!(r.unaddressed, Vec::<String>::new());
    assert_eq!(
        r.decisions.unwrap()[0].observations,
        ["o-rule-removed-RG-ST1-1"]
    );
    // A second contradicting passage nobody cited: not addressed.
    let o =
        s.c.observations
            .iter_mut()
            .find(|o| o.id == "o-rule-removed-RG-ST1-1")
            .unwrap();
    let mut second = o
        .evidence
        .iter()
        .find(|e| e.role == "contradicts")
        .unwrap()
        .clone();
    second.range = Some(Range { start: 5, end: 5 });
    o.evidence.push(second);
    assert_eq!(one(&run(&s)).observations, [] as [String; 0]);
}

#[test]
fn st207_an_observation_without_fragments_is_never_addressed() {
    let d = repo("cmp-rename");
    let b = commit(
        &d,
        &[
            ("src/a.rs", "fn a() {}\nfn b() {}\nfn c() {}\n"),
            ("src/z.txt", "1\n"),
        ],
        "b",
    );
    git(&d, &["mv", "src/a.rs", "src/b.rs"]);
    let h = commit(&d, &[("src/z.txt", "2\n")], "h");
    let mut s = scene(&d, &b, &h);
    let empty: Vec<String> =
        s.c.observations
            .iter()
            .filter(|o| o.fragments.is_empty())
            .map(|o| o.id.clone())
            .collect();
    assert!(!empty.is_empty(), "{:?}", s.c.observations);
    let got = s.composed(NO, |_| vec![answer("d-z", &s.all_of(&["src/z.txt"]), &[])]);
    let r = published(
        &s,
        Some(Run {
            id: "run-1",
            outcome: Ok(got),
        }),
    );
    assert!(
        empty.iter().all(|e| r.unaddressed.contains(e)),
        "{:?}",
        r.unaddressed
    );
    // A structural fact needs only its lines: with none, a model's decision does not claim it.
    let mut bare = s.c.observations[0].clone();
    (bare.id, bare.analyzer) = ("o-bare".into(), "structural".into());
    (bare.fragments, bare.evidence) = (vec![], vec![]);
    s.c.observations = vec![bare];
    let got = s.composed(NO, |_| vec![answer("d-z", &s.all_of(&["src/z.txt"]), &[])]);
    assert_eq!(one(&got).observations, [] as [String; 0]);
}

#[test]
fn st207_a_structural_fact_the_answer_skips_keeps_its_deterministic_decision() {
    let d = repo("cmp-struct");
    let b = commit(&d, &[("src/a.rs", "fn a() {}\n")], "b");
    let h = commit(
        &d,
        &[
            ("src/a.rs", "fn a() { b() }\n"),
            (".config/nextest.toml", "x = 1\n"),
        ],
        "h",
    );
    let s = scene(&d, &b, &h);
    let got = s.composed(NO, |_| vec![answer("d-a", &s.all_of(&["src/a.rs"]), &[])]);
    let r = published(
        &s,
        Some(Run {
            id: "run-1",
            outcome: Ok(got),
        }),
    );
    let ids: Vec<String> = r.decisions.unwrap().into_iter().map(|d| d.id).collect();
    assert_eq!(ids, ["d-a", "d-o-config-.config/nextest.toml"]);
}

// ---- S2: an explanation never covers its neighbour (B5) ----------------------------------------

#[test]
fn st207_s2_the_authorization_line_stays_uncited_and_is_not_shown_as_support() {
    let d = repo("cmp-s2");
    let b = commit(&d, &[("src/share.rs", SHARE)], "b");
    let h = commit(&d, &[("src/share.rs", &share_after())], "h");
    let mut s = scene(&d, &b, &h);
    s.zones = zones_of("Full = [\"src/share.rs\"]\n");
    let f = [
        s.frag("src/share.rs", Side::Old, 2),
        s.frag("src/share.rs", Side::New, 2),
    ];
    let got = s.composed(NO, |_| vec![answer("d-lock", &f, &[])]);
    let dec = one(&got).clone();
    assert_eq!(dec.importance, "high", "a Full zone sets the floor");
    let changed: Vec<_> = dec
        .evidence
        .iter()
        .filter(|e| e.kind == "changed")
        .map(|e| (e.side.unwrap(), e.range.unwrap(), e.claim.as_str()))
        .collect();
    let line = Range { start: 2, end: 2 };
    assert_eq!(
        changed,
        [(Side::Old, line, "before"), (Side::New, line, "after")]
    );
    let r = published(
        &s,
        Some(Run {
            id: "run-1",
            outcome: Ok(got),
        }),
    );
    assert_eq!(r.block_states["src/share.rs#1"], "partial");
    assert_eq!(r.residuals.unwrap().fragments.uncited, 2);
}

// ---- declared or inferred (B3, B4) -------------------------------------------------------------

fn with_message(tag: &str, message: &str) -> Scene {
    let d = repo(tag);
    let story = "## Before\n\nEvery member may share.\n\n## After\n\nOnly admins may share. Guests never do.\n";
    let b = commit(
        &d,
        &[
            ("src/a.txt", "1\n"),
            (".ctdd/stories/ST-1/01_story.md", story),
        ],
        "b",
    );
    let h = commit(
        &d,
        &[
            ("src/a.txt", "2\n"),
            (".ctdd/stories/ST-1/state.json", "{}\n"),
        ],
        message,
    );
    scene(&d, &b, &h)
}

#[test]
fn st207_only_a_whole_passage_in_its_own_role_is_declared() {
    let s = with_message(
        "cmp-decl",
        "We must not remove the admin check. Support asked for the rest.",
    );
    let f = s.all_of(&["src/a.txt"]);
    let commit_id = "declared_rationale";
    let run = |slot: &str, text: &str, kind: &str, needle: &str| {
        let got = s.composed(CYCLE_DOCS, |b| {
            vec![answer(
                "d-a",
                &f,
                &[(slot, declared(text, &item(b, kind, needle)))],
            )]
        });
        let d = one(&got).clone();
        match slot {
            "before" => d.before,
            "after" => d.after,
            _ => match d.rationale {
                Rationale::Stmt(x) => x,
                Rationale::Unknown => panic!("rationale lost"),
            },
        }
    };
    let ok = run(
        "after",
        "Only admins may share. Guests never do.",
        "cycle_doc",
        "Only admins",
    );
    assert_eq!(
        (ok.basis.as_str(), support(&ok)),
        ("declared", vec![pair("resolved", "quote")])
    );
    assert_eq!(
        quote(&ok),
        "Only admins may share. Guests never do.",
        "the exception stays beside it"
    );
    assert_eq!(
        run(
            "before",
            "Every member\n may share.",
            "cycle_doc",
            "Every member"
        )
        .basis,
        "declared"
    );
    assert_eq!(
        run(
            "rationale",
            "We must not remove the admin check. Support asked for the rest.",
            commit_id,
            "Support asked"
        )
        .basis,
        "declared"
    );
    // A negation cut off, an old state given as the target, an unsorted source as the target, a paraphrase.
    // A sentence alone leaves the exception of the next one out.
    for (slot, text, kind, needle) in [
        (
            "after",
            "Only admins may share.",
            "cycle_doc",
            "Only admins",
        ),
        (
            "rationale",
            "remove the admin check.",
            commit_id,
            "Support asked",
        ),
        (
            "after",
            "Every member may share.",
            "cycle_doc",
            "Every member",
        ),
        (
            "after",
            "We must not remove the admin check. Support asked for the rest.",
            commit_id,
            "Support asked",
        ),
        (
            "after",
            "Only administrators may share.",
            "cycle_doc",
            "Only admins",
        ),
    ] {
        let st = run(slot, text, kind, needle);
        assert_eq!(
            (st.basis.as_str(), support(&st)),
            ("inferred", vec![pair("inferred", "model")]),
            "{slot}: {text}"
        );
        assert!(quote(&st).contains(needle), "{slot}: {text}");
    }
}

// ---- ids (B2) ----------------------------------------------------------------------------------

#[test]
fn st207_a_new_decision_never_takes_an_id_already_used_in_the_pr() {
    let s = with_message("cmp-ids", "m");
    let f = s.all_of(&["src/a.txt"]);
    let got = s.composed_with(NO, &["d-lock", "d-lock-2"], |_| {
        vec![answer("d-lock", &f, &[])]
    });
    assert_eq!(one(&got).id, "d-lock-3");
}

// ---- performance claims (B9) -------------------------------------------------------------------

#[test]
fn st207_a_performance_claim_becomes_one_question_even_when_quoted() {
    let s = with_message("cmp-perf", "RwLock makes reads 3x faster");
    let f = s.all_of(&["src/a.txt"]);
    let claim = "RwLock makes reads 3x faster";
    let got = s.composed(NO, |b| {
        let c = item(b, "declared_rationale", "RwLock");
        let list = |v| anvil_core::Value::List(vec![v]);
        vec![answer(
            "d-a",
            &f,
            &[
                ("after", declared(claim, &c)),
                ("rationale", declared(claim, &c)),
                ("alternatives", list(wave2_common::s(claim))),
                ("risks", list(inferred("Writers may wait."))),
            ],
        )]
    });
    let d = one(&got);
    assert_eq!(
        (d.after.text.as_str(), d.after.basis.as_str()),
        ("Changed: src/a.txt", "observed")
    );
    assert_eq!(d.alternatives, []);
    assert_eq!(d.risks.len(), 1);
    assert_eq!(
        d.questions,
        ["Is this measured? No run is attached: \"RwLock makes reads 3x faster\""]
    );
    assert!(matches!(&d.rationale, Rationale::Stmt(x) if x.basis == "declared" && x.text == claim));
}

// ---- model evidence (B6, B10) ------------------------------------------------------------------

#[test]
fn st207_a_claim_naming_what_the_excerpt_does_not_contain_is_dropped() {
    let d = repo("cmp-claim");
    let b = commit(&d, &[("src/share.rs", SHARE)], "b");
    let h = commit(&d, &[("src/share.rs", &share_after())], "message only");
    let s = scene(&d, &b, &h);
    let f = s.all_of(&["src/share.rs"]);
    let got = s.composed(NO, |b| {
        let x = item(b, "context_excerpt", "can_share");
        let r = item(b, "declared_rationale", "message only");
        let ev = vec![
            cite(&x, "context", "`can_share` decides"),
            cite(&x, "context", "`may_share` is the only caller"),
            cite(&x, "context", "RG-ST1-1 allows it"),
            cite(&r, "supports", "the author says so"),
        ];
        vec![answer(
            "d-a",
            &f,
            &[("evidence", anvil_core::Value::List(ev))],
        )]
    });
    let dec = one(&got);
    let model: Vec<(&str, Vec<&str>)> = dec
        .evidence
        .iter()
        .filter(|e| e.kind != "changed")
        .map(|e| {
            (
                e.claim.as_str(),
                e.support.iter().map(|q| q.kind.as_str()).collect(),
            )
        })
        .collect();
    assert_eq!(
        model,
        [("`can_share` decides", vec!["resolved", "inferred"])]
    );
    let mut c = codes(&got.limits);
    c.sort_unstable();
    assert_eq!(
        c,
        [
            "evidence_dropped",
            "evidence_dropped",
            "evidence_without_excerpt"
        ]
    );
    assert!(
        got.limits.iter().all(|l| l.text.starts_with("d-a: ")),
        "{:?}",
        got.limits
    );
}

// ---- failed run (B11) --------------------------------------------------------------------------

#[test]
fn st207_a_failed_run_is_partial_with_the_deterministic_decisions() {
    let d = repo("cmp-fail");
    let b = commit(&d, &[("src/a.rs", "fn a() {}\n")], "b");
    let h = commit(&d, &[(".config/nextest.toml", "x = 1\n")], "h");
    let s = scene(&d, &b, &h);
    let r = published(
        &s,
        Some(Run {
            id: "run-1",
            outcome: Err("offline"),
        }),
    );
    assert_eq!(
        (r.profile.as_str(), r.status.as_str(), r.reason.as_deref()),
        ("enriched", "partial", Some("interpret_failed"))
    );
    assert!(
        r.limits
            .iter()
            .any(|l| l.code == "interpret_failed" && l.text == "interpret: failed (offline)"),
        "{:?}",
        r.limits
    );
    let plain = published(&s, None);
    assert_eq!(
        (plain.profile.as_str(), plain.status.as_str()),
        ("deterministic", "complete")
    );
    assert_eq!(r.decisions, plain.decisions);
    assert_ne!(r.key, plain.key);
    let second = published(
        &s,
        Some(Run {
            id: "run-2",
            outcome: Err("offline"),
        }),
    );
    assert_ne!(r.key, second.key, "two runs on one head are two reports");
}

// ---- what is sent (B1) -------------------------------------------------------------------------

#[test]
fn st207_candidates_leave_out_covered_and_mechanical_lines_and_mark_cycle_documents() {
    let d = repo("cmp-cand");
    let spec = "**RG-ST1-1**: admins only.\n";
    let b = commit(
        &d,
        &[
            (".ctdd/stories/ST-1/02_specs.md", spec),
            ("src/a.rs", "// RG-ST1-1\nfn a() {}\nfn b() {}\n"),
            ("src/c.rs", "fn c() { d(1) }\n"),
        ],
        "b",
    );
    let h = commit(
        &d,
        &[
            ("src/a.rs", "fn a() {}\nfn b() { a() }\n"),
            ("src/c.rs", "fn c() {  d(1)  }\n"),
        ],
        "h",
    );
    let s = scene(&d, &b, &h);
    let skip: BTreeSet<String> = [s.frag("src/a.rs", Side::Old, 1)].into();
    let got = candidates(&s.inputs(), &skip);
    let frags: Vec<&str> = got
        .iter()
        .filter(|c| c.kind == Kind::Fragment)
        .map(|c| c.text.as_str())
        .collect();
    assert_eq!(frags, ["fn b() {}", "fn b() { a() }"]);
    let docs: Vec<_> = got
        .iter()
        .filter(|c| c.path.as_deref().is_some_and(|p| p.starts_with(".ctdd/")))
        .collect();
    assert!(
        !docs.is_empty() && docs.iter().all(|c| c.kind == Kind::CycleDoc),
        "{docs:?}"
    );
    let sent = s.built(NO);
    assert!(
        !sent.bytes.contains("admins only"),
        "a cycle document left without permission"
    );
    let f = s.frag("src/a.rs", Side::Old, 3);
    assert_eq!(sent.origin[&f], f);
}

// ---- declared sources in the report (A8) -------------------------------------------------------

#[test]
fn st207_the_report_without_a_model_publishes_the_declared_sources() {
    let s = with_message("cmp-a8", "why it changed");
    let r = published(&s, None);
    let anvil_core::Value::List(l) = r.declared.clone().unwrap() else {
        panic!()
    };
    let anvil_core::Value::Object(first) = &l[0] else {
        panic!()
    };
    let head = &s.c.head;
    let want = obj(&[
        (
            "id",
            wave2_common::s(&format!("s-commit-{}-1", &head[..12])),
        ),
        ("role", wave2_common::s("unsorted")),
        ("source", wave2_common::s("commit")),
        (
            "ref",
            obj(&[
                ("type", wave2_common::s("git_commit")),
                ("id", wave2_common::s(head)),
                ("revision", wave2_common::s(head)),
            ]),
        ),
        ("text", wave2_common::s("why it changed")),
    ]);
    assert_eq!(anvil_core::Value::Object(first.clone()), want);
    assert_eq!(l.len(), 3, "the commit and two story passages: {l:?}");
    assert!(codes(&r.limits).contains(&"pr_body_unavailable"));
    assert_eq!(codes(&r.limits).last(), Some(&"review_fields_unavailable"));
    assert_eq!(Report::from_value(&r.to_value()).unwrap(), r);
}

// ---- phase 8 findings --------------------------------------------------------------------------

#[test]
fn st207_the_context_revision_covers_the_profile_the_run_and_the_sources() {
    let mut s = with_message("cmp-ctx", "m");
    let mut item = s.sources.items[0].clone();
    (item.reference.id, item.text) = ("abc".into(), "why".into());
    s.sources = anvil_diff::declared::Sources {
        items: vec![item],
        limits: vec![],
    };
    let r = published(
        &s,
        Some(Run {
            id: "run-1",
            outcome: Ok(Default::default()),
        }),
    );
    // sha256 of {"base_ref","profile","run","sources"}, computed outside this code.
    assert_eq!(
        r.context_revision,
        "754344f2ec24d0aba65eedff3c1eafcbc4f2bb118e5bf9f8da6aa529e77a5fa9"
    );
}

#[test]
fn st207_a_count_is_not_a_performance_claim() {
    let s = with_message("cmp-times", "m");
    let f = s.all_of(&["src/a.txt"]);
    for (text, asked) in [
        ("Retries 3 times before failing", 0),
        ("Reads are 3 times faster", 1),
        ("Uses 3 times less memory", 1),
        ("Reads are 3 times as fast", 1),
        ("Asked 3 times as documented", 0),
    ] {
        let got = s.composed(NO, |_| {
            vec![answer("d-a", &f, &[("after", inferred(text))])]
        });
        assert_eq!(one(&got).questions.len(), asked, "{text}");
        assert_eq!(one(&got).after.text == text, asked == 0, "{text}");
    }
}

#[test]
fn st207_model_words_stay_out_of_limits_and_its_contradictions_are_kept() {
    let s = with_message("cmp-limits", "why it changed");
    let f = s.all_of(&["src/a.txt"]);
    let got = s.composed(NO, |b| {
        let commit = item(b, "declared_rationale", "why it changed");
        vec![answer(
            "d-a",
            &f,
            &[(
                "evidence",
                anvil_core::Value::List(vec![
                    cite(&commit, "supports", "everything is fine"),
                    cite(&f[0], "supports", "the line itself"),
                    cite(&f[1], "contradicts", "this line breaks it"),
                ]),
            )],
        )]
    });
    assert_eq!(codes(&got.limits), ["evidence_without_excerpt"]);
    assert!(!got.limits[0].text.contains("fine"), "{:?}", got.limits);
    let kept: Vec<(&str, &str)> = one(&got)
        .evidence
        .iter()
        .filter(|e| e.kind != "changed")
        .map(|e| (e.role.as_str(), e.claim.as_str()))
        .collect();
    assert_eq!(kept, [("contradicts", "this line breaks it")]);
}

#[test]
fn st207_a_name_must_stand_as_a_word_and_an_english_word_is_not_a_symbol() {
    let d = repo("cmp-names");
    let b = commit(
        &d,
        &[
            ("src/a.rs", "fn new() {}\n"),
            ("src/b.rs", "fn can_share() {}\n"),
        ],
        "b",
    );
    let h = commit(
        &d,
        &[
            ("src/a.rs", "fn new() { x() }\n"),
            ("src/b.rs", "fn can_share() { x() }\n"),
        ],
        "h",
    );
    let s = scene(&d, &b, &h);
    let got = s.composed(NO, |b| {
        let x = item(b, "context_excerpt", "can_share");
        vec![answer(
            "d-b",
            &s.all_of(&["src/b.rs"]),
            &[(
                "evidence",
                anvil_core::Value::List(vec![
                    cite(&x, "context", "the new lock"),
                    cite(&x, "context", "`share` decides"),
                    cite(&x, "context", "`() { x() }` is its body"),
                ]),
            )],
        )]
    });
    let kept: Vec<&str> = one(&got)
        .evidence
        .iter()
        .filter(|e| e.kind != "changed")
        .map(|e| e.claim.as_str())
        .collect();
    assert_eq!(kept, ["the new lock", "`() { x() }` is its body"]);
}

/// The new side of a changed file is no longer UTF-8: it has no excerpt, never an empty one.
#[test]
fn st225_an_unreadable_side_gives_no_excerpt() {
    let d = repo("latin1");
    let base = commit(&d, &[("src/a.rs", "const A: u8 = 1;\nfn b() {}\n")], "base");
    let body = b"const A: u8 = 2; // \xe9t\xe9\nfn b() {}\n";
    std::fs::write(d.join("src/a.rs"), body).unwrap();
    let head = commit(&d, &[], "head");
    let s = scene(&d, &base, &head);
    let sent: Vec<(Option<String>, String)> = candidates(&s.inputs(), &BTreeSet::new())
        .into_iter()
        .filter(|c| c.path.as_deref() == Some("src/a.rs"))
        .map(|c| (c.side, c.text))
        .collect();
    assert_eq!(
        sent,
        [(Some("old".to_string()), "const A: u8 = 1;".to_string())]
    );
}
