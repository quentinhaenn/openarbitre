//! ST-206 T-14: `account` and the deterministic profile (RG-ST206-40, 41).

use std::collections::BTreeMap;

use anvil_core::Value;
use anvil_diff::account::{account, deterministic};
use anvil_diff::model::{
    Attributions, Block, BlockCounts, Comparison, Decision, Evidence, Fragment, FragmentCounts,
    Impact, Observation, Pin, Range, Rationale, Ref, Residuals, Review, Side, Stmt, Symbols,
};
use anvil_diff::zones;

fn frag(occ: &str, line: u32) -> Fragment {
    Fragment {
        id: format!("{occ}:new:{line}"),
        side: Side::New,
        line,
        symbol: None,
    }
}

fn block(path: &str, lines: &[u32], mechanical: bool) -> Block {
    let occ = format!("{path}#1");
    Block {
        occurrence: occ.clone(),
        content: "c".into(),
        path: path.into(),
        old_path: None,
        old: None,
        new: lines.first().map(|l| Range {
            start: *l,
            end: *lines.last().unwrap(),
        }),
        after: 0,
        symbols: Symbols::default(),
        fragments: lines.iter().map(|l| frag(&occ, *l)).collect(),
        mechanical: mechanical.then(|| Value::Str("whitespace".into())),
        unreadable: None,
    }
}

fn obs(id: &str, kind: &str, analyzer: &str, fragments: &[String]) -> Observation {
    Observation {
        id: id.into(),
        analyzer: analyzer.into(),
        kind: kind.into(),
        fragments: fragments.to_vec(),
        text: format!("text of {id}"),
        evidence: vec![],
    }
}

fn comparison(blocks: Vec<Block>, observations: Vec<Observation>) -> Comparison {
    Comparison {
        key: "k".into(),
        base: Pin {
            requested_oid: "b".into(),
            resolved: "b".into(),
        },
        head: "h".into(),
        segmentation: "canon-2".into(),
        analyzers: vec![],
        blocks,
        observations,
    }
}

fn stmt() -> Stmt {
    Stmt {
        text: "t".into(),
        basis: "observed".into(),
        source: None,
        support: vec![],
    }
}

fn decision(id: &str, fragments: &[String], observations: &[&str]) -> Decision {
    Decision {
        id: id.into(),
        evidence_revision: None,
        review_revision: None,
        category: "operational".into(),
        importance: "normal".into(),
        before: stmt(),
        after: stmt(),
        rationale: Rationale::Unknown,
        alternatives: vec![],
        risks: vec![],
        questions: vec![],
        symbols: vec![],
        users: None,
        fragments: fragments.to_vec(),
        observations: observations.iter().map(|s| s.to_string()).collect(),
        evidence: vec![],
        guarantees: vec![],
        impact: Impact::default(),
        review: Review {
            state: "to_review".into(),
            rest: BTreeMap::new(),
        },
    }
}

fn ids(b: &Block) -> Vec<String> {
    b.fragments.iter().map(|f| f.id.clone()).collect()
}

fn scene() -> (Comparison, Vec<Decision>) {
    let a = block("a.rs", &[1, 2], false);
    let b = block("b.rs", &[1], false);
    let m = block("m.rs", &[1], true);
    let p = block("p.rs", &[1, 2], false);
    let empty = Block {
        fragments: vec![],
        new: None,
        ..block("e.rs", &[], false)
    };
    let o1 = obs("o-1", "config", "structural", &ids(&a));
    let o2 = obs("o-2", "k", "rules", &[]);
    let o3 = obs("o-3", "k", "rules", &[]);
    let d1 = decision("d-1", &ids(&a), &["o-1"]);
    let d2 = decision("d-2", &[ids(&a)[0].clone(), ids(&p)[0].clone()], &["o-2"]);
    let c = comparison(vec![a, b, m, p, empty], vec![o1, o2, o3]);
    (c, vec![d1, d2])
}

