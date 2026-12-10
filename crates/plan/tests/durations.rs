//! ST-08: durations learned from corrections (RG-7.3, 7.5; PROP-11; AMB-9).

use arbitre_core::*;
use arbitre_plan::Plan;
use arbitre_plan::duration::{Correction, propose};

const NOW: u64 = 1_768_485_900_000;

struct H {
    store: SimStore,
    clock: SimClock,
}

fn h() -> H {
    H {
        store: SimStore::new(DeviceId::from_u128(1)),
        clock: SimClock::new(NOW),
    }
}

fn s(x: &str) -> Value {
    Value::Str(x.into())
}

fn inp(kv: &[(&str, Value)]) -> Value {
    Value::Object(kv.iter().map(|(k, v)| (k.to_string(), v.clone())).collect())
}

fn field(v: &Value, k: &str) -> Value {
    match v {
        Value::Object(o) => o[k].clone(),
        _ => panic!("not an object"),
    }
}

impl H {
    fn call(&self, name: &str, input: Value) -> Result<Value, ActionError> {
        self.clock.advance(1);
        let ctx = Context {
            projects: &[],
            author: Author::CliUser,
            clock: &self.clock,
            store: ModuleStore::new(&self.store, "plan", Author::CliUser, &self.clock),
            ai: None,
            principal: Principal::LocalCli,
        };
        ready(Module::<SimStore>::execute(
            &Plan::default(),
            name,
            input,
            &ctx,
        ))
    }

    /// Adds an item; returns `(id, duration, duration_origin)`.
    fn add(&self, title: &str, kind: &str, minutes: Option<i64>) -> (String, i64, String) {
        let mut kv = vec![("title", s(title)), ("type", s(kind))];
        if let Some(m) = minutes {
            kv.push(("minutes", Value::Int(m)));
        }
        let v = self.call("plan.add", inp(&kv)).expect("add");
        self.read(&v)
    }

    fn read(&self, v: &Value) -> (String, i64, String) {
        let Value::Str(id) = field(v, "id") else {
            panic!()
        };
        let Value::Int(d) = field(v, "duration") else {
            panic!()
        };
        let Value::Str(o) = field(v, "duration_origin") else {
            panic!()
        };
        (id, d, o)
    }

    fn show(&self, id: &str) -> (i64, String) {
        let v = self.call("plan.show", inp(&[("id", s(id))])).expect("show");
        let (_, d, o) = self.read(&v);
        (d, o)
    }
}

#[test]
fn a_correction_moves_the_next_similar_proposal() {
    let h = h();
    assert_eq!(h.add("relire le contrat", "gesture", None).1, 30);
    h.add("relire le contrat", "gesture", Some(120));
    let (_, d, o) = h.add("relire le contrat de Y", "gesture", None);
    assert_eq!((d, o.as_str()), (75, "proposed"));
}

#[test]
fn another_type_or_another_title_is_not_learned_from() {
    let h = h();
    h.add("relire le contrat", "gesture", Some(120));
    assert_eq!(h.add("relire le contrat", "decision", None).1, 15);
    assert_eq!(h.add("envoyer le devis", "gesture", None).1, 30);
}

#[test]
fn proposed_items_are_not_corrections() {
    let h = h();
    h.add("relire le contrat", "gesture", None);
    h.add("relire le contrat", "gesture", None);
    assert_eq!(h.add("relire le contrat", "gesture", None).1, 30);
}

#[test]
fn an_explicit_duration_is_fixed_and_never_replaced_by_a_proposal() {
    let h = h();
    let (given, _, o) = h.add("relire le contrat", "gesture", Some(10));
    assert_eq!(o, "you");
    let (proposed, d, _) = h.add("relire le contrat de Y", "gesture", None);
    assert_eq!(d, 20); // (30+10)/2
    h.add("relire le contrat de Z", "gesture", Some(240)); // another correction
    assert_eq!(h.show(&given), (10, "you".into()));
    assert_eq!(h.show(&proposed), (20, "proposed".into())); // AMB-9: no silent recompute
    // Type edit leaves a fixed duration alone (RG-7.3, case 9)
    h.call(
        "plan.edit",
        inp(&[
            ("id", s(&given)),
            ("type", s("commitment")),
            ("due", s("2026-02-01")),
        ]),
    )
    .expect("edit");
    assert_eq!(h.show(&given), (10, "you".into()));
}

#[test]
fn a_deleted_item_is_no_longer_a_correction() {
    let h = h();
    let (id, _, _) = h.add("relire le contrat", "gesture", Some(120));
    assert_eq!(h.add("relire le contrat", "gesture", None).1, 75);
    h.call("plan.delete", inp(&[("id", s(&id))]))
        .expect("delete");
    assert_eq!(h.add("relire le contrat", "gesture", None).1, 30);
}

/// Deterministic generator of correction histories (xorshift).
struct Gen(u64);

impl Gen {
    fn next(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % n
    }
}

const TITLES: [&str; 4] = [
    "relire le contrat",
    "relire le contrat de Y",
    "envoyer le devis",
    "le brief",
];

#[test]
fn proposals_converge_toward_corrections_and_never_overshoot() {
    let mut g = Gen(0x9E37_79B9_7F4A_7C15);
    let kind = ItemType::Gesture;
    for _ in 0..200 {
        let mut history: Vec<Correction> = vec![];
        let target = u32::try_from(1 + g.next(2400)).unwrap();
        let title = TITLES[usize::try_from(g.next(2)).unwrap()];
        let mut prev = propose(kind, title, &history);
        for _ in 0..(5 + g.next(60)) {
            // a similar correction (same title) or noise elsewhere
            let (t, m) = if g.next(3) == 0 {
                (TITLES[2], u32::try_from(1 + g.next(2400)).unwrap())
            } else {
                (title, target)
            };
            history.push(Correction {
                kind,
                title: t.into(),
                minutes: m,
            });
            let next = propose(kind, title, &history);
            let similar = t == title;
            // PROP-11: a similar correction lands the proposal between the old one and it
            let (lo, hi) = (prev.min(m), prev.max(m));
            if similar {
                assert!((lo..=hi).contains(&next), "{prev} -> {next} toward {m}");
            } else {
                assert_eq!(next, prev, "dissimilar correction changed the proposal");
            }
            prev = next;
        }
        // convergence: with n corrections at the target, |proposal - target| <= |default - target| / (n + 1) + 1
        let n = u64::try_from(history.iter().filter(|c| c.title == title).count()).unwrap();
        let d = u64::from(target.abs_diff(prev));
        assert!(
            d * (n + 1) <= u64::from(target.abs_diff(30)) + n + 1,
            "{d} {n}"
        );
    }
}
