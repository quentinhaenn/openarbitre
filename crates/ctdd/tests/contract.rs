//! ST-163 T-3: the compiled contract and `untested` (red until the coder).
use arbitre_ctdd::contract::{Change, Contract, RuleChange, compile_contract, untested};
use arbitre_ctdd::lock::Sealed;
use arbitre_ctdd::spec::{Spec, SpecRule};

fn rule(id: &str, hash: &str, resolves: &[&str], checks: &[&str]) -> SpecRule {
    SpecRule {
        id: id.into(),
        hash: hash.into(),
        resolves: resolves.iter().map(|x| (*x).into()).collect(),
        checks: checks.iter().map(|x| (*x).into()).collect(),
        ..SpecRule::default()
    }
}

const REF_CHECK: &str = "rust:pricing::tests::discount_above_half_is_refused";
const DISCOUNT: &str = "discount rust:pricing::Quote::discount exact";
const PROFILE: &str = "profile rust:pricing::Profile exact";

fn spec(rules: Vec<SpecRule>) -> Spec {
    Spec {
        domain: "pricing".into(),
        rules,
        ..Spec::default()
    }
}

fn base() -> Spec {
    spec(vec![
        rule(
            "INV-01",
            "hash-inv",
            &["quote rust:pricing::Quote exact"],
            &["rust:pricing::tests::margin_floor_holds"],
        ),
        rule("REF-01", "hash-ref-50", &[DISCOUNT, PROFILE], &[REF_CHECK]),
    ])
}

#[test]
fn contract_lists_changed_rules_only() {
    let head = spec(vec![
        rule(
            "INV-01",
            "hash-inv",
            &["quote rust:pricing::Quote exact"],
            &["rust:pricing::tests::margin_floor_holds"],
        ),
        rule(
            "PROP-01",
            "hash-prop",
            &["price rust:pricing::price exact"],
            &["rust:pricing::tests::scarcity_raises_price"],
        ),
        rule("REF-01", "hash-ref-51", &[DISCOUNT, PROFILE], &[REF_CHECK]),
    ]);
    let got = compile_contract(&base(), &head);
    let want = Contract {
        rules: vec![
            RuleChange {
                id: "PROP-01".into(),
                change: Change::Added,
                symbols: vec!["rust:pricing::price".into()],
                checks: vec!["rust:pricing::tests::scarcity_raises_price".into()],
            },
            RuleChange {
                id: "REF-01".into(),
                change: Change::Changed,
                symbols: vec![
                    "rust:pricing::Quote::discount".into(),
                    "rust:pricing::Profile".into(),
                ],
                checks: vec![REF_CHECK.into()],
            },
        ],
    };
    assert_eq!(got, want);
}

#[test]
fn a_removed_rule_is_listed_from_the_base() {
    let head = spec(vec![rule(
        "INV-01",
        "hash-inv",
        &["quote rust:pricing::Quote exact"],
        &["rust:pricing::tests::margin_floor_holds"],
    )]);
    let got = compile_contract(&base(), &head);
    let want = [RuleChange {
        id: "REF-01".into(),
        change: Change::Removed,
        symbols: vec![
            "rust:pricing::Quote::discount".into(),
            "rust:pricing::Profile".into(),
        ],
        checks: vec![REF_CHECK.into()],
    }];
    assert_eq!(got.rules, want);
}

fn s(symbol: &str, hash: &str) -> Sealed {
    Sealed {
        symbol: symbol.into(),
        body_hash: hash.into(),
    }
}

fn changed(checks: &[&str]) -> Contract {
    Contract {
        rules: vec![RuleChange {
            id: "REF-01".into(),
            change: Change::Changed,
            symbols: vec![],
            checks: checks.iter().map(|x| (*x).into()).collect(),
        }],
    }
}

#[test]
fn a_changed_rule_with_unchanged_checks_is_untested() {
    let c = changed(&[REF_CHECK]);
    assert_eq!(
        untested(&c, &[s(REF_CHECK, "h1")], &[s(REF_CHECK, "h1")]),
        ["REF-01"]
    );
}

#[test]
fn a_changed_rule_whose_test_was_edited_is_tested() {
    let c = changed(&[REF_CHECK]);
    assert_eq!(
        untested(&c, &[s(REF_CHECK, "h1")], &[s(REF_CHECK, "h2")]),
        Vec::<String>::new()
    );
}

#[test]
fn a_changed_rule_with_a_new_tagged_test_is_tested() {
    let new = "rust:pricing::tests::discount_at_51_is_refused";
    let c = changed(&[REF_CHECK, new]);
    let got = untested(
        &c,
        &[s(REF_CHECK, "h1")],
        &[s(REF_CHECK, "h1"), s(new, "h3")],
    );
    assert_eq!(got, Vec::<String>::new());
}

#[test]
fn added_and_removed_rules_are_not_untested() {
    let mut c = changed(&[REF_CHECK]);
    c.rules[0].change = Change::Added;
    c.rules.push(RuleChange {
        id: "TR-01".into(),
        change: Change::Removed,
        symbols: vec![],
        checks: vec![],
    });
    assert_eq!(
        untested(&c, &[], &[s(REF_CHECK, "h1")]),
        Vec::<String>::new()
    );
}
