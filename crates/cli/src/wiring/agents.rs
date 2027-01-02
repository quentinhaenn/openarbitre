//! Module `agents`: gesture deposits and lists (ST-33). Every rule lives in `anvil-agents`;
//! this file reads, sequences and writes. External I/O (git) happens outside any write.

use anvil_agents::adapters::claude_code::ClaudeCode;
use anvil_agents::adapters::docker::{CliDocker, Docker};
use anvil_agents::adapters::providers::Providers;
use anvil_agents::adapters::vibe::Vibe;
use anvil_agents::gesture::{CopyFacts, Deposit, Form, Gesture, check, is_critical};
use anvil_agents::key::{generation_id, id, strip_control, texts};
use anvil_agents::launcher::Launcher;
use anvil_agents::note;
use anvil_agents::pilot::Extension;
use anvil_agents::refusal::{
    FORM_INVALID, KEY_COLLISION, ORCHESTRATOR_NO_MERGE, Refusal, SCOPE_INVALID,
};
use anvil_agents::reply::CopyCheck;
use anvil_agents::report::{batch_id, parse_point, parse_question, point_id, question_id};
use anvil_agents::settings::Settings;
use anvil_core::{
    ActionDescriptor, ActionError, Change, Context, Edge, Item, ItemApplyError, ItemOp, ItemType,
    LocalBoxFuture, Module, ModuleStore, Output, PortError, Problem, Property, Recipient, RecordId,
    Schema, Store, StoreError, StoredStatus, Value, encode, unblocks,
};

use super::foundation::{action, list, mutating, object, prop, string, text as input_text};
use crate::store::{map_apply, map_item, map_store};

#[path = "agents_card.rs"]
mod card;
#[cfg(test)]
#[path = "agents_card_tests.rs"]
mod card_tests;
#[path = "agents_change.rs"]
mod change;
#[cfg(test)]
#[path = "agents_change_tests.rs"]
mod change_tests;
#[path = "agents_chantier.rs"]
mod chantier;
#[path = "agents_dates.rs"]
mod dates;
#[path = "agents_delegation.rs"]
mod delegation;
#[path = "agents_end.rs"]
mod end;
#[path = "agents_epic.rs"]
mod epic;
#[path = "agents_exec.rs"]
mod exec;
pub(crate) use exec::store_path;
#[path = "agents_delivery.rs"]
mod delivery;
#[path = "agents_docs.rs"]
mod docs;
#[path = "agents_exec_ticket.rs"]
mod exec_ticket;
#[cfg(test)]
#[path = "agents_exec_ticket_tests.rs"]
mod exec_ticket_tests;
#[path = "agents_limit.rs"]
mod limit;
#[path = "agents_machine.rs"]
mod machine;
#[path = "agents_orchestrator.rs"]
mod orchestrator;
#[path = "agents_pack.rs"]
mod pack;
#[path = "agents_phase_docs.rs"]
mod phase_docs;
#[path = "agents_pilot.rs"]
mod pilot;
#[path = "agents_progress.rs"]
mod progress;
pub(crate) use progress::open_step;
#[path = "agents_reconcile.rs"]
mod reconcile;
#[path = "agents_reply.rs"]
mod reply;
#[path = "agents_result.rs"]
mod result;
#[path = "agents_roadmap.rs"]
mod roadmap;
#[path = "agents_role.rs"]
mod role;
#[path = "agents_run.rs"]
mod run;
#[path = "agents_scope.rs"]
mod scope;
#[path = "agents_session.rs"]
mod session;
#[path = "agents_setup.rs"]
mod setup;
#[path = "agents_shown.rs"]
mod shown;
#[path = "agents_subs.rs"]
mod subs;
#[path = "agents_wake.rs"]
mod wake;
#[path = "agents_work.rs"]
mod work;
pub(crate) use chantier::{cycle_by_branch, cycle_of};
pub(crate) use end::on_merged;
pub(crate) use session::{Proven, Who, proven, session_facts, who};
pub(crate) use setup::with_declared;

pub(crate) use exec::{ENVELOPE, data_dir, envelope};

#[cfg(test)]
type Seam = Box<dyn FnMut(&str)>;

/// `R` is the git adapter, injected by `modules.rs`.
pub struct Agents<R> {
    repo: R,
    launcher: Box<dyn Launcher>,
    /// The reader of the machine facts (ST-254 RG-254-20). In cfg(test) the default is a stub
    /// with unknown facts, never the real adapter (da A3), so no existing test reads the real
    /// machine; `with_machine` injects the facts a test needs.
    machine: Box<dyn anvil_agents::room::Machine>,
    forge: Box<dyn crate::modules::envforge::RepoForge>,
    docker: Box<dyn Docker>,
    /// The data directory when it is not the store's (tests); else derived from the store path.
    data: Option<std::path::PathBuf>,
    /// The reader of Review; `None` reads the records of the store (ST-244).
    reviews: Option<Box<dyn crate::modules::review_port::Reviews>>,
    /// Test seam (ST-208 T-5, T-6): called with a label at the two points where a competing
    /// event may land, so a test orders it without threads.
    #[cfg(test)]
    seam: std::cell::RefCell<Option<Seam>>,
    /// Test seam (ST-216): labels at which a write is made to fail; see `fails`.
    #[cfg(test)]
    failing: std::cell::RefCell<Vec<String>>,
}

impl<R> Agents<R> {
    /// With both providers behind one launcher (ST-251 RG-1): Claude Code (`ANVIL_CLAUDE`) and
    /// Vibe (`ANVIL_VIBE`, its sessions under the data dir), and `docker` on `PATH`.
    pub fn new(repo: R, forge: impl crate::modules::envforge::RepoForge + 'static) -> Self {
        // RG-1: Vibe's session files live in `<data>/sessions`, the data dir being the store's.
        let sessions = data_dir(&store_path().unwrap_or_default()).join("sessions");
        let bin = std::env::var(anvil_agents::adapters::vibe::BIN_VAR)
            .ok()
            .filter(|v| !v.is_empty())
            .unwrap_or_else(|| "vibe".into());
        Self {
            repo,
            launcher: Box::new(Providers {
                claude: ClaudeCode::from_env(),
                vibe: Vibe::new(bin, sessions),
            }),
            #[cfg(not(test))]
            machine: Box::new(machine::SysMachine),
            #[cfg(test)]
            machine: Box::new(machine::StubMachine::default()),
            forge: Box::new(forge),
            docker: Box::new(CliDocker::new()),
            data: None,
            reviews: None,
            #[cfg(test)]
            seam: std::cell::RefCell::new(None),
            #[cfg(test)]
            failing: std::cell::RefCell::new(Vec::new()),
        }
    }

