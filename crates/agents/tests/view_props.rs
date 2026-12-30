//! ST-217 T-6: INV-A6, the RA-C1/RA-C2 table layer and generic invariants (RG-217-8, 11, 17, 20).
//! Oracles are direct `match`es written here, never a call to `raised` or `view`. Red until phase 7.

mod view_common;

use std::collections::BTreeSet;

use anvil_agents::chantier::{
    Actor, Applied, Call, Chantier, End, PilotEvent, Spec, State, builtin_full,
};
use anvil_agents::reconcile::{Held, Prereq, owed, resume_sessions};
use anvil_agents::transition::{Cell, Kind, RecordRow, all, at_of};
use anvil_agents::view::*;
use proptest::prelude::*;
use view_common::*;

// ---- generators ----

#[derive(Debug, Clone)]
enum Op {
    Submit,
    Validate,
    Resume,
    Back(usize),
    Reopen(usize),
    Amend(u8),
    Abandon,
    Finish,
}

fn arb_op() -> impl Strategy<Value = Op> {
    prop_oneof![
        12 => Just(Op::Submit),
        9 => Just(Op::Validate),
        3 => Just(Op::Resume),
        3 => (0usize..5).prop_map(Op::Back),
        6 => (0usize..5).prop_map(Op::Reopen),
        3 => (0u8..3).prop_map(Op::Amend),
        1 => Just(Op::Abandon),
        3 => Just(Op::Finish),
    ]
}

fn step(c: &Chantier, ev: &PilotEvent, now: u64) -> Option<Chantier> {
    let payload = format!("p{now}");
    let call = Call {
        actor: Actor::Pilot,
        rev: c.rev(),
        payload: &payload,
        lazy_digest: "",
        now,
    };
    match c.apply(ev, &call) {
        Ok(Applied::Step(s)) => Some(s.next),
        _ => None,
    }
}

/// A work item built by best-effort pilot and session events (refused ones are skipped).
fn apply_ops(ops: &[Op]) -> Chantier {
    let mut c = Chantier::create(&builtin_full(), "system", 1);
    for (i, op) in ops.iter().enumerate() {
        let now = i as u64 + 2;
        let phase = |k: usize| c.phases[k % c.phases.len()].name.clone();
        let next = match op {
            Op::Submit => c.current().and_then(|i| {
                let role = c.phases[i].roles[0].clone();
                c.submit(&role, "s-1", now).ok().map(|s| s.next)
            }),
            Op::Validate => c.decide("validate", now).ok().map(|s| s.next),
            Op::Resume => step(
                &c,
                &PilotEvent::Resume {
                    note: "",
                    cites: &[],
                    held: Held::Free,
                },
                now,
            ),
            Op::Back(k) => step(
                &c,
                &PilotEvent::Reopen {
                    phase: &phase(*k),
                    note: "",
                    cites: &[],
                    back: true,
                },
                now,
            ),
            Op::Reopen(k) => step(
                &c,
                &PilotEvent::Reopen {
                    phase: &phase(*k),
                    note: "",
                    cites: &[],
                    back: false,
                },
                now,
            ),
            Op::Amend(v) => {
                let list = match v {
                    0 => vec![],
                    1 => vec![
                        Spec::new("lint", &["codeur"], false),
                        Spec::new("extra", &["codeur"], true),
                    ],
                    _ => vec![Spec::new("extra", &["codeur"], true)],
                };
                c.amend(&list, now).ok().map(|s| s.next)
            }
            Op::Abandon => step(&c, &PilotEvent::Abandon, now),
            Op::Finish => c.live().ok().map(|()| {
                let mut n = c.clone();
                while let Some(i) = n.current() {
                    let role = n.phases[i].roles[0].clone();
                    n = match n.phases[i].state {
                        State::InProgress => n.submit(&role, "s-1", now).unwrap().next,
                        _ => n.decide("validate", now).unwrap().next,
                    };
                }
                n
            }),
        };
        if let Some(n) = next {
            c = n;
        }
    }
    pin(c)
}

type Gen = (Vec<Op>, usize, Vec<(u32, usize)>, usize, usize, u16);

fn arb_scene() -> impl Strategy<Value = Scene> {
    (
        prop::collection::vec(arb_op(), 0..14),
        0usize..6,
        prop::collection::vec((0u32..4, 0usize..5), 0..3),
        0usize..4,
        0usize..4,
        0u16..2048,
    )
        .prop_map(build)
}

