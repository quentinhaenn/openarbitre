//! ST-217 shared builders: pinned timeline, work items built through the public transitions,
//! and `Scene`, an owned set of facts (the view's `Facts` borrows). Never a `Default` of `Facts`.
#![allow(dead_code)]

use anvil_agents::change::{Change, PrChange};
use anvil_agents::chantier::{
    Actor, Call, Chantier, Cite, CiteTarget, PilotEvent, builtin_full, builtin_light,
};
use anvil_agents::delegation::After;
use anvil_agents::reconcile::{Held, HeldRec, Prereq};
use anvil_agents::session::{EndedAs, Lifecycle};
use anvil_agents::view::*;

/// Time of history entry `i` (1-based).
pub const fn t(i: u64) -> u64 {
    1_768_480_000_000 + 60_000 * i
}
pub const NOW: u64 = 1_768_485_900_000;
pub const DIGEST: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
pub const NAME: &str = "at-10";

/// Entry `i` (1-based) is stamped `t(i)`.
pub fn pin(mut c: Chantier) -> Chantier {
    for (i, e) in c.history.iter_mut().enumerate() {
        e.at = t(i as u64 + 1);
    }
    c
}

fn pilot_cycle(mut c: Chantier, roles: &[&str]) -> Chantier {
    for role in roles {
        c = c.submit(role, "s-1", 2).unwrap().next;
        c = c.decide("validate", 3).unwrap().next;
    }
    c
}

/// F-STORE at-10: sheet, da, skeleton validated; `code` in progress; rev 7, attempt 7.
pub fn at10_code_in_progress() -> Chantier {
    let c = Chantier::create(&builtin_full(), "system", 1);
    pin(pilot_cycle(c, &["planner", "devil-advocate", "skeleton"]))
}

/// at-10 with `code` handed over by `s-1`: rev 8, attempt 7.
pub fn at10_code_to_validate() -> Chantier {
    pin(at10_code_in_progress()
        .submit("codeur", "s-1", 2)
        .unwrap()
        .next)
}

/// at-10 with `skeleton` handed over: a `submitted` entry gives rev 6, attempt 5.
pub fn at10_skeleton_to_validate() -> Chantier {
    let c = Chantier::create(&builtin_full(), "system", 1);
    let c = pilot_cycle(c, &["planner", "devil-advocate"]);
    pin(c.submit("skeleton", "s-1", 2).unwrap().next)
}

/// at-12: `sheet` handed over, rev 2.
pub fn at12_sheet_to_validate() -> Chantier {
    let c = Chantier::create(&builtin_light(), "system", 1);
    pin(c.submit("planner", "s-9", 2).unwrap().next)
}

/// at-10 with every phase validated: rev 11, attempt 0.
pub fn all_validated() -> Chantier {
    let c = Chantier::create(&builtin_full(), "system", 1);
    pin(pilot_cycle(
        c,
        &[
            "planner",
            "devil-advocate",
            "skeleton",
            "codeur",
            "reviewer",
        ],
    ))
}

pub fn ended_item() -> Chantier {
    pin(all_validated().finish(anvil_agents::chantier::End::Ended, "pilot", 2))
}

pub fn pilot_call(c: &Chantier) -> Call<'static> {
    Call {
        actor: Actor::Pilot,
        rev: c.rev(),
        payload: "p-resume",
        lazy_digest: "",
        now: 2,
    }
}

/// at-10 `code` resumed (attempt 8) with `cites`, on review `acme/app#33`.
pub fn at10_resumed_citing(cites: &[Cite]) -> Chantier {
    let mut c = at10_code_in_progress();
    c.review = "acme/app#33".into();
    let ev = PilotEvent::Resume {
        note: "fix",
        cites,
        held: Held::Free,
    };
    match c.apply(&ev, &pilot_call(&c)).unwrap() {
        anvil_agents::chantier::Applied::Step(s) => pin(s.next),
        other => panic!("not a step: {other:?}"),
    }
}

pub fn decision_cite(id: &str) -> Cite {
    Cite {
        pr: "acme/app#33".into(),
        target: CiteTarget::Decision {
            decision: id.into(),
            review_revision: "r1".into(),
        },
    }
}

pub fn line_cite() -> Cite {
    Cite {
        pr: "acme/app#33".into(),
        target: CiteTarget::Lines {
            head: "h1".into(),
            path: "src/a.rs".into(),
            side: anvil_agents::chantier::Side::Head,
            start: 1,
            end: 2,
        },
    }
}

/// A session record of attempt `attempt` (`None` = pre-S-A1).
pub fn with_holder(id: &str, attempt: Option<u32>, life: Life) -> RecordFact {
    RecordFact {
        id: id.into(),
        attempt,
        life,
        started_at: None,
        lost_since: None,
        observation_since: None,
        has_ref: true,
        adopted: false,
    }
}

