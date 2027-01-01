//! Pilot actions on gestures, `resolve`, `settings set` and the redeposit (ST-44). The rules
//! live in `anvil_agents::pilot`; this file reads, decides, writes (`03_archi.md`).

use anvil_agents::app::grant::{self, Effect};
use anvil_agents::exec::D_EXEC_MAX_SECS;
#[cfg(test)]
use anvil_agents::pilot::Authorized;
use anvil_agents::pilot::{
    DEFER_MAX_MINUTES, Extension, Facts, SendBack, Shown, Unreadable, conform, defer, done,
    resolve, revoke, send_back, validate_targets, withdraw,
};
use anvil_agents::refusal::{EXECUTING, Refusal, UNKNOWN};
use anvil_agents::reply::{Carrier, allowed};
use anvil_core::{
    ActionDescriptor, ActionError, Context, Item, ItemOp, Output, Recipient, Repo, Store,
    StoredStatus, Value, playable,
};

use super::*;

pub const GRANT: &str = "agents.gesture.grant";
pub const REVOKE: &str = "agents.gesture.revoke";
pub const SEND_BACK: &str = "agents.gesture.send-back";
pub const DONE: &str = "agents.gesture.done";
pub const DEFER: &str = "agents.gesture.defer";
pub const SETTINGS_SET: &str = "agents.settings.set";
pub const SETTINGS_GET: &str = "agents.settings.get";
pub const EXEC_LIMIT_SET: &str = "agents.settings.exec-limit";
pub const TURN_LANES_SET: &str = "agents.settings.turn-lanes";
pub const RESOLVE: &str = "agents.gesture.resolve";

fn pilot(a: ActionDescriptor) -> ActionDescriptor {
    ActionDescriptor {
        pilot_only: true,
        ..mutating(a)
    }
}

fn changed_out() -> Vec<Property> {
    let changed = prop(
        "changed",
        "False if it already was so.",
        true,
        Schema::Boolean,
    );
    vec![word("id", "Item id.", true), changed]
}

fn gesture_id() -> Property {
    named("id", "Gesture item id.")
}

pub fn descriptors() -> Vec<ActionDescriptor> {
    let session_read = || {
        vec![
            named("gesture", "Gesture item id."),
            named("tool", "Agent tool that deposited it."),
            named(
                "copy",
                "Absolute path of the working copy it was deposited from.",
            ),
        ]
    };
    vec![
        pilot(action(
            GRANT,
            "Authorizes a gesture (the go) on the fingerprint displayed.",
            vec![
                gesture_id(),
                named("fingerprint", "Fingerprint displayed."),
                word(
                    "target_branch",
                    "Branch displayed, required for a merge.",
                    false,
                ),
                word("head", "Commit displayed, required for a merge.", false),
            ],
            changed_out(),
        )),
        pilot(action(
            REVOKE,
            "Withdraws the authorization of a gesture.",
            vec![gesture_id()],
            changed_out(),
        )),
        pilot(action(
            SEND_BACK,
            "Sends a gesture back to the agent, with an optional note.",
            vec![
                gesture_id(),
                word("note", "One line, 200 characters at most.", false),
            ],
            changed_out(),
        )),
        pilot(action(
            DONE,
            "Declares a gesture done, refusing a blocked or executing one.",
            vec![gesture_id()],
            vec![
                word("id", "Item id.", true),
                word("status", "Stored status after the call.", true),
                prop(
                    "changed",
                    "False if it already was so.",
                    true,
                    Schema::Boolean,
                ),
            ],
        )),
        pilot(action(
            DEFER,
            "Moves a gesture down the pilot's list for some minutes (0 shows it again); the agent sees nothing.",
            vec![
                gesture_id(),
                prop(
                    "minutes",
                    "Minutes from now, 0 to 10080 (0 clears).",
                    true,
                    Schema::Integer {
                        minimum: Some(0),
                        maximum: Some(DEFER_MAX_MINUTES),
                    },
                ),
            ],
            {
                let mut out = changed_out();
                out.push(prop(
                    "deferred_until",
                    "Time it comes back (ms); absent once cleared.",
                    false,
                    Schema::Integer {
                        minimum: Some(0),
                        maximum: None,
                    },
                ));
                out
            },
        )),
        // `mutating` only because `pilot_only` requires it (RG-STA1-9.1); it writes nothing.
        pilot(action(
            SETTINGS_GET,
            "Reads the critical targets of the pilot; refused if the stored value is unreadable.",
            vec![],
            vec![
                prop(
                    "critical_targets",
                    "The list stored (empty when none).",
                    true,
                    list(string(None)),
                ),
                prop(
                    "tiers",
                    "Model and effort of tiers 1 to 3.",
                    true,
                    list(Schema::Object(vec![
                        prop(
                            "tier",
                            "Tier, 1 to 3.",
                            true,
                            Schema::Integer {
                                minimum: Some(1),
                                maximum: Some(3),
                            },
                        ),
                        word("model", "Model.", true),
                        word("effort", "Effort.", true),
                    ])),
                ),
            ],
        )),
        pilot(action(
            SETTINGS_SET,
            "Replaces the critical targets of the pilot.",
            vec![prop(
                "critical_targets",
                "Target names that make a gesture critical (an empty list clears).",
                true,
                list(string(None)),
            )],
            vec![prop(
                "critical_targets",
                "The list now stored.",
                true,
                list(string(None)),
            )],
        )),
        pilot(action(
            EXEC_LIMIT_SET,
            "Sets the longest an execution may last (`d_exec_secs`).",
            vec![d_exec()],
            vec![d_exec()],
        )),
        pilot(action(
            TURN_LANES_SET,
            "Sets how many heavy commands may hold a turn at once (`turn_lanes`).",
            vec![turn_lanes()],
            vec![turn_lanes()],
        )),
        mutating({
            let mut input = session_read();
            input.push(prop(
                "as",
                "resolved (default: close a gesture sent back to you) or withdrawn (retire your own).",
                false,
                Schema::Enum(["resolved", "withdrawn"].map(String::from).into()),
            ));
            action(
                RESOLVE,
                "Closes a gesture sent back to this session, or withdraws its own.",
                input,
                vec![
                    word("id", "Item id.", true),
                    word("result", "resolved, withdrawn or already.", true),
                ],
            )
        }),
    ]
}

/// Item, extension and graph facts of one gesture.
pub(super) struct Loaded {
    pub(super) item: Item,
    pub(super) ext: Extension,
    pub(super) playable: bool,
    pub(super) blockers: Vec<String>,
}

impl Loaded {
    pub(super) fn facts(&self) -> Facts<'_> {
        Facts {
            item: &self.item,
            ext: &self.ext,
            playable: self.playable,
            blockers: self.blockers.clone(),
        }
    }
}

