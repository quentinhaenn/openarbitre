//! ST-34 T-4: selection and bounded reads (RG-ST34-5.2; matrix 11, 12, 13).
use std::cell::{Cell, RefCell};

use anvil_core::*;
use anvil_sources::refresh::{refresh, select};

fn s() -> Settings {
    Settings::default()
}

fn pr(n: usize) -> String {
    format!("code_review:o/r#{n}")
}

fn read(at: u64) -> Reading {
    Reading {
        at,
        result: Ok(ForgeObject {
            state: ForgeState::Open,
            version: 1,
            head: None,
            base: None,
            passed: false,
        }),
    }
}

fn keys(v: &[Cited]) -> Vec<String> {
    v.iter().map(Cited::key).collect()
}

#[test]
fn fifty_citations_of_eight_objects_cost_eight_calls() {
    // Matrix 11.
    let texts: Vec<String> = (0..50).map(|n| format!("{}@v{n}", pr(n % 8 + 1))).collect();
    let got = select(&texts, &Facts::default(), 1_000, &s());
    assert_eq!(got.len(), 8);
}

#[test]
fn the_budget_caps_and_never_read_objects_go_first_then_the_oldest() {
    // Matrix 12.
    let texts: Vec<String> = (1..=60).map(pr).collect();
    let mut f = Facts::default();
    for n in 1..=30 {
        f.readings.insert(pr(n), read(100 + (30 - n as u64)));
    }
    let now = 1_000_000;
    let got = keys(&select(&texts, &f, now, &s()));
    assert_eq!(got.len(), 20);
    assert_eq!(got[0], pr(31));
    assert_eq!(got[19], pr(50));
    let only_read: Vec<String> = (1..=30).map(pr).collect();
    let got = keys(&select(&only_read, &f, now, &Settings { budget: 3, ..s() }));
    assert_eq!(got, vec![pr(30), pr(29), pr(28)]);
}

#[test]
fn a_young_reading_is_not_read_again_and_bad_texts_are_skipped() {
    let mut f = Facts::default();
    f.readings.insert(pr(1), read(1_000_000));
    f.readings.insert(pr(2), read(1_000_000 - 120_001));
    let texts = vec![
        pr(1),
        pr(2),
        "code_review:bad".into(),
        "other:https://x.y/z".into(),
    ];
    assert_eq!(keys(&select(&texts, &f, 1_000_000, &s())), vec![pr(2)]);
}

struct Counting {
    sim: SimForge,
    calls: Cell<usize>,
    fail_at: Option<(usize, PortError)>,
    log: RefCell<Vec<String>>,
}

impl Forge for Counting {
    fn read<'a>(
        &'a self,
        kind: ForgeKind,
        locator: &'a str,
    ) -> LocalBoxFuture<'a, Result<ForgeObject, PortError>> {
        self.calls.set(self.calls.get() + 1);
        self.log.borrow_mut().push(locator.to_string());
        if let Some((n, e)) = &self.fail_at
            && *n == self.calls.get()
        {
            return Box::pin(async move { Err(e.clone()) });
        }
        self.sim.read(kind, locator)
    }
}

fn forge(n: usize, fail_at: Option<(usize, PortError)>) -> Counting {
    let sim = SimForge::default();
    for i in 1..=n {
        let o = ForgeObject {
            state: ForgeState::Merged,
            version: i as u64,
            head: None,
            base: None,
            passed: false,
        };
        sim.put(ForgeKind::Review, &format!("o/r#{i}"), o);
    }
    Counting {
        sim,
        calls: Cell::new(0),
        fail_at,
        log: RefCell::default(),
    }
}

fn objects(n: usize) -> Vec<Cited> {
    (1..=n)
        .map(|i| Cited::parse(&pr(i)).unwrap().unwrap())
        .collect()
}

#[test]
fn refresh_reads_each_object_once_and_dates_it() {
    let f = forge(3, None);
    let mut t = 10;
    let got = ready(refresh(&f, objects(3), || {
        t += 1;
        t
    }));
    assert_eq!(f.calls.get(), 3);
    assert_eq!(got.len(), 3);
    assert_eq!((got[0].0.as_str(), got[0].1.at), (pr(1).as_str(), 11));
    assert_eq!(got[2].1.at, 13);
    assert_eq!(got[1].1.result.as_ref().unwrap().version, 2);
}

#[test]
fn a_rate_limit_stops_the_run_and_keeps_the_failure() {
    // Matrix 13.
    let f = forge(5, Some((3, PortError::Failed("rate limit: 403".into()))));
    let got = ready(refresh(&f, objects(5), || 1));
    assert_eq!(f.calls.get(), 3);
    assert_eq!(got.len(), 3);
    assert!(got[2].1.result.is_err());
}

#[test]
fn an_unreachable_forge_stops_the_run_but_not_found_does_not() {
    let f = forge(4, Some((1, PortError::Unreachable)));
    assert_eq!(ready(refresh(&f, objects(4), || 1)).len(), 1);
    let f = forge(4, Some((2, PortError::NotFound)));
    let got = ready(refresh(&f, objects(4), || 1));
    assert_eq!((f.calls.get(), got.len()), (4, 4));
}
