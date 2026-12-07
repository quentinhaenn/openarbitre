//! `diff.verdict.set` (pilot-only) and `diff.verdict.list` (ST-27 RG-ST27-4, 5). The rule and the
//! record are `arbitre_diff::verdict`; this file owns the store records of category `verdict`.
//! Why a store and not a file, and why pilot-only: `docs/decisions/ST-27-verdicts.md`.

use arbitre_core::{
    ActionDescriptor, ActionError, Change, Context, ModuleStore, Output, Property, Schema, Store,
    Value,
};
use arbitre_diff::verdict::{self, Review, State};
use arbitre_sources::forge::pr_locator;

use super::{
    descriptor, head_ok, map_apply, map_store, object, pr_invalid, present, prop, refusal, string,
    summary, text,
};

/// Category of the verdict records of module `diff`.
pub(super) const VERDICT: &str = "verdict";

fn pr_head_props() -> Vec<Property> {
    vec![
        prop("pr", "Pull request <owner>/<repo>#<n>.", true, string(None)),
        prop("head", "Head commit, 40 lowercase hex.", true, string(None)),
    ]
}

fn out(name: &str, description: &str, required: bool) -> Property {
    prop(name, description, required, string(None))
}

fn judged_schema(with_head: bool) -> Schema {
    let mut p = vec![
        out("decision", "Decision id.", true),
        out("summary", "What the decision does.", true),
        out("state", "accepted, rejected or to_review.", true),
        out("reason", "The pilot's reason, when given.", false),
    ];
    p.push(if with_head {
        out("head", "Head the verdict was given on.", true)
    } else {
        out("reviewed_head", "Head the verdict was given on.", false)
    });
    Schema::Object(p)
}

pub(super) fn descriptors() -> Vec<ActionDescriptor> {
    let mut set_in = pr_head_props();
    set_in.extend([
        prop(
            "decision",
            "Decision id, as listed by diff.summary.",
            true,
            string(None),
        ),
        // A string, not an enum: the catalogue refuses `_` in enum values (`to_review` is frozen).
        prop(
            "state",
            "accepted, rejected or to_review.",
            true,
            string(None),
        ),
        prop(
            "reason",
            "One line, 200 characters at most; not with to_review.",
            false,
            string(None),
        ),
    ]);
    let set_out = Schema::Object(vec![
        out("pr", "The pull request as keyed (lower-case).", true),
        out("decision", "Decision id.", true),
        out("state", "The state written.", true),
        out("head", "The head judged.", true),
        prop(
            "written",
            "False when an identical verdict already existed.",
            true,
            Schema::Boolean,
        ),
        out("reason", "The reason, when given.", false),
    ]);
    let list_out = Schema::Object(vec![
        out("pr", "The pull request as keyed (lower-case).", true),
        out("head", "The head read.", true),
        prop(
            "decisions",
            "The decisions of the head, each with its state.",
            true,
            Schema::List(Box::new(judged_schema(false))),
        ),
        prop(
            "stale",
            "Verdicts that apply to no decision of the head, by decision id.",
            true,
            Schema::List(Box::new(judged_schema(true))),
        ),
    ]);
    let set = descriptor(
        "diff.verdict.set",
        "Accepts, rejects or resets the pilot's verdict on one decision of a pull request head. Interface only, with the presence window open.",
        set_in,
        set_out,
        true,
    );
    vec![
        ActionDescriptor {
            pilot_only: true,
            ..set
        },
        descriptor(
            "diff.verdict.list",
            "Lists the decisions of a pull request head with the pilot's verdict on each, and the verdicts that no longer apply; never writes.",
            pr_head_props(),
            list_out,
            false,
        ),
    ]
}

/// One decision of a stored summary: `(id, digest, summary)`.
type Dec = (String, String, String);