/// `None` if there is no such gesture (an item without extension is not one).
pub(super) async fn load<S: Store>(
    view: &ModuleStore<'_, S>,
    id: &str,
) -> Result<Option<Loaded>, ActionError> {
    let (items, _) = view.items().await.map_err(map_store)?;
    let (edges, _) = view.edges().await.map_err(map_store)?;
    let (Some(item), Some(state)) = (
        items.iter().find(|i| i.id == id).cloned(),
        view.state("gesture", id).await.map_err(map_store)?,
    ) else {
        return Ok(None);
    };
    Ok(Some(Loaded {
        playable: playable(&items, &edges).contains(id),
        ext: Extension::read(|k| state.text(k)),
        item,
        blockers: super::active_blockers(&items, &edges, id),
    }))
}

pub(super) fn unknown() -> ActionError {
    Refusal::new(UNKNOWN, "gesture", "no such gesture").to_action_error()
}

/// The refusal of a session that is not the carrier: the same as for an unknown id (INV-ST44-1).
pub(super) fn not_yours() -> ActionError {
    Refusal::new(UNKNOWN, "gesture", "no such gesture for this identity").to_action_error()
}

pub(super) async fn pilot_load<S: Store>(
    view: &ModuleStore<'_, S>,
    id: &str,
) -> Result<Loaded, ActionError> {
    load(view, id).await?.ok_or_else(unknown)
}

pub(super) fn fields(
    id: &str,
    fields: Vec<(&str, String)>,
) -> Vec<(String, String, anvil_core::Change)> {
    record("gesture", id, fields)
}

fn changed_obj(id: &str, changed: bool) -> Output {
    object([
        ("id", Value::Str(id.into())),
        ("changed", Value::Bool(changed)),
    ])
}

pub(super) fn refused(r: Refusal) -> ActionError {
    r.to_action_error()
}

pub(super) async fn write<S: Store>(
    ctx: &Context<'_, S>,
    own: &[(String, String, anvil_core::Change)],
    ops: &[ItemOp],
) -> Result<(), ActionError> {
    ctx.store
        .apply_items(own, ops)
        .await
        .map(drop)
        .map_err(map_item)
}

impl<R: Repo> Agents<R> {
    pub(super) async fn pilot_action<S: Store>(
        &self,
        name: &str,
        input: &Value,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        match name {
            GRANT => {
                let [fingerprint, branch, head] =
                    ["fingerprint", "target_branch", "head"].map(|k| s(input, k));
                let shown = Shown {
                    fingerprint: &fingerprint,
                    branch: &branch,
                    head: &head,
                };
                self.grant(&s(input, "id"), shown, ctx).await
            }
            REVOKE => revoke_gesture(&s(input, "id"), ctx).await,
            SEND_BACK => send_back_gesture(&s(input, "id"), &s(input, "note"), ctx).await,
            DONE => done_gesture(&s(input, "id"), ctx).await,
            DEFER => defer_gesture(input, ctx).await,
            SETTINGS_SET => settings_set(&strings(input, "critical_targets"), ctx).await,
            EXEC_LIMIT_SET => exec_limit_set(input, ctx).await,
            TURN_LANES_SET => turn_lanes_set(input, ctx).await,
            _ => self.resolve_gesture(input, ctx).await,
        }
    }

    /// RG-ST44-1.1: checks 1 to 6 from the store, the pull request of a merge (ST-208 T-d) and
    /// the copy outside any write, one apply. `seen`: what the pilot was shown.
    async fn grant<S: Store>(
        &self,
        id: &str,
        seen: Shown<'_>,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        let l = pilot_load(&ctx.store, id).await?;
        let outcome = grant::grant(
            &l.facts(),
            seen,
            self.origin_check(ctx, &l.ext),
            async |shown| {
                if let Some(m) = self.merge_read(&ctx.store, ctx.projects, &l.ext).await? {
                    grant::check_target(shown, &m.branch, &m.head).map_err(refused)?;
                    self.merge_holds(&ctx.store, &l.ext, &m).await?;
                }
                Ok(())
            },
            async {
                self.go_state(ctx, &l.ext)
                    .await
                    .map_err(|Unreadable(why)| tool_error(why))
            },
            || ctx.clock.now() as i64,
        )
        .await?;
        let (writes, result) = match outcome {
            Effect::Unchanged => return Ok(changed_obj(id, false)),
            Effect::Granted(a) => (
                vec![("authorized", a.encode()), ("stale", String::new())],
                Ok(changed_obj(id, true)),
            ),
            Effect::Stale { stale, revoke } => {
                let mut writes = vec![("stale", stale.encode())];
                if revoke {
                    writes.push(("authorized", String::new()));
                }
                (writes, Err(refused(stale.refusal(&l.ext.revision))))
            }
        };
        ctx.store
            .apply(&fields(id, writes))
            .await
            .map_err(map_apply)?;
        result
    }

    /// The copy of a gesture against its stored revision.
    pub(super) async fn copy_state(
        &self,
        ext: &Extension,
    ) -> Result<anvil_agents::pilot::CopyState, Unreadable> {
        let head = self.repo.head(&ext.copy).await;
        let clean = match head {
            Ok(_) => self.repo.tracked_clean(&ext.copy).await,
            Err(_) => Ok(true),
        };
        conform(&ext.revision, head, clean)
    }

    /// RG-ST44-2.1 and 2.2: the session closes what was sent back, or withdraws its own.
    async fn resolve_gesture<S: Store>(
        &self,
        input: &Value,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        let id = s(input, "gesture");
        let Some(l) = load(&ctx.store, &id).await? else {
            return Err(not_yours());
        };
        let reader = Carrier {
            session: ctx.principal.session().unwrap_or(""),
            tool: &s(input, "tool"),
            copy: &s(input, "copy"),
        };
        let carrier = Carrier {
            session: &l.ext.session,
            tool: &l.ext.tool,
            copy: &l.ext.copy,
        };
        if !allowed(&carrier, &reader) {
            return Err(not_yours());
        }
        let (result, acted) = if s(input, "as") == "withdrawn" {
            let go = withdraw(&l.facts()).map_err(refused)?;
            if go {
                let own = fields(&id, vec![("authorized", String::new())]);
                let op = ItemOp::SetStatus {
                    id: id.clone(),
                    to: StoredStatus::Deleted,
                };
                write(ctx, &own, &[op]).await?;
            }
            ("withdrawn", go)
        } else {
            let go = resolve(&l.facts()).map_err(refused)?;
            if go {
                close(ctx, &id).await?;
            }
            ("resolved", go)
        };
        let result = if acted { result } else { "already" };
        Ok(object([
            ("id", Value::Str(id)),
            ("result", Value::Str(result.into())),
        ]))
    }