#[test]
fn account_counts_fragments_and_blocks() {
    let (c, ds) = scene();
    let acc = account(&c, &ds);
    // fragments: a(2) b(1) m(1, mechanical) p(2): cited a1 a2 p1 = 3, mechanical 1, uncited b1 p2 = 2.
    assert_eq!(
        acc.residuals,
        Residuals {
            fragments: FragmentCounts {
                total: 6,
                cited: 3,
                mechanical: 1,
                uncited: 2
            },
            blocks: BlockCounts {
                explained: 1,
                partial: 1,
                unexplained: 2,
                mechanical: 1
            },
        }
    );
    let states: Vec<(&str, &str)> = acc
        .block_states
        .iter()
        .map(|(k, v)| (k.as_str(), v.as_str()))
        .collect();
    assert_eq!(
        states,
        vec![
            ("a.rs#1", "explained"),
            ("b.rs#1", "unexplained"),
            ("e.rs#1", "unexplained"),
            ("m.rs#1", "mechanical"),
            ("p.rs#1", "partial"),
        ]
    );
}

#[test]
fn account_attributes_fragments_and_observations_and_lists_the_unaddressed() {
    let (c, ds) = scene();
    let acc = account(&c, &ds);
    let a1 = "a.rs#1:new:1".to_string();
    assert_eq!(
        acc.attributions.fragments[&a1],
        vec!["d-1".to_string(), "d-2".to_string()]
    );
    assert_eq!(
        acc.attributions.fragments["a.rs#1:new:2"],
        vec!["d-1".to_string()]
    );
    assert_eq!(acc.attributions.fragments.len(), 3);
    assert_eq!(
        acc.attributions.observations["o-1"],
        vec!["d-1".to_string()]
    );
    assert_eq!(
        acc.attributions.observations["o-2"],
        vec!["d-2".to_string()]
    );
    assert_eq!(acc.unaddressed, vec!["o-3".to_string()]);
}

#[test]
fn account_is_pure_and_independent_of_decision_order() {
    let (c, ds) = scene();
    let first = account(&c, &ds);
    let mut rev = ds.clone();
    rev.reverse();
    assert_eq!(account(&c, &rev), first);
    assert_eq!(account(&c, &ds), first);
}

#[test]
fn no_decision_means_every_fragment_uncited_and_every_observation_unaddressed() {
    let (c, _) = scene();
    let acc = account(&c, &[]);
    assert_eq!(acc.attributions, Attributions::default());
    assert_eq!(
        acc.residuals.fragments,
        FragmentCounts {
            total: 6,
            cited: 0,
            mechanical: 1,
            uncited: 5
        }
    );
    assert_eq!(
        acc.unaddressed,
        vec!["o-1".to_string(), "o-2".to_string(), "o-3".to_string()]
    );
}

fn zones_with(full: &str) -> zones::Zones {
    zones::parse(&[("z.toml", format!("Full = [\"{full}\"]\nGen = [\"**\"]\n"))]).unwrap()
}

fn structural_comparison() -> Comparison {
    let cfg = block("cfg/x.toml", &[1, 2], false);
    let dep = block("docs/y.md", &[3], false);
    let mut o1 = obs("o-config-cfg/x.toml", "config", "structural", &ids(&cfg));
    o1.evidence = vec![Evidence {
        kind: "changed".into(),
        reference: Ref {
            ty: "git_blob".into(),
            id: "cfg/x.toml".into(),
            revision: "h".into(),
        },
        path: Some("cfg/x.toml".into()),
        side: Some(Side::New),
        range: Some(Range { start: 1, end: 2 }),
        symbol: None,
        role: "supports".into(),
        claim: "after".into(),
        support: vec![],
    }];
    let o2 = obs(
        "o-migration-docs/y.md",
        "migration",
        "structural",
        &ids(&dep),
    );
    let other = obs("o-rule-removed-X", "rule-removed", "rules", &[]);
    comparison(vec![cfg, dep], vec![o1, o2, other])
}

