//! ST-06 score, weights, breakdown, proposed order (RG-ST06-2; INV-ST06-4, 5, 7, 14).

use arbitre_core::Value;
use arbitre_plan::Priority;
use arbitre_plan::score::*;

fn inputs() -> Inputs {
    Inputs {
        priority: Priority::Normal,
        urgent: false,
        duration: 30,
        unblocks: 2,
        capacity: None,
    }
}

fn contributions(b: &Breakdown) -> Vec<u32> {
    b.factors.iter().map(|f| f.contribution).collect()
}

#[test]
fn default_weights_are_q1_a() {
    let w = Weights::default();
    assert_eq!(
        (w.fits, w.priority, w.short, w.unblocks, w.urgency),
        (10, 30, 10, 20, 30)
    );
}

#[test]
fn breakdown_of_the_matrix_example_scores_34() {
    // US-2 row 1: normal priority, 30 min, not urgent, blocks 2 of max 4, capacity unknown.
    let b = breakdown(&inputs(), &Weights::default(), 4);
    assert_eq!(contributions(&b), [0, 15, 9, 10, 0]); // fits, priority, short, unblocks, urgency
    assert_eq!(b.factors[0].value, None);
    assert_eq!(b.factors[2].value, Some(934));
    assert_eq!((b.score, b.score_max), (34, 100));
}

#[test]
fn duration_450_and_2400_give_no_short_factor() {
    for d in [450, 2400] {
        let b = breakdown(
            &Inputs {
                duration: d,
                ..inputs()
            },
            &Weights::default(),
            4,
        );
        assert_eq!(b.factors[2].value, Some(0), "{d}");
    }
    let b = breakdown(
        &Inputs {
            duration: 449,
            ..inputs()
        },
        &Weights::default(),
        4,
    );
    assert_eq!(b.factors[2].value, Some(3));
}

#[test]
fn nobody_blocks_anything_means_zero_unblocks_factor() {
    let b = breakdown(
        &Inputs {
            unblocks: 0,
            ..inputs()
        },
        &Weights::default(),
        0,
    );
    assert_eq!(b.factors[3].value, Some(0));
}

#[test]
fn urgent_high_priority_with_known_capacity() {
    let i = Inputs {
        priority: Priority::High,
        urgent: true,
        duration: 30,
        unblocks: 4,
        capacity: Some(30),
    };
    let b = breakdown(&i, &Weights::default(), 4);
    assert_eq!(b.factors[0].value, Some(1000));
    assert_eq!(contributions(&b), [10, 30, 9, 20, 30]);
    let b = breakdown(
        &Inputs {
            capacity: Some(29),
            ..i
        },
        &Weights::default(),
        4,
    );
    assert_eq!(b.factors[0].value, Some(0));
}

#[test]
fn contributions_sum_to_the_score_and_never_pass_the_maximum() {
    let weights = [
        Weights::default(),
        Weights {
            fits: 100,
            priority: 100,
            short: 100,
            unblocks: 100,
            urgency: 100,
        },
        Weights {
            fits: 0,
            priority: 0,
            short: 0,
            unblocks: 0,
            urgency: 0,
        },
        Weights {
            fits: 7,
            priority: 33,
            short: 91,
            unblocks: 3,
            urgency: 55,
        },
    ];
    for w in weights {
        for p in [Priority::High, Priority::Normal, Priority::Low] {
            for (d, u, c) in [(1, 0, Some(5)), (45, 3, None), (2400, 9, Some(2400))] {
                let b = breakdown(
                    &Inputs {
                        priority: p,
                        urgent: d > 40,
                        duration: d,
                        unblocks: u,
                        capacity: c,
                    },
                    &w,
                    9,
                );
                assert_eq!(b.score, contributions(&b).iter().sum::<u32>());
                assert!(b.score <= b.score_max);
                assert!(b.factors.iter().all(|f| f.value.is_none_or(|v| v <= 1000)));
            }
        }
    }
}

#[test]
fn all_weights_zero_scores_zero() {
    let w = Weights {
        fits: 0,
        priority: 0,
        short: 0,
        unblocks: 0,
        urgency: 0,
    };
    let b = breakdown(&inputs(), &w, 4);
    assert_eq!((b.score, b.score_max), (0, 0));
}

#[test]
fn proposed_order_is_score_desc_then_id() {
    let s = |id: &str, n| (id.to_string(), n);
    assert_eq!(
        proposed_order(&[s("b", 5), s("a", 5), s("c", 9), s("d", 0)]),
        ["c", "a", "b", "d"]
    );
}

#[test]
fn thousandths_text() {
    let t = |v| thousandths(v);
    assert_eq!(
        [t(0), t(500), t(934), t(1000), t(5), t(10)],
        ["0", "0.5", "0.934", "1", "0.005", "0.01"]
    );
}

#[test]
fn breakdown_document_shape() {
    let b = breakdown(&inputs(), &Weights::default(), 4);
    let Value::Object(o) = breakdown_value(&b) else {
        panic!()
    };
    assert_eq!(
        o.keys().collect::<Vec<_>>(),
        ["fits", "priority", "short", "unblocks", "urgency"]
    );
    let Value::Object(f) = &o["fits"] else {
        panic!()
    };
    assert_eq!(f["value"], Value::Str("capacity unknown".into()));
    assert_eq!(f["contribution"], Value::Int(0));
    let Value::Object(p) = &o["priority"] else {
        panic!()
    };
    assert_eq!(p["value"], Value::Str("0.5".into()));
    assert_eq!(p["weight"], Value::Int(30));
    assert_eq!(p["contribution"], Value::Int(15));
}