    /// RG-ST44-3.6: a deposit of an authorize gesture marked stale, or whose head or origin
    /// moved since the stored ones, is sealed again; `None` means ST-33's replay applies.
    pub(super) async fn redeposit<S: Store>(
        &self,
        ctx: &Context<'_, S>,
        (d, verified): (&Deposit, bool),
        g: &Gesture,
        item: &Item,
        unblocks: &[String],
    ) -> Result<Option<Output>, ActionError> {
        let Some(st) = ctx
            .store
            .state("gesture", &item.id)
            .await
            .map_err(map_store)?
        else {
            return Ok(None);
        };
        let ext = Extension::read(|k| st.text(k));
        match self.repo.head(&g.copy).await {
            Ok(h)
                if h == ext.revision && ext.stale.is_none() && g.origin.holds(&ext.fingerprint) =>
            {
                return Ok(None);
            }
            Err(e @ (PortError::Unreachable | PortError::Failed(_))) => {
                return Err(tool_error(format!("{e:?}")));
            }
            _ => {}
        }
        if ext.executing {
            let r = Refusal::new(EXECUTING, "gesture", "executing, interrupt it first");
            return Err(r.to_action_error());
        }
        let facts = self.facts(g).await?;
        let sealed = match g.clone().seal(&facts) {
            Ok(g) => g,
            Err(r) => {
                return self
                    .refuse(ctx, d, unblocks, r.to_action_error(), &r)
                    .await
                    .map(Some);
            }
        };
        let (edges, _) = ctx.store.edges().await.map_err(map_store)?;
        let missing: Vec<ItemOp> = unblocks
            .iter()
            .filter(|t| !edges.iter().any(|e| e.from == item.id && &e.to == *t))
            .map(|t| ItemOp::AddEdge {
                name: "blocks".into(),
                from: item.id.clone(),
                to: t.clone(),
            })
            .collect();
        let mut own_fields = vec![
            ("revision", sealed.revision.clone()),
            ("fingerprint", sealed.fingerprint.clone()),
            ("repo", sealed.repo.clone()),
            ("copy", sealed.copy.clone()),
            // the copy, tool and session are one identity (ST-44): it passes to this depositor
            (
                "session",
                ctx.principal.session().unwrap_or_default().into(),
            ),
            ("verified", if verified { "1" } else { "0" }.into()),
            ("authorized", String::new()),
            ("stale", String::new()),
        ];
        if sealed.fingerprint != ext.fingerprint {
            own_fields.push(("modified_at", ctx.clock.now().to_string()));
        }
        let own = fields(&item.id, own_fields);
        match ctx.store.apply_items(&own, &missing).await {
            Err(ItemApplyError::Refused(e)) => {
                let r = Refusal::new("", "unblocks", e.message());
                self.refuse(ctx, d, unblocks, e, &r).await.map(Some)
            }
            Err(e) => Err(map_item(e)),
            Ok(_) => Ok(Some(out(
                "redeposited",
                &sealed,
                &item.id,
                missing.len(),
                false,
            ))),
        }
    }
}

async fn close<S: Store>(ctx: &Context<'_, S>, id: &str) -> Result<(), ActionError> {
    let op = ItemOp::SetStatus {
        id: id.into(),
        to: StoredStatus::Done,
    };
    write(ctx, &[], &[op]).await
}

async fn revoke_gesture<S: Store>(id: &str, ctx: &Context<'_, S>) -> Result<Output, ActionError> {
    let l = pilot_load(&ctx.store, id).await?;
    let changed = revoke(&l.facts()).map_err(refused)?;
    if changed {
        let w = fields(id, vec![("authorized", String::new())]);
        ctx.store.apply(&w).await.map_err(map_apply)?;
    }
    Ok(changed_obj(id, changed))
}

/// RG-ST44-1.3: recipient, note and cleared authorization in one apply.
async fn send_back_gesture<S: Store>(
    id: &str,
    note: &str,
    ctx: &Context<'_, S>,
) -> Result<Output, ActionError> {
    let l = pilot_load(&ctx.store, id).await?;
    let sb: SendBack = send_back(&l.facts(), note).map_err(refused)?;
    let mut own = Vec::new();
    if let Some(n) = &sb.note {
        let at = ctx.clock.now() as i64;
        own.push((
            "sent_back",
            anvil_agents::pilot::SentBack {
                note: n.clone(),
                at,
            }
            .encode(),
        ));
    }
    if sb.flip {
        own.push(("authorized", String::new()));
    }
    let ops: Vec<ItemOp> = sb
        .flip
        .then(|| ItemOp::SetRecipient {
            id: id.into(),
            to: Recipient::Agent,
        })
        .into_iter()
        .collect();
    if sb.changed() {
        write(ctx, &fields(id, own), &ops).await?;
    }
    Ok(changed_obj(id, sb.changed()))
}

async fn done_gesture<S: Store>(id: &str, ctx: &Context<'_, S>) -> Result<Output, ActionError> {
    let l = pilot_load(&ctx.store, id).await?;
    let changed = done(&l.facts()).map_err(refused)?;
    if changed {
        close(ctx, id).await?;
    }
    Ok(object([
        ("id", Value::Str(id.into())),
        ("status", Value::Str("done".into())),
        ("changed", Value::Bool(changed)),
    ]))
}

/// RG-ST58-1.2: one field written, nothing else of the request changes.
async fn defer_gesture<S: Store>(
    input: &Value,
    ctx: &Context<'_, S>,
) -> Result<Output, ActionError> {
    let id = s(input, "id");
    let Some(&Value::Int(minutes)) = (match input {
        Value::Object(o) => o.get("minutes"),
        _ => None,
    }) else {
        unreachable!("minutes is required")
    };
    let l = pilot_load(&ctx.store, &id).await?;
    let until = defer(&l.facts(), minutes, ctx.clock.now() as i64).map_err(refused)?;
    let changed = until != l.ext.deferred_until;
    if changed {
        let text = until.map(|u| u.to_string()).unwrap_or_default();
        ctx.store
            .apply(&fields(&id, vec![("deferred_until", text)]))
            .await
            .map_err(map_apply)?;
    }
    let mut out = vec![("id", Value::Str(id)), ("changed", Value::Bool(changed))];
    out.extend(until.map(|u| ("deferred_until", Value::Int(u))));
    Ok(object(out))
}

pub(super) async fn settings_get<S: Store>(ctx: &Context<'_, S>) -> Result<Output, ActionError> {
    let st = ctx
        .store
        .state("settings", "pilot")
        .await
        .map_err(map_store)?;
    let targets = st.and_then(|s| s.text("critical_targets"));
    let s = Settings::from_text(targets.as_deref()).map_err(|why| {
        refused(Refusal::new(
            anvil_agents::refusal::SETTINGS_INVALID,
            "critical_targets",
            why,
        ))
    })?;
    Ok(object([
        (
            "critical_targets",
            Value::List(s.critical_targets.into_iter().map(Value::Str).collect()),
        ),
        ("tiers", {
            let t = super::session::tiers(&ctx.store).await?;
            let row = |n: i64, d: anvil_agents::role::Declaration| {
                object([
                    ("tier", Value::Int(n)),
                    ("model", Value::Str(d.model)),
                    ("effort", Value::Str(d.effort.unwrap_or_default())),
                ])
            };
            Value::List(vec![row(1, t.one), row(2, t.two), row(3, t.three)])
        }),
    ]))
}