    /// Runs the test seam, if one is set: `locked` (a pilot event holds the lock, before it
    /// reads the record) or `prechecked` (a submit finished its prechecks, before the transition).
    #[cfg(test)]
    pub(super) fn seam(&self, at: &str) {
        if let Some(f) = self.seam.borrow_mut().as_mut() {
            f(at);
        }
    }

    #[cfg(not(test))]
    #[inline(always)]
    pub(super) fn seam(&self, _at: &str) {}

    /// Whether a test made the write at `at` fail. Label `marker`: the write of `launching = 1`
    /// before `launcher.launch` (ST-216 T-6a, RG-216-13).
    #[cfg(test)]
    pub(super) fn fails(&self, at: &str) -> bool {
        self.failing.borrow().iter().any(|l| l == at)
    }

    #[cfg(not(test))]
    #[inline(always)]
    pub(super) fn fails(&self, _at: &str) -> bool {
        false
    }

    #[cfg(test)]
    pub(super) fn fail_at(&self, at: &str) {
        self.failing.borrow_mut().push(at.into());
    }

    #[cfg(test)]
    pub(super) fn set_seam(&self, f: impl FnMut(&str) + 'static) {
        *self.seam.borrow_mut() = Some(Box::new(f));
    }

    #[cfg(test)]
    fn with_docker(mut self, docker: impl Docker + 'static) -> Self {
        self.docker = Box::new(docker);
        self
    }

    #[cfg(test)]
    fn with_launcher(mut self, launcher: impl Launcher + 'static) -> Self {
        self.launcher = Box::new(launcher);
        self
    }

    /// The machine facts of a test (ST-254 RG-254-20, da A3): injected, never the real machine.
    #[cfg(test)]
    fn with_machine(mut self, machine: impl anvil_agents::room::Machine + 'static) -> Self {
        self.machine = Box::new(machine);
        self
    }

    #[cfg(test)]
    pub(crate) fn with_data(mut self, data: std::path::PathBuf) -> Self {
        self.data = Some(data);
        self
    }

    /// What Review holds, played by a test (ST-244).
    #[cfg(test)]
    pub(crate) fn with_reviews(
        mut self,
        reviews: Box<dyn crate::modules::review_port::Reviews>,
    ) -> Self {
        self.reviews = Some(reviews);
        self
    }

    /// `<data>`: where copies and session files live (ST-38a).
    fn data(&self) -> Result<std::path::PathBuf, ActionError> {
        match &self.data {
            Some(d) => Ok(d.clone()),
            None => Ok(exec::data_dir(&exec::store_path()?)),
        }
    }

    /// The store file of the launch wiring: the configured data dir's `anvil.db` when the
    /// data dir is given (tests), the selected store otherwise.
    fn store_file(&self) -> Result<std::path::PathBuf, ActionError> {
        match &self.data {
            Some(d) => Ok(d.join("anvil.db")),
            None => exec::store_path(),
        }
    }

    /// The store the turn shim names (ST-254 RG-254-1): the selected store (`--store`,
    /// ANVIL_STORE); with none selected (a dev run refuses the default) the store file
    /// above, which is what the launch names.
    fn shim_store(&self) -> Result<std::path::PathBuf, ActionError> {
        exec::store_path().or_else(|_| self.store_file())
    }
}

fn word(name: &str, description: &str, required: bool) -> Property {
    prop(name, description, required, string(None))
}

fn int() -> Schema {
    Schema::Integer {
        minimum: Some(0),
        maximum: None,
    }
}

fn named(name: &str, description: &str) -> Property {
    prop(
        name,
        description,
        true,
        Schema::String {
            min_length: Some(1),
            max_length: None,
        },
    )
}

fn lines(name: &str, description: &str) -> Property {
    prop(name, description, true, list(string(None)))
}

/// Flags shared by the three deposit forms.
fn common() -> Vec<Property> {
    vec![
        word("title", "Plain title: what it is, in a few words.", true),
        named("tool", "Agent tool depositing (any name)."),
        named("repo", "Repository name."),
        named("copy", "Absolute path of the working copy."),
        word(
            "chantier",
            "Chantier id, replaces the copy in the deposit key.",
            false,
        ),
        word("dir", "Directory inside the copy (default .).", false),
        word(
            "category",
            "console, strong_auth, secret, approval or decision.",
            false,
        ),
        prop(
            "recipient",
            "pilot (default) or agent.",
            false,
            Schema::Enum(["pilot", "agent"].map(String::from).into()),
        ),
        lines("unblocks", "Item id this gesture blocks (repeatable)."),
        word(
            "why",
            "Why you ask, in your own words (300 characters at most).",
            false,
        ),
        lines(
            "sub",
            "A sub-step the pilot ticks (repeatable, 12 at most, 200 characters each).",
        ),
    ]
}

fn deposit_out() -> Vec<Property> {
    let int = Schema::Integer {
        minimum: Some(0),
        maximum: None,
    };
    vec![
        word("result", "deposited or already deposited.", true),
        word("id", "Item id.", true),
        word("form", "authorize, by_hand or decision.", true),
        word("recipient", "pilot or agent.", true),
        word("category", "Category, absent for an agent.", false),
        prop(
            "verified",
            "True when the depositor is a started session proven by its token.",
            true,
            Schema::Boolean,
        ),
        word("chantier", "Declared chantier.", false),
        prop(
            "edges_added",
            "Blocking edges added by this call.",
            true,
            int,
        ),
        word("warning", "Dropped address, if any.", false),
    ]
}

