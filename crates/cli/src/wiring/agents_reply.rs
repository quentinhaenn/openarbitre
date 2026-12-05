//! `agents.reply`: what a session reads of its gestures (ST-44 RG-ST44-3.1 to 3.5). Reads
//! only; the rules are in `arbitre_agents::reply`.

use arbitre_agents::pilot::{Extension, Facts};
use arbitre_agents::reply::{Carrier, CopyCheck, Reading, allowed, needs_copy, reading};
use arbitre_core::{
    ActionDescriptor, ActionError, Context, Item, Output, Repo, Store, Value, playable,
};

use super::pilot::not_yours;
use super::*;

pub const REPLY: &str = "agents.reply";

fn int() -> Schema {
    Schema::Integer {
        minimum: Some(0),
        maximum: None,
    }
}

fn nested(name: &str, props: Vec<Property>) -> Property {
    prop(name, "Facts of the state.", false, Schema::Object(props))
}

pub fn descriptor() -> ActionDescriptor {
    let rows = ["id", "state", "form", "title"].map(|n| word(n, "Gesture of this identity.", true));
    let text = |n: &str| word(n, "Fact of the reading.", false);
    action(
        REPLY,
        "Reads what became of your gestures (one with --gesture, else all of this identity).",
        vec![
            word(
                "gesture",
                "Gesture item id; absent lists all of this identity.",
                false,
            ),
            named("tool", "Agent tool that deposited it."),
            named(
                "copy",
                "Absolute path of the working copy it was deposited from.",
            ),
        ],
        vec![
            text("id"),
            text("state"),
            text("to"),
            text("form"),
            text("title"),
            text("depositor"),
            text("blocked"),
            text("next"),
            text("message"),
            prop("started_at", "When the run started.", false, int()),
            prop("warnings", "Reading caveats.", false, list(string(None))),
            nested(
                "answer",
                vec![word("option", "Key.", true), word("label", "Text.", true)],
            ),
            nested(
                "authorization",
                vec![prop("at", "When the go was given.", true, int())],
            ),
            nested(
                "stale",
                vec![
                    word("reason", "Why.", true),
                    word("seen_head", "Head found.", false),
                    word("deposited_head", "Head at deposit.", true),
                ],
            ),
            nested(
                "outcome",
                vec![
                    word("result", "success, failure or unknown.", true),
                    prop("at", "When.", true, int()),
                    prop(
                        "copy_changed",
                        "The copy changed during the run.",
                        true,
                        Schema::Boolean,
                    ),
                ],
            ),
            nested("sent_back", vec![word("note", "The pilot's note.", true)]),
            prop(
                "gestures",
                "List form.",
                false,
                list(Schema::Object(rows.into())),
            ),
        ],
    )
}

impl<R: Repo> Agents<R> {
    pub(super) async fn reply<S: Store>(
        &self,
        input: &Value,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        let view = &ctx.store;
        let (items, _) = view.items().await.map_err(map_store)?;
        let (edges, _) = view.edges().await.map_err(map_store)?;
        let play = playable(&items, &edges);
        let (tool, copy, want) = (s(input, "tool"), s(input, "copy"), s(input, "gesture"));
        let reader = Carrier {
            session: ctx.caller.as_deref().unwrap_or(""),
            tool: &tool,
            copy: &copy,
        };
        let records = view.records("gesture").await.map_err(map_store)?;
        let mut mine: Vec<(&Item, Extension)> = Vec::new();
        for item in items.iter().filter(|i| want.is_empty() || i.id == want) {
            let Some((_, st)) = records.iter().find(|(id, _)| *id == item.id) else {
                continue;
            };
            let ext = Extension::read(|k| st.text(k));
            let carrier = Carrier {
                session: &ext.session,
                tool: &ext.tool,
                copy: &ext.copy,
            };
            if allowed(&carrier, &reader) {
                mine.push((item, ext));
            }
        }
        let mut readings = Vec::new();
        for (item, ext) in &mine {
            let facts = Facts {
                item,
                ext,
                playable: play.contains(&item.id),
                blockers: Vec::new(),
            };
            let copy = match needs_copy(&facts) {
                true => CopyCheck::from(self.copy_state(ext).await),
                false => CopyCheck::Skipped,
            };
            readings.push(reading(&facts, &copy));
        }
        if !want.is_empty() {
            let (Some((item, ext)), Some(r)) = (mine.first(), readings.first()) else {
                return Err(not_yours());
            };
            return Ok(single(item, ext, r));
        }
        let t = |v: &str| Value::Str(v.into());
        let rows = mine.iter().zip(&readings).map(|((item, ext), r)| {
            object([
                ("id", t(&item.id)),
                ("state", t(r.state.as_str())),
                ("form", t(&ext.form)),
                ("title", t(&item.title)),
            ])
        });
        let mut out = vec![("gestures", Value::List(rows.collect()))];
        if mine.is_empty() {
            out.push(("message", t("no gesture for this identity")));
        }
        Ok(object(out))
    }
}

fn single(item: &Item, ext: &Extension, r: &Reading) -> Output {
    let t = |v: &str| Value::Str(v.into());
    let yes = |b: bool| t(if b { "yes" } else { "no" });
    let mut o = vec![
        ("id", t(&item.id)),
        ("state", t(r.state.as_str())),
        ("to", t(item.recipient.as_str())),
        ("form", t(&ext.form)),
        ("title", t(&item.title)),
        ("depositor", t("unverified")),
        ("blocked", yes(r.blocked)),
        ("next", t(&r.next)),
    ];
    if let Some((option, label)) = &r.answer {
        o.push((
            "answer",
            object([("option", t(option)), ("label", t(label))]),
        ));
    }
    if let Some(at) = r
        .authorized_at
        .filter(|_| r.state == arbitre_agents::reply::State::Authorized)
    {
        o.push(("authorization", object([("at", Value::Int(at))])));
    }
    if let Some(reason) = &r.reason {
        o.push((
            "stale",
            object(
                [("reason", t(reason)), ("deposited_head", t(&ext.revision))]
                    .into_iter()
                    .chain(r.seen_head.as_deref().map(|h| ("seen_head", t(h)))),
            ),
        ));
    }
    if let Some(n) = &r.note {
        o.push(("sent_back", object([("note", t(n))])));
    }
    if let Some(at) = r.started {
        o.push(("started_at", Value::Int(at)));
    }
    if let Some(oc) = &r.outcome {
        o.push((
            "outcome",
            object([
                ("result", t(&oc.result)),
                ("at", Value::Int(oc.at)),
                ("copy_changed", Value::Bool(oc.copy_changed)),
            ]),
        ));
    }
    if !r.warnings.is_empty() {
        o.push((
            "warnings",
            Value::List(r.warnings.iter().map(|w| t(w)).collect()),
        ));
    }
    object(o)
}