async fn settings_set<S: Store>(
    targets: &[String],
    ctx: &Context<'_, S>,
) -> Result<Output, ActionError> {
    let text = validate_targets(targets).map_err(refused)?;
    let w = record("settings", "pilot", vec![("critical_targets", text)]);
    ctx.store.apply(&w).await.map_err(map_apply)?;
    Ok(object([(
        "critical_targets",
        Value::List(targets.iter().map(|t| Value::Str(t.clone())).collect()),
    )]))
}

fn d_exec() -> Property {
    let schema = Schema::Integer {
        minimum: Some(1),
        maximum: Some(D_EXEC_MAX_SECS),
    };
    prop("d_exec_secs", "Seconds, 1 to 86400.", true, schema)
}

/// The turn lanes setting (ST-254 RG-254-1): bounded like `d_exec_secs`, at least 1.
fn turn_lanes() -> Property {
    let schema = Schema::Integer {
        minimum: Some(1),
        maximum: Some(64),
    };
    prop("turn_lanes", "Lanes, 1 to 64.", true, schema)
}

/// Stores `d_exec_secs` (read at each take, ST-37); the schema bounds the value.
async fn exec_limit_set<S: Store>(
    input: &Value,
    ctx: &Context<'_, S>,
) -> Result<Output, ActionError> {
    let Value::Object(o) = input else {
        unreachable!("input conforms to an object schema")
    };
    let Some(&Value::Int(n)) = o.get("d_exec_secs") else {
        unreachable!("d_exec_secs is required")
    };
    let w = record("settings", "pilot", vec![("d_exec_secs", n.to_string())]);
    ctx.store.apply(&w).await.map_err(map_apply)?;
    Ok(object([("d_exec_secs", Value::Int(n))]))
}

/// Stores `turn_lanes` (ST-254 RG-254-1), read at each turn; the schema bounds the value.
async fn turn_lanes_set<S: Store>(
    input: &Value,
    ctx: &Context<'_, S>,
) -> Result<Output, ActionError> {
    let Value::Object(o) = input else {
        unreachable!("input conforms to an object schema")
    };
    let Some(&Value::Int(n)) = o.get("turn_lanes") else {
        unreachable!("turn_lanes is required")
    };
    let w = record("settings", "pilot", vec![("turn_lanes", n.to_string())]);
    ctx.store.apply(&w).await.map_err(map_apply)?;
    Ok(object([("turn_lanes", Value::Int(n))]))
}

#[cfg(test)]
mod tests {
    use anvil_agents::settings::Settings;
    use anvil_core::{
        Author, Clock, LocalBoxFuture, Module, ModuleStore, PortError, SimClock, SimForge, SimRepo,
    };

    use super::*;
    use crate::store::block_on;

    struct Fx {
        path: std::path::PathBuf,
        store: anvil_sqlite::SqliteStore,
        clock: SimClock,
    }

