//! The `.spec` text: build, print, parse (lang 8).
use crate::{
    ast::{Law, Rigor, RuleKind},
    canon::{canonical, law_hash, rule_hash},
    check::Exploration,
    diag::{Diagnostic, Source},
    examples::{Mark, of_rule},
    resolve::{Status, resolve},
    sort::{Sort, Sorts},
    symbols::Symbols,
};
use alloc::{
    collections::BTreeSet,
    format,
    string::{String, ToString},
    vec::Vec,
};

/// One line of text per entry, as printed after its keyword.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SpecRule {
    pub id: String,
    pub hash: String,
    pub canonical: String,
    /// `discount percent`
    pub sorts: Vec<String>,
    /// `discount rust:pricing::Quote::discount exact`
    pub resolves: Vec<String>,
    /// `refuse_and_unchanged`
    pub obligation: String,
    pub min_activations: u32,
    /// `out discount = 50%`
    pub examples: Vec<String>,
    pub checks: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Spec {
    pub domain: String,
    /// `\rigor` of the law; decides whether `VACUOUS` blocks (lang 9.2).
    pub rigor: Rigor,
    pub law_hash: String,
    /// Sorted by id.
    pub rules: Vec<SpecRule>,
    /// `(list length, states reached)`.
    pub explored: Vec<(usize, usize)>,
    /// Terminal states: `var=Member` joined by `,` (the armed bytes print their number).
    pub terminals: Vec<String>,
}

/// Ids of the rules whose committed `\checks`, `\example` or `\min_activations` differ from `fresh` (RG-209-6).
pub fn outdated<'a>(committed: &Spec, fresh: &'a Spec) -> Vec<&'a str> {
    let differs = |new: &SpecRule| {
        committed.rules.iter().any(|old| {
            old.id == new.id
                && (old.checks != new.checks
                    || old.examples != new.examples
                    || old.min_activations != new.min_activations)
        })
    };
    fresh
        .rules
        .iter()
        .filter(|r| differs(r))
        .map(|r| r.id.as_str())
        .collect()
}

pub fn build(law: &Law, sorts: &Sorts, syms: &dyn Symbols, exp: &Exploration) -> Spec {
    let tests = syms.tagged_tests();
    let min_activations = match law.rigor {
        Rigor::Full => 10,
        Rigor::Std => 3,
        Rigor::Gen => 1,
    };
    let mut rules: Vec<SpecRule> = law
        .rules
        .iter()
        .map(|rule| {
            let one = Law {
                rules: alloc::vec![rule.clone()],
                ..law.clone()
            };
            let res = resolve(&one, sorts, syms, true).resolutions;
            let sort_of = |t: &str| sorts.get(t).map(|s| format!("{t} {}", sort_text(s)));
            let mut checks: Vec<String> = tests
                .iter()
                .filter(|t| t.tags.contains(&rule.id))
                .map(|t| t.id.clone())
                .collect();
            checks.sort();
            checks.dedup();
            SpecRule {
                id: rule.id.clone(),
                hash: rule_hash(rule),
                canonical: canonical(rule),
                sorts: res.iter().filter_map(|r| sort_of(&r.term)).collect(),
                resolves: res
                    .iter()
                    .map(|r| {
                        let id = if r.ids.is_empty() {
                            "-".to_string()
                        } else {
                            r.ids.join(",")
                        };
                        let st = match r.status {
                            Status::Exact => "exact",
                            Status::Ambiguous => "ambiguous",
                            Status::Missing => "missing",
                        };
                        format!("{} {id} {st}", r.term)
                    })
                    .collect(),
                obligation: obligation(&rule.kind).to_string(),
                min_activations,
                examples: of_rule(rule)
                    .into_iter()
                    .map(|e| {
                        let m = match e.mark {
                            Mark::In => "in",
                            Mark::Out => "out",
                            Mark::Probe => "probe",
                        };
                        format!("{m} {} = {}", e.subject, e.value)
                    })
                    .collect(),
                checks,
            }
        })
        .collect();
    rules.sort_by(|a, b| a.id.cmp(&b.id));
    Spec {
        domain: law.domain.clone(),
        rigor: law.rigor,
        law_hash: law_hash(law),
        rules,
        explored: exp.reached.iter().copied().enumerate().collect(),
        terminals: terminals(sorts, exp),
    }
}

fn sort_text(s: &Sort) -> String {
    match s {
        Sort::Int => "int".into(),
        Sort::Decimal => "decimal".into(),
        Sort::Percent => "percent".into(),
        Sort::Duration => "duration".into(),
        Sort::Bool => "bool".into(),
        Sort::Enum(m) => format!(
            "enum [{}]",
            m.iter().cloned().collect::<Vec<_>>().join(", ")
        ),
        Sort::Instant => "instant".into(),
        Sort::List(i) => format!("list of {}", sort_text(i)),
        Sort::Entity => "entity".into(),
        Sort::Text => "text".into(),
        Sort::Numeric => "numeric".into(),
        Sort::FromCode => "from_code".into(),
    }
}

fn obligation(k: &RuleKind) -> &'static str {
    match k {
        RuleKind::Invariant { .. } => "holds",
        RuleKind::Refusal { .. } => "refuse_and_unchanged",
        RuleKind::Policy { .. } => "matrix",
        RuleKind::Transition { .. } => "allowed_succeed_others_refused",
        RuleKind::Temporal { .. } => "probes_around_deadline",
        RuleKind::Property { .. } => "holds_on_pairs",
        RuleKind::Degraded { .. } => "fallback_holds",
    }
}

