//! ST-253 T-1, T-3, T-5: the limits and the cost of a work item (RG-253-1, 2, 4, 6), pure.
//! Red until the coder writes the rules; each test is tagged `// CTDD: RG-253-<n>` directly
//! above `#[test]`. The RG-253-1 and RG-253-2 tests live here, in the integration target,
//! rather than beside the stubs in `src/`.

use anvil_agents::cost::{Lacking, Row, Sum, budget_hold, spent_of, sum_of};
use anvil_agents::provider::{Figures, RunEnd, RunReport, Tokens, figures_of};
use anvil_agents::settings::RunLimits;

fn row(id: &str, role: &str, figures: Figures) -> Row {
    Row {
        id: id.into(),
        role: role.into(),
        figures,
    }
}

fn full(input: u64, cached: u64, output: u64) -> Figures {
    Figures {
        runs: Some(1),
        input: Some(input),
        cached: Some(cached),
        output: Some(output),
        cost_usd: Some(0.5),
        ran_ms: Some(1000),
    }
}

// ---- RG-253-4: the spend and the hold ----

// CTDD: RG-253-4
#[test]
fn spent_sums_input_not_cached_plus_output_over_the_kept_figures() {
    // red against the stub: nothing is summed yet
    let rows = vec![
        row("s-1", "codeur", full(100, 60, 20)), // (100 - 60) + 20 = 60
        row("s-2", "codeur", full(50, 50, 10)),  // 0 + 10 = 10
        row("s-3", "reviewer", Figures::default()), // no figures kept: adds nothing
    ];
    assert_eq!(spent_of(&rows), 70);
    // every session record of the item counts, released and lost included
    assert_eq!(spent_of(&rows[..2]), 70);
    assert_eq!(spent_of(&[]), 0);
}

// CTDD: RG-253-4
#[test]
fn spent_saturates_and_skips_partial_figures() {
    // red against the stub
    let rows = vec![
        row("s-1", "codeur", full(10, 100, 5)), // cached > input: saturates at 0, + 5
        row(
            "s-2",
            "codeur",
            Figures {
                input: Some(10),
                output: Some(5),
                ..Figures::default()
            }, // no cached figure: a partial triple adds nothing
        ),
    ];
    assert_eq!(spent_of(&rows), 5);
}

// CTDD: RG-253-4
#[test]
fn the_budget_holds_when_the_spend_reaches_it() {
    // red against the stub: nothing holds yet
    assert!(!budget_hold(None, 100), "no budget, no hold");
    assert!(!budget_hold(Some(100), 99));
    assert!(budget_hold(Some(100), 100), "the spend reaches the budget");
    assert!(budget_hold(Some(100), 101));
    // the hold is derived, never stored: raising the budget clears it
    assert!(!budget_hold(Some(101), 100));
}

// ---- RG-253-6: the aggregation ----

// CTDD: RG-253-6
#[test]
fn the_total_sums_the_figures_and_counts_the_lacking() {
    // red against the stub: no figure is summed yet
    let rows = vec![
        row("s-1", "codeur", full(100, 60, 20)),
        row(
            "s-2",
            "codeur",
            Figures {
                runs: Some(2),
                ..Figures::default()
            },
        ),
    ];
    assert_eq!(
        sum_of(&rows),
        Sum {
            runs: Some(3),
            input_not_cached: Some(40),
            input_cached: Some(60),
            output: Some(20),
            cost_usd: Some(0.5),
            ran_ms: Some(1000),
            lacking: Lacking {
                runs: 0,
                input_not_cached: 1,
                input_cached: 1,
                output: 1,
                cost_usd: 1,
                ran_ms: 1,
            },
        }
    );
}

