//! ST-209 T-3a red tests: the diagnostic shape (RG-209-14..18).
use anvil_ctdd::check::Severity;
use anvil_ctdd::diag::{Pos, Range, Source};
use anvil_ctdd::spec;
use anvil_ctdd::symbols::{Sym, SymKind, Symbols, TaggedTest};
use anvil_ctdd::trace::{self, LawFile};
use anvil_ctdd::verdict::records;

struct NoCode;
impl Symbols for NoCode {
    fn lookup(&self, _: &str) -> Vec<Sym> {
        Vec::new()
    }
    fn member(&self, _: &str, _: &str) -> Vec<Sym> {
        Vec::new()
    }
    fn tagged_tests(&self) -> Vec<TaggedTest> {
        Vec::new()
    }
}
const _: SymKind = SymKind::Fn;

#[test]
fn the_enum_has_exactly_eight_variants() {
    // an exhaustive match: a ninth variant stops this file from compiling
    let all = [
        Source::Parse,
        Source::Sort,
        Source::Model,
        Source::Resolve,
        Source::Trace,
        Source::Verdict,
        Source::Precheck,
        Source::Lock,
    ];
    let names: Vec<&str> = all
        .iter()
        .map(|s| match s {
            Source::Parse => "parse",
            Source::Sort => "sort",
            Source::Model => "model",
            Source::Resolve => "resolve",
            Source::Trace => "trace",
            Source::Verdict => "verdict",
            Source::Precheck => "precheck",
            Source::Lock => "lock",
        })
        .collect();
    assert_eq!(names, all.iter().map(|s| s.as_str()).collect::<Vec<_>>());
}

#[test]
fn trace_and_verdict_producers_carry_their_file() {
    let (law, d) = anvil_ctdd::parse::parse(
        "\\domain t\n\n\\refusal REF-01 \"r\"\n\\when a > 1\n\\reject \\with x\n",
    );
    assert_eq!(d.len(), 0);
    let laws = [LawFile {
        path: "laws/t.law".into(),
        law,
    }];
    let r = trace::check(&trace::Input {
        laws: &laws,
        syms: &NoCode,
        committed: &[],
        base: &[],
        tasks: None,
        phase_skeleton_done: true,
    });
    let nc: Vec<_> = r.iter().filter(|x| x.diag.code == "no_check").collect();
    assert_eq!(nc.len(), 1);
    assert_eq!(
        (
            nc[0].diag.file.as_str(),
            nc[0].diag.source,
            nc[0].diag.severity
        ),
        ("laws/t.law", Source::Trace, Severity::Error)
    );
    let (_, d) = records("garbage\n");
    assert_eq!(
        (d[0].file.as_str(), d[0].source),
        ("target/law-hits/hits.tsv", Source::Verdict)
    );
}

#[test]
fn a_spec_parse_failure_names_its_spec_file_when_the_caller_sets_it() {
    let e = spec::parse("garbage\n").expect_err("malformed");
    assert_eq!(e.source, Source::Verdict);
    assert_eq!(e.in_file("laws/t.spec").file, "laws/t.spec");
}

#[test]
fn a_point_finding_serves_end_equal_to_start_and_end_is_inclusive() {
    let (_, d) = anvil_ctdd::parse::parse("\\domain t\n\n\\foo bar\n");
    assert_eq!(d[0].range, Some(Range::point(3, 1)));
    let r = Range::point(3, 1);
    assert_eq!(
        (r.start, r.end),
        (Pos { line: 3, col: 1 }, Pos { line: 3, col: 1 })
    );
}

fn finding(src: &str, code: &str) -> (anvil_ctdd::ast::Law, anvil_ctdd::check::Finding) {
    let (law, d) = anvil_ctdd::parse::parse(src);
    assert_eq!(d.len(), 0, "{d:?}");
    let (sorts, _) = anvil_ctdd::sort::infer(&law);
    let exp = anvil_ctdd::check::explore(&law, &sorts);
    let f = exp
        .findings
        .into_iter()
        .find(|f| f.code == code)
        .unwrap_or_else(|| panic!("no {code}"));
    (law, f)
}

#[test]
fn whole_file_finding_has_null_range() {
    // `\transition` with no `\initial`: the finding names no rule
    let (law, f) = finding(
        "\\domain t\n\\transition TR-01 \"t\"\n\\allow s A \\becomes B\n",
        "not_explored",
    );
    assert_eq!(f.rule, None);
    let d = f.to_diagnostic(&law);
    assert_eq!(
        (d.code, d.source, d.range),
        ("not_explored", Source::Model, None)
    );
    assert_eq!((d.line(), d.col()), (0, 0));
}

#[test]
fn a_rule_level_model_finding_starts_at_the_rule_keyword() {
    let (law, f) = finding(
        "\\domain t\n\\transition TR-01 \"t\"\n\\initial s = A\n\\allow s A \\becomes B\n\\forbid s \\becomes B \\given s \\was A\n",
        "contradiction",
    );
    assert_eq!(f.rule.as_deref(), Some("TR-01"));
    let d = f.to_diagnostic(&law);
    assert_eq!(
        (d.source, d.severity, d.range),
        (Source::Model, Severity::Error, Some(Range::point(2, 1)))
    );
}