fn gesture_rows() -> Vec<Property> {
    let int = Schema::Integer {
        minimum: Some(0),
        maximum: None,
    };
    vec![
        word("id", "Item id.", true),
        word("form", "authorize, by_hand, decision or point.", true),
        word("title", "Title.", true),
        word("recipient", "pilot or agent.", true),
        word("category", "Category.", false),
        word("status", "active, done or deleted.", true),
        word("depositor", "verified or unverified depositor.", true),
        word("authorization", "yes if the pilot gave the go.", true),
        word("stale", "yes if a go met a moved copy.", true),
        word("waiting", "Session, else tool and chantier or copy.", true),
        prop("unblocks", "Active items it unblocks.", true, int),
        word("address_dropped", "Why the address was dropped.", false),
    ]
}

fn refusal_rows() -> Vec<Property> {
    [
        "id",
        "at",
        "depositor",
        "title",
        "error_id",
        "field",
        "reason",
    ]
    .map(|n| word(n, "Recorded refusal.", true))
    .into()
}

fn strings(input: &Value, key: &str) -> Vec<String> {
    let Value::Object(o) = input else {
        unreachable!("input conforms to an object schema")
    };
    match o.get(key) {
        Some(Value::List(l)) => l
            .iter()
            .filter_map(|v| match v {
                Value::Str(s) => Some(s.clone()),
                _ => None,
            })
            .collect(),
        _ => Vec::new(),
    }
}

fn s(input: &Value, key: &str) -> String {
    input_text(input, key).unwrap_or_default().to_string()
}

fn deposit_of(form: Form, input: &Value) -> Deposit {
    let mut d = Deposit::new(form);
    d.title = s(input, "title");
    d.tool = s(input, "tool");
    d.repo = s(input, "repo");
    d.copy = s(input, "copy");
    d.chantier = s(input, "chantier");
    d.category = s(input, "category");
    if let Some(r) = input_text(input, "recipient").and_then(Recipient::parse) {
        d.recipient = r;
    }
    if let Some(dir) = input_text(input, "dir") {
        d.dir = dir.into();
    }
    match form {
        Form::Authorize => {
            d.command = s(input, "command");
            d.scope = s(input, "scope");
            d.target = s(input, "target");
            d.revision = s(input, "revision");
            d.objects = strings(input, "object");
        }
        Form::ByHand => {
            d.steps = strings(input, "step");
            d.address = s(input, "address");
        }
        Form::Decision => {
            d.question = s(input, "question");
            d.options = strings(input, "option");
        }
    }
    d
}

/// `(category, id, field)` writes of one record.
fn record(category: &str, id: &str, fields: Vec<(&str, String)>) -> Vec<(String, String, Change)> {
    fields
        .into_iter()
        .map(|(k, v)| (category.into(), id.into(), Change::field(k, v.as_bytes())))
        .collect()
}

fn tool_error(why: impl std::fmt::Display) -> ActionError {
    ActionError::tool_error("copy_unreadable", format!("copy: cannot read ({why})"))
}

/// Attempts at a deposit racing an identical one (the loser re-reads and converges).
const ATTEMPTS: usize = 3;

impl<R: anvil_core::Repo> Agents<R> {
    /// Head and, for `authorize`, cleanliness of the copy (RG-ST33-5.1).
    async fn facts(&self, g: &Gesture) -> Result<CopyFacts, ActionError> {
        let head = match self.repo.head(&g.copy).await {
            Ok(h) => h,
            Err(PortError::NotFound) => return Ok(CopyFacts::Absent),
            Err(PortError::Unreachable) => return Err(tool_error("git unreachable")),
            Err(PortError::Failed(m)) => return Err(tool_error(m)),
        };
        let tracked_clean = match g.form {
            Form::Authorize => self
                .repo
                .tracked_clean(&g.copy)
                .await
                .map_err(|e| tool_error(format!("{e:?}")))?,
            _ => true,
        };
        Ok(CopyFacts::Present {
            head,
            tracked_clean,
        })
    }

    /// The identity of the caller comes first (RG-ST38a-1.4); the output says what it came to.
    async fn deposit<S: Store>(
        &self,
        form: Form,
        input: &Value,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        let (d, unblocks) = (deposit_of(form, input), strings(input, "unblocks"));
        let verified = self.proven(ctx, &d, &unblocks).await?;
        if verified && d.scope == "merge" {
            let by = orchestrator::orchestrator_of(&ctx.store, ctx.principal.session()).await?;
            if by.is_some() {
                let e = orchestrator::no_merge();
                let r = Refusal::new(
                    ORCHESTRATOR_NO_MERGE,
                    "scope",
                    "no merge from an orchestrator",
                );
                return self.refuse(ctx, &d, &unblocks, e, &r).await;
            }
        }
        let o = self.deposit_as(form, input, ctx, verified).await?;
        Ok(with_verified(o, verified))
    }

