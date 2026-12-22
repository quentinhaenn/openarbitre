//! ST-217 T-3: the tie table (RG-217-8) and the XR-19 rows (RG-217-9), literal. Red until phase 7.

mod view_common;

use anvil_agents::reconcile::Prereq;
use anvil_agents::view::*;
use view_common::*;

/// `(condition, owner, detail)` of the leading condition.
fn lead(s: &Scene) -> (&'static str, String, Vec<&'static str>) {
    let b = s.view().blocking.expect("a condition is raised");
    (b.condition, b.owner, b.detail)
}

fn expect(s: &Scene, condition: &str, owner: &str, detail: &[&str]) {
    let (c, o, d) = lead(s);
    assert_eq!(
        (c, o.as_str(), d.as_slice()),
        (condition, owner, detail),
        "{:?}",
        s.raised()
    );
}

// ---- RG-217-8 ties ----

#[test]
fn tie_a_rejection_outstanding_and_session_lost() {
    let s = Scene::of(at10_code_in_progress())
        .records(vec![with_holder("s-7", Some(7), Life::Lost)])
        .known(&["d-subsets"]);
    expect(&s, "rejection_outstanding", "pilot", &["session_lost"]);
}

#[test]
fn tie_b_merged_waiting_observation_keeps_conditions_order() {
    let mut r = with_holder("s-7", Some(7), Life::Running);
    r.observation_since = Some(NOW - 1000);
    let s = Scene::of(at10_code_to_validate())
        .records(vec![r])
        .pr(PrState::Merged);
    expect(
        &s,
        "merged_outside",
        "pilot",
        &["waiting_pilot", "observation_unavailable"],
    );
}

#[test]
fn tie_c_lost_older_attempt_with_owed_launch() {
    let lost = with_holder("s-3", Some(3), Life::Lost);
    let s = Scene::of(at10_code_in_progress()).records(vec![lost.clone()]);
    expect(&s, "session_lost", "pilot", &["launch_pending"]);
    let s = s.refused("session_lost", false);
    expect(&s, "session_lost", "pilot", &["launch_refused"]);
}

#[test]
fn tie_d_no_live_session_and_limit() {
    let mut s =
        Scene::of(at10_code_in_progress()).records(vec![with_holder("s-7", Some(7), Life::Ended)]);
    s.limit = Some(LimitFact {
        until: NOW + 1,
        since: None,
    });
    expect(&s, "no_live_session", "pilot", &["limit_until"]);
}

#[test]
fn tie_e_limit_and_working() {
    let mut s = s0();
    s.limit = Some(LimitFact {
        until: NOW + 1,
        since: None,
    });
    expect(&s, "limit_until", "provider", &["working"]);
}

#[test]
fn tie_f_launch_refused_and_prerequisite_open() {
    let mut s = Scene::of(at10_code_in_progress()).refused("story_blocked", false);
    s.prerequisites = vec![prereq("st-12", Prereq::Open)];
    expect(&s, "launch_refused", "pilot", &["prerequisite_open"]);
}

#[test]
fn tie_g_final_item_is_ended_with_no_detail() {
    let mut s = Scene::of(ended_item()).pr(PrState::Merged);
    s.records = vec![with_holder("s-7", Some(7), Life::Lost)];
    expect(&s, "ended", "", &[]);
}

#[test]
fn detail_is_in_conditions_order() {
    let mut s =
        Scene::of(at10_code_in_progress()).records(vec![with_holder("s-7", Some(7), Life::Lost)]);
    s.patch_changed = Some(Since { since: None });
    s.law_changed_since_plan = true;
    s.rejections = Rejections::Unknown { since: None };
    expect(
        &s,
        "rejection_unknown",
        "system",
        &["pr_patch_changed", "session_lost", "law_changed_since_plan"],
    );
}

// ---- RG-217-9 XR-19 ----