#[test]
fn deterministic_builds_one_complete_decision_per_structural_observation() {
    let c = structural_comparison();
    let ds = deterministic(&c, &zones_with("cfg/**"));
    assert_eq!(ds.len(), 2);
    let d = &ds[0];
    assert_eq!(d.id, "d-o-config-cfg/x.toml");
    assert_eq!(d.category, "operational");
    assert_eq!(d.importance, "high");
    assert_eq!(
        d.before,
        Stmt {
            text: String::new(),
            basis: "observed".into(),
            source: None,
            support: vec![]
        }
    );
    assert_eq!(d.after.text, "text of o-config-cfg/x.toml");
    assert_eq!(d.after.basis, "observed");
    assert_eq!(d.after.support.len(), 1);
    assert_eq!(d.after.support[0].kind, "observed");
    assert_eq!(d.after.support[0].scope, "analyzer structural");
    assert_eq!(d.rationale, Rationale::Unknown);
    assert!(d.alternatives.is_empty() && d.risks.is_empty() && d.questions.is_empty());
    assert!(d.symbols.is_empty());
    assert_eq!(d.fragments, ids(&c.blocks[0]));
    assert_eq!(d.observations, vec!["o-config-cfg/x.toml".to_string()]);
    assert_eq!(d.evidence, c.observations[0].evidence);
    assert!(d.guarantees.is_empty());
    assert_eq!(d.impact, Impact::default());
    assert_eq!(
        d.review,
        Review {
            state: "to_review".into(),
            rest: BTreeMap::new()
        }
    );
    assert!(d.users.is_none() && d.evidence_revision.is_none() && d.review_revision.is_none());
}

#[test]
fn importance_is_high_only_in_a_full_zone_and_category_follows_the_kind() {
    let c = structural_comparison();
    let ds = deterministic(&c, &zones_with("cfg/**"));
    assert_eq!(
        (ds[0].importance.as_str(), ds[1].importance.as_str()),
        ("high", "normal")
    );
    assert_eq!(ds[1].category, "data");
    let none = deterministic(&c, &zones_with("nothing/**"));
    assert_eq!(
        (none[0].importance.as_str(), none[1].importance.as_str()),
        ("normal", "normal")
    );
    for (kind, cat) in [
        ("dependency", "architecture"),
        ("public-api", "architecture"),
        ("module", "architecture"),
        ("migration", "data"),
        ("config", "operational"),
    ] {
        let mut c = structural_comparison();
        c.observations[1].kind = kind.into();
        assert_eq!(
            deterministic(&c, &zones_with("x"))[1].category,
            cat,
            "{kind}"
        );
    }
}

#[test]
fn symbols_are_the_distinct_symbols_of_the_cited_fragments() {
    let mut c = structural_comparison();
    c.blocks[0].fragments[0].symbol = Some("f::a".into());
    c.blocks[0].fragments[1].symbol = Some("f::a".into());
    let ds = deterministic(&c, &zones_with("x"));
    assert_eq!(ds[0].symbols, vec!["f::a".to_string()]);
}

fn site_evidence(claim: &str) -> Evidence {
    Evidence {
        kind: "context".into(),
        reference: Ref {
            ty: "git_blob".into(),
            id: "x".into(),
            revision: "h".into(),
        },
        path: Some("x".into()),
        side: Some(Side::New),
        range: Some(Range { start: 1, end: 2 }),
        symbol: None,
        role: "context".into(),
        claim: claim.into(),
        support: vec![],
    }
}

#[test]
fn impact_comes_from_the_impact_observations_of_those_symbols() {
    let mut c = structural_comparison();
    c.blocks[0].fragments[0].symbol = Some("cfg/x.toml::a".into());
    let mut callers = obs("o-callers-cfg/x.toml::a", "callers", "impact", &[]);
    callers.evidence = vec![
        site_evidence("src/b.rs::zeta"),
        site_evidence("src/a.rs::alpha"),
    ];
    let mut tests = obs("o-tests-cfg/x.toml::a", "tests", "impact", &[]);
    tests.evidence = vec![site_evidence("t/a.rs::t1")];
    let mut other = obs("o-callers-other.rs::z", "callers", "impact", &[]);
    other.evidence = vec![site_evidence("src/zz.rs::no")];
    c.observations.extend([callers, tests, other]);
    let ds = deterministic(&c, &zones_with("x"));
    assert_eq!(
        ds[0].impact,
        Impact {
            callers: vec!["src/a.rs::alpha".to_string(), "src/b.rs::zeta".to_string()],
            tests: vec!["t/a.rs::t1".to_string()],
        }
    );
    assert_eq!(ds[1].impact, Impact::default());
}