    async fn deposit_as<S: Store>(
        &self,
        form: Form,
        input: &Value,
        ctx: &Context<'_, S>,
        verified: bool,
    ) -> Result<Output, ActionError> {
        let d = deposit_of(form, input);
        let unblocks = strings(input, "unblocks");
        let view = &ctx.store;
        let critical = critical_targets(view).await?;
        let checked =
            check(&d, critical.0.as_ref().unwrap_or(&Settings::default())).and_then(|g| {
                if critical.is(&g.target, &d.command) && g.scope != "production" {
                    Err(Refusal::new(
                        SCOPE_INVALID,
                        "scope",
                        "critical target needs production",
                    ))
                } else {
                    Ok(g)
                }
            });
        let checked = checked.and_then(|g| {
            let why = note::why(&s(input, "why"))?;
            Ok((
                g,
                note::Extra {
                    why,
                    subs: note::subs(&strings(input, "sub"))?,
                },
            ))
        });
        let (mut g, extra) = match checked {
            Ok(x) => x,
            Err(r) => {
                return self
                    .refuse(ctx, &d, &unblocks, r.to_action_error(), &r)
                    .await;
            }
        };
        let from = Extension {
            session: ctx.principal.session().unwrap_or_default().into(),
            copy: g.copy.clone(),
            chantier: g.chantier.clone(),
            verified,
            ..Default::default()
        };
        g.origin = match self.origin_of(ctx, &from).await {
            Ok(o) => o,
            Err(anvil_agents::pilot::Unreadable(why)) => {
                // a copy that is refused anyway says so itself
                let facts = self.facts(&g).await?;
                let Err(r) = g.seal(&facts) else {
                    return Err(tool_error(why));
                };
                return self
                    .refuse(ctx, &d, &unblocks, r.to_action_error(), &r)
                    .await;
            }
        };
        let key = g.key();
        let mut last_error = None;
        for _ in 0..ATTEMPTS {
            let (items, _) = view.items().await.map_err(map_store)?;
            let (mut n, mut found) = (0, None);
            while let Some(i) = items.iter().find(|i| i.id == generation_id(&key, n)) {
                let stored = view.state("gesture", &i.id).await.map_err(map_store)?;
                if stored.and_then(|st| st.text("key")).as_deref() != Some(&key) {
                    let r = Refusal::new(KEY_COLLISION, "title", "another deposit has the same id");
                    return self
                        .refuse(ctx, &d, &unblocks, r.to_action_error(), &r)
                        .await;
                }
                found = Some(i);
                n += 1;
            }
            if let Some(i) = found.filter(|i| i.stored == StoredStatus::Active) {
                if g.form == Form::Authorize
                    && let Some(o) = self
                        .redeposit(ctx, (&d, verified), &g, i, &unblocks)
                        .await?
                {
                    return Ok(o);
                }
                return match self.replay(ctx, &g, i, &unblocks).await {
                    Err(ItemApplyError::Refused(e)) => {
                        let r = Refusal::new("", "unblocks", e.message());
                        self.refuse(ctx, &d, &unblocks, e, &r).await
                    }
                    other => other.map_err(map_item),
                };
            }
            let id = generation_id(&key, n);
            let facts = self.facts(&g).await?;
            let g = match g.clone().seal(&facts) {
                Ok(g) => g,
                Err(r) => {
                    return self
                        .refuse(ctx, &d, &unblocks, r.to_action_error(), &r)
                        .await;
                }
            };
            match self.create(ctx, &g, &extra, &id, &unblocks, verified).await {
                Err(ItemApplyError::Refused(e))
                    if e.id() == "item_invalid" && e.message().contains("taken") =>
                {
                    last_error = Some(e);
                }
                Err(ItemApplyError::Refused(e)) => {
                    let r = Refusal::new("", "unblocks", e.message());
                    return self.refuse(ctx, &d, &unblocks, e, &r).await;
                }
                Err(e) => return Err(map_item(e)),
                Ok(()) => return Ok(out("deposited", &g, &id, unblocks.len(), true)),
            }
        }
        Err(last_error.expect("an attempt was made"))
    }

    /// Item, extension and edges in one apply (RG-ST33-1.1).
    async fn create<S: Store>(
        &self,
        ctx: &Context<'_, S>,
        g: &Gesture,
        extra: &note::Extra,
        id: &str,
        unblocks: &[String],
        verified: bool,
    ) -> Result<(), ItemApplyError> {
        let key = g.key();
        let main = g.objects.first().map(|o| o.to_text());
        let mut ops = vec![ItemOp::Create {
            id: Some(id.into()),
            kind: g.form.item_type(),
            title: g.title.clone(),
            recipient: g.recipient,
            origin_object: main,
            parent: None,
            due: None,
            on_behalf_of_user: false,
            options: g.options.clone(),
        }];
        ops.extend(unblocks.iter().map(|t| ItemOp::AddEdge {
            name: "blocks".into(),
            from: id.into(),
            to: t.clone(),
        }));
        let objects = texts(&g.objects.iter().map(|o| o.to_text()).collect::<Vec<_>>());
        let mut fields = vec![
            ("form", g.form.as_str().to_string()),
            ("key", key),
            ("tool", g.tool.clone()),
            (
                "session",
                ctx.principal.session().unwrap_or_default().to_string(),
            ),
            ("chantier", g.chantier.clone()),
            ("repo", g.repo.clone()),
            ("copy", g.copy.clone()),
            ("revision", g.revision.clone()),
            ("rel_dir", g.rel_dir.clone()),
            ("verified", if verified { "1" } else { "0" }.into()),
            ("category", g.category.clone()),
            ("command", g.command.clone()),
            ("scope", g.scope.clone()),
            ("target", g.target.clone()),
            ("objects", encode(&objects)),
            ("steps", encode(&texts(&g.steps))),
            ("address", g.address.clone()),
            ("address_dropped", g.address_dropped.clone()),
            ("question", g.question.clone()),
            ("fingerprint", g.fingerprint.clone()),
            ("deposited_at", ctx.clock.now().to_string()),
            ("modified_at", ctx.clock.now().to_string()),
        ];
        if !extra.why.is_empty() {
            fields.push(("why", extra.why.clone()));
        }
        if !extra.subs.is_empty() {
            fields.push(("subs", note::encode_list(&extra.subs)));
        }
        ctx.store
            .apply_items(&record("gesture", id, fields), &ops)
            .await
            .map(drop)
    }

    /// Same key, active item: nothing rewritten, missing `--unblocks` edges added (RG-ST33-1.7).
    async fn replay<S: Store>(
        &self,
        ctx: &Context<'_, S>,
        g: &Gesture,
        item: &Item,
        unblocks: &[String],
    ) -> Result<Output, ItemApplyError> {
        let (edges, _) = ctx.store.edges().await?;
        let missing: Vec<ItemOp> = unblocks
            .iter()
            .filter(|t| !edges.iter().any(|e| e.from == item.id && &e.to == *t))
            .map(|t| ItemOp::AddEdge {
                name: "blocks".into(),
                from: item.id.clone(),
                to: t.clone(),
            })
            .collect();
        if !missing.is_empty() {
            ctx.store.apply_items(&[], &missing).await?;
        }
        Ok(out("already deposited", g, &item.id, missing.len(), false))
    }

