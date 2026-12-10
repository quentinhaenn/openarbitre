use arbitre_ctdd::ast::{Law, Rule};
use arbitre_ctdd::canon::{canonical, law_hash, rule_hash};
use arbitre_ctdd::parse::parse;

const PRICING: &str = include_str!("laws/pricing.law");
const REFORMATTED: &str = include_str!("laws/pricing_reformatted.law");
const IDS: [&str; 7] = [
    "INV-01", "REF-01", "POL-01", "TR-01", "TMP-01", "PROP-01", "DEG-01",
];

fn law(src: &str) -> Law {
    let (law, diags) = parse(src);
    assert_eq!(diags, vec![]);
    law
}

fn rule<'a>(law: &'a Law, id: &str) -> &'a Rule {
    law.rules.iter().find(|r| r.id == id).expect("rule present")
}

#[test]
fn canonical_text_of_ref_01() {
    let l = law(PRICING);
    assert_eq!(
        canonical(rule(&l, "REF-01")),
        "\\refusal REF-01 \\when discount > 50% \\and profile != Management \\reject \\with authorization_required"
    );
}

#[test]
fn rule_hash_is_the_sha256_of_the_canonical_text() {
    let l = law(PRICING);
    assert_eq!(
        rule_hash(rule(&l, "REF-01")),
        "60ee51bf22bd58ec3f87e09f6699634bca82a2bd474c17549566172b4a45d88d"
    );
}

#[test]
fn law_hash_of_one_rule_is_the_sha256_of_its_hash() {
    let l = law(
        "\\domain x\n\\refusal REF-01 \"t\" \\when discount > 50% \\and profile != Management \\reject \\with authorization_required",
    );
    assert_eq!(
        law_hash(&l),
        "98631da62cacd49e47a9740949bdcde37eb5e6845013f795114d9d6331a65bed"
    );
}

#[test]
fn format_title_comment_order_change_no_hash() {
    let (a, b) = (law(PRICING), law(REFORMATTED));
    assert_eq!(a.rules.len(), 7);
    assert_eq!(b.rules.len(), 7);
    assert_eq!(law_hash(&a), law_hash(&b));
    for id in IDS {
        assert_eq!(rule_hash(rule(&a, id)), rule_hash(rule(&b, id)), "{id}");
    }
}

#[test]
fn meaning_changes_the_hash() {
    let (a, b) = (law(PRICING), law(&PRICING.replace("> 50%", "> 51%")));
    assert_ne!(law_hash(&a), law_hash(&b));
    for id in IDS {
        let same = rule_hash(rule(&a, id)) == rule_hash(rule(&b, id));
        assert_eq!(same, id != "REF-01", "{id}");
    }
}

#[test]
fn durations_and_decimals_normalize() {
    let tmp = |d: &str| {
        format!(
            "\\domain x\n\\temporal TMP-01 \"t\"\n\\when a \\created\n\\expires_in {d}\n\\then a.s \\becomes E"
        )
    };
    let (h2, m120) = (law(&tmp("2h")), law(&tmp("120min")));
    assert_eq!(
        canonical(rule(&h2, "TMP-01")),
        "\\temporal TMP-01 \\when a \\created \\expires_in 7200000ms \\then a.s \\becomes E"
    );
    assert_eq!(
        rule_hash(rule(&h2, "TMP-01")),
        rule_hash(rule(&m120, "TMP-01"))
    );

    let inv =
        |n: &str| format!("\\domain x\n\\invariant INV-01 \"t\" \\forall q \\ensure q.p >= {n}");
    let (d50, d5) = (law(&inv("0.50")), law(&inv("0.5")));
    assert_ne!(
        rule_hash(rule(&d50, "INV-01")),
        rule_hash(rule(&d5, "INV-01"))
    );
}
