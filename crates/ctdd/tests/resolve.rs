mod common;
use arbitre_ctdd::resolve::{Resolution, Resolved, Status, resolve};
use arbitre_ctdd::sort::infer;
use common::{fake::FakeSymbols, law};

fn run(src: &str, syms: &FakeSymbols, code_written: bool) -> Resolved {
    let l = law(src);
    let (sorts, _) = infer(&l);
    resolve(&l, &sorts, syms, code_written)
}

fn find<'a>(r: &'a Resolved, term: &str) -> &'a Resolution {
    r.resolutions
        .iter()
        .find(|x| x.term == term)
        .unwrap_or_else(|| panic!("no resolution for {term}: {:?}", r.resolutions))
}

fn reports<'a>(r: &'a Resolved, code: &str) -> Vec<&'a arbitre_ctdd::symbols::Report> {
    r.reports.iter().filter(|x| x.diag.code == code).collect()
}

const PRICING_LAW: &str = "\\domain pricing
\\invariant INV-01 \"m\"
\\forall quote
\\except profile = Employee
\\ensure quote.final_price >= quote.cost_price
\\refusal REF-01 \"r\"
\\when profile != Management
\\reject \\with authorization_required
";

fn refusal(when: &str) -> String {
    format!("\\domain t\n\\refusal REF-01 \"r\"\n\\when {when}\n\\reject \\with x\n")
}

#[test]
fn pricing_resolves_exactly() {
    let r = run(PRICING_LAW, &FakeSymbols::minimal(), true);
    for (term, id) in [
        ("quote", "rust:pricing::Quote"),
        ("quote.final_price", "rust:pricing::Quote::final_price"),
        (
            "authorization_required",
            "rust:pricing::AUTHORIZATION_REQUIRED",
        ),
        ("Employee", "rust:pricing::Profile::Employee"),
    ] {
        let x = find(&r, term);
        assert_eq!(
            (x.status, x.ids.as_slice()),
            (Status::Exact, &[id.to_string()][..]),
            "{term}"
        );
    }
    assert_eq!(r.reports, vec![]);
}

#[test]
fn two_candidates_are_ambiguous_and_listed() {
    let syms = FakeSymbols::new()
        .func("rust:b::total")
        .func("rust:a::total");
    let r = run(&refusal("total(order) > 5%"), &syms, true);
    let x = find(&r, "total");
    assert_eq!(x.status, Status::Ambiguous);
    assert_eq!(x.ids, ["rust:a::total", "rust:b::total"]);
    let amb = reports(&r, "ambiguous");
    assert_eq!(amb.len(), 1);
    assert!(amb[0].diag.message.contains("rust:a::total"));
    assert!(amb[0].diag.message.contains("rust:b::total"));
}

#[test]
fn a_missing_name_is_an_error_or_a_warning() {
    use arbitre_ctdd::check::Severity;
    let src =
        "\\domain t\n\\degraded DEG-01 \"d\"\n\\when stock_service \\unavailable\n\\ensure x = 1\n";
    let syms = FakeSymbols::minimal();
    let r = run(src, &syms, true);
    assert_eq!(find(&r, "stock_service").status, Status::Missing);
    let m: Vec<_> = reports(&r, "missing")
        .into_iter()
        .filter(|x| x.diag.message.contains("stock_service"))
        .collect();
    assert_eq!(m.len(), 1);
    assert_eq!(m[0].severity, Severity::Error);
    let r = run(src, &syms, false);
    let m: Vec<_> = reports(&r, "missing")
        .into_iter()
        .filter(|x| x.diag.message.contains("stock_service"))
        .collect();
    assert_eq!((m.len(), m[0].severity), (1, Severity::Warning));
}

#[test]
fn no_alias_no_fuzz() {
    let syms = FakeSymbols::new()
        .strukt("rust:c::WorkItems", &[])
        .strukt("rust:c::Chantier", &[]);
    let r = run(&refusal("work_item.state = Open"), &syms, true);
    let x = find(&r, "work_item");
    assert_eq!((x.status, x.ids.clone()), (Status::Missing, vec![]));
}

#[test]
fn builtins_are_not_looked_up() {
    let syms = FakeSymbols::minimal();
    let r = run(&refusal("length(note) > 500"), &syms, true);
    let asked = syms.lookups.borrow().clone();
    for w in ["length", "Length", "LENGTH"] {
        assert!(
            !asked.iter().any(|a| a == w),
            "{w} was looked up: {asked:?}"
        );
    }
    assert!(r.resolutions.iter().all(|x| x.term != "length"));
    // Control: a named term is looked up.
    assert!(asked.iter().any(|a| a == "note" || a == "Note"));
}

#[test]
fn enum_mismatch_both_ways() {
    use arbitre_ctdd::check::Severity;
    let syms = FakeSymbols::new().enm("rust:w::WorkState", &["Closed", "InProgress"]);
    let r = run(
        &refusal("work_state = Closed \\or work_state = Open"),
        &syms,
        true,
    );
    let mut m: Vec<&str> = reports(&r, "enum_mismatch")
        .iter()
        .map(|x| x.diag.message.as_str())
        .collect();
    m.sort();
    assert_eq!(m.len(), 2, "{m:?}");
    assert!(
        m.iter()
            .any(|x| x.contains("Open") && x.contains("law only"))
    );
    assert!(
        m.iter()
            .any(|x| x.contains("InProgress") && x.contains("code only"))
    );
    assert!(
        reports(&r, "enum_mismatch")
            .iter()
            .all(|x| x.severity == Severity::Error)
    );
}

#[test]
fn sort_against_code() {
    let syms = FakeSymbols::new().strukt("rust:q::Quote", &[("paid", "u64")]);
    let src = "\\domain t\n\\invariant INV-01 \"i\"\n\\forall quote\n\\ensure quote.paid\n";
    let r = run(src, &syms, true);
    assert_eq!(reports(&r, "sort_mismatch").len(), 1, "{:?}", r.reports);
    let ok = FakeSymbols::new().strukt("rust:q::Quote", &[("paid", "bool")]);
    assert_eq!(reports(&run(src, &ok, true), "sort_mismatch").len(), 0);
}

#[test]
fn sort_mismatch_reads_the_type_text() {
    let src =
        "\\domain t\n\\refusal REF-01 \"r\"\n\\when quote.discount > 50%\n\\reject \\with x\n";
    let sm = |ty: &str| {
        let syms = FakeSymbols::new().strukt("rust:q::Quote", &[("discount", ty)]);
        reports(&run(src, &syms, true), "sort_mismatch").len()
    };
    assert_eq!(sm("String"), 1);
    assert_eq!(sm("u8"), 0);
    assert_eq!(sm("Decimal"), 0);
}
