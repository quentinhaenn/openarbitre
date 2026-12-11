//! ST-149 T-1: the digest a review is tied to (RG-149-1, AC-1).

use arbitre_diff::extract::{Category, Coverage, Risk};
use arbitre_diff::summary::SummaryDecision;

fn decision(summary: &str, files: &[&str]) -> SummaryDecision {
    SummaryDecision {
        id: "public_api:a.rs".into(),
        category: Category::PublicApi,
        summary: summary.into(),
        files: files.iter().map(|f| f.to_string()).collect(),
        locations: vec![("a.rs".into(), 3)],
        risk: Risk::High,
        coverage: Coverage::Violates,
    }
}

// Expected values: `printf '%s' $'public_api\nNew endpoint\na.rs' | shasum -a 256 | cut -c1-16`.
const ONE_FILE: &str = "c25d1cac7605eae7";
const TWO_FILES: &str = "fb44358cbd9f53b5";

#[test]
fn digest_is_the_literal_16_hex_of_category_summary_and_files() {
    assert_eq!(decision("New endpoint", &["a.rs"]).digest(), ONE_FILE);
}

#[test]
fn digest_ignores_file_order() {
    assert_eq!(
        decision("New endpoint", &["b.rs", "a.rs"]).digest(),
        TWO_FILES
    );
    assert_eq!(
        decision("New endpoint", &["a.rs", "b.rs"]).digest(),
        TWO_FILES
    );
}

#[test]
fn digest_changes_with_the_summary() {
    assert_ne!(
        decision("New endpoint", &["a.rs"]).digest(),
        decision("New route", &["a.rs"]).digest()
    );
}

#[test]
fn digest_changes_with_the_category() {
    let mut d = decision("New endpoint", &["a.rs"]);
    d.category = Category::Config;
    assert_ne!(d.digest(), ONE_FILE);
}

#[test]
fn digest_ignores_risk_coverage_id_and_locations() {
    let mut d = decision("New endpoint", &["a.rs"]);
    d.risk = Risk::Low;
    d.coverage = Coverage::Respects;
    d.id = "public_api:other".into();
    d.locations = vec![("a.rs".into(), 99)];
    assert_eq!(d.digest(), ONE_FILE);
}
