//! ST-253 T-3, T-5: the cost of a work item (RG-253-4, 6), pure. Red until the coder
//! writes the rules of `anvil_agents::cost`; each test is tagged `// CTDD: RG-253-<n>` directly above `#[test]`.

use anvil_agents::cost::{Lacking, Row, Sum, budget_hold, spent_of, sum_of};
use anvil_agents::provider::Figures;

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
        row("s-1", "codeur", full(100, 60, 20)),  // (100 - 60) + 20 = 60
        row("s-2", "codeur", full(50, 50, 10)),   // 0 + 10 = 10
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
