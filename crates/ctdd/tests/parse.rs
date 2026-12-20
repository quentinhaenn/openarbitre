use anvil_ctdd::Diagnostic;
use anvil_ctdd::ast::{
    CmpOp, DeadlineArg, DeadlineKind, Expr, Law, Operand, Rigor, RuleKind, TrItem, When,
};
use anvil_ctdd::lex::Lit;
use anvil_ctdd::parse::parse;

const PRICING: &str = include_str!("laws/pricing.law");
const CHANTIER: &str = include_str!("laws/chantier.law");
const RUNS: &str = include_str!("laws/runs.law");

fn ids(law: &Law) -> Vec<&str> {
    law.rules.iter().map(|r| r.id.as_str()).collect()
}

fn codes(diags: &[Diagnostic]) -> Vec<(&'static str, u32)> {
    diags.iter().map(|d| (d.code, d.line())).collect()
}

fn path(p: &[&str]) -> Vec<String> {
    p.iter().map(|s| s.to_string()).collect()
}

#[test]
fn pricing_parses_to_seven_rules() {
    let (law, diags) = parse(PRICING);
    assert_eq!(diags, vec![]);
    assert_eq!(
        ids(&law),
        [
            "INV-01", "REF-01", "POL-01", "TR-01", "TMP-01", "PROP-01", "DEG-01"
        ]
    );
    assert_eq!(law.domain, "pricing");
    assert_eq!(law.rigor, Rigor::Full);
    assert_eq!(law.bound, 8);
}

#[test]
fn both_spike_laws_parse_clean() {
    let (law, diags) = parse(CHANTIER);
    assert_eq!(diags, vec![]);
    assert_eq!(law.rules.len(), 8);
    let RuleKind::Transition { binder, items, .. } = &law.rules[0].kind else {
        panic!("TR-01 is a transition");
    };
    assert_eq!(law.rules[0].id, "TR-01");
    assert_eq!(binder.as_ref().map(|b| b.var.as_str()), Some("phase"));
    let moves: Vec<usize> = items
        .iter()
        .map(|i| match i {
            TrItem::Allow(a) => a.more.len(),
            TrItem::Forbid(_) => panic!("TR-01 has only allows"),
        })
        .collect();
    assert_eq!(moves.len(), 5);
    assert_eq!(moves[2], 1);
    assert_eq!(moves, [0, 1, 1, 0, 1]);

    let (runs, diags) = parse(RUNS);
    assert_eq!(diags, vec![]);
    assert_eq!(runs.rules.len(), 6);
    assert_eq!(runs.rigor, Rigor::Std);
}

#[test]
fn a_block_ends_only_at_a_primitive_at_line_start() {
    let src = "\\domain x\n\\refusal REF-01 \"t\"\n\\when a = B\n\\and b = C\n\\and c = D\n\\reject \\with e";
    let (law, diags) = parse(src);
    assert_eq!(diags, vec![]);
    assert_eq!(ids(&law), ["REF-01"]);
    let RuleKind::Refusal {
        when: When::Expr(Expr::And(parts)),
        reject,
        ..
    } = &law.rules[0].kind
    else {
        panic!("a refusal on a conjunction");
    };
    assert_eq!(parts.len(), 3);
    assert_eq!(reject, "e");
}

#[test]
fn the_id_prefix_matches_the_primitive() {
    let (_, diags) = parse("\\invariant REF-01 \"x\"");
    let bad: Vec<_> = diags.iter().filter(|d| d.code == "id_prefix").collect();
    assert_eq!(bad.len(), 1);
    assert_eq!((bad[0].line(), bad[0].col()), (1, 12));
}

#[test]
fn a_duplicate_id_names_both_lines() {
    let inv = |id: &str| format!("\\invariant {id} \"t\" \\forall q \\ensure q.a = B\n");
    let src = format!(
        "\\domain x\n\n{}{}\n% c\n{}",
        inv("INV-01"),
        inv("INV-02"),
        inv("INV-01")
    );
    let (_, diags) = parse(&src);
    assert_eq!(diags.len(), 1);
    assert_eq!(
        (diags[0].code, diags[0].line(), diags[0].col()),
        ("duplicate_id", 7, 12)
    );
    assert!(diags[0].message.contains("line 3"), "{}", diags[0].message);
}

