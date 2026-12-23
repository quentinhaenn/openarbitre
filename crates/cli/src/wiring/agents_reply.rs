//! `agents.reply`: what a session reads of its gestures (ST-44 RG-ST44-3.1 to 3.5). Reads
//! only; the rules are in `anvil_agents::reply`.

use anvil_agents::gesture::parse_object;
use anvil_agents::pilot::{Extension, Facts};
use anvil_agents::reply::{
    Carrier, CopyCheck, Reading, State, allowed, mark_lost, needs_copy, reading,
};
use anvil_core::{
    ActionDescriptor, ActionError, Context, Item, Output, Repo, Store, Value, decode, playable,
};

use super::pilot::not_yours;
use super::*;

pub const REPLY: &str = "agents.reply";
pub const SHOW: &str = "agents.gesture.show";

pub fn show_descriptor() -> ActionDescriptor {
    let out = |n: &str| word(n, "Stored field of the gesture.", false);
    let bool_p = |n: &str, d: &str| prop(n, d, true, Schema::Boolean);
    let obj_row = Schema::Object(vec![
        word("kind", "code_review, ci_run or other.", true),
        word("locator", "Object locator.", true),
        word("seen_version", "Version pinned at deposit.", false),
    ]);
    let opt_row = Schema::Object(vec![
        word("key", "Option letter.", true),
        word("label", "Option text.", true),
    ]);
    action(
        SHOW,
        "Shows one gesture with what a card needs (read-only).",
        vec![named("id", "Gesture item id.")],
        vec![
            word("id", "Item id.", true),
            word("form", "Kind of gesture.", true),
            word("title", "Title.", true),
            word("recipient", "pilot or agent.", true),
            word("status", "active, done or deleted.", true),
            word("state", "Reading state word.", true),
            bool_p("playable", "Active and unblocked."),
            prop(
                "blockers",
                "Active blocker item ids.",
                true,
                list(string(None)),
            ),
            bool_p("verified", "Whether depositor identity is verified."),
            bool_p(
                "critical",
                "Whether target or command matches critical_targets.",
            ),
            prop("modified_at", "Last content change time (ms).", true, int()),
            prop("objects", "Objects of the gesture.", true, list(obj_row)),
            prop(
                "steps",
                "Steps of a by_hand gesture.",
                true,
                list(string(None)),
            ),
            prop(
                "options",
                "Options of a decision gesture.",
                true,
                list(opt_row),
            ),
            word("authorization", "yes if the pilot gave the go.", true),
            word("stale", "yes if a go met a moved copy.", true),
            out("command"),
            word("target_branch", "Branch the merge goes into.", false),
            word("head", "Commit the merge takes.", false),
            out("target"),
            out("scope"),
            out("category"),
            out("fingerprint"),
            out("revision"),
            out("copy"),
            out("repo"),
            out("directory"),
            out("address"),
            out("question"),
            out("session"),
            out("why"),
            super::subs::rows_prop(),
            prop("authorized_at", "When the go was given.", false, int()),
            out("stale_reason"),
            out("stale_instruction"),
            prop("executing_since", "When execution started.", false, int()),
            prop("deferred_until", "When a deferral ends (ms).", false, int()),
            prop(
                "run_lost",
                "True when the run's process is gone and no outcome is written.",
                false,
                Schema::Boolean,
            ),
            nested(
                "outcome",
                vec![
                    word("result", "success, failure or unknown.", true),
                    prop("at", "When the run ended.", true, int()),
                    prop(
                        "copy_changed",
                        "The copy changed during the run.",
                        true,
                        Schema::Boolean,
                    ),
                    word("cause", "exited, timeout, interrupted or lost.", false),
                    prop("code", "Exit status, when there is one.", false, int()),
                ],
            ),
            nested(
                "answer",
                vec![word("option", "Key.", true), word("label", "Text.", true)],
            ),
            out("note"),
        ],
    )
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
            super::subs::rows_prop(),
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
    pub(super) async fn show<S: Store>(
        &self,
        input: &Value,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        let id = s(input, "id");
        let (items, _) = ctx.store.items().await.map_err(map_store)?;
        let (edges, _) = ctx.store.edges().await.map_err(map_store)?;
        let st = ctx.store.state("gesture", &id).await.map_err(map_store)?;
        let (Some(item), Some(st)) = (items.iter().find(|i| i.id == id), st) else {
            return Err(super::pilot::unknown());
        };
        let settings = super::critical_targets(&ctx.store).await?;
        let ext = Extension::read(|k| st.text(k));
        let is_playable = playable(&items, &edges).contains(&id);
        let blockers = super::active_blockers(&items, &edges, &id);
        let facts = Facts {
            item,
            ext: &ext,
            playable: is_playable,
            blockers: blockers.clone(),
        };
        let mut r = reading(&facts, &self.origin_check(ctx, &ext).await);
        let lost = super::exec::is_lost(&id, &ext);
        mark_lost(&mut r, lost);
        let t = |k: &str| st.text(k).unwrap_or_default();
        let str_list = |k: &str| -> Vec<String> {
            st.text(k)
                .and_then(|raw| decode(&raw))
                .and_then(|v| match v {
                    Value::List(l) => Some(
                        l.into_iter()
                            .filter_map(|x| match x {
                                Value::Str(s) => Some(s),
                                _ => None,
                            })
                            .collect(),
                    ),
                    _ => None,
                })
                .unwrap_or_default()
        };
        let objects: Vec<Value> = str_list("objects")
            .into_iter()
            .filter_map(|raw| parse_object(&raw))
            .map(|obj| {
                let mut fields = vec![
                    ("kind", Value::Str(obj.kind)),
                    ("locator", Value::Str(obj.locator)),
                ];
                if !obj.version.is_empty() {
                    fields.push(("seen_version", Value::Str(obj.version)));
                }
                object(fields)
            })
            .collect();
        let steps: Vec<Value> = str_list("steps").into_iter().map(Value::Str).collect();
        let options: Vec<Value> = item
            .options
            .iter()
            .map(|(k, l)| {
                object([
                    ("key", Value::Str(k.clone())),
                    ("label", Value::Str(l.clone())),
                ])
            })
            .collect();
        let (target, command) = (t("target"), t("command"));
        let go = ext.authorized.as_ref().filter(|_| ext.scope == "merge");
        let branch = go.map_or_else(String::new, |a| a.target_branch.clone());
        let head = go.map_or_else(String::new, |a| a.head.clone());
        let merge = go.and_then(|a| super::super::pulls::merge_text(&ext.review, &a.head));
        let modified_at = st
            .text("modified_at")
            .or_else(|| st.text("deposited_at"))
            .and_then(|v| v.parse::<i64>().ok())
            .unwrap_or(0);
        let mut o = vec![
            ("id", Value::Str(id)),
            ("form", Value::Str(t("form"))),
            ("title", Value::Str(item.title.clone())),
            ("recipient", Value::Str(item.recipient.as_str().into())),
            ("status", Value::Str(item.stored.as_str().into())),
            ("state", Value::Str(r.state.as_str().into())),
            ("playable", Value::Bool(is_playable)),
            (
                "blockers",
                Value::List(blockers.into_iter().map(Value::Str).collect()),
            ),
            ("verified", Value::Bool(t("verified") == "1")),
            ("critical", Value::Bool(settings.is(&target, &command))),
            ("modified_at", Value::Int(modified_at)),
            ("objects", Value::List(objects)),
            ("steps", Value::List(steps)),
            ("options", Value::List(options)),
            ("authorization", super::yes(ext.authorized.is_some())),
            ("stale", super::yes(ext.stale.is_some())),
        ];
        for (out_k, val) in [
            ("command", merge.unwrap_or(command)),
            ("target_branch", branch),
            ("head", head),
            ("target", target),
            ("scope", t("scope")),
            ("category", t("category")),
            ("fingerprint", t("fingerprint")),
            ("revision", t("revision")),
            ("copy", t("copy")),
            ("repo", t("repo")),
            ("directory", t("rel_dir")),
            ("why", t("why")),
            ("address", t("address")),
            ("question", t("question")),
            ("session", t("session")),
        ] {
            if !val.is_empty() {
                o.push((out_k, Value::Str(val)));
            }
        }
        if let Some(a) = &ext.authorized {
            o.push(("authorized_at", Value::Int(a.at)));
        }
        if let Some(reason) = r.reason {
            o.push(("stale_reason", Value::Str(reason)));
            if r.state == State::Stale {
                o.push(("stale_instruction", Value::Str(r.next)));
            }
        }
        if r.state == State::Executing
            && let Some(started) = r.started
        {
            o.push(("executing_since", Value::Int(started)));
        }
        if let Some(until) = ext.deferred_until {
            o.push(("deferred_until", Value::Int(until)));
        }
        super::subs::push_rows(&mut o, &st);
        if lost && r.state == State::Executing {
            o.push(("run_lost", Value::Bool(true)));
        }
        if let Some(out) = &ext.last_outcome {
            let mut f = vec![
                ("result", Value::Str(out.result.clone())),
                ("at", Value::Int(out.at)),
                ("copy_changed", Value::Bool(out.copy_changed)),
            ];
            f.extend(out.cause.clone().map(|c| ("cause", Value::Str(c))));
            f.extend(out.code.map(|c| ("code", Value::Int(c))));
            o.push(("outcome", object(f)));
        }
        if let Some((opt, label)) = r.answer {
            o.push((
                "answer",
                object([("option", Value::Str(opt)), ("label", Value::Str(label))]),
            ));
        }
        if let Some(note) = r.note {
            o.push(("note", Value::Str(note)));
        }
        Ok(object(o))
    }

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
            session: ctx.principal.session().unwrap_or(""),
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
                true => CopyCheck::from(self.go_state(ctx, ext).await),
                false => CopyCheck::Skipped,
            };
            let mut r = reading(&facts, &copy);
            mark_lost(&mut r, super::exec::is_lost(&item.id, ext));
            readings.push(r);
        }
        if !want.is_empty() {
            let (Some((item, ext)), Some(r)) = (mine.first(), readings.first()) else {
                return Err(not_yours());
            };
            let mut out = single(item, ext, r);
            let subs = records
                .iter()
                .find(|(id, _)| *id == item.id)
                .map(|(_, st)| super::subs::rows(st))
                .unwrap_or_default();
            if let (Value::Object(m), false) = (&mut out, subs.is_empty()) {
                m.insert("subs".into(), Value::List(subs));
            }
            return Ok(out);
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
        .filter(|_| r.state == anvil_agents::reply::State::Authorized)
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
