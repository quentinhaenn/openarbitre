//! Module contract, action context, namespace-bound store view, pre-parse helpers
//! (ST-04 specs RG-ST04-1.5, 1.6, 2.2, 3.1 to 3.3, 7.1; plan P-1 to P-6).

use alloc::boxed::Box;
use alloc::collections::BTreeSet;
use alloc::string::String;
use alloc::vec::Vec;
use core::future::Future;
use core::pin::Pin;

use crate::ai::Ai;
use crate::catalog::ActionDescriptor;
use crate::clock::Clock;
use crate::error::ActionError;
use crate::hlc::{DeviceId, Stamp};
use crate::item::{
    Actor, BadRecord, Edge, Item, ItemApplyError, ItemOp, apply_items, read_edges, read_items,
};
use crate::merge::RecordState;
use crate::principal::Principal;
use crate::store::{ApplyError, LocalChange, Store, StoreError};
use crate::value::{Output, Value};
use crate::write::{Author, Change, Field, RecordId, Write};

/// Future returned by `Module` and `Ai` methods (dyn-compatible, Q3 (a)).
pub type LocalBoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + 'a>>;

/// One finding of `Module::revalidate` (RG-ST04-7.1, frozen).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    pub record: RecordId,
    /// Stable `snake_case` id.
    pub id: String,
    pub message: String,
}

/// A toggleable module (RG-ST04-3.1, frozen). `S` is the store adapter.
pub trait Module<S: Store> {
    /// First segment of its action names; also its namespace.
    fn id(&self) -> &'static str;

    fn actions(&self) -> Vec<ActionDescriptor>;

    /// Runs `action` on a conforming `input` (RG-ST03-4.4); the output is checked after.
    fn execute<'a>(
        &'a self,
        action: &'a str,
        input: Value,
        ctx: &'a Context<'a, S>,
    ) -> LocalBoxFuture<'a, Result<Output, ActionError>>;

    /// Re-checks `records` (`(category, id)` of its namespace); reads only (CONFLICT-1).
    fn revalidate<'a>(
        &'a self,
        records: &'a [(String, String)],
        view: &'a ModuleStore<'a, S>,
    ) -> LocalBoxFuture<'a, Result<Vec<Problem>, StoreError>>;
}

/// What an action runs with, built by the surface (RG-ST04-3.2, frozen).
pub struct Context<'a, S> {
    pub author: Author,
    pub clock: &'a dyn Clock,
    pub store: ModuleStore<'a, S>,
    /// `None` on every surface until ST-30.
    pub ai: Option<&'a dyn Ai>,
    /// Who is acting (ST-105).
    pub principal: Principal,
    /// The projects of the registry, filled by the surface at each call (ST-134).
    pub projects: &'a [ProjectRef],
}

/// A project of the registry as a module sees it: its name and repository texts (ST-134).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectRef {
    pub name: String,
    pub repos: Vec<String>,
}

/// The store as module `module` sees it: no method names a module (RG-ST04-3.3, frozen).
///
/// Fields are private, so a module cannot reach the whole store (DA F-4):
///
/// ```compile_fail
/// fn leak<'a, S: arbitre_core::Store>(v: &arbitre_core::ModuleStore<'a, S>) -> &'a S {
///     v.store
/// }
/// ```
pub struct ModuleStore<'a, S> {
    store: &'a S,
    module: &'static str,
    author: Author,
    clock: &'a dyn Clock,
}

impl<'a, S: Store> ModuleStore<'a, S> {
    pub fn new(store: &'a S, module: &'static str, author: Author, clock: &'a dyn Clock) -> Self {
        Self {
            store,
            module,
            author,
            clock,
        }
    }

    fn record(&self, category: &str, id: &str) -> RecordId {
        RecordId {
            module: self.module.into(),
            category: category.into(),
            id: id.into(),
        }
    }