fn build((ops, h, others, rf, pr, later): Gen) -> Scene {
    let rec = apply_ops(&ops);
    let att = rec.attempt();
    let lives = [
        Life::Reserved,
        Life::Running,
        Life::Ended,
        Life::Lost,
        Life::Released,
    ];
    let mut records = Vec::new();
    if h > 0 && att > 0 {
        records.push(with_holder("s-1", Some(att), lives[h - 1]));
    }
    for (i, (k, l)) in others.iter().enumerate() {
        let a = match k {
            0 => None,
            1 => Some(att + 1),
            2 => Some(att.saturating_sub(1)),
            _ => Some(att + 2),
        };
        let a = a.filter(|a| *a != att);
        records.push(with_holder(&format!("s-{}", i + 2), a, lives[*l]));
    }
    let held = records.iter().any(|r| att > 0 && r.attempt == Some(att));
    let lost = records.iter().any(|r| r.life == Life::Lost);
    let mut s = Scene::of(rec).records(records);
    if !held {
        s.refusal = match rf {
            1 => Some(with_refusal("copy_failed", true)),
            2 => Some(with_refusal("escalation_exhausted", false)),
            3 if lost => Some(with_refusal("session_lost", false)),
            _ => None,
        };
    }
    s.pr = [
        PrState::NoReview,
        PrState::Open,
        PrState::Merged,
        PrState::Unreadable,
    ][pr];
    let bit = |n: u16| later & (1 << n) != 0;
    let since = Some(Since { since: Some(t(3)) });
    s.limit = bit(0).then_some(LimitFact {
        until: NOW + 1,
        since: Some(t(3)),
    });
    s.wait = bit(1).then(|| since.clone()).flatten();
    s.patch_changed = bit(2).then(|| since.clone()).flatten();
    s.rebind = bit(2).then(pr_now);
    s.request_open = bit(3).then(|| since.clone()).flatten();
    s.delivery_failed = bit(4).then(|| since.clone()).flatten();
    s.law_changed_since_plan = bit(5);
    s.rejections = match (later >> 6) & 3 {
        1 => Rejections::Unknown { since: None },
        2 => Rejections::Known {
            ids: vec!["d-a".into()],
            since: since.clone().and_then(|s| s.since),
        },
        3 => Rejections::Known {
            ids: vec!["d-a".into(), "d-b".into()],
            since: None,
        },
        _ => Rejections::Absent,
    };
    s.prerequisites = match (later >> 8) & 3 {
        1 => vec![prereq("st-12", Prereq::Open)],
        2 => vec![prereq("st-12", Prereq::Abandoned)],
        3 => vec![prereq("st-12", Prereq::NotStarted)],
        _ => vec![],
    };
    if bit(10) {
        s.digest = String::new();
    }
    s
}

fn cfg() -> ProptestConfig {
    ProptestConfig {
        cases: 128,
        failure_persistence: None,
        ..ProptestConfig::default()
    }
}

fn cur_row(s: &Scene) -> RecordRow {
    at_of(&s.rec)
}

// ---- INV-A6 ----

proptest! {
    #![proptest_config(cfg())]

    #[test]
    fn inv_a6_in_progress_item_always_has_one_case(s in arb_scene()) {
        if cur_row(&s) == RecordRow::InProgress {
            let att = s.rec.attempt();
            let holder = s.records.iter().find(|r| r.attempt == Some(att));
            let case = match holder {
                None if s.refusal.is_some() => "launch_refused",
                None => "launch_pending",
                Some(r) => match r.life {
                    Life::Reserved | Life::Running => "working",
                    Life::Lost => "session_lost",
                    Life::Ended | Life::Released => "no_live_session",
                },
            };
            let mut want = BTreeSet::from([case]);
            if s.records.iter().any(|r| r.life == Life::Lost) {
                want.insert("session_lost");
            }
            const CASES: [&str; 5] =
                ["launch_pending", "launch_refused", "working", "no_live_session", "session_lost"];
            let got: BTreeSet<&str> = s.raised().into_iter().filter(|c| CASES.contains(c)).collect();
            prop_assert_eq!(got, want);
            prop_assert!(s.view().blocking.is_some());
        }
    }

    #[test]
    fn launch_conditions_iff_owed_is_some(s in arb_scene()) {
        let holders: Vec<Option<u32>> = s.records.iter().map(|r| r.attempt).collect();
        let r = s.raised();
        let launch = r.contains(&"launch_pending") || r.contains(&"launch_refused");
        prop_assert_eq!(launch, owed(&s.rec, &holders).is_some());
    }

    #[test]
    fn detail_invariants(s in arb_scene()) {
        let v = s.view();
        let raised = s.raised();
        match v.blocking {
            None => prop_assert!(raised.is_empty()),
            Some(b) => {
                let idx = |c: &str| CONDITIONS.iter().position(|x| *x == c).unwrap();
                prop_assert!(b.detail.windows(2).all(|w| idx(w[0]) < idx(w[1])));
                prop_assert!(!b.detail.contains(&b.condition));
                let mut merged: Vec<&str> = b.detail.clone();
                merged.push(b.condition);
                merged.sort_by_key(|c| idx(c));
                prop_assert_eq!(merged, raised);
            }
        }
    }

    #[test]
    fn owner_matches_closed_regex(s in arb_scene()) {
        if let Some(b) = s.view().blocking {
            let ok = match b.owner.as_str() {
                "" => b.condition == "ended",
                "pilot" | "system" | "provider" | "event" => true,
                o => ["session ", "story "].iter().any(|p| {
                    o.strip_prefix(p).is_some_and(|id| {
                        !id.is_empty() && id.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
                    })
                }),
            };
            prop_assert!(ok, "owner {:?} on {}", b.owner, b.condition);
        }
    }

    #[test]
    fn two_calls_give_equal_views(s in arb_scene()) {
        prop_assert_eq!(s.view(), s.view());
    }

    #[test]
    fn ended_only_for_a_final_item(s in arb_scene()) {
        prop_assert_eq!(s.raised().contains(&"ended"), s.rec.end != End::None);
        if s.rec.end != End::None {
            prop_assert_eq!(s.raised(), vec!["ended"]);
            prop_assert!(s.view().actions.is_empty());
        }
    }
}