/// The `decisions` of a summary document; anything short of a full list is `decisions_unavailable`.
fn decisions(summary: &Value) -> Result<Vec<Dec>, ActionError> {
    let unavailable = |why: &str| refusal("decisions_unavailable", format!("no decisions: {why}"));
    let Value::Object(m) = summary else {
        return Err(unavailable("the summary is not a document"));
    };
    let Some(Value::List(list)) = m.get("decisions") else {
        return Err(match m.get("decisions_error") {
            Some(Value::Str(e)) => unavailable(e),
            _ => unavailable("the summary predates decisions; summarize the head again"),
        });
    };
    let field = |d: &Value, k: &str| match d {
        Value::Object(o) => match o.get(k) {
            Some(Value::Str(v)) => Some(v.clone()),
            _ => None,
        },
        _ => None,
    };
    list.iter()
        .map(|d| Some((field(d, "id")?, field(d, "digest")?, field(d, "summary")?)))
        .collect::<Option<Vec<_>>>()
        .ok_or_else(|| unavailable("a decision has no id, digest or summary"))
}

/// The valid verdicts of `pr`; damaged records are ignored (INV-ST64-6 as for summaries).
async fn reviews<S: Store>(
    view: &ModuleStore<'_, S>,
    pr: &str,
) -> Result<Vec<Review>, ActionError> {
    let prefix = verdict::prefix(pr);
    let all = view.records(VERDICT).await.map_err(map_store)?;
    Ok(all
        .into_iter()
        .filter(|(id, _)| id.starts_with(&prefix))
        .filter_map(|(id, st)| {
            let body = present(Some(st))?.text("body")?;
            Review::from_body(&id, body.as_bytes())
        })
        .collect())
}

fn state_str(s: State) -> Value {
    Value::Str(s.as_str().into())
}

fn s(v: &str) -> Value {
    Value::Str(v.into())
}

fn with_reason(mut o: Vec<(&'static str, Value)>, reason: Option<&String>) -> Value {
    if let Some(r) = reason {
        o.push(("reason", s(r)));
    }
    object(o)
}

/// The grammar of a `set` input (RG-ST27-4 step 2); nothing is read.
struct Asked<'a> {
    pr: String,
    head: &'a str,
    decision: &'a str,
    state: State,
    reason: Option<&'a str>,
}

fn invalid(message: &str) -> ActionError {
    refusal("verdict_invalid", message)
}

fn ask(input: &Value) -> Result<Asked<'_>, ActionError> {
    let head = text(input, "head")
        .filter(|h| head_ok(h))
        .ok_or_else(pr_invalid)?;
    let pr = text(input, "pr")
        .filter(|p| pr_locator(p).is_some())
        .ok_or_else(pr_invalid)?;
    let decision = text(input, "decision")
        .filter(|d| !d.is_empty())
        .ok_or_else(|| invalid("the decision id is empty"))?;
    let state = text(input, "state")
        .and_then(State::parse)
        .ok_or_else(|| invalid("state is accepted, rejected or to_review"))?;
    let reason = text(input, "reason");
    if reason.is_some_and(|r| !verdict::valid_reason(r)) {
        return Err(invalid(
            "a reason is 1 to 200 characters, no control character",
        ));
    }
    if reason.is_some() && state == State::ToReview {
        return Err(invalid("a reset carries no reason"));
    }
    Ok(Asked {
        pr: verdict::pr_key(pr),
        head,
        decision,
        state,
        reason,
    })
}

