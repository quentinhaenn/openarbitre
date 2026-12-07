//! Unit scores, integer ratios and gates (RG-ST25-2, 4, 5). No float anywhere.

use std::collections::BTreeMap;

use super::case::{Case, Category, Decision, Split, units};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Row {
    pub category: Category,
    pub gold: usize,
    pub predicted: usize,
    pub hit: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Scores {
    pub split: Option<Split>,
    pub scored: usize,
    pub unlabelled_skipped: usize,
    pub rows: Vec<Row>,
    pub cosmetic: usize,
    pub false_alarms: usize,
    pub other_units: usize,
}

/// `100·hit/den` rounded to the nearest tenth, half up; `None` when `den == 0`.
pub fn tenths(hit: usize, den: usize) -> Option<u64> {
    let (h, d) = (hit as u64, den as u64);
    (d > 0).then(|| (2000 * h + d) / (2 * d))
}

fn pct(hit: usize, den: usize) -> String {
    tenths(hit, den).map_or("n/a".into(), |t| format!("{}.{}%", t / 10, t % 10))
}

/// Scores the labelled cases of `split` (`None` = all); unlabelled ones are only counted.
pub fn score(
    cases: &[Case],
    predictions: &BTreeMap<String, Vec<Decision>>,
    split: Option<Split>,
) -> Scores {
    let mut s = Scores {
        split,
        scored: 0,
        unlabelled_skipped: 0,
        rows: Category::SCORED
            .map(|category| Row {
                category,
                gold: 0,
                predicted: 0,
                hit: 0,
            })
            .to_vec(),
        cosmetic: 0,
        false_alarms: 0,
        other_units: 0,
    };
    for c in cases.iter().filter(|c| split.is_none_or(|x| c.split == x)) {
        if !c.labelled {
            s.unlabelled_skipped += 1;
            continue;
        }
        s.scored += 1;
        let gold = units(&c.decisions);
        let predicted = predictions.get(&c.id).map(|d| units(d)).unwrap_or_default();
        s.other_units += gold.iter().filter(|(k, _)| *k == Category::Other).count();
        for row in &mut s.rows {
            let of = |k: &(Category, &str)| k.0 == row.category;
            row.gold += gold.iter().filter(|k| of(k)).count();
            row.predicted += predicted.iter().filter(|k| of(k)).count();
            row.hit += predicted
                .iter()
                .filter(|k| of(k) && gold.contains(k))
                .count();
        }
        if c.cosmetic {
            s.cosmetic += 1;
            s.false_alarms += usize::from(!predicted.is_empty());
        }
    }
    s
}

impl Scores {
    /// The report `score` prints (UX): one line per fact; a category with no gold is never 100 %.
    pub fn render(&self) -> String {
        let split = self.split.map_or("all", Split::name);
        let mut out = format!(
            "extractor eval, split {split}: {} cases scored, {} unlabelled skipped\n",
            self.scored, self.unlabelled_skipped
        );
        out += &format!(
            "{:<12}{:>6}{:>11}{:>5}{:>9}{:>11}\n",
            "category", "gold", "predicted", "hit", "recall", "precision"
        );
        for r in &self.rows {
            out += &format!(
                "{:<12}{:>6}{:>11}{:>5}{:>9}{:>11}\n",
                r.category.name(),
                r.gold,
                r.predicted,
                r.hit,
                pct(r.hit, r.gold),
                pct(r.hit, r.predicted)
            );
        }
        out += &format!(
            "cosmetic cases: {}, with a predicted decision: {}\n",
            self.cosmetic, self.false_alarms
        );
        let unmeasured: Vec<&str> = self
            .rows
            .iter()
            .filter(|r| r.gold == 0)
            .map(|r| r.category.name())
            .collect();
        if !unmeasured.is_empty() {
            out += &format!("unmeasured (no gold): {}\n", unmeasured.join(", "));
        }
        out += &format!(
            "gold with category other: {} units, not scored\n",
            self.other_units
        );
        out
    }

    /// One line per category failing a gate (RG-ST25-5); equal passes, no denominator never fails.
    pub fn failures(&self, min_recall: Option<u32>, min_precision: Option<u32>) -> Vec<String> {
        let mut out = Vec::new();
        for r in &self.rows {
            for (what, min, den) in [
                ("recall", min_recall, r.gold),
                ("precision", min_precision, r.predicted),
            ] {
                if let Some(p) = min.filter(|p| den > 0 && r.hit * 100 < *p as usize * den) {
                    out.push(format!(
                        "{} {what} {} < {p}%",
                        r.category.name(),
                        pct(r.hit, den)
                    ));
                }
            }
        }
        out
    }
}