    /// Points and framing questions of a phase: one atomic apply, ids from content only
    /// (RG-ST33-2.1 to 2.3).
    async fn report<S: Store>(
        &self,
        input: &Value,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        let (chantier, phase) = (s(input, "chantier"), s(input, "phase"));
        let parse = |key| {
            strings(input, key)
                .iter()
                .map(|p| parse_point(p))
                .collect::<Result<Vec<_>, _>>()
        };
        // Blocking first: a point both blocking and remaining goes to the pilot, in any order.
        let mut points = Vec::new();
        for (key, to) in [("blocking", Recipient::Pilot), ("point", Recipient::Agent)] {
            let parsed = parse(key).map_err(|r| r.to_action_error())?;
            points.extend(parsed.into_iter().map(|p| (p, to)));
        }
        parse("done").map_err(|r| r.to_action_error())?;
        let questions = strings(input, "framing_question")
            .iter()
            .map(|q| parse_question(q))
            .collect::<Result<Vec<_>, _>>()
            .map_err(|r| r.to_action_error())?;
        if !questions.is_empty() && phase.is_empty() {
            let r = Refusal::new(FORM_INVALID, "phase", "required with framing questions");
            return Err(r.to_action_error());
        }
        let mut last_error = None;
        for _ in 0..ATTEMPTS {
            let (items, _) = ctx.store.items().await.map_err(map_store)?;
            let mut plan = Plan::new(ctx, &chantier, &items);
            for (p, to) in &points {
                let create = plan.create(&point_id(&chantier, &p.identity), &p.title, *to, PLAIN);
                plan.add(create, "point", &p.identity, "");
            }
            if !questions.is_empty() {
                let parent = batch_id(&chantier, &phase);
                let title = format!("Framing questions: {chantier} {phase}");
                let kind = What {
                    kind: ItemType::PendingDecision,
                    ..PLAIN
                };
                let create = plan.create(&parent, &title, Recipient::Pilot, kind);
                plan.add(create, "point", &parent, "");
                for (q, options) in &questions {
                    let id = question_id(&chantier, &phase, q);
                    let what = What {
                        kind: ItemType::PendingDecision,
                        parent: Some(&parent),
                        options,
                    };
                    let child = plan.create(&id, q, Recipient::Pilot, what);
                    plan.add(child, "decision", &id, "decision");
                }
            }
            match plan.apply(ctx).await {
                Err(ItemApplyError::Refused(e)) if e.message().contains("taken") => {
                    last_error = Some(e);
                }
                Err(e) => return Err(map_item(e)),
                Ok(()) => return Ok(plan.output()),
            }
        }
        Err(last_error.expect("an attempt was made"))
    }

    /// The caller is a started session proven by its token; a wrong claim is refused and recorded
    /// (RG-ST38a-1.4).
    async fn proven<S: Store>(
        &self,
        ctx: &Context<'_, S>,
        d: &Deposit,
        unblocks: &[String],
    ) -> Result<bool, ActionError> {
        match session::caller(&ctx.store, ctx.principal.session()).await {
            Ok(by) => Ok(by.is_some()),
            Err(e) => {
                let r = Refusal::new("identity_mismatch", "session", e.message());
                self.refuse(ctx, d, unblocks, e, &r).await.map(|_| false)
            }
        }
    }

    /// Records the refusal, then returns `err` (a failed record write is the error instead).
    async fn refuse<S: Store>(
        &self,
        ctx: &Context<'_, S>,
        d: &Deposit,
        unblocks: &[String],
        err: ActionError,
        r: &Refusal,
    ) -> Result<Output, ActionError> {
        let key = format!("{}\u{0}{}", d.raw_key(unblocks), err.id());
        let rid = id("r-", &key);
        let depositor = match ctx.principal.session() {
            Some(c) => format!("{}/{c}", strip_control(&d.tool)),
            None => strip_control(&d.tool),
        };
        let fields = vec![
            ("at", ctx.clock.now().to_string()),
            ("depositor", depositor),
            ("title", strip_control(&d.title)),
            ("error_id", err.id().to_string()),
            ("field", r.field.clone()),
            ("reason", r.reason.clone()),
        ];
        ctx.store
            .apply(&record("refusal", &rid, fields))
            .await
            .map_err(map_apply)?;
        Err(err)
    }
}

/// Kind, parent and options of an item to create.
struct What<'a> {
    kind: ItemType,
    parent: Option<&'a str>,
    options: &'a [(String, String)],
}

const PLAIN: What<'static> = What {
    kind: ItemType::Gesture,
    parent: None,
    options: &[],
};

/// Items and records of one report, built against the items read.
struct Plan<'a> {
    known: &'a [Item],
    chantier: &'a str,
    session: String,
    now: String,
    seen: std::collections::BTreeSet<String>,
    ops: Vec<ItemOp>,
    own: Vec<(String, String, Change)>,
    new: usize,
    already: usize,
}

impl<'a> Plan<'a> {
    fn new<S>(ctx: &Context<'_, S>, chantier: &'a str, known: &'a [Item]) -> Self {
        Self {
            known,
            chantier,
            session: ctx.principal.session().unwrap_or_default().to_string(),
            now: ctx.clock.now().to_string(),
            seen: Default::default(),
            ops: Vec::new(),
            own: Vec::new(),
            new: 0,
            already: 0,
        }
    }

    /// `Create` of `id`, or `None` (counted as known) if it exists or is already planned.
    fn create(&mut self, id: &str, title: &str, to: Recipient, what: What<'_>) -> Option<ItemOp> {
        if self.known.iter().any(|i| i.id == id) || !self.seen.insert(id.into()) {
            self.already += 1;
            return None;
        }
        self.new += 1;
        Some(ItemOp::Create {
            id: Some(id.into()),
            kind: what.kind,
            title: title.into(),
            recipient: to,
            origin_object: None,
            parent: what.parent.map(Into::into),
            due: None,
            on_behalf_of_user: false,
            options: what.options.to_vec(),
        })
    }

    fn add(&mut self, create: Option<ItemOp>, form: &str, key: &str, category: &str) {
        let Some(ItemOp::Create { id: Some(id), .. }) = &create else {
            return;
        };
        let fields = vec![
            ("form", form.to_string()),
            ("key", key.to_string()),
            ("chantier", self.chantier.to_string()),
            ("session", self.session.clone()),
            ("category", category.to_string()),
            ("verified", "0".into()),
            ("deposited_at", self.now.clone()),
            ("modified_at", self.now.clone()),
        ];
        self.own.extend(record("gesture", id, fields));
        self.ops.extend(create);
    }