    pub fn module(&self) -> &'static str {
        self.module
    }

    pub async fn device(&self) -> Result<DeviceId, StoreError> {
        self.store.device().await
    }

    /// Projected state of `(module, category, id)`.
    pub async fn state(&self, category: &str, id: &str) -> Result<Option<RecordState>, StoreError> {
        self.store.state(&self.record(category, id)).await
    }

    /// Records of a category of this namespace, sorted by id: `(id, state)`.
    pub async fn records(&self, category: &str) -> Result<Vec<(String, RecordState)>, StoreError> {
        let records = self.store.records(self.module, category).await?;
        Ok(records.into_iter().map(|(r, st)| (r.id, st)).collect())
    }

    /// Writes of `(module, category, id)`, `Log::writes` order.
    pub async fn writes_of(&self, category: &str, id: &str) -> Result<Vec<Write>, StoreError> {
        self.store.writes_of(&self.record(category, id)).await
    }

    /// One atomic local apply of `(category, id, change)`, stamped with the view's clock
    /// and author.
    pub async fn apply(
        &self,
        changes: &[(String, String, Change)],
    ) -> Result<Vec<Write>, ApplyError> {
        let local: Vec<LocalChange> = changes
            .iter()
            .map(|(category, id, change)| LocalChange {
                record: self.record(category, id),
                change: change.clone(),
                author: self.author,
            })
            .collect();
        self.store.apply_local(self.clock.now(), &local).await
    }

    /// The item `id`, if it decodes (RG-STA1-7.2).
    pub async fn item(&self, id: &str) -> Result<Option<Item>, StoreError> {
        Ok(read_items(self.store)
            .await?
            .0
            .into_iter()
            .find(|i| i.id == id))
    }

    /// Every item and the records that do not decode, creation order (RG-STA1-7.2).
    pub async fn items(&self) -> Result<(Vec<Item>, Vec<BadRecord>), StoreError> {
        read_items(self.store).await
    }

    pub async fn edges(&self) -> Result<(Vec<Edge>, Vec<BadRecord>), StoreError> {
        read_edges(self.store).await
    }

    /// Stamp reserved at the view's clock, to seed a generated id (ST-106).
    pub async fn reserve_stamp(&self) -> Result<Stamp, ApplyError> {
        self.store.reserve_stamp(self.clock.now()).await
    }

    /// `own` changes of this namespace and item `ops` in one atomic apply, the actor being
    /// this module (RG-STA1-1.2, 7.1).
    pub async fn apply_items(
        &self,
        own: &[(String, String, Change)],
        ops: &[ItemOp],
    ) -> Result<Vec<Write>, ItemApplyError> {
        let own = own
            .iter()
            .map(|(category, id, change)| LocalChange {
                record: self.record(category, id),
                change: change.clone(),
                author: self.author,
            })
            .collect();
        let actor = Actor::Module(self.module);
        apply_items(
            self.store,
            self.clock,
            self.author,
            actor,
            own,
            ops,
            &[self.module],
        )
        .await
    }
}

/// Refuses a `pilot_only` action whose author is not the interface user (RG-STA1-9.4).
///
/// Pre: none. Post: `Ok` iff `!action.pilot_only || author != Author::UiUser`; else refusal
/// `pilot_only`.
pub fn check_pilot(action: &ActionDescriptor, author: Author) -> Result<(), ActionError> {
    if action.pilot_only && author != Author::UiUser {
        return Err(ActionError::refusal(
            "pilot_only",
            format!("{} is offered by the interface only", action.name),
        ));
    }
    Ok(())
}

/// Refuses a `pilot_only` action to any principal but `Pilot`, and a `mutating` one to
/// `UntrustedClient` (RG-105-1.3). Unlike `check_pilot` it sees the whole identity.
pub fn check_principal(
    action: &ActionDescriptor,
    principal: &Principal,
) -> Result<(), ActionError> {
    if action.pilot_only && !principal.is_pilot() {
        return Err(ActionError::refusal(
            "pilot_only",
            format!("{} is offered by the interface only", action.name),
        ));
    }
    if action.mutating && *principal == Principal::UntrustedClient {
        return Err(ActionError::refusal(
            "principal_forbidden",
            format!("{} is not allowed to this principal", action.name),
        ));
    }
    Ok(())
}

/// What the binary needs before parsing (RG-ST04-2.2, 2.3; plan P-5).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PreScan<'a> {
    /// Last `--store x` or `--store=x` before `--`.
    pub store: Option<&'a str>,
    /// First argument that is neither an option nor `--store`'s value, before `--`.
    pub first_word: Option<&'a str>,
    /// `--json` before `--` (RG-ST03-2.1).
    pub json: bool,
}

/// Reads `args` (program name excluded) without the catalogue.
pub fn pre_scan<'a>(args: &[&'a str]) -> PreScan<'a> {
    let mut scan = PreScan {
        json: args
            .iter()
            .take_while(|a| **a != "--")
            .any(|a| *a == "--json"),
        ..PreScan::default()
    };
    let mut rest = args.iter().copied().take_while(|a| *a != "--");
    while let Some(a) = rest.next() {
        if a == "--store" {
            scan.store = rest.next().or(scan.store);
        } else if let Some(v) = a.strip_prefix("--store=") {
            scan.store = Some(v);
        } else if !a.starts_with('-') && scan.first_word.is_none() {
            scan.first_word = Some(a);
        }
    }
    scan
}

/// Record holding the enabled state of `device`: `arbitre/module-state/<device hex>` (P-6).
pub fn state_record(device: DeviceId) -> RecordId {
    RecordId {
        module: "arbitre".into(),
        category: "module-state".into(),
        id: device.hex(),
    }
}

/// Modules on until their state field says otherwise (first-use comfort).
pub const DEFAULT_ON: [&str; 3] = ["plan", "agents", "inbox"];

/// Enabled modules among `build`: a field `b"1"` enables, `b"0"` disables; no field gives
/// the default (on for `DEFAULT_ON`, else off); fields naming ids outside `build` are
/// ignored (RG-ST04-1.6, DA F-15).
pub fn enabled_from(state: Option<&RecordState>, build: &[&'static str]) -> BTreeSet<&'static str> {
    let on = |m: &str| match state.and_then(|s| s.fields.get(&Field(m.into()))) {
        Some(w) => w.change == state_change(m, true),
        None => DEFAULT_ON.contains(&m),
    };
    build.iter().copied().filter(|m| on(m)).collect()
}

/// Change writing `module` on (`b"1"`) or off (`b"0"`) in the state record.
pub fn state_change(module: &str, on: bool) -> Change {
    Change::field(module, if on { b"1" } else { b"0" })
}
