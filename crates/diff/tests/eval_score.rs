//! Units, ratios, gates against the synthetic set (ST-25 RG-ST25-2, 4, 5; specs cases 1 to 12, 16, 23; INV-ST25-1 to 3).

mod eval_support;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;

use arbitre_diff::eval::case::{Case, Category, Decision, Split, load_set, parse_predictions};
use arbitre_diff::eval::score::{Scores, score, tenths};
use eval_support::fixtures;
use proptest::prelude::*;

type Predictions = BTreeMap<String, Vec<Decision>>;

fn set() -> Vec<Case> {
    load_set(&fixtures().join("eval")).unwrap()
}

fn predictions(file: &str) -> Predictions {
    let text = fs::read_to_string(fixtures().join("eval").join(file)).unwrap();
    let known: BTreeSet<&str> = ["c1", "c2", "c3", "c4", "c5", "c6"].into();
    parse_predictions(file, &text, &known, &BTreeSet::new()).unwrap()
}

fn decision(category: Category, file: &str) -> Decision {
    Decision {
        category,
        files: vec![file.into()],
        summary: None,
    }
}

fn run(split: Option<Split>, p: &Predictions) -> Scores {
    score(&set(), p, split)
}

const ALL: &str = "\
extractor eval, split all: 5 cases scored, 1 unlabelled skipped
category      gold  predicted  hit   recall  precision
dependency       2          3    2   100.0%      66.7%
public_api       3          3    2    66.7%      66.7%
migration        1          1    1   100.0%     100.0%
module           2          1    1    50.0%     100.0%
config           1          1    0     0.0%       0.0%
cosmetic cases: 1, with a predicted decision: 1
gold with category other: 1 units, not scored
";

#[test]
fn case_1_all_splits() {
    assert_eq!(run(None, &predictions("p1.toml")).render(), ALL);
}

#[test]
fn case_2_dev_split_leaves_the_held_out_case_out() {
    let expected = "\
extractor eval, split dev: 4 cases scored, 1 unlabelled skipped
category      gold  predicted  hit   recall  precision
dependency       2          3    2   100.0%      66.7%
public_api       3          3    2    66.7%      66.7%
migration        0          0    0      n/a        n/a
module           0          0    0      n/a        n/a
config           1          1    0     0.0%       0.0%
cosmetic cases: 1, with a predicted decision: 1
unmeasured (no gold): migration, module
gold with category other: 1 units, not scored
";
    assert_eq!(
        run(Some(Split::Dev), &predictions("p1.toml")).render(),
        expected
    );
}

#[test]
fn case_3_test_split() {
    let expected = "\
extractor eval, split test: 1 cases scored, 0 unlabelled skipped
category      gold  predicted  hit   recall  precision
dependency       0          0    0      n/a        n/a
public_api       0          0    0      n/a        n/a
migration        1          1    1   100.0%     100.0%
module           2          1    1    50.0%     100.0%
config           0          0    0      n/a        n/a
cosmetic cases: 0, with a predicted decision: 0
unmeasured (no gold): dependency, public_api, config
gold with category other: 0 units, not scored
";
    assert_eq!(
        run(Some(Split::Test), &predictions("p1.toml")).render(),
        expected
    );
}

#[test]
fn case_4_predicting_nothing() {
    let expected = "\
extractor eval, split all: 5 cases scored, 1 unlabelled skipped
category      gold  predicted  hit   recall  precision
dependency       2          0    0     0.0%        n/a
public_api       3          0    0     0.0%        n/a
migration        1          0    0     0.0%        n/a
module           2          0    0     0.0%        n/a
config           1          0    0     0.0%        n/a
cosmetic cases: 1, with a predicted decision: 0
gold with category other: 1 units, not scored
";
    let s = run(None, &predictions("p0.toml"));
    assert_eq!(s.false_alarms, 0);
    assert_eq!(s.rows.iter().map(|r| r.hit).sum::<usize>(), 0);
    assert_eq!(s.render(), expected);
}

fn only(entries: &[(&str, Vec<Decision>)]) -> Predictions {
    entries
        .iter()
        .map(|(id, d)| (id.to_string(), d.clone()))
        .collect()
}

fn row(s: &Scores, c: Category) -> (usize, usize, usize) {
    let r = s.rows.iter().find(|r| r.category == c).unwrap();
    (r.gold, r.predicted, r.hit)
}

#[test]
fn case_5_a_duplicate_unit_counts_once() {
    let dep = decision(Category::Dependency, "Cargo.toml");
    let s = run(None, &only(&[("c2", vec![dep.clone(), dep])]));
    assert_eq!(row(&s, Category::Dependency), (2, 1, 1));
}