    async fn apply<S: Store>(&self, ctx: &Context<'_, S>) -> Result<(), ItemApplyError> {
        if self.ops.is_empty() {
            return Ok(());
        }
        ctx.store.apply_items(&self.own, &self.ops).await.map(drop)
    }

    fn output(&self) -> Output {
        let (new, known) = (self.new, self.already);
        object([
            (
                "reported",
                Value::Str(format!("reported {new} new, {known} already known")),
            ),
            ("new", Value::Int(new as i64)),
            ("known", Value::Int(known as i64)),
        ])
    }
}

/// The output of a deposit with `verified` set from the caller's proof.
fn with_verified(mut o: Output, verified: bool) -> Output {
    if let Value::Object(m) = &mut o {
        m.insert("verified".into(), Value::Bool(verified));
    }
    o
}

fn out(result: &str, g: &Gesture, id: &str, edges_added: usize, fresh: bool) -> Output {
    let mut o = vec![
        ("result", Value::Str(result.into())),
        ("id", Value::Str(id.into())),
        ("form", Value::Str(g.form.as_str().into())),
        ("recipient", Value::Str(g.recipient.as_str().into())),
        ("verified", Value::Bool(false)),
        ("edges_added", Value::Int(edges_added as i64)),
    ];
    for (k, v) in [("category", &g.category), ("chantier", &g.chantier)] {
        if !v.is_empty() {
            o.push((k, Value::Str(v.clone())));
        }
    }
    if fresh && !g.address_dropped.is_empty() {
        let w = format!("address dropped ({})", g.address_dropped);
        o.push(("warning", Value::Str(w)));
    }
    object(o)
}