#[test]
fn record_with_attempt_none_reads_launch_pending() {
    let s =
        Scene::of(at10_code_in_progress()).records(vec![with_holder("s-7", None, Life::Running)]);
    assert_eq!(s.raised(), ["launch_pending"]);
}

// ---- RA-C1 / RA-C2, table layer ----

const KIND_TO_ROWS: [(Kind, &[&str]); 9] = [
    (Kind::Validate, &["validate"]),
    (Kind::Resume, &["resume", "resume_extend_cap"]),
    (Kind::Back, &["back-"]),
    (Kind::Reopen, &["reopen-"]),
    (Kind::Amend, &["amend"]),
    (Kind::Rebind, &["rebind"]),
    (Kind::End, &["end"]),
    (Kind::Abandon, &["abandon"]),
    (Kind::Delegate, &["delegate", "undelegate"]),
];
const NOT_OFFERED: [Kind; 2] = [Kind::Submit, Kind::Launch];

#[test]
fn kind_to_rows_is_complete() {
    for (_, k, _) in all() {
        let rows = KIND_TO_ROWS.iter().filter(|(x, _)| *x == k).count();
        let off = NOT_OFFERED.contains(&k) as usize;
        assert_eq!(
            rows + off,
            1,
            "{k:?} is in exactly one of KIND_TO_ROWS and NOT_OFFERED"
        );
    }
}

fn hex64(d: &str) -> bool {
    d.len() == 64 && d.chars().all(|c| matches!(c, '0'..='9' | 'a'..='f'))
}

fn resume_ok(s: &Scene) -> bool {
    let att = s.rec.attempt();
    let to_validate = cur_row(s) == RecordRow::ToValidate;
    let lost = s.records.iter().any(|r| r.life == Life::Lost);
    let live = s
        .records
        .iter()
        .any(|r| r.attempt == Some(att) && matches!(r.life, Life::Reserved | Life::Running));
    !lost && (to_validate || !live)
}

/// RG-217-19 restated as literals: what the table cell does not know.
fn guard(kind: Kind, id: &str, s: &Scene) -> bool {
    let cur = s.rec.current();
    let q = id.split_once('-').map(|(_, q)| q).unwrap_or("");
    let at = s.rec.phases.iter().position(|p| p.name == q);
    match kind {
        Kind::Validate => hex64(&s.digest),
        Kind::Resume if id == "resume" => resume_ok(s),
        Kind::Resume => {
            resume_ok(s)
                && s.refusal
                    .as_ref()
                    .is_some_and(|r| r.id == "escalation_exhausted" || r.id == "cycle_cap_reached")
        }
        Kind::Back => matches!((at, cur), (Some(a), Some(c)) if a < c),
        Kind::Reopen => at.is_some_and(|a| a <= cur.unwrap_or(s.rec.phases.len())),
        Kind::End => matches!(
            (s.pr, s.rec.all_validated()),
            (PrState::NoReview, true) | (PrState::Merged, _)
        ),
        Kind::Amend | Kind::Abandon => true,
        Kind::Rebind => s.rebind.is_some() && !s.rec.review.is_empty(),
        Kind::Submit | Kind::Launch => false,
        // RG-252-1 final: `delegate` when not delegated, `undelegate` when delegated
        Kind::Delegate => match id {
            "delegate" => !s.rec.delegated(),
            _ => s.rec.delegated(),
        },
    }
}