#[test]
fn errors_do_not_stop_the_parse() {
    let bad = |id: &str| format!("\\refusal {id} \"bad\" \\when\n");
    let good = "\\refusal REF-09 \"ok\" \\when a = B \\reject \\with e\n";

    let src = format!("\\domain x\n\n{}\n\n{good}", bad("REF-01"));
    let (law, diags) = parse(&src);
    assert_eq!(ids(&law), ["REF-09"]);
    assert_eq!(codes(&diags), [("syntax", 3)]);

    let src = format!("\\domain x\n\n{}\n\n{}", bad("REF-01"), bad("REF-02"));
    let (law, diags) = parse(&src);
    assert_eq!(ids(&law), Vec::<&str>::new());
    assert_eq!(codes(&diags), [("syntax", 3), ("syntax", 6)]);
}

#[test]
fn bound_header_is_read() {
    let (law, diags) = parse("\\domain x\n\\bound 12");
    assert_eq!(diags, vec![]);
    assert_eq!(law.bound, 12);
    let (law, diags) = parse("\\domain x");
    assert_eq!(diags, vec![]);
    assert_eq!(law.bound, 8);
}

#[test]
fn bare_bool_path_is_a_condition() {
    let (law, diags) =
        parse("\\domain x\n\\refusal REF-01 \"t\"\n\\when phase.pilot\n\\reject \\with e");
    assert_eq!(diags, vec![]);
    let RuleKind::Refusal { when, .. } = &law.rules[0].kind else {
        panic!("a refusal");
    };
    assert_eq!(when, &When::Expr(Expr::Path(path(&["phase", "pilot"]))));
}

#[test]
fn at_takes_an_instant_path() {
    let (law, diags) = parse(
        "\\domain x\n\\temporal TMP-01 \"t\"\n\\when g \\created\n\\at g.due\n\\then g.status \\becomes Expired",
    );
    assert_eq!(diags, vec![]);
    let RuleKind::Temporal { deadline, .. } = &law.rules[0].kind else {
        panic!("a temporal rule");
    };
    assert_eq!(deadline.kind, DeadlineKind::At);
    assert_eq!(deadline.arg, DeadlineArg::Path(path(&["g", "due"])));
    let (_, diags) = parse(
        "\\domain x\n\\temporal TMP-01 \"t\"\n\\when g \\created\n\\at 2h\n\\then g.status \\becomes Expired",
    );
    assert_eq!(diags.iter().map(|d| d.code).collect::<Vec<_>>(), ["syntax"]);
}

#[test]
fn instant_minus_instant_parses_once() {
    let refusal = |cond: &str| {
        format!("\\domain x\n\\refusal REF-01 \"t\"\n\\when {cond}\n\\reject \\with e")
    };
    let (law, diags) = parse(&refusal("a.at - b.at > 5s"));
    assert_eq!(diags, vec![]);
    let RuleKind::Refusal { when, .. } = &law.rules[0].kind else {
        panic!("a refusal");
    };
    assert_eq!(
        when,
        &When::Expr(Expr::Cmp(
            Operand::Diff(path(&["a", "at"]), path(&["b", "at"])),
            CmpOp::Gt,
            Operand::Lit(Lit::Duration(5000)),
        ))
    );

    let (_, diags) = parse(&refusal("a - b - c > 5s"));
    assert!(
        diags.iter().any(|d| d.code == "syntax" && d.line() == 3),
        "{diags:?}"
    );
}

#[test]
fn a_non_condition_is_reported_at_its_own_start() {
    // ST-164: no backtracking, but the error still points at the operand, not past it.
    let (_, diags) =
        parse("\\domain x\n\\refusal REF-01 \"t\"\n\\when 3 \\and a\n\\reject \\with e");
    let d = diags
        .iter()
        .find(|d| d.message.contains("expected a condition"))
        .expect("a diagnostic");
    assert_eq!((d.code, d.line(), d.col()), ("syntax", 3, 7));
}