impl<S: Store, R: anvil_core::Repo> Module<S> for Agents<R> {
    fn id(&self) -> &'static str {
        "agents"
    }

    fn actions(&self) -> Vec<ActionDescriptor> {
        let with = |extra: Vec<Property>| [common(), extra].concat();
        let scope = "draft, preprod, merge or production (default).";
        vec![
            mutating(action(
                "agents.gesture.authorize",
                "Deposits a command for the pilot to authorize.",
                // `command` first: the CLI conformance walker takes a usage line ending in
                // `<COMMAND>` for a command group.
                [
                    vec![word(
                        "command",
                        "The command, one or several lines; none for a merge.",
                        false,
                    )],
                    common(),
                    vec![
                        word("scope", scope, false),
                        word("target", "Target (default repo).", false),
                        word("revision", "Head the gesture expects.", false),
                        lines(
                            "object",
                            "kind:locator[@version], the first is the main one.",
                        ),
                    ],
                ]
                .concat(),
                deposit_out(),
            )),
            mutating(action(
                "agents.gesture.by-hand",
                "Deposits steps only the pilot can do by hand.",
                with(vec![
                    word("address", "https address where to do it.", false),
                    lines("step", "One step (2 to 4)."),
                ]),
                deposit_out(),
            )),
            mutating(action(
                "agents.gesture.decide",
                "Deposits a decision with lettered options.",
                with(vec![
                    word("question", "The question.", true),
                    lines("option", "letter=text, consecutive from a."),
                ]),
                deposit_out(),
            )),
            mutating(action(
                "agents.report",
                "Reports the points left at the end of a phase (idempotent).",
                vec![
                    named("chantier", "Chantier id."),
                    word(
                        "phase",
                        "Phase name, required with framing questions.",
                        false,
                    ),
                    lines(
                        "point",
                        "Remaining point, KEY=TITLE or TITLE: an item for the agents.",
                    ),
                    lines(
                        "blocking",
                        "Blocking point, KEY=TITLE or TITLE: an item for the pilot.",
                    ),
                    lines("done", "Done point, KEY=TITLE or TITLE: nothing is added."),
                    lines(
                        "framing_question",
                        "QUESTION|a=text|b=text, one decision of the batch.",
                    ),
                ],
                vec![
                    word("reported", "reported N new, M already known.", true),
                    prop(
                        "new",
                        "Items created.",
                        true,
                        Schema::Integer {
                            minimum: Some(0),
                            maximum: None,
                        },
                    ),
                    prop(
                        "known",
                        "Points already present.",
                        true,
                        Schema::Integer {
                            minimum: Some(0),
                            maximum: None,
                        },
                    ),
                ],
            )),
            reply::descriptor(),
            reply::show_descriptor(),
            action(
                "agents.gesture.list",
                "Lists gestures with form, category and depositor.",
                vec![],
                vec![prop(
                    "gestures",
                    "Gestures.",
                    true,
                    list(Schema::Object(gesture_rows())),
                )],
            ),
            action(
                "agents.refusal.list",
                "Lists refused deposits, with title and reason.",
                vec![],
                vec![prop(
                    "refusals",
                    "Refusals.",
                    true,
                    list(Schema::Object(refusal_rows())),
                )],
            ),
        ]
        .into_iter()
        .chain(pilot::descriptors())
        .chain(exec::descriptors())
        .chain(session::descriptors())
        .chain(role::descriptors())
        .chain(limit::descriptors())
        .chain(machine::descriptors())
        .chain(wake::descriptors())
        .chain(orchestrator::descriptors())
        .chain(chantier::descriptors())
        .chain(delegation::descriptors())
        .chain(progress::descriptors())
        .chain(phase_docs::descriptors())
        .chain(work::descriptors())
        .chain(docs::descriptors())
        .chain(end::descriptors())
        .chain(epic::descriptors())
        .chain(roadmap::descriptors())
        .chain(dates::descriptors())
        .chain(setup::descriptors())
        .chain(subs::descriptors())
        .chain(result::descriptors())
        .chain(run::descriptors())
        .chain(card::descriptors())
        .chain(delivery::descriptors())
        .chain(reconcile::descriptors())
        .collect()
    }

    fn execute<'a>(
        &'a self,
        action: &'a str,
        input: Value,
        ctx: &'a Context<'a, S>,
    ) -> LocalBoxFuture<'a, Result<Output, ActionError>> {
        Box::pin(async move {
            match action {
                "agents.gesture.authorize" => self.deposit(Form::Authorize, &input, ctx).await,
                "agents.gesture.by-hand" => self.deposit(Form::ByHand, &input, ctx).await,
                "agents.gesture.decide" => self.deposit(Form::Decision, &input, ctx).await,
                "agents.report" => self.report(&input, ctx).await,
                "agents.gesture.list" => self.gestures(ctx).await,
                pilot::SETTINGS_GET => pilot::settings_get(ctx).await,
                pilot::GRANT
                | pilot::REVOKE
                | pilot::SEND_BACK
                | pilot::DONE
                | pilot::DEFER
                | pilot::SETTINGS_SET
                | pilot::EXEC_LIMIT_SET
                | pilot::TURN_LANES_SET
                | pilot::RESOLVE => self.pilot_action(action, &input, ctx).await,
                session::LAUNCH => self.session_launch(&input, ctx).await,
                session::LIST => self.session_list(ctx).await,
                session::STOP => self.session_stop(&input, ctx).await,
                session::REFRESH => self.session_refresh(ctx).await,
                run::RESULT => self.session_result(&input, ctx).await,
                session::STORY_DRAFT => self.launch_story(&input, ctx).await,
                session::INBOX_TRIAGE => self.launch_triage(&s(&input, "repo"), ctx).await,
                wake::RESUME => self.session_resume(&input, ctx).await,
                wake::UNLINKED => self.session_unlinked(&input, ctx).await,
                wake::ATTACH => self.session_attach(&input, ctx).await,
                wake::SEND => self.session_send(&input, ctx).await,
                wake::PUSH_LIST => self.push_list(&input, ctx).await,
                wake::PUSH_RESOLVE => self.push_resolve(&input, ctx).await,
                orchestrator::START => self.orchestrator_start(&input, ctx).await,
                orchestrator::RETIRE => self.orchestrator_retire(&input, ctx).await,
                orchestrator::SAY => self.orchestrator_say(&input, ctx).await,
                orchestrator::LIST => self.orchestrator_list(ctx).await,
                orchestrator::THREAD => self.orchestrator_thread(&input, ctx).await,
                orchestrator::PASS => self.orchestrator_pass(&input, ctx).await,
                role::SET => self.role_set(&input, ctx).await,
                role::LIST => self.role_list(ctx).await,
                role::UNSET => self.role_unset(&input, ctx).await,
                limit::INGEST => limit::usage_ingest(&input, ctx).await,
                limit::SHOW => self.limits_show(ctx).await,
                session::SESSION_LIMIT => session::session_limit(&input, ctx).await,
                session::RUN_LIMITS => session::run_limits_set(&input, ctx).await,
                machine::MACHINE_SHOW => self.machine_show(ctx).await,
                machine::MACHINE_LIMITS_SET => machine::machine_limits_set(&input, ctx).await,
                session::PROVIDERS => session::providers_set(&input, ctx).await,
                session::TIER_SET => session::tier_set(&input, ctx).await,
                reconcile::RECONCILE => self.reconcile(&input, ctx).await,
                reconcile::DECLARE_ENDED => self.declare_ended(&input, ctx).await,
                reconcile::DECLARE_LOST => self.declare_lost(&input, ctx).await,
                n if chantier::NAMES.contains(&n) => {
                    let r = self.chantier_action(n, &input, ctx).await;
                    self.restate(ctx, &input, r).await
                }
                n if delegation::NAMES.contains(&n) => {
                    let r = self.delegation_action(n, &input, ctx).await;
                    self.restate(ctx, &input, r).await
                }
                progress::LIST => self.progress_list(ctx).await,
                phase_docs::DOCUMENTS => self.documents(&input, ctx).await,
                n if work::NAMES.contains(&n) => self.work_action(n, &input, ctx).await,
                n if docs::NAMES.contains(&n) => self.docs_action(n, &input, ctx).await,
                n if end::NAMES.contains(&n) => {
                    let r = self.end_action(n, &input, ctx).await;
                    self.restate(ctx, &input, r).await
                }
                n if epic::NAMES.contains(&n) => self.epic_action(n, &input, ctx).await,
                roadmap::LEFT => self.roadmap_left(&input, ctx).await,
                dates::SET => self.dates_set(&input, ctx).await,
                n if setup::NAMES.contains(&n) => self.setup_action(n, &input, ctx).await,
                n if result::NAMES.contains(&n) => self.result_action(n, &input, ctx).await,
                n if subs::NAMES.contains(&n) => self.subs_action(n, &input, ctx).await,
                n if card::NAMES.contains(&n) => self.card_call(n, &input, ctx).await,
                delivery::ANSWER => self.request_answer(&input, ctx).await,
                exec::RUN => self.run_action(&input, ctx).await,
                exec::INTERRUPT => self.interrupt(&input, ctx).await,
                exec::RECOVER => self.recover(ctx).await,
                reply::REPLY => self.reply(&input, ctx).await,
                reply::SHOW => self.show(&input, ctx).await,
                _ => refusals(&ctx.store).await,
            }
        })
    }

    /// Gestures whose extension no longer decodes, and unreadable pilot settings.
    fn revalidate<'a>(
        &'a self,
        records: &'a [(String, String)],
        view: &'a ModuleStore<'a, S>,
    ) -> LocalBoxFuture<'a, Result<Vec<Problem>, StoreError>> {
        Box::pin(async move {
            let mut problems = Vec::new();
            for (category, id) in records {
                let Some(st) = view.state(category, id).await? else {
                    continue;
                };
                let why = match category.as_str() {
                    "gesture" => {
                        let form = st.text("form").unwrap_or_default();
                        let known = ["authorize", "by_hand", "decision", "point"];
                        let unreadable = Extension::read(|k| st.text(k)).unreadable;
                        if !known.contains(&form.as_str()) || st.text("key").is_none() {
                            Some((
                                "gesture_record_invalid",
                                "form or key missing or unknown".into(),
                            ))
                        } else if unreadable.is_empty() {
                            None
                        } else {
                            let why = format!("unreadable fields: {}", unreadable.join(", "));
                            Some(("gesture_field_unreadable", why))
                        }
                    }
                    "chantier" | "cycle" => chantier::unreadable(category, &st),
                    "settings" => Settings::from_text(st.text("critical_targets").as_deref())
                        .err()
                        .map(|_| {
                            (
                                "settings_invalid",
                                "critical_targets is not a list of strings".into(),
                            )
                        }),
                    _ => None,
                };
                if let Some((pid, message)) = why {
                    problems.push(Problem {
                        record: RecordId {
                            module: view.module().into(),
                            category: category.clone(),
                            id: id.clone(),
                        },
                        id: pid.into(),
                        message: format!("{category} {id}: {message}"),
                    });
                }
            }
            Ok(problems)
        })
    }
}