/// Steps 4 to 7 of RG-ST27-4 on the summary `sum` of the head: the digest and the text of the
/// decision come from it, never from the caller; at most one write.
async fn record<S: Store>(
    a: &Asked<'_>,
    sum: &Value,
    at: i64,
    view: &ModuleStore<'_, S>,
) -> Result<Output, ActionError> {
    let found = decisions(sum)?
        .into_iter()
        .find(|d| d.0 == a.decision)
        .ok_or_else(|| {
            refusal(
                "decision_unknown",
                "no such decision in this head's summary",
            )
        })?;
    let review = Review {
        decision: a.decision.into(),
        state: a.state,
        reason: a.reason.map(Into::into),
        head: a.head.into(),
        digest: found.1,
        summary: found.2,
        at,
    };
    let key = verdict::key(&a.pr, a.decision);
    let old = present(view.state(VERDICT, &key).await.map_err(map_store)?)
        .and_then(|st| Review::from_body(&key, st.text("body")?.as_bytes()));
    let same = old.is_some_and(|o| Review { at, ..o } == review);
    if !same {
        let change = Change::field("body", &review.to_body());
        view.apply(&[(VERDICT.into(), key, change)])
            .await
            .map_err(map_apply)?;
    }
    let doc = vec![
        ("pr", s(&a.pr)),
        ("decision", s(a.decision)),
        ("state", state_str(a.state)),
        ("head", s(a.head)),
        ("written", Value::Bool(!same)),
    ];
    Ok(with_reason(doc, review.reason.as_ref()))
}

async fn set<S: Store>(input: &Value, ctx: &Context<'_, S>) -> Result<Output, ActionError> {
    let asked = ask(input)?;
    let sum = summary(input, &ctx.store).await?;
    let at = i64::try_from(ctx.clock.now()).unwrap_or(i64::MAX);
    record(&asked, &sum, at, &ctx.store).await
}

/// The document of `list` from the summary `sum` and the stored verdicts of `pr` (RG-ST27-5).
fn document(pr: &str, head: &str, sum: &Value, reviews: &[Review]) -> Result<Output, ActionError> {
    let decs = decisions(sum)?;
    let refs: Vec<_> = decs
        .iter()
        .map(|d| (d.0.as_str(), d.1.as_str(), d.2.as_str()))
        .collect();
    let r = verdict::resolve(&refs, reviews);
    let decisions = r.decisions.iter().map(|j| {
        let mut o = vec![
            ("decision", s(&j.decision)),
            ("summary", s(&j.summary)),
            ("state", state_str(j.state)),
        ];
        if let Some(h) = &j.reviewed_head {
            o.push(("reviewed_head", s(h)));
        }
        with_reason(o, j.reason.as_ref())
    });
    let stale = r.stale.iter().map(|v| {
        let o = vec![
            ("decision", s(&v.decision)),
            ("summary", s(&v.summary)),
            ("state", state_str(v.state)),
            ("head", s(&v.head)),
        ];
        with_reason(o, v.reason.as_ref())
    });
    Ok(object([
        ("pr", s(pr)),
        ("head", s(head)),
        ("decisions", Value::List(decisions.collect())),
        ("stale", Value::List(stale.collect())),
    ]))
}

async fn list<S: Store>(input: &Value, view: &ModuleStore<'_, S>) -> Result<Output, ActionError> {
    let (Some(pr), Some(head)) = (text(input, "pr"), text(input, "head")) else {
        return Err(pr_invalid());
    };
    if pr_locator(pr).is_none() || !head_ok(head) {
        return Err(pr_invalid());
    }
    let (pr, sum) = (verdict::pr_key(pr), summary(input, view).await?);
    document(&pr, head, &sum, &reviews(view, &pr).await?)
}

pub(super) async fn execute<S: Store>(
    action: &str,
    input: &Value,
    ctx: &Context<'_, S>,
) -> Result<Output, ActionError> {
    match action {
        "diff.verdict.set" => set(input, ctx).await,
        _ => list(input, &ctx.store).await,
    }
}

/// A verdict record that does not decode is `verdict_unreadable` (RG-ST27-1).
pub(super) fn unreadable(id: &str, body: Option<&str>) -> bool {
    body.is_none_or(|b| Review::from_body(id, b.as_bytes()).is_none())
}

#[cfg(test)]
#[path = "diff_verdict_tests.rs"]
mod tests;