/// `var=Member` per variable, joined by `,`; a variable with no enum sort (the armed bytes) prints its number.
fn terminals(sorts: &Sorts, exp: &Exploration) -> Vec<String> {
    let mut out = BTreeSet::new();
    for f in exp.findings.iter().filter(|f| f.code == "terminal") {
        for st in &f.states {
            let cells: Vec<String> = exp
                .vars
                .iter()
                .zip(&st.0)
                .map(|(v, &i)| {
                    let key = unindex(v);
                    let name = match sorts.get(&key) {
                        Some(Sort::Enum(m)) => m.iter().nth(usize::from(i)).cloned(),
                        _ => None,
                    };
                    format!("{v}={}", name.unwrap_or_else(|| i.to_string()))
                })
                .collect();
            out.insert(cells.join(","));
        }
    }
    out.into_iter().collect()
}

/// `a[2].b` -> `a[].b`, the sort key of a list element.
fn unindex(v: &str) -> String {
    let mut out = String::new();
    let mut rest = v;
    while let Some(i) = rest.find('[') {
        out.push_str(&rest[..i]);
        match rest[i..].find(']') {
            Some(j) if rest[i + 1..i + j].bytes().all(|b| b.is_ascii_digit()) => {
                out.push_str("[]");
                rest = &rest[i + j + 1..];
            }
            _ => {
                out.push('[');
                rest = &rest[i + 1..];
            }
        }
    }
    out.push_str(rest);
    out
}

pub fn print(spec: &Spec) -> String {
    let rigor = match spec.rigor {
        Rigor::Full => "Full",
        Rigor::Std => "Std",
        Rigor::Gen => "Gen",
    };
    let mut o = format!(
        "\\spec {} \\rigor {rigor} \\law_hash {}\n",
        spec.domain, spec.law_hash
    );
    for r in &spec.rules {
        o.push_str(&format!("\\rule {} \\hash {}\n", r.id, r.hash));
        o.push_str(&format!("\\canonical {}\n", r.canonical));
        if !r.sorts.is_empty() {
            o.push_str(&format!("\\sort {}\n", r.sorts.join(" ; ")));
        }
        for x in &r.resolves {
            o.push_str(&format!("\\resolve {x}\n"));
        }
        o.push_str(&format!(
            "\\obligation {} \\min_activations {}\n",
            r.obligation, r.min_activations
        ));
        for x in &r.examples {
            o.push_str(&format!("\\example {x}\n"));
        }
        for x in &r.checks {
            o.push_str(&format!("\\checks {x}\n"));
        }
    }
    for (len, n) in &spec.explored {
        o.push_str(&format!("\\explored {len} {n}\n"));
    }
    for t in &spec.terminals {
        o.push_str(&format!("\\terminal {t}\n"));
    }
    o
}

/// `spec_malformed` with the line of the first line that is not part of the format.
pub fn parse(text: &str) -> Result<Spec, Diagnostic> {
    let mut spec = Spec::default();
    let mut seen_spec = false;
    for (i, line) in text.lines().enumerate() {
        let n = u32::try_from(i + 1).unwrap_or(u32::MAX);
        let bad = |m: &str| Diagnostic::at(Source::Verdict, "spec_malformed", n, 1, m.to_string());
        if line.trim().is_empty() {
            continue;
        }
        let (kw, rest) = line.split_once(' ').unwrap_or((line, ""));
        if kw == "\\spec" {
            let mut t = rest.split(' ');
            spec.domain = t.next().unwrap_or("").to_string();
            while let Some(k) = t.next() {
                let v = t.next().ok_or_else(|| bad("missing value"))?;
                match k {
                    "\\rigor" => {
                        spec.rigor = match v {
                            "Full" => Rigor::Full,
                            "Std" => Rigor::Std,
                            "Gen" => Rigor::Gen,
                            _ => return Err(bad("unknown rigor")),
                        }
                    }
                    "\\law_hash" => spec.law_hash = v.to_string(),
                    _ => return Err(bad("unknown header field")),
                }
            }
            seen_spec = true;
            continue;
        }
        if !seen_spec {
            return Err(bad("expected \\spec first"));
        }
        let uint = |s: &str| s.parse::<usize>().map_err(|_| bad("not a number"));
        match kw {
            "\\rule" => {
                let (id, h) = rest
                    .split_once(" \\hash ")
                    .ok_or_else(|| bad("expected `<id> \\hash <hash>`"))?;
                spec.rules.push(SpecRule {
                    id: id.to_string(),
                    hash: h.to_string(),
                    ..SpecRule::default()
                });
            }
            "\\explored" => {
                let (a, b) = rest
                    .split_once(' ')
                    .ok_or_else(|| bad("expected two numbers"))?;
                spec.explored.push((uint(a)?, uint(b)?));
            }
            "\\terminal" => spec.terminals.push(rest.to_string()),
            "\\canonical" | "\\sort" | "\\resolve" | "\\obligation" | "\\example" | "\\checks" => {
                let r = spec
                    .rules
                    .last_mut()
                    .ok_or_else(|| bad("no \\rule before"))?;
                match kw {
                    "\\canonical" => r.canonical = rest.to_string(),
                    "\\sort" => r.sorts = rest.split(" ; ").map(str::to_string).collect(),
                    "\\resolve" => r.resolves.push(rest.to_string()),
                    "\\example" => r.examples.push(rest.to_string()),
                    "\\checks" => r.checks.push(rest.to_string()),
                    _ => {
                        let (o, m) = rest
                            .split_once(" \\min_activations ")
                            .ok_or_else(|| bad("expected `<name> \\min_activations <n>`"))?;
                        r.obligation = o.to_string();
                        r.min_activations =
                            u32::try_from(uint(m)?).map_err(|_| bad("not a number"))?;
                    }
                }
            }
            _ => return Err(bad("unknown keyword")),
        }
    }
    Ok(spec)
}