#[test]
fn case_6_a_file_under_two_categories_is_two_units() {
    let p = only(&[(
        "c1",
        vec![
            decision(Category::Dependency, "Cargo.toml"),
            decision(Category::Config, "Cargo.toml"),
        ],
    )]);
    let s = run(None, &p);
    assert_eq!(row(&s, Category::Dependency), (2, 1, 1));
    assert_eq!(row(&s, Category::Config), (1, 1, 0));
}

#[test]
fn case_7_a_cosmetic_false_alarm() {
    let p = only(&[("c3", vec![decision(Category::Dependency, "Cargo.toml")])]);
    let s = run(None, &p);
    assert_eq!((s.cosmetic, s.false_alarms), (1, 1));
    assert_eq!(row(&s, Category::Dependency), (2, 1, 0));
    assert_eq!(run(None, &only(&[])).false_alarms, 0);
}

#[test]
fn case_16_a_predicted_file_outside_changed_is_a_false_positive() {
    let p = only(&[("c1", vec![decision(Category::PublicApi, "ghost.rs")])]);
    assert_eq!(row(&run(None, &p), Category::PublicApi), (3, 1, 0));
}

#[test]
fn cases_8_to_12_gates() {
    let all = run(None, &predictions("p1.toml"));
    let dev = run(Some(Split::Dev), &predictions("p1.toml"));
    assert_eq!(all.failures(Some(50), None), ["config recall 0.0% < 50%"]);
    assert_eq!(
        all.failures(Some(70), None),
        [
            "public_api recall 66.7% < 70%",
            "module recall 50.0% < 70%",
            "config recall 0.0% < 70%"
        ]
    );
    assert_eq!(
        all.failures(None, Some(70)),
        [
            "dependency precision 66.7% < 70%",
            "public_api precision 66.7% < 70%",
            "config precision 0.0% < 70%"
        ]
    );
    assert_eq!(
        dev.failures(Some(100), None),
        [
            "public_api recall 66.7% < 100%",
            "config recall 0.0% < 100%"
        ]
    );
    assert!(all.failures(None, None).is_empty());
    assert_eq!(
        all.failures(Some(100), Some(100)).len(),
        6,
        "recall: public_api, module, config; precision: dependency, public_api, config"
    );
}

#[test]
fn case_23_ratio_arithmetic() {
    let shown: Vec<u64> = [(1, 3), (2, 3), (1, 2), (5, 7), (0, 4), (4, 4), (1, 16)]
        .iter()
        .map(|(h, d)| tenths(*h, *d).unwrap())
        .collect();
    assert_eq!(shown, [333, 667, 500, 714, 0, 1000, 63]);
    assert_eq!(tenths(0, 0), None);
}

proptest! {
    // INV-ST25-3: nearest tenth, ties up, 1000 iff hit == den.
    #[test]
    fn tenths_is_the_nearest_tenth_and_exact_at_the_ends(
        (den, hit) in (1usize..=200).prop_flat_map(|d| (Just(d), 0..=d))
    ) {
        let mut best = (i64::MAX, 0i64);
        for t in 0..=1000i64 {
            let dist = (1000 * hit as i64 - t * den as i64).abs();
            if dist <= best.0 {
                best = (dist, t);
            }
        }
        let got = tenths(hit, den).unwrap();
        prop_assert_eq!(got as i64, best.1);
        prop_assert_eq!(got == 1000, hit == den);
        prop_assert_eq!(got == 0, hit == 0);
    }
}

#[test]
fn inv_1_order_of_cases_and_decisions_changes_nothing() {
    let p = predictions("p1.toml");
    let base = score(&set(), &p, None).render();
    let mut cases = set();
    cases.reverse();
    assert_eq!(score(&cases, &p, None).render(), base);
    for c in &mut cases {
        c.decisions.reverse();
    }
    let mut shuffled = p.clone();
    for d in shuffled.values_mut() {
        d.reverse();
    }
    assert_eq!(score(&cases, &shuffled, None).render(), base);
}

#[test]
fn inv_2_unlabelled_cases_and_violations_move_no_number() {
    let p = predictions("p1.toml");
    let base = score(&set(), &p, None);
    let mut without_c5 = p.clone();
    without_c5.remove("c5");
    assert_eq!(score(&set(), &without_c5, None), base);
    let mut cases = set();
    cases[0].violations.clear();
    cases[4].decisions.clear();
    assert_eq!(score(&cases, &p, None), base);
}