pub fn with_refusal(id: &str, transient: bool) -> RefusalFact {
    RefusalFact {
        id: id.into(),
        transient,
        at: t(7) + 30_000,
        not_before: transient.then(|| t(7) + 40_000),
    }
}

/// `HeldRec`s as `resume_guard` reads them: non-released records.
pub fn held_recs(records: &[RecordFact]) -> Vec<HeldRec> {
    records
        .iter()
        .filter(|r| r.life != Life::Released)
        .map(|r| HeldRec {
            id: r.id.clone(),
            attempt: r.attempt,
            lifecycle: match r.life {
                Life::Reserved => Lifecycle::Reserved,
                Life::Running => Lifecycle::Running,
                Life::Ended => Lifecycle::Ended(EndedAs::Stopped),
                Life::Lost => Lifecycle::Lost,
                Life::Released => unreachable!(),
            },
        })
        .collect()
}

/// An owned set of facts; `facts()` builds the borrowing `Facts` through `later_absent`.
#[derive(Debug, Clone)]
pub struct Scene {
    pub name: String,
    pub rec: Chantier,
    pub records: Vec<RecordFact>,
    pub refusal: Option<RefusalFact>,
    pub pr: PrState,
    pub patch_changed: Option<Since>,
    pub rebind: Option<PrChange>,
    pub rejections: Rejections,
    pub limit: Option<LimitFact>,
    pub request_open: Option<Since>,
    pub delivery_failed: Option<Since>,
    pub prerequisites: Vec<PrereqFact>,
    pub law_changed_since_plan: bool,
    pub wait: Option<Since>,
    pub question_open: bool,
    pub digest: String,
    pub now: u64,
    pub after: Option<After>,
}

impl Scene {
    pub fn of(rec: Chantier) -> Self {
        Self {
            name: NAME.into(),
            rec,
            records: Vec::new(),
            refusal: None,
            pr: PrState::NoReview,
            patch_changed: None,
            rebind: None,
            rejections: Rejections::Absent,
            limit: None,
            request_open: None,
            delivery_failed: None,
            prerequisites: Vec::new(),
            law_changed_since_plan: false,
            wait: None,
            question_open: false,
            digest: DIGEST.into(),
            now: NOW,
            after: None,
        }
    }

    pub fn facts(&self) -> Facts<'_> {
        let mut f =
            Facts::later_absent(&self.name, &self.rec, &self.records, self.now, &self.digest);
        f.refusal = self.refusal.clone();
        f.pr = self.pr;
        f.patch_changed = self.patch_changed.clone();
        f.rebind = self.rebind.as_ref();
        f.rejections = self.rejections.clone();
        f.limit = self.limit.clone();
        f.request_open = self.request_open.clone();
        f.delivery_failed = self.delivery_failed.clone();
        f.prerequisites = self.prerequisites.clone();
        f.law_changed_since_plan = self.law_changed_since_plan;
        f.wait = self.wait.clone();
        f.question_open = self.question_open;
        f.after = self.after;
        f
    }

    pub fn raised(&self) -> Vec<&'static str> {
        raised(&self.facts())
    }

    pub fn view(&self) -> View {
        view(&self.facts())
    }

    pub fn actions(&self) -> Vec<String> {
        self.view().actions.into_iter().map(|a| a.action).collect()
    }

    pub fn records(mut self, r: Vec<RecordFact>) -> Self {
        self.records = r;
        self
    }

    pub fn refused(mut self, id: &str, transient: bool) -> Self {
        self.refusal = Some(with_refusal(id, transient));
        self
    }

    pub fn pr(mut self, pr: PrState) -> Self {
        self.pr = pr;
        self
    }

    pub fn known(mut self, ids: &[&str]) -> Self {
        self.rejections = Rejections::Known {
            ids: ids.iter().map(|s| s.to_string()).collect(),
            since: Some(t(8)),
        };
        self
    }
}

/// A pull request at head `h9` that brings `p9` to `main`.
pub fn pr_now() -> PrChange {
    PrChange {
        head: "h9".into(),
        change: Change {
            merge_base: "m9".into(),
            patch: "p9".into(),
            anchors: vec![],
            target: "main".into(),
        },
        carried: vec![],
    }
}

/// at-10 `code` in progress, `s-7` `Running` of attempt 7 (the base situation S0: `working`).
pub fn s0() -> Scene {
    Scene::of(at10_code_in_progress()).records(vec![with_holder("s-7", Some(7), Life::Running)])
}

pub fn prereq(story: &str, kind: Prereq) -> PrereqFact {
    PrereqFact {
        story: story.into(),
        kind,
    }
}

pub fn strs(v: &[String]) -> Vec<&str> {
    v.iter().map(String::as_str).collect()
}