// CTDD: RG-253-6
#[test]
fn a_group_where_none_reports_a_figure_serves_it_absent() {
    // red against the stub: the lacking counts are not counted yet
    let rows = vec![
        row("s-1", "codeur", Figures::default()),
        row("s-2", "codeur", Figures::default()),
    ];
    let total = sum_of(&rows);
    assert_eq!(total.runs, None, "absent, never 0");
    assert_eq!(total.input_not_cached, None);
    assert_eq!(total.input_cached, None);
    assert_eq!(total.output, None);
    assert_eq!(total.cost_usd, None);
    assert_eq!(total.ran_ms, None);
    assert_eq!(
        total.lacking,
        Lacking {
            runs: 2,
            input_not_cached: 2,
            input_cached: 2,
            output: 2,
            cost_usd: 2,
            ran_ms: 2,
        }
    );
    // green against the stub: an empty group is all absent and lacks nothing
    assert_eq!(sum_of(&[]), Sum::default());
}

// ---- RG-253-1: the run limits ----

// CTDD: RG-253-1
#[test]
fn run_limits_read_the_stored_values() {
    // red against the stub: the stored values are ignored, the default returned
    let l = RunLimits::from_texts(Some("1000"), Some("60"));
    assert_eq!(
        (l.max_tokens, l.time_limit_secs),
        (1000, 60),
        "the setting is read"
    );
}

// CTDD: RG-253-1
#[test]
fn run_limits_default_on_absent_or_invalid_values() {
    let d = RunLimits::default();
    assert_eq!((d.max_tokens, d.time_limit_secs), (20_000_000, 3600));
    for bad in [
        None,
        Some("0"),
        Some("-1"),
        Some("x"),
        Some(""),
        Some("1.5"),
    ] {
        let l = RunLimits::from_texts(bad, bad);
        assert_eq!(
            (l.max_tokens, l.time_limit_secs),
            (20_000_000, 3600),
            "{bad:?}"
        );
    }
    // one valid value, one invalid: each falls back on its own
    let l = RunLimits::from_texts(Some("5"), Some("x"));
    assert_eq!((l.max_tokens, l.time_limit_secs), (5, 3600));
}

// ---- RG-253-2: the figures a report gives ----

fn report_of(end: RunEnd) -> RunReport {
    RunReport {
        end,
        detail: String::new(),
        answer: String::new(),
        model: String::new(),
        runs: 3,
        tokens: Some(Tokens {
            input: 100,
            output: 20,
            cached: 60,
        }),
        cost_usd: Some(0.5),
        ran_ms: Some(5000),
        denied: Vec::new(),
    }
}

// CTDD: RG-253-2
#[test]
fn an_ended_report_gives_its_figures_a_working_one_nothing() {
    // red against the stub: no report gives figures yet
    let f = figures_of(&report_of(RunEnd::Finished)).expect("an ended run gives figures");
    assert_eq!(
        f,
        Figures {
            runs: Some(3),
            input: Some(100),
            cached: Some(60),
            output: Some(20),
            cost_usd: Some(0.5),
            ran_ms: Some(5000),
        }
    );
    for end in [
        RunEnd::Interrupted,
        RunEnd::Budget,
        RunEnd::Quota,
        RunEnd::Failed,
        RunEnd::Undetermined,
    ] {
        assert!(figures_of(&report_of(end)).is_some(), "{end:?}");
    }
    assert_eq!(figures_of(&report_of(RunEnd::Working)), None);
}

// CTDD: RG-253-2
#[test]
fn absent_facts_stay_absent_never_zero() {
    // red against the stub: no report gives figures yet
    let mut r = report_of(RunEnd::Finished);
    r.tokens = None;
    r.cost_usd = None;
    r.ran_ms = None;
    let f = figures_of(&r).expect("an ended run gives figures");
    assert_eq!(
        f,
        Figures {
            runs: Some(3),
            input: None,
            cached: None,
            output: None,
            cost_usd: None,
            ran_ms: None,
        }
    );
    // the fields of the record carry only what is present
    let fields = f.fields();
    assert_eq!(
        fields,
        vec![("runs", "3".to_string())],
        "absent facts are absent, never 0: {fields:?}"
    );
}
