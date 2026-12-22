//! `diff.interpret`, its policy and its purge (ST-207 `02c_wave2b.md`, I1 to I9, P1 to P3).
//! What is sent, checked and recorded is decided in `anvil_diff::{compose, interpret}`.

use std::collections::BTreeSet;

use anvil_core::{ActionDescriptor, ActionError, Context, Network, Output, Schema, Store, Value};

use crate::modules::foundation::{action, prop, string};

/// id = run id, field `body`; the bytes of the request are never in it.
pub(super) const RUN: &str = "interpretation-run";
/// id `<owner/repo>` in lower case, field `allow_cycle_docs`.
pub(super) const POLICY: &str = "policy";

pub(super) fn descriptors() -> Vec<ActionDescriptor> {
    let pilot = |d: ActionDescriptor| ActionDescriptor {
        mutating: true,
        pilot_only: true,
        ..d
    };
    vec![
        ActionDescriptor {
            requires_network: BTreeSet::from([Network::Ai]),
            ..pilot(action(
                "diff.interpret",
                "Sends the changed lines not explained yet of the current report to the model, once, and stores the report it gives; each run is paid.",
                vec![
                    prop("pr", "Pull request <owner>/<repo>#<n>.", true, string(None)),
                    prop(
                        "report",
                        "Id of the current report, as diff.report gave it.",
                        true,
                        string(None),
                    ),
                    prop(
                        "again",
                        "Pay for another run of a report already interpreted.",
                        false,
                        Schema::Boolean,
                    ),
                ],
                vec![
                    prop("id", "Id of the stored report.", true, string(None)),
                    prop("report", "The report.", true, Schema::Any),
                    prop(
                        "current",
                        "False when a newer report became current during the run.",
                        true,
                        Schema::Boolean,
                    ),
                ],
            ))
        },
        pilot(action(
            "diff.policy.set",
            "Says whether cycle documents may be sent to the model as context for a repository (off by default); changed lines are sent either way, those of cycle documents included.",
            vec![
                prop("repo", "Repository <owner>/<repo>.", true, string(None)),
                prop(
                    "allow_cycle_docs",
                    "Send cycle documents as context.",
                    true,
                    Schema::Boolean,
                ),
            ],
            vec![
                prop("repo", "The repository.", true, string(None)),
                prop("allow_cycle_docs", "As recorded.", true, Schema::Boolean),
            ],
        )),
        pilot(action(
            "diff.interpretation.purge",
            "Deletes for good the request a run sent; the record of the run stays.",
            vec![prop("run", "Id of the run.", true, string(None))],
            vec![prop("run", "The run.", true, string(None))],
        )),
    ]
}

pub(super) async fn interpret<S: Store>(
    _input: &Value,
    _ctx: &Context<'_, S>,
) -> Result<Output, ActionError> {
    todo!("I1 to I9")
}

pub(super) async fn set_policy<S: Store>(
    _input: &Value,
    _ctx: &Context<'_, S>,
) -> Result<Output, ActionError> {
    todo!("P1")
}

pub(super) async fn purge<S: Store>(
    _input: &Value,
    _ctx: &Context<'_, S>,
) -> Result<Output, ActionError> {
    todo!("P2")
}