/// attempt 8 opened by a `resumed` entry citing `cites`; `Known [d-subsets]`.
fn correcting(cites: &[anvil_agents::chantier::Cite], holder: Option<Life>) -> Scene {
    let mut s = Scene::of(at10_resumed_citing(cites)).known(&["d-subsets"]);
    s.records = holder
        .map(|l| with_holder("s-11", Some(8), l))
        .into_iter()
        .collect();
    s
}

#[test]
fn xr19_a_cited_rejection_under_correction_does_not_lead() {
    let s = correcting(&[decision_cite("d-subsets")], Some(Life::Running));
    expect(&s, "working", "session s-11", &["rejection_outstanding"]);
}

#[test]
fn xr19_b_a_newer_review_revision_does_not_change_the_skip() {
    let mut c = decision_cite("d-subsets");
    if let anvil_agents::chantier::CiteTarget::Decision {
        review_revision, ..
    } = &mut c.target
    {
        *review_revision = "r0-before-the-push".into();
    }
    let s = correcting(&[c], Some(Life::Running));
    expect(&s, "working", "session s-11", &["rejection_outstanding"]);
}

#[test]
fn xr19_c_after_submit_the_rejection_leads_again() {
    let mut s = correcting(&[decision_cite("d-subsets")], Some(Life::Running));
    s.rec = pin(s.rec.submit("codeur", "s-11", 2).unwrap().next);
    expect(&s, "rejection_outstanding", "pilot", &["waiting_pilot"]);
}

#[test]
fn xr19_d_lost_holder_makes_it_lead() {
    let s = correcting(&[decision_cite("d-subsets")], Some(Life::Lost));
    expect(&s, "rejection_outstanding", "pilot", &["session_lost"]);
}

#[test]
fn xr19_e_ended_holder_makes_it_lead() {
    let s = correcting(&[decision_cite("d-subsets")], Some(Life::Ended));
    expect(&s, "rejection_outstanding", "pilot", &["no_live_session"]);
}

#[test]
fn xr19_f_an_uncited_second_id_leads() {
    let mut s = correcting(&[decision_cite("d-subsets")], Some(Life::Running));
    s = s.known(&["d-subsets", "d-other"]);
    expect(&s, "rejection_outstanding", "pilot", &["working"]);
}

#[test]
fn xr19_g_a_line_citation_names_no_decision() {
    let s = correcting(&[line_cite()], Some(Life::Running));
    expect(&s, "rejection_outstanding", "pilot", &["working"]);
}

#[test]
fn xr19_h_entry_att_without_citation_is_not_skipped() {
    let s = s0().known(&["d-subsets"]);
    expect(&s, "rejection_outstanding", "pilot", &["working"]);
}

#[test]
fn xr19_i_owed_launch_with_a_citation_skips_too() {
    let s = correcting(&[decision_cite("d-subsets")], None);
    expect(&s, "launch_pending", "system", &["rejection_outstanding"]);
    let s = s.refused("copy_failed", true);
    expect(&s, "launch_refused", "system", &["rejection_outstanding"]);
}

#[test]
fn xr19_boundaries() {
    // Known [] is not raised.
    let s = correcting(&[decision_cite("d-subsets")], Some(Life::Running)).known(&[]);
    assert_eq!(s.raised(), ["working"]);
    // Known [d-a, d-b] with only d-a cited is not skipped.
    let mut s = correcting(&[decision_cite("d-a")], Some(Life::Running)).known(&["d-a", "d-b"]);
    expect(&s, "rejection_outstanding", "pilot", &["working"]);
    // both cited: skipped.
    s.rec = at10_resumed_citing(&[decision_cite("d-a"), decision_cite("d-b")]);
    expect(&s, "working", "session s-11", &["rejection_outstanding"]);
}

#[test]
fn xr19_final_item_is_ended_even_with_a_rejection() {
    let mut s = Scene::of(ended_item()).known(&["d-subsets"]);
    s.records = vec![];
    expect(&s, "ended", "", &[]);
}
