//! ST-207 T-16, pure part (`02c_wave2b.md` S3 to S5, S8, I9).

mod eval_support;
mod wave2_common;

use anvil_core::{Value, decode, encode};
use anvil_diff::account::PrContext;
use anvil_diff::carry::Carry;
use anvil_diff::compose::{Run, report};
use anvil_diff::model::Status;
use anvil_diff::stored::{Stored, base_key};
use wave2_common::*;

fn pr() -> PrContext {
    PrContext {
        repo: REPO.into(),
        pr: 7,
        requested_ref: "main".into(),
    }
}

/// `src/a.txt` changed on two far lines; the head and a next head that touches only the second.
fn heads(tag: &str) -> (std::path::PathBuf, String, String, String) {
    let d = repo(tag);
    let text = |a: &str, b: &str| {
        let l: Vec<String> = (1..=40).map(|i| format!("line {i}")).collect();
        let l = l.join("\n").replace("line 5\n", &format!("{a}\n"));
        format!("{}\n", l.replace("line 30\n", &format!("{b}\n")))
    };
    let base = commit(&d, &[("src/a.txt", &text("line 5", "line 30"))], "base");
    let h1 = commit(&d, &[("src/a.txt", &text("five", "thirty"))], "h1");
    let h2 = commit(&d, &[("src/a.txt", &text("five", "THIRTY"))], "h2");
    (d, base, h1, h2)
}

fn told(s: &Scene, run: &str) -> anvil_diff::model::Report {
    let first: Vec<String> = s.c.blocks[0]
        .fragments
        .iter()
        .map(|f| f.id.clone())
        .collect();
    let composed = s.composed(Default::default(), |_| vec![answer("d-five", &first, &[])]);
    let outcome = Ok(composed);
    report(
        &s.inputs(),
        &pr(),
        Carry::default(),
        Some(Run { id: run, outcome }),
    )
}

#[test]
fn a_stored_report_reads_back_and_its_id_covers_the_predecessor() {
    let (d, base, h1, _) = heads("st-round");
    let s = scene(&d, &base, &h1);
    let a = Stored::new(&s.inputs(), &pr(), told(&s, "r1"), None);
    let b = Stored::new(&s.inputs(), &pr(), told(&s, "r1"), Some("p".into()));
    for x in [&a, &b] {
        let back = Stored::from_value(&decode(&encode(&x.to_value())).unwrap()).unwrap();
        assert_eq!(&back, x);
        assert_eq!(back.id(), x.id());
    }
    assert_ne!(a.id(), b.id());
    assert_ne!(
        a.id(),
        Stored::new(&s.inputs(), &pr(), told(&s, "r2"), None).id()
    );
    assert_eq!(a.id().len(), 64);
}

#[test]
fn the_base_key_is_the_key_without_a_run() {
    let (d, base, h1, h2) = heads("st-base");
    let s = scene(&d, &base, &h1);
    let plain = report(&s.inputs(), &pr(), Carry::default(), None);
    assert_eq!(base_key(&s.inputs(), &pr()), plain.key);
    let told = told(&s, "r1");
    assert_ne!(told.key, plain.key);
    assert_eq!(
        Stored::new(&s.inputs(), &pr(), told, None).base_key,
        plain.key
    );
    let next = scene(&d, &base, &h2);
    assert_ne!(base_key(&next.inputs(), &pr()), plain.key);
    let release = PrContext {
        requested_ref: "release".into(),
        ..pr()
    };
    assert_ne!(base_key(&s.inputs(), &release), plain.key);
    // The clone's default branch and the name the forge gives are one base.
    let origin = PrContext {
        requested_ref: "origin/main".into(),
        ..pr()
    };
    assert_eq!(base_key(&s.inputs(), &origin), plain.key);
}

#[test]
fn the_comparison_is_kept_only_when_an_analyzer_failed() {
    let (d, base, h1, _) = heads("st-cmp");
    let mut s = scene(&d, &base, &h1);
    let ok = Stored::new(&s.inputs(), &pr(), told(&s, "r1"), None);
    assert_eq!(ok.comparison, None);
    s.c.analyzers[0].status = Status::Failed;
    let failed = Stored::new(&s.inputs(), &pr(), told(&s, "r1"), None);
    assert_eq!(failed.comparison.as_ref(), Some(&s.c));
    let back = Stored::from_value(&decode(&encode(&failed.to_value())).unwrap()).unwrap();
    assert_eq!(back, failed);
}

#[test]
fn a_decision_is_followed_from_the_stored_body_alone() {
    let (d, base, h1, h2) = heads("st-carry");
    let s = scene(&d, &base, &h1);
    let kept = Stored::new(&s.inputs(), &pr(), told(&s, "r1"), None);
    let kept = Stored::from_value(&decode(&encode(&kept.to_value())).unwrap()).unwrap();
    let next = scene(&d, &base, &h2);
    let c = kept.carry(&next.inputs(), &s.c).unwrap();
    let ids: Vec<&str> = c.kept.iter().map(|d| d.id.as_str()).collect();
    assert_eq!(ids, ["d-five"], "changed: {:?}", c.changed);
    let r = report(&next.inputs(), &pr(), c, None);
    let second = Stored::new(&next.inputs(), &pr(), r, Some(kept.id()));
    assert!(second.used().contains("d-five"));
}

#[test]
fn a_withdrawn_id_stays_used() {
    let (d, base, h1, _) = heads("st-used");
    let s = scene(&d, &base, &h1);
    let first = Stored::new(&s.inputs(), &pr(), told(&s, "r1"), None);
    // The next head puts line 5 back.
    git(&d, &["checkout", "-q", "--detach", &base]);
    let undone = commit(&d, &[("src/b.txt", "new\n")], "undone");
    let next = scene(&d, &base, &undone);
    let c = first.carry(&next.inputs(), &s.c).unwrap();
    let r = report(&next.inputs(), &pr(), c, None);
    assert!(!r.decisions.iter().flatten().any(|d| d.id == "d-five"));
    let second = Stored::new(&next.inputs(), &pr(), r, Some(first.id()));
    assert!(second.used().contains("d-five"));
}

#[test]
fn a_body_that_is_not_a_stored_report_is_an_error() {
    let (d, base, h1, _) = heads("st-bad");
    let s = scene(&d, &base, &h1);
    let good = Stored::new(&s.inputs(), &pr(), told(&s, "r1"), None).to_value();
    let Value::Object(m) = good else { panic!() };
    for drop in ["report", "revisions", "base_key"] {
        let mut m = m.clone();
        m.remove(drop);
        assert!(Stored::from_value(&Value::Object(m)).is_err(), "{drop}");
    }
    let mut extra = m.clone();
    extra.insert("other".into(), Value::Int(1));
    assert!(Stored::from_value(&Value::Object(extra)).is_err());
    assert!(Stored::from_value(&Value::Str("x".into())).is_err());
}