    fn fx(tag: &str) -> Fx {
        let dir =
            std::env::temp_dir().join(format!("anvil-agents-pilot-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.join("s.db");
        Fx {
            store: crate::store::open(&path).expect("store"),
            path,
            clock: SimClock::new(1_000),
        }
    }

    fn sim(head: &str, clean: bool) -> SimRepo {
        let r = SimRepo::default();
        r.add("/w", "main", head);
        r.set_clean("/w", clean);
        r
    }

    fn input(kv: &[(&str, &str)], lists: &[(&str, &[&str])]) -> Value {
        let strs = kv.iter().map(|(k, v)| (*k, Value::Str((*v).into())));
        let lists = lists.iter().map(|(k, v)| {
            (
                *k,
                Value::List(v.iter().map(|x| Value::Str((*x).into())).collect()),
            )
        });
        object(strs.chain(lists))
    }

    fn get(v: &Value, k: &str) -> Value {
        let Value::Object(o) = v else {
            panic!("object")
        };
        o.get(k).cloned().unwrap_or_else(|| panic!("{k} in {v:?}"))
    }

    fn txt(v: &Value, k: &str) -> String {
        input_text(v, k).expect("text").to_string()
    }

    impl Fx {
        fn call_on(
            &self,
            store: &anvil_sqlite::SqliteStore,
            repo: SimRepo,
            caller: Option<&str>,
            name: &str,
            args: Value,
        ) -> Result<Value, ActionError> {
            self.clock.advance(1);
            let author = Author::UiUser;
            let ctx = Context {
                projects: &[],
                author,
                clock: &self.clock,
                store: ModuleStore::new(store, "agents", author, &self.clock),
                ai: None,
                principal: match caller {
                    Some(c) => anvil_core::Principal::Agent {
                        session: Some(c.into()),
                    },
                    None => anvil_core::Principal::Pilot,
                },
            };
            let data = self.path.parent().unwrap().into();
            let agents = Agents::new(repo, SimForge::default()).with_data(data);
            let run: LocalBoxFuture<'_, _> = agents.execute(name, args, &ctx);
            block_on(run).expect("ready")
        }

        fn call(&self, head: &str, name: &str, kv: &[(&str, &str)]) -> Result<Value, ActionError> {
            let args = input(kv, &[("unblocks", &[]), ("object", &[])]);
            self.call_on(&self.store, sim(head, true), None, name, args)
        }

        fn deposit(
            &self,
            head: &str,
            caller: Option<&str>,
            unblocks: &[&str],
        ) -> Result<Value, ActionError> {
            let kv = [
                ("title", "Merge PR 33 of repo X"),
                ("tool", "t"),
                ("repo", "r"),
                ("copy", "/w"),
                ("command", "git push"),
                ("scope", "draft"),
            ];
            let args = input(&kv, &[("unblocks", unblocks), ("object", &[])]);
            self.call_on(
                &self.store,
                sim(head, true),
                caller,
                "agents.gesture.authorize",
                args,
            )
        }

        fn field(&self, id: &str, k: &str) -> String {
            let view = ModuleStore::new(&self.store, "agents", Author::UiUser, &self.clock);
            let st = block_on(view.state("gesture", id))
                .unwrap()
                .unwrap()
                .unwrap();
            st.text(k).unwrap_or_default()
        }

        fn put(&self, id: &str, k: &str, v: &str) {
            let view = ModuleStore::new(&self.store, "agents", Author::UiUser, &self.clock);
            block_on(view.apply(&record("gesture", id, vec![(k, v.into())])))
                .unwrap()
                .unwrap();
        }

        /// Fingerprint of the stored authorization.
        fn go_fp(&self, id: &str) -> Option<String> {
            Authorized::decode(&self.field(id, "authorized"))
                .unwrap()
                .map(|a| a.fingerprint)
        }

        fn writes(&self, id: &str) -> usize {
            let view = ModuleStore::new(&self.store, "agents", Author::UiUser, &self.clock);
            block_on(view.writes_of("gesture", id))
                .unwrap()
                .unwrap()
                .len()
        }

        /// A gesture deposited at `h1`, and its fingerprint.
        fn gesture(&self) -> (String, String) {
            let id = txt(&self.deposit("h1", None, &[]).unwrap(), "id");
            let fp = self.field(&id, "fingerprint");
            (id, fp)
        }

        fn grant(&self, head: &str, id: &str, fp: &str) -> Result<Value, ActionError> {
            self.call(head, GRANT, &[("id", id), ("fingerprint", fp)])
        }

        fn state(&self, id: &str, head: &str) -> String {
            let args = input(&[("gesture", id), ("tool", "t"), ("copy", "/w")], &[]);
            let r = self.call_on(&self.store, sim(head, true), None, "agents.reply", args);
            txt(&r.unwrap(), "state")
        }
    }

    fn refused(r: Result<Value, ActionError>) -> String {
        r.expect_err("a refusal").id().to_string()
    }

    #[test]
    fn the_five_pilot_actions_are_pilot_only_and_mutating_the_others_are_not() {
        let all = Module::<anvil_sqlite::SqliteStore>::actions(&Agents::new(
            sim("h", true),
            SimForge::default(),
        ));
        let flags = |n: &str| {
            let a = all.iter().find(|a| a.name == n).expect(n);
            (a.pilot_only, a.mutating)
        };
        for n in [GRANT, REVOKE, SEND_BACK, DONE, SETTINGS_SET, EXEC_LIMIT_SET] {
            assert_eq!(flags(n), (true, true), "{n}");
        }
        assert_eq!(flags(SETTINGS_GET), (true, true), "hidden from sessions");
        assert_eq!(flags(RESOLVE), (false, true));
        assert_eq!(flags("agents.reply"), (false, false));
    }

    #[test]
    fn go_nominal_then_twice_writes_nothing_the_second_time() {
        let f = fx("go");
        let (id, fp) = f.gesture();
        let r = f.grant("h1", &id, &fp).unwrap();
        assert_eq!(get(&r, "changed"), Value::Bool(true));
        assert_eq!(f.go_fp(&id), Some(fp.clone()));
        assert_eq!(f.state(&id, "h1"), "authorized");
        let before = f.writes(&id);
        let r = f.grant("h1", &id, &fp).unwrap();
        assert_eq!(get(&r, "changed"), Value::Bool(false));
        assert_eq!(f.writes(&id), before);
    }

    #[test]
    fn go_refusals_write_nothing_except_the_stale_notice() {
        let f = fx("go-refusals");
        let (id, fp) = f.gesture();
        let before = f.writes(&id);
        assert_eq!(refused(f.grant("h1", &id, "other")), "gesture_changed");
        assert_eq!(refused(f.grant("h1", "g-nope", &fp)), "gesture_unknown");
        f.put(&id, "executing", r#"{"started":1}"#);
        assert_eq!(refused(f.grant("h1", &id, &fp)), "gesture_executing");
        f.put(&id, "executing", "");
        let before = before + 2;
        assert_eq!(f.writes(&id), before);
        // head moved: one field written, the gesture is stale and playable again
        assert_eq!(refused(f.grant("h2", &id, &fp)), "gesture_revision_stale");
        assert_eq!(f.writes(&id), before + 1);
        assert!(f.field(&id, "stale").contains("head_moved"));
        assert_eq!(f.field(&id, "authorized"), "");
        assert_eq!(f.state(&id, "h1"), "stale");
        // dirty copy and missing copy
        let dirty = input(&[("id", &id), ("fingerprint", &fp)], &[]);
        let e = f
            .call_on(&f.store, sim("h1", false), None, GRANT, dirty)
            .unwrap_err();
        assert_eq!(
            (e.id(), e.message()),
            (
                "gesture_revision_stale",
                "refused (gesture_revision_stale): copy: tracked files modified"
            )
        );
        let gone = input(&[("id", &id), ("fingerprint", &fp)], &[]);
        let e = f
            .call_on(&f.store, SimRepo::default(), None, GRANT, gone)
            .unwrap_err();
        assert_eq!(
            e.message(),
            "refused (gesture_revision_stale): copy: missing"
        );
        assert!(f.field(&id, "stale").contains("copy_missing"));
    }

    #[test]
    fn a_git_failure_is_a_tool_error_and_writes_nothing() {
        let f = fx("go-git");
        let (id, fp) = f.gesture();
        let before = f.writes(&id);
        let repo = sim("h1", true);
        repo.fail_next("head", PortError::Unreachable);
        let args = input(&[("id", &id), ("fingerprint", &fp)], &[]);
        let e = f.call_on(&f.store, repo, None, GRANT, args).unwrap_err();
        assert_eq!(e.id(), "copy_unreadable");
        assert_eq!(f.writes(&id), before);
    }

    #[test]
    fn go_on_a_blocked_gesture_names_the_blocker() {
        let f = fx("go-blocked");
        let (a, fp) = f.gesture();
        let args = input(
            &[
                ("title", "Release the app now"),
                ("tool", "t"),
                ("repo", "r"),
                ("copy", "/w"),
                ("command", "make release"),
                ("scope", "draft"),
            ],
            &[("unblocks", &[a.as_str()]), ("object", &[])],
        );
        let b = txt(
            &f.call_on(
                &f.store,
                sim("h1", true),
                None,
                "agents.gesture.authorize",
                args,
            )
            .unwrap(),
            "id",
        );
        let e = f.grant("h1", &a, &fp).unwrap_err();
        assert_eq!(e.id(), "gesture_not_playable");
        assert_eq!(
            e.data(),
            Some(&object([
                ("field", Value::Str("gesture".into())),
                ("blockers", Value::List(vec![Value::Str(b.clone())]))
            ]))
        );
        // done on it is refused the same way, until the blocker is done
        assert_eq!(
            refused(f.call("h1", DONE, &[("id", &a)])),
            "gesture_not_playable"
        );
        f.call("h1", DONE, &[("id", &b)]).unwrap();
        assert_eq!(
            get(&f.call("h1", DONE, &[("id", &a)]).unwrap(), "changed"),
            Value::Bool(true)
        );
    }

    #[test]
    fn non_authorize_gestures_and_agent_addressed_gestures_take_no_go() {
        let f = fx("go-form");
        let kv = [
            ("title", "Ask for the secret"),
            ("tool", "t"),
            ("repo", "r"),
            ("copy", "/w"),
            ("category", "secret"),
        ];
        let args = input(
            &kv,
            &[
                ("unblocks", &[]),
                ("step", &["open the vault", "copy the key"]),
            ],
        );
        let by_hand = txt(
            &f.call_on(
                &f.store,
                sim("h1", true),
                None,
                "agents.gesture.by-hand",
                args,
            )
            .unwrap(),
            "id",
        );
        assert_eq!(
            refused(f.grant("h1", &by_hand, "x")),
            "gesture_not_authorizable"
        );
        let (id, fp) = f.gesture();
        f.call("h1", SEND_BACK, &[("id", &id)]).unwrap();
        assert_eq!(refused(f.grant("h1", &id, &fp)), "gesture_not_authorizable");
    }

    #[test]
    fn two_grants_on_two_handles_converge() {
        let f = fx("go-race");
        let (id, fp) = f.gesture();
        let path = f.path.clone();
        let run = |id: String, fp: String| {
            let path = path.clone();
            std::thread::spawn(move || {
                let store = crate::store::open(&path).expect("store");
                let clock = SimClock::new(5_000);
                let ctx = Context {
                    projects: &[],
                    author: Author::UiUser,
                    clock: &clock,
                    store: ModuleStore::new(&store, "agents", Author::UiUser, &clock),
                    ai: None,
                    principal: anvil_core::Principal::Pilot,
                };
                let args = input(&[("id", &id), ("fingerprint", &fp)], &[]);
                let agents = Agents::new(sim("h1", true), SimForge::default())
                    .with_data(path.parent().unwrap().into());
                block_on(agents.execute(GRANT, args, &ctx)).unwrap().is_ok()
            })
        };
        let (a, b) = (run(id.clone(), fp.clone()), run(id.clone(), fp.clone()));
        assert!(a.join().unwrap() && b.join().unwrap(), "neither fails");
        assert_eq!(f.go_fp(&id), Some(fp.clone()));
        assert_eq!(f.state(&id, "h1"), "authorized");
    }

    impl Fx {
        fn defer_call(&self, id: &str, minutes: i64) -> Result<Value, ActionError> {
            let args = object([
                ("id", Value::Str(id.into())),
                ("minutes", Value::Int(minutes)),
            ]);
            self.call_on(&self.store, sim("h1", true), None, DEFER, args)
        }
    }

    #[test]
    fn defer_moves_one_field_and_nothing_else_of_the_request() {
        let f = fx("defer");
        let (id, fp) = f.gesture();
        f.grant("h1", &id, &fp).unwrap();
        let shown = |f: &Fx| {
            let Value::Object(mut o) = f.call("h1", "agents.gesture.show", &[("id", &id)]).unwrap()
            else {
                panic!("object")
            };
            o.remove("deferred_until");
            o
        };
        let (before, state, writes) = (shown(&f), f.state(&id, "h1"), f.writes(&id));
        let r = f.defer_call(&id, 60).unwrap();
        let until = f.clock.now() as i64 + 3_600_000;
        assert_eq!(get(&r, "changed"), Value::Bool(true));
        assert_eq!(get(&r, "deferred_until"), Value::Int(until));
        assert_eq!(f.field(&id, "deferred_until"), until.to_string());
        assert_eq!(f.writes(&id), writes + 1);
        assert_eq!(
            shown(&f),
            before,
            "state, fingerprint, modified_at, go, recipient, status"
        );
        assert_eq!(f.state(&id, "h1"), state, "the agent's reading is the same");
        let shown_until = f.call("h1", "agents.gesture.show", &[("id", &id)]).unwrap();
        assert_eq!(get(&shown_until, "deferred_until"), Value::Int(until));
    }

    #[test]
    fn deferring_again_replaces_the_time_and_zero_clears_it() {
        let f = fx("defer-again");
        let (id, _) = f.gesture();
        f.defer_call(&id, 60).unwrap();
        let r = f.defer_call(&id, 240).unwrap();
        let until = f.clock.now() as i64 + 240 * 60_000;
        assert_eq!(get(&r, "deferred_until"), Value::Int(until));
        assert_eq!(f.field(&id, "deferred_until"), until.to_string());
        let writes = f.writes(&id);
        let r = f.defer_call(&id, 0).unwrap();
        assert_eq!(get(&r, "changed"), Value::Bool(true));
        assert!(matches!(&r, Value::Object(o) if !o.contains_key("deferred_until")));
        assert_eq!(f.field(&id, "deferred_until"), "");
        assert_eq!(f.writes(&id), writes + 1);
        let shown = f.call("h1", "agents.gesture.show", &[("id", &id)]).unwrap();
        assert!(matches!(&shown, Value::Object(o) if !o.contains_key("deferred_until")));
        let writes = f.writes(&id);
        let r = f.defer_call(&id, 0).unwrap();
        assert_eq!(get(&r, "changed"), Value::Bool(false), "nothing to clear");
        assert_eq!(f.writes(&id), writes);
    }

    #[test]
    fn a_refused_deferral_writes_nothing() {
        let f = fx("defer-refused");
        let (id, _) = f.gesture();
        assert_eq!(refused(f.defer_call("g-nope", 60)), "gesture_unknown");
        f.call("h1", SEND_BACK, &[("id", &id)]).unwrap();
        let writes = f.writes(&id);
        assert_eq!(refused(f.defer_call(&id, 60)), "gesture_not_authorizable");
        assert_eq!(f.field(&id, "deferred_until"), "");
        assert_eq!(f.writes(&id), writes);
        let (done, _) = f.gesture();
        f.call("h1", DONE, &[("id", &done)]).unwrap();
        assert_eq!(refused(f.defer_call(&done, 60)), "gesture_not_authorizable");
    }

    #[test]
    fn defer_is_a_pilot_only_action_whose_minutes_are_bounded() {
        let all = Module::<anvil_sqlite::SqliteStore>::actions(&Agents::new(
            sim("h", true),
            SimForge::default(),
        ));
        let a = all.iter().find(|a| a.name == DEFER).expect("defer");
        assert_eq!((a.pilot_only, a.mutating), (true, true));
        let Schema::Object(props) = &a.input else {
            panic!("an object input")
        };
        let minutes = props.iter().find(|p| p.name == "minutes").expect("minutes");
        assert!(minutes.required);
        assert!(matches!(
            minutes.schema,
            Schema::Integer {
                minimum: Some(0),
                maximum: Some(10_080)
            }
        ));
    }

    #[test]
    fn revoke_cases() {
        let f = fx("revoke");
        let (id, fp) = f.gesture();
        assert_eq!(
            get(&f.call("h1", REVOKE, &[("id", &id)]).unwrap(), "changed"),
            Value::Bool(false)
        );
        f.grant("h1", &id, &fp).unwrap();
        assert_eq!(
            get(&f.call("h1", REVOKE, &[("id", &id)]).unwrap(), "changed"),
            Value::Bool(true)
        );
        assert_eq!(f.state(&id, "h1"), "waiting");
        f.grant("h1", &id, &fp).unwrap();
        f.put(&id, "executing", r#"{"started":1}"#);
        assert_eq!(
            refused(f.call("h1", REVOKE, &[("id", &id)])),
            "gesture_executing"
        );
        assert_eq!(f.go_fp(&id), Some(fp.clone()), "nothing written");
    }

    #[test]
    fn send_back_is_one_move_recipient_note_and_authorization() {
        let f = fx("sendback");
        let (id, fp) = f.gesture();
        f.grant("h1", &id, &fp).unwrap();
        let r = f
            .call(
                "h1",
                SEND_BACK,
                &[("id", &id), ("note", "fix the test first")],
            )
            .unwrap();
        assert_eq!(get(&r, "changed"), Value::Bool(true));
        assert_eq!(f.field(&id, "authorized"), "");
        assert!(f.field(&id, "sent_back").contains("fix the test first"));
        assert_eq!(f.state(&id, "h1"), "sent_back");
        let again = f
            .call(
                "h1",
                SEND_BACK,
                &[("id", &id), ("note", "fix the test first")],
            )
            .unwrap();
        assert_eq!(get(&again, "changed"), Value::Bool(false));
        let long = "a".repeat(201);
        assert_eq!(
            refused(f.call("h1", SEND_BACK, &[("id", &id), ("note", &long)])),
            "gesture_note_invalid"
        );
        assert_eq!(
            refused(f.call("h1", SEND_BACK, &[("id", "g-x")])),
            "gesture_unknown"
        );
    }

    #[test]
    fn send_back_and_done_refuse_while_executing_and_change_nothing() {
        let f = fx("executing");
        let (id, _) = f.gesture();
        f.put(&id, "executing", r#"{"started":1}"#);
        let before = f.writes(&id);
        assert_eq!(
            refused(f.call("h1", SEND_BACK, &[("id", &id)])),
            "gesture_executing"
        );
        assert_eq!(
            refused(f.call("h1", DONE, &[("id", &id)])),
            "gesture_executing"
        );
        assert_eq!(f.writes(&id), before);
        assert_eq!(f.state(&id, "h1"), "executing");
    }

    #[test]
    fn done_twice_and_an_answered_decision_is_never_reached_by_a_session() {
        let f = fx("done");
        let (id, _) = f.gesture();
        assert_eq!(
            get(&f.call("h1", DONE, &[("id", &id)]).unwrap(), "changed"),
            Value::Bool(true)
        );
        assert_eq!(
            get(&f.call("h1", DONE, &[("id", &id)]).unwrap(), "changed"),
            Value::Bool(false)
        );
        assert_eq!(f.state(&id, "h1"), "done");
        assert_eq!(
            refused(f.call("h1", SEND_BACK, &[("id", &id)])),
            "gesture_not_authorizable"
        );
        assert_eq!(
            refused(f.call("h1", REVOKE, &[("id", &id)])),
            "gesture_not_authorizable"
        );
    }

    fn resolve_as(
        f: &Fx,
        id: &str,
        caller: Option<&str>,
        tool: &str,
        how: &str,
    ) -> Result<Value, ActionError> {
        let mut kv = vec![("gesture", id), ("tool", tool), ("copy", "/w")];
        if !how.is_empty() {
            kv.push(("as", how));
        }
        f.call_on(&f.store, sim("h1", true), caller, RESOLVE, input(&kv, &[]))
    }

    #[test]
    fn a_session_resolves_what_was_sent_back_to_it_and_only_that() {
        let f = fx("resolve");
        let id = txt(&f.deposit("h1", Some("s1"), &[]).unwrap(), "id");
        // pilot-addressed: refused, nothing written
        let before = f.writes(&id);
        let e = resolve_as(&f, &id, Some("s1"), "t", "").unwrap_err();
        assert_eq!(e.id(), "gesture_not_sent_back");
        assert_eq!(f.writes(&id), before);
        f.call("h1", SEND_BACK, &[("id", &id)]).unwrap();
        // another session, another tool, no session: the same refusal as for an unknown id
        let unknown = resolve_as(&f, "g-nope", Some("s1"), "t", "").unwrap_err();
        for (caller, tool) in [(Some("s2"), "t"), (None, "t"), (Some("s1"), "other")] {
            let e = resolve_as(&f, &id, caller, tool, "").unwrap_err();
            assert_eq!(
                (e.id(), e.message(), e.category()),
                (unknown.id(), unknown.message(), unknown.category())
            );
        }
        let r = resolve_as(&f, &id, Some("s1"), "t", "").unwrap();
        assert_eq!(txt(&r, "result"), "resolved");
        assert_eq!(
            txt(&resolve_as(&f, &id, Some("s1"), "t", "").unwrap(), "result"),
            "already"
        );
        assert_eq!(f.state_for(&id, Some("s1")), "done");
    }

    impl Fx {
        fn state_for(&self, id: &str, caller: Option<&str>) -> String {
            let args = input(&[("gesture", id), ("tool", "t"), ("copy", "/w")], &[]);
            txt(
                &self
                    .call_on(&self.store, sim("h1", true), caller, "agents.reply", args)
                    .unwrap(),
                "state",
            )
        }
    }

    #[test]
    fn a_session_withdraws_its_own_gesture_and_it_reads_as_withdrawn_never_decided() {
        let f = fx("withdraw");
        let id = txt(&f.deposit("h1", Some("s1"), &[]).unwrap(), "id");
        let fp = f.field(&id, "fingerprint");
        f.grant("h1", &id, &fp).unwrap();
        let r = resolve_as(&f, &id, Some("s1"), "t", "withdrawn").unwrap();
        assert_eq!(txt(&r, "result"), "withdrawn");
        assert_eq!(f.field(&id, "authorized"), "");
        assert_eq!(f.state_for(&id, Some("s1")), "withdrawn");
        assert_eq!(
            txt(
                &resolve_as(&f, &id, Some("s1"), "t", "withdrawn").unwrap(),
                "result"
            ),
            "already"
        );
        // someone else cannot, and a decided gesture cannot be withdrawn
        assert_eq!(
            refused(resolve_as(&f, &id, Some("s2"), "t", "withdrawn")),
            "gesture_unknown"
        );
    }

    #[test]
    fn a_decided_or_executing_gesture_is_not_withdrawn() {
        let f = fx("withdraw-no");
        let id = txt(&f.deposit("h1", Some("s1"), &[]).unwrap(), "id");
        f.put(&id, "executing", r#"{"started":1}"#);
        assert_eq!(
            refused(resolve_as(&f, &id, Some("s1"), "t", "withdrawn")),
            "gesture_executing"
        );
        f.put(&id, "executing", "");
        f.call("h1", DONE, &[("id", &id)]).unwrap();
        assert_eq!(
            refused(resolve_as(&f, &id, Some("s1"), "t", "withdrawn")),
            "gesture_not_authorizable"
        );
        assert_eq!(f.state_for(&id, Some("s1")), "done");
    }

    #[test]
    fn settings_round_trip_and_refusals() {
        let f = fx("settings");
        let set = |l: &[&str]| {
            f.call_on(
                &f.store,
                sim("h", true),
                None,
                SETTINGS_SET,
                input(&[], &[("critical_targets", l)]),
            )
        };
        let stored = || {
            let view = ModuleStore::new(&f.store, "agents", Author::UiUser, &f.clock);
            let st = block_on(view.state("settings", "pilot"))
                .unwrap()
                .unwrap()
                .unwrap();
            Settings::from_text(st.text("critical_targets").as_deref())
                .unwrap()
                .critical_targets
        };
        set(&["prod", "app"]).unwrap();
        assert_eq!(stored(), ["prod", "app"]);
        assert_eq!(refused(set(&["a", "a"])), "settings_invalid");
        assert_eq!(stored(), ["prod", "app"], "a refusal writes nothing");
        set(&[]).unwrap();
        assert!(stored().is_empty());
    }

    #[test]
    fn settings_get_reads_the_list_and_refuses_an_unreadable_one() {
        let f = fx("settings-get");
        // the tiers are read in ST-138 (`tier_set_stores_model_and_effort_...`)
        let get = || {
            let out = f.call_on(
                &f.store,
                sim("h", true),
                None,
                SETTINGS_GET,
                input(&[], &[]),
            )?;
            let Value::Object(mut o) = out else {
                unreachable!("an object")
            };
            o.remove("tiers");
            Ok(Value::Object(o))
        };
        assert_eq!(get().unwrap(), input(&[], &[("critical_targets", &[])]));
        f.call_on(
            &f.store,
            sim("h", true),
            None,
            SETTINGS_SET,
            input(&[], &[("critical_targets", &["prod", "app"])]),
        )
        .unwrap();
        assert_eq!(
            get().unwrap(),
            input(&[], &[("critical_targets", &["prod", "app"])])
        );
        let view = ModuleStore::new(&f.store, "agents", Author::UiUser, &f.clock);
        let bad = record(
            "settings",
            "pilot",
            vec![("critical_targets", "not json".into())],
        );
        block_on(view.apply(&bad)).unwrap().unwrap();
        assert_eq!(refused(get()), "settings_invalid");
    }

    #[test]
    fn exec_limit_is_stored_where_the_executor_reads_it() {
        let f = fx("exec-limit");
        let set = |n: i64| {
            let v = object([("d_exec_secs", Value::Int(n))]);
            f.call_on(&f.store, sim("h", true), None, EXEC_LIMIT_SET, v)
        };
        let view = ModuleStore::new(&f.store, "agents", Author::UiUser, &f.clock);
        assert_eq!(get(&set(900).unwrap(), "d_exec_secs"), Value::Int(900));
        let st = block_on(view.state("settings", "pilot")).unwrap().unwrap();
        assert_eq!(st.unwrap().text("d_exec_secs").as_deref(), Some("900"));
    }

    fn deposit_at(f: &Fx, head: &str, clean: bool) -> Result<Value, ActionError> {
        let kv = [
            ("title", "Merge PR 33 of repo X"),
            ("tool", "t"),
            ("repo", "r"),
            ("copy", "/w"),
            ("command", "git push"),
            ("scope", "draft"),
        ];
        let args = input(&kv, &[("unblocks", &[]), ("object", &[])]);
        f.call_on(
            &f.store,
            sim(head, clean),
            None,
            "agents.gesture.authorize",
            args,
        )
    }

    #[test]
    fn a_deposit_from_a_new_head_refreezes_a_stale_gesture() {
        let f = fx("redeposit");
        let (id, fp) = f.gesture();
        f.grant("h1", &id, &fp).unwrap();
        // same head: ST-33 replay, authorization kept, nothing written
        let before = f.writes(&id);
        assert_eq!(
            txt(&deposit_at(&f, "h1", true).unwrap(), "result"),
            "already deposited"
        );
        assert_eq!(f.writes(&id), before);
        assert_eq!(f.go_fp(&id), Some(fp.clone()));
        // head moved: the reading is stale; a dirty copy cannot refreeze
        assert_eq!(f.state(&id, "h2"), "stale");
        assert_eq!(refused(deposit_at(&f, "h2", false)), "gesture_copy_invalid");
        assert_eq!(f.field(&id, "revision"), "h1");
        f.put(&id, "executing", r#"{"started":1}"#);
        assert_eq!(refused(deposit_at(&f, "h2", true)), "gesture_executing");
        f.put(&id, "executing", "");
        let r = deposit_at(&f, "h2", true).unwrap();
        assert_eq!(
            (txt(&r, "result"), txt(&r, "id")),
            ("redeposited".to_string(), id.clone())
        );
        assert_eq!(f.field(&id, "revision"), "h2");
        assert_ne!(f.field(&id, "fingerprint"), fp);
        assert_eq!(f.field(&id, "authorized"), "");
        assert_eq!(f.state(&id, "h2"), "waiting");
        // the old go is now a go on a changed gesture; the new one succeeds
        assert_eq!(refused(f.grant("h2", &id, &fp)), "gesture_changed");
        let fresh = f.field(&id, "fingerprint");
        f.grant("h2", &id, &fresh).unwrap();
        assert_eq!(f.state(&id, "h2"), "authorized");
        let items =
            block_on(ModuleStore::new(&f.store, "agents", Author::UiUser, &f.clock).items())
                .unwrap()
                .unwrap()
                .0;
        assert_eq!(items.len(), 1);
    }

    #[test]
    fn a_go_that_lands_after_a_redeposit_never_reads_authorized() {
        let f = fx("race");
        let (id, fp) = f.gesture();
        deposit_at(&f, "h2", true).unwrap();
        // the interleaving the sequence cannot exclude: the go's write lands after the refreeze
        f.put(
            &id,
            "authorized",
            &Authorized {
                fingerprint: fp,
                at: 9,
                target_branch: String::new(),
                head: String::new(),
            }
            .encode(),
        );
        assert_eq!(f.state(&id, "h2"), "stale");
        let args = input(&[("gesture", &id), ("tool", "t"), ("copy", "/w")], &[]);
        let r = f
            .call_on(&f.store, sim("h2", true), None, "agents.reply", args)
            .unwrap();
        assert_eq!(txt(&get(&r, "stale"), "reason"), "gesture_changed");
    }
}