fn candidates(kind: Kind, s: &Scene) -> Vec<String> {
    let rows = KIND_TO_ROWS
        .iter()
        .find(|(k, _)| *k == kind)
        .map_or(&[][..], |r| r.1);
    rows.iter()
        .flat_map(|r| match r.strip_suffix('-') {
            Some(p) => s
                .rec
                .phases
                .iter()
                .map(|ph| format!("{p}-{}", ph.name))
                .collect(),
            None => vec![r.to_string()],
        })
        .collect()
}

/// The event a row stands for (`None` for `amend`, whose list the pilot sends).
fn event<'a>(id: &'a str, s: &'a Scene) -> Option<PilotEvent<'a>> {
    let att = s.rec.attempt();
    let held = resume_sessions(&held_recs(&s.records), att);
    let phase = id.split_once('-').map_or("", |(_, q)| q);
    Some(match id {
        "validate" => PilotEvent::Validate {
            digest: &s.digest,
            confirm: None,
        },
        "resume" | "resume_extend_cap" => PilotEvent::Resume {
            note: "",
            cites: &[],
            held,
        },
        "amend" => return None,
        "abandon" => PilotEvent::Abandon,
        "rebind" => {
            let pr = s.rebind.as_ref()?;
            PilotEvent::Rebind {
                head: &pr.head,
                base: &pr.change.merge_base,
                target: &pr.change.target,
                pr: Some(pr),
            }
        }
        "end" => PilotEvent::End { end: End::Ended },
        "delegate" => PilotEvent::Delegate { on: true },
        "undelegate" => PilotEvent::Delegate { on: false },
        _ if id.starts_with("back-") => PilotEvent::Reopen {
            phase,
            note: "",
            cites: &[],
            back: true,
        },
        _ => PilotEvent::Reopen {
            phase,
            note: "",
            cites: &[],
            back: false,
        },
    })
}

proptest! {
    #![proptest_config(cfg())]

    // CTDD: RG-252-1
    #[test]
    fn listed_equals_cell_and_guard_and_listed_is_accepted(s in arb_scene()) {
        let listed = s.actions();
        let row = cur_row(&s);
        for (kind, cell) in all().filter(|(r, _, _)| *r == row).map(|(_, k, c)| (k, c)) {
            if NOT_OFFERED.contains(&kind) {
                continue;
            }
            for id in candidates(kind, &s) {
                let is_listed = listed.contains(&id);
                let admitted = if kind == Kind::Delegate {
                    // RG-252-1 final cells, stated here so the coder need not touch this test
                    matches!(row, RecordRow::InProgress | RecordRow::ToValidate)
                } else {
                    cell == Cell::Ok
                };
                prop_assert_eq!(is_listed, admitted && guard(kind, &id, &s), "{} on {:?}", id, row);
                let Some(ev) = event(&id, &s) else { continue };
                let call = Call { actor: Actor::Pilot, rev: s.rec.rev(), payload: "dry-run", lazy_digest: &s.digest, now: s.now };
                let got = s.rec.apply(&ev, &call);
                if is_listed {
                    prop_assert!(matches!(got, Ok(Applied::Step(_))), "{id} is listed but refused: {got:?}");
                } else if let Cell::Refuse(want) = cell {
                    prop_assert_eq!(got.err().map(|e| e.id), Some(want), "{}", id);
                }
            }
        }
    }
}

#[test]
fn literal_cells_listed_and_refused() {
    let s = s0();
    let call = Call {
        actor: Actor::Pilot,
        rev: 7,
        payload: "dry-run",
        lazy_digest: DIGEST,
        now: NOW,
    };
    let validate = PilotEvent::Validate {
        digest: DIGEST,
        confirm: None,
    };
    let e = s.rec.apply(&validate, &call).unwrap_err();
    assert_eq!(e.id, "phase_transition_refused");
    assert!(!s.actions().contains(&"validate".to_string()));
    let f = Scene::of(ended_item());
    let call = Call { rev: 12, ..call };
    let reopen = PilotEvent::Reopen {
        phase: "sheet",
        note: "",
        cites: &[],
        back: false,
    };
    assert_eq!(
        f.rec.apply(&reopen, &call).unwrap_err().id,
        "chantier_ended"
    );
    assert!(f.actions().is_empty());
    let mut v = validated_open();
    v.patch_changed = Some(Since { since: None });
    assert!(!v.actions().contains(&"rebind".to_string()));
    assert_eq!(at_of(&v.rec), RecordRow::AllValidated);
}

fn validated_open() -> Scene {
    Scene::of(all_validated()).pr(PrState::Open)
}