pub(super) fn active_blockers(items: &[Item], edges: &[Edge], id: &str) -> Vec<String> {
    let active = |f: &str| {
        items
            .iter()
            .any(|i| i.id == f && i.stored == StoredStatus::Active)
    };
    edges
        .iter()
        .filter(|e| e.name == "blocks" && !e.retired && e.to == id && active(&e.from))
        .map(|e| e.from.clone())
        .collect()
}

fn yes(b: bool) -> Value {
    Value::Str(if b { "yes" } else { "no" }.into())
}

/// The pilot's `critical_targets`; unreadable (`None`) makes every request critical (ST-44b).
/// The one reading for the deposit, `gesture show`, the waiting list and the executor.
pub(super) struct Critical(Option<Settings>);

impl Critical {
    pub(super) fn is(&self, target: &str, command: &str) -> bool {
        self.0
            .as_ref()
            .is_none_or(|s| is_critical(s, target, command))
    }
}

pub(super) async fn critical_targets<S: Store>(
    view: &ModuleStore<'_, S>,
) -> Result<Critical, ActionError> {
    let st = view.state("settings", "pilot").await.map_err(map_store)?;
    let targets = st.and_then(|s| s.text("critical_targets"));
    Ok(Critical(Settings::from_text(targets.as_deref()).ok()))
}

/// A waiting request as plain facts (ST-49 RG-ST49-2.1).
#[derive(Debug, Clone)]
pub(crate) struct RequestFact {
    pub id: String,
    pub verified: bool,
    /// Session the depositor named, empty when none.
    pub session: String,
    pub repo: String,
    pub critical: bool,
    /// The gesture form (`decision`, `by_hand`, `authorize`).
    pub form: String,
    /// A go is recorded (ST-70 asks).
    pub authorized: bool,
}

/// The requests that wait for the pilot: item active, addressed to the pilot. A gesture without its item is
/// skipped, as in `gesture list`.
pub(crate) async fn waiting<S: Store>(
    view: &ModuleStore<'_, S>,
) -> Result<Vec<RequestFact>, ActionError> {
    let (items, _) = view.items().await.map_err(map_store)?;
    let critical = critical_targets(view).await?;
    let mut out = Vec::new();
    for (id, st) in view.records("gesture").await.map_err(map_store)? {
        let live = |i: &&Item| {
            i.id == id && i.stored == StoredStatus::Active && i.recipient == Recipient::Pilot
        };
        if items.iter().find(live).is_none() {
            continue;
        }
        let t = |k: &str| st.text(k).unwrap_or_default();
        out.push(RequestFact {
            verified: t("verified") == "1",
            session: t("session"),
            repo: t("repo"),
            critical: critical.is(&t("target"), &t("command")),
            form: t("form"),
            authorized: !t("authorized").is_empty(),
            id,
        });
    }
    Ok(out)
}

impl<R: anvil_core::Repo> Agents<R> {
    async fn gestures<S: Store>(&self, ctx: &Context<'_, S>) -> Result<Output, ActionError> {
        let view = &ctx.store;
        let (items, _) = view.items().await.map_err(map_store)?;
        let (edges, _) = view.edges().await.map_err(map_store)?;
        let mut rows = Vec::new();
        for (id, st) in view.records("gesture").await.map_err(map_store)? {
            let Some(i) = items.iter().find(|i| i.id == id) else {
                continue;
            };
            let t = |k: &str| st.text(k).unwrap_or_default();
            // a go that holds no more reads as stale (RG-ST37-1.2)
            let live = i.stored == StoredStatus::Active;
            let ext = Extension::read(|k| st.text(k));
            let dead = live && matches!(self.origin_check(ctx, &ext).await, CopyCheck::Read(_));
            let waiting = match (t("session"), t("chantier")) {
                (s, _) if !s.is_empty() => s,
                (_, c) if !c.is_empty() => format!("{} {c}", t("tool")),
                _ => format!("{} {}", t("tool"), t("copy")),
            };
            let depositor = if t("verified") == "1" {
                "verified depositor"
            } else {
                "unverified depositor"
            };
            let mut row = vec![
                ("id", Value::Str(id.clone())),
                ("form", Value::Str(t("form"))),
                ("title", Value::Str(i.title.clone())),
                ("recipient", Value::Str(i.recipient.as_str().into())),
                ("status", Value::Str(i.stored.as_str().into())),
                ("depositor", Value::Str(depositor.into())),
                ("authorization", yes(!t("authorized").is_empty())),
                ("stale", yes(dead || !t("stale").is_empty())),
                ("waiting", Value::Str(waiting)),
                ("unblocks", Value::Int(unblocks(&items, &edges, &id) as i64)),
            ];
            for k in ["category", "address_dropped"] {
                if !t(k).is_empty() {
                    row.push((k, Value::Str(t(k))));
                }
            }
            rows.push(object(row));
        }
        Ok(object([("gestures", Value::List(rows))]))
    }
}

async fn refusals<S: Store>(view: &ModuleStore<'_, S>) -> Result<Output, ActionError> {
    let mut rows = Vec::new();
    for (id, st) in view.records("refusal").await.map_err(map_store)? {
        let t = |k: &str| Value::Str(st.text(k).unwrap_or_default());
        let at = st
            .text("at")
            .and_then(|a| a.parse::<u64>().ok())
            .unwrap_or(0);
        let cols = ["at", "depositor", "title", "error_id", "field", "reason"];
        let mut row = vec![("id", Value::Str(id))];
        row.extend(cols.map(|c| (c, t(c))));
        rows.push((at, object(row)));
    }
    rows.sort_by_key(|(at, _)| *at);
    let rows = rows.into_iter().map(|(_, r)| r).collect();
    Ok(object([("refusals", Value::List(rows))]))
}
