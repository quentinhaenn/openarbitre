//! ST-217 PR B (T-7a, T-7b, T-8a, T-8b, T-8c): the blocking view on `agents.chantier.show` and
//! `.list` (RG-217-1..5, 15, 16, 20..29, 35..37). Sim forge, sim repo, planted records, no model,
//! no network. Red until phase 7. Delta from the plan: these live in the crate (the binary's
//! `Agents` is not reachable from `crates/cli/tests`), the goldens stay in `crates/cli/tests/golden`.

use std::cell::Cell;
use std::collections::BTreeMap;
use std::rc::Rc;

use anvil_agents::chantier::End;
use anvil_agents::view::{
    Blocking, Expects, Facts as ViewFacts, LastTransition, PrState, Rejections, VerbRow, View,
};
use anvil_core::{
    ApplyError, Catalog, DeviceId, ForgeKind, ForgeObject, ForgeState, LocalChange, Module,
    PortError, Position, RecordId, RecordState, Report, SimClock, SimForge, SimRepo, Stamp,
    StoreError, Watermark, Write, conforms, fill_defaults,
};

use super::super::chantier::tests::{Fx, fx_builtin, val};
use super::*;

const END_ACTION: &str = "agents.chantier.end";
const ABANDON_ACTION: &str = "agents.chantier.abandon";
const SETTLE_ACTION: &str = "agents.chantier.settle";
const REVIEW_AT: &str = "acme/app#33";

// ---- reading outputs ----

fn get<'a>(v: &'a Value, k: &str) -> Option<&'a Value> {
    match v {
        Value::Object(o) => o.get(k),
        other => panic!("not an object: {other:?}"),
    }
}

fn has(v: &Value, k: &str) -> bool {
    get(v, k).is_some()
}

fn text(v: &Value, k: &str) -> String {
    match get(v, k) {
        Some(Value::Str(s)) => s.clone(),
        other => panic!("{k}: {other:?}"),
    }
}

fn int(v: &Value, k: &str) -> i64 {
    match get(v, k) {
        Some(Value::Int(n)) => *n,
        other => panic!("{k}: {other:?}"),
    }
}

fn list<'a>(v: &'a Value, k: &str) -> &'a [Value] {
    match get(v, k) {
        Some(Value::List(l)) => l,
        other => panic!("{k}: {other:?}"),
    }
}

fn shown(f: &Fx) -> Value {
    f.run(SHOW, &[("chantier", C)], &[]).expect("show")
}

fn row_of(f: &Fx) -> Value {
    let out = f.run(LIST, &[], &[]).expect("list");
    list(&out, "chantiers")
        .iter()
        .find(|r| text(r, "chantier") == C)
        .expect("the row of c")
        .clone()
}

const VIEW_KEYS: [&str; 4] = ["blocking", "last_transition", "actions", "other_actions"];

/// The members `list` and `show` must serve equal (RG-217-26).
fn view_part(v: &Value) -> Vec<(&'static str, Option<Value>)> {
    let keys = [
        "attempt",
        "blocking",
        "last_transition",
        "actions",
        "other_actions",
    ];
    keys.map(|k| (k, get(v, k).cloned())).to_vec()
}

fn action_ids(v: &Value, k: &str) -> Vec<String> {
    list(v, k).iter().map(|r| text(r, "action")).collect()
}

fn row_named(v: &Value, k: &str, action: &str) -> Value {
    list(v, k)
        .iter()
        .find(|r| text(r, "action") == action)
        .unwrap_or_else(|| panic!("{action} not in {k}"))
        .clone()
}

fn object_at(state: ForgeState) -> ForgeObject {
    ForgeObject {
        state,
        version: 1,
        head: None,
        base: Some("main".into()),
        passed: false,
    }
}

/// `c` with every phase validated (current none), review `REVIEW_AT` read as `state`.
fn finished(tag: &str, state: Option<ForgeState>) -> Fx {
    let (f, _) = world(tag, &[]);
    let mut rec = f.get(C);
    while let Some(i) = rec.current() {
        let role = rec.phases[i].roles[0].clone();
        rec = rec.submit(&role, "s", 1).unwrap().next;
        rec = rec.decide("validate", 1).unwrap().next;
    }
    f.put(C, &rec);
    f.put_field("chantier", C, "review", REVIEW_AT);
    if let Some(s) = state {
        f.merged_as_validated(C);
        f.forge.put(ForgeKind::Review, REVIEW_AT, object_at(s));
    }
    f
}

fn plant_refusal(f: &Fx, id: &str, attempt: u32, cause: &str, after: &str) {
    for (k, v) in [
        ("id", id.to_string()),
        ("message", "m".into()),
        ("at", "5000".into()),
        ("attempt", attempt.to_string()),
        ("tries", "1".into()),
        ("not_before", String::new()),
        ("cause", cause.into()),
        ("after", after.into()),
    ] {
        f.put_field("chantier", C, &format!("launch_refused_{k}"), &v);
    }
}

// ---- T-7a: wire, catalogue, absence ----

fn show_descriptor(f: &Fx) -> ActionDescriptor {
    let all = Module::<anvil_sqlite::SqliteStore>::actions(&f.agents);
    all.into_iter().find(|a| a.name == SHOW).unwrap()
}

fn out_props(a: &ActionDescriptor) -> &[Property] {
    match &a.output {
        Schema::Object(p) => p,
        other => panic!("{other:?}"),
    }
}

fn prop_named<'a>(props: &'a [Property], name: &str) -> &'a Property {
    props
        .iter()
        .find(|p| p.name == name)
        .unwrap_or_else(|| panic!("property {name}"))
}

fn names_of(s: &Schema) -> Vec<&str> {
    match s {
        Schema::Object(p) => p.iter().map(|p| p.name.as_str()).collect(),
        other => panic!("{other:?}"),
    }
}

#[test]
fn catalogue_accepts_the_new_properties() {
    let f = fx_builtin("vw-catalogue");
    let all = Module::<anvil_sqlite::SqliteStore>::actions(&f.agents);
    Catalog::build(&[], &[("agents", all.clone())]).expect("the catalogue is valid");
    let show = show_descriptor(&f);
    let list_action = all.iter().find(|a| a.name == LIST).unwrap();
    let list_row = match &prop_named(out_props(list_action), "chantiers").schema {
        Schema::List(row) => (**row).clone(),
        other => panic!("{other:?}"),
    };
    for props in [
        out_props(&show),
        match &list_row {
            Schema::Object(p) => p.as_slice(),
            other => panic!("{other:?}"),
        },
    ] {
        for k in VIEW_KEYS {
            let p = prop_named(props, k);
            assert!(!p.required, "{k} is optional");
            assert!(!p.description.is_empty(), "{k} is described");
        }
    }
    let props = out_props(&show);
    let blocking = &prop_named(props, "blocking").schema;
    assert_eq!(
        names_of(blocking),
        ["condition", "owner", "since", "until", "detail"]
    );
    let last = &prop_named(props, "last_transition").schema;
    assert_eq!(names_of(last), ["rev", "kind", "phase", "by", "at"]);
    let Schema::List(row) = &prop_named(props, "actions").schema else {
        panic!("a list of rows")
    };
    assert_eq!(
        names_of(row),
        [
            "action",
            "label",
            "name",
            "option",
            "enabled",
            "reason",
            "takes_note",
            "confirm",
            "expects"
        ]
    );
    let Schema::Object(row_props) = &**row else {
        panic!()
    };
    let expects = &prop_named(row_props, "expects").schema;
    assert_eq!(
        names_of(expects),
        [
            "chantier",
            "id",
            "phase",
            "rev",
            "digest",
            "confirm",
            "extend_cap",
            "answer",
            "head",
            "base",
            "target"
        ]
    );
    assert!(matches!(
        prop_named(out_props(&show), "other_actions").schema,
        Schema::List(_)
    ));
}

#[test]
fn view_fields_literal() {
    let v = View {
        blocking: Some(Blocking {
            condition: "limit_until",
            owner: "provider".into(),
            since: None,
            until: Some(1_768_486_000_000),
            detail: vec!["working"],
        }),
        last_transition: Some(LastTransition {
            rev: 7,
            kind: "resumed".into(),
            phase: "code".into(),
            by: "pilot".into(),
            at: 1_768_480_420_000,
        }),
        attempt: 7,
        actions: vec![VerbRow {
            action: "abandon".into(),
            label: "Abandon".into(),
            name: "agents.chantier.abandon",
            option: String::new(),
            enabled: true,
            reason: "",
            takes_note: false,
            confirm: true,
            expects: Expects {
                chantier: Some("at-10".into()),
                rev: Some(7),
                ..Expects::default()
            },
        }],
        other_actions: vec![],
    };
    let got: BTreeMap<_, _> = super::super::super::view_fields(&v).into_iter().collect();
    let want = object([
        (
            "blocking",
            object([
                ("condition", Value::Str("limit_until".into())),
                ("owner", Value::Str("provider".into())),
                ("until", Value::Int(1_768_486_000_000)),
                ("detail", Value::List(vec![Value::Str("working".into())])),
            ]),
        ),
        (
            "last_transition",
            object([
                ("rev", Value::Int(7)),
                ("kind", Value::Str("resumed".into())),
                ("phase", Value::Str("code".into())),
                ("by", Value::Str("pilot".into())),
                ("at", Value::Int(1_768_480_420_000)),
            ]),
        ),
        (
            "actions",
            Value::List(vec![object([
                ("action", Value::Str("abandon".into())),
                ("label", Value::Str("Abandon".into())),
                ("name", Value::Str("agents.chantier.abandon".into())),
                ("option", Value::Str(String::new())),
                ("enabled", Value::Bool(true)),
                ("reason", Value::Str(String::new())),
                ("takes_note", Value::Bool(false)),
                ("confirm", Value::Bool(true)),
                (
                    "expects",
                    object([
                        ("chantier", Value::Str("at-10".into())),
                        ("rev", Value::Int(7)),
                    ]),
                ),
            ])]),
        ),
        ("other_actions", Value::List(vec![])),
    ]);
    let Value::Object(want) = want else { panic!() };
    let want: BTreeMap<&str, Value> = want.iter().map(|(k, v)| (k.as_str(), v.clone())).collect();
    assert_eq!(
        got, want,
        "no `since` key, no null, `attempt` is not a view field"
    );
}

#[test]
fn view_fields_skip_an_absent_blocking_and_last_transition() {
    let v = View {
        blocking: None,
        last_transition: None,
        attempt: 0,
        actions: vec![],
        other_actions: vec![],
    };
    let keys: Vec<&str> = super::super::super::view_fields(&v)
        .into_iter()
        .map(|(k, _)| k)
        .collect();
    assert_eq!(keys, ["actions", "other_actions"]);
}

#[test]
fn show_carries_view_fields_for_a_live_item() {
    let (f, _) = world("vw-show", &[]);
    plant(&f, "s-7", 1, RUNNING);
    let s = shown(&f);
    let history = list(&s, "history");
    let b = get(&s, "blocking").expect("working is raised");
    assert_eq!(text(b, "condition"), "working");
    assert_eq!(text(b, "owner"), "session s-7");
    assert_eq!(list(b, "detail").len(), 0);
    assert_eq!(
        int(b, "since"),
        int(&history[0], "at"),
        "the entry that opened the attempt"
    );
    assert!(!has(b, "until"));
    let last = get(&s, "last_transition").expect("last_transition");
    let tail = history.last().unwrap();
    assert_eq!(int(last, "rev"), history.len() as i64);
    for k in ["kind", "phase", "by"] {
        assert_eq!(text(last, k), text(tail, k), "{k} as stored");
    }
    assert_eq!(int(last, "at"), int(tail, "at"));
    let abandon = row_named(&s, "actions", "abandon");
    let want = object([
        ("action", Value::Str("abandon".into())),
        ("label", Value::Str("Abandon".into())),
        ("name", Value::Str(ABANDON_ACTION.into())),
        ("option", Value::Str(String::new())),
        ("enabled", Value::Bool(true)),
        ("reason", Value::Str(String::new())),
        ("takes_note", Value::Bool(false)),
        ("confirm", Value::Bool(true)),
        (
            "expects",
            object([
                ("chantier", Value::Str(C.into())),
                ("rev", Value::Int(int(&s, "rev"))),
            ]),
        ),
    ]);
    assert_eq!(abandon, want);
    assert!(!action_ids(&s, "actions").contains(&"validate".to_string()));
    assert_eq!(
        action_ids(&s, "other_actions"),
        [
            "stop",
            "declare_lost",
            "declare_ended",
            "reconcile_now",
            "resume"
        ]
    );
    let stop = row_named(&s, "other_actions", "stop");
    assert_eq!(text(&stop, "label"), "Stop s-7");
    assert_eq!(get(&stop, "enabled"), Some(&Value::Bool(true)));
}

#[test]
fn no_cycle_show_has_no_view_fields() {
    let f = fx_builtin("vw-no-cycle");
    let s = f.run(SHOW, &[("chantier", "nope")], &[]).unwrap();
    for k in VIEW_KEYS {
        assert!(!has(&s, k), "{k}");
    }
    assert_eq!(text(&s, "cycle"), "no cycle");
}

#[test]
fn undecodable_list_row_has_no_view_fields() {
    let (f, _) = world("vw-undecodable", &[]);
    f.put_field("chantier", C, "phases", "{broken");
    let row = row_of(&f);
    assert_eq!(text(&row, "current"), "unreadable");
    for k in VIEW_KEYS {
        assert!(!has(&row, k), "{k}");
    }
}

#[test]
fn collect_leaves_the_five_later_fields_absent() {
    let (f, _) = world("vw-collect", &[]);
    f.put_field("chantier", C, "review", REVIEW_AT);
    // the forge holds a rejection-shaped object: nothing reads it (RG-217-16)
    f.forge
        .put(ForgeKind::Review, REVIEW_AT, object_at(ForgeState::Open));
    let st = f.stored(C);
    let g = Gathered::default();
    let now = 1_768_485_900_000;
    let got = super::super::super::collect(C, &st, &g, PrState::Open, "", now);
    let mut want = ViewFacts::later_absent(C, &st.rec, &g.records, now, "");
    want.pr = PrState::Open;
    assert_eq!(got, want);
    assert_eq!(got.rejections, Rejections::Absent);
    assert_eq!(got.patch_changed, None);
    assert_eq!(got.request_open, None);
    assert_eq!(got.delivery_failed, None);
    assert!(!got.law_changed_since_plan);
    assert_eq!(got.wait, None, "waiting_external is not fed");
}

#[test]
fn prerequisites_come_from_the_stored_refusal_not_the_epic() {
    for (cause, id, owner) in [
        ("prerequisite_open", "prerequisite_open", "story at-9"),
        ("prerequisite_abandoned", "prerequisite_abandoned", "pilot"),
        (
            "prerequisite_not_started",
            "prerequisite_not_started",
            "pilot",
        ),
    ] {
        let (f, _) = world("vw-prereq", &[]);
        plant_refusal(&f, "story_blocked", 1, cause, "at-9");
        let s = shown(&f);
        let b = get(&s, "blocking").expect("launch_refused leads");
        assert_eq!(text(b, "condition"), "launch_refused", "{cause}");
        assert_eq!(text(b, "owner"), "pilot", "story_blocked is terminal");
        assert_eq!(int(b, "since"), 5000);
        let detail: Vec<String> = list(b, "detail")
            .iter()
            .map(|d| match d {
                Value::Str(s) => s.clone(),
                other => panic!("{other:?}"),
            })
            .collect();
        assert_eq!(detail, [id], "{cause}");
        let _ = owner;
        // the stored refusal is served with the dependency it waits for
        let served = get(&s, "launch_refused").expect("served");
        assert_eq!(text(served, "after"), "at-9", "{cause}");
    }
}

#[test]
fn a_refusal_that_names_no_dependency_serves_no_after() {
    let (f, _) = world("vw-no-after", &[]);
    plant_refusal(&f, "copy_failed", 1, "", "");
    let s = shown(&f);
    let served = get(&s, "launch_refused").expect("served");
    assert!(!has(served, "after"), "absent, not empty");
    let b = get(&s, "blocking").unwrap();
    assert_eq!(text(b, "condition"), "launch_refused");
    assert_eq!(text(b, "owner"), "system", "transient: the system retries");
}

#[test]
fn empty_history_show_has_no_last_transition_and_attempt_zero() {
    let (f, _) = world("vw-empty", &[]);
    let mut rec = f.get(C);
    rec.history.clear();
    f.put(C, &rec);
    let s = shown(&f);
    assert!(!has(&s, "last_transition"));
    assert_eq!(int(&s, "attempt"), 0);
    assert!(!has(&s, "blocking"), "no launch is invented");
    assert!(has(&s, "actions"), "the dry run still runs");
    assert!(has(&s, "other_actions"));
}

#[test]
fn rev_stale_state_equals_show_with_view_fields() {
    let (f, _) = world("vw-stale", &[]);
    plant(&f, "s-7", 1, RUNNING);
    let mut args = val(&[("chantier", C), ("phase", "sheet")], &[]);
    if let Value::Object(o) = &mut args {
        o.insert("rev".into(), Value::Int(0));
        o.insert("cites".into(), Value::List(vec![]));
    }
    let e = f.run_as(None, REOPEN, args).expect_err("stale");
    assert_eq!(e.id(), "rev_stale");
    let Some(Value::Object(d)) = e.data() else {
        panic!("{e:?}")
    };
    let state = d.get("state").expect("state");
    assert!(has(state, "blocking"), "the view fields ride with `state`");
    assert_eq!(*state, shown(&f), "field for field");
}

#[test]
fn other_error_state_has_no_view_fields() {
    let (f, _) = world("vw-other-error", &[]);
    let e = f
        .run(DECIDE, &[("chantier", C), ("option", "validate")], &[])
        .expect_err("a phase in progress cannot be validated");
    assert_ne!(e.id(), "rev_stale");
    if let Some(Value::Object(d)) = e.data()
        && let Some(state) = d.get("state")
    {
        for k in VIEW_KEYS {
            assert!(!has(state, k), "{k}");
        }
    }
}

// ---- T-5 wiring twin and the session list (RG-217-23, ST-216 DA-8) ----

#[test]
fn session_list_offers_declare_ended_for_a_running_record_without_a_reference() {
    let (f, _) = world("vw-ref-less", &[]);
    plant(&f, "s-7", 1, &[("adopted", "1")]);
    let out = f.run("agents.session.list", &[], &[]).unwrap();
    let row = list(&out, "sessions")
        .iter()
        .find(|r| text(r, "id") == "s-7")
        .expect("the row");
    assert_eq!(text(row, "lifecycle"), "running");
    let acts = list(row, "other_actions");
    let verbs: Vec<(String, bool, String)> = acts
        .iter()
        .map(|a| {
            let on = matches!(get(a, "enabled"), Some(Value::Bool(true)));
            (text(a, "action"), on, text(a, "reason"))
        })
        .collect();
    assert_eq!(verbs[0], ("stop".into(), false, "not_running".into()));
    assert_eq!(verbs[2], ("declare_ended".into(), true, String::new()));
}

#[test]
fn other_actions_rows_equal_session_list_rows() {
    let shapes: [(&str, &[(&str, &str)]); 5] = [
        ("running", RUNNING),
        ("ref-less", &[("adopted", "1")]),
        (
            "lost",
            &[("lost", "1"), ("lost_why", "declared"), ("lost_at", "2000")],
        ),
        ("ended", ENDED),
        ("reserved", &[]),
    ];
    for (tag, fields) in shapes {
        let (f, _) = world(&format!("vw-twin-{tag}"), &[]);
        plant(&f, "s-7", 1, fields);
        let s = shown(&f);
        let out = f.run("agents.session.list", &[], &[]).unwrap();
        let session = list(&out, "sessions")
            .iter()
            .find(|r| text(r, "id") == "s-7")
            .unwrap();
        let key = |r: &Value| {
            (
                text(r, "action"),
                get(r, "enabled").cloned(),
                text(r, "reason"),
            )
        };
        let mine: Vec<_> = list(&s, "other_actions").iter().map(key).collect();
        let theirs: Vec<_> = list(session, "other_actions").iter().map(key).collect();
        assert_eq!(mine, theirs, "{tag}: one guard, no second copy");
    }
}

// ---- A3: the PR reader ----

#[test]
fn pr_state_reads_one_review_as_the_views_state() {
    let (f, _) = world("vw-pr-state", &[]);
    let read = |review: &str| {
        let run = f.agents.pr_state("/r", review);
        block_on(run).expect("ready")
    };
    assert_eq!(read(""), PrState::NoReview);
    assert_eq!(read(REVIEW_AT), PrState::Unreadable, "no such review");
    for (state, want) in [
        (ForgeState::Open, PrState::Open),
        (ForgeState::Merged, PrState::Merged),
        (ForgeState::Closed, PrState::Open),
    ] {
        f.forge.put(ForgeKind::Review, REVIEW_AT, object_at(state));
        assert_eq!(
            read(REVIEW_AT),
            want,
            "{state:?}: closed without merge is never merged"
        );
    }
    f.forge.fail_next(PortError::Failed("down".into()));
    assert_eq!(read(REVIEW_AT), PrState::Unreadable);
}

#[test]
fn a_review_closed_without_merge_never_leads_merged_outside() {
    let f = finished("vw-closed", Some(ForgeState::Closed));
    let s = shown(&f);
    assert!(!has(&s, "blocking"), "{:?}", get(&s, "blocking"));
    assert_eq!(get(&s, "merged_outside"), Some(&Value::Bool(false)));
}

// ---- T-7b / T-8a / T-8b: bounds, counts, equality ----

/// Counts the `session`, `chantier` and item reads of a call.
struct CountingStore<'a> {
    inner: &'a anvil_sqlite::SqliteStore,
    reads: std::cell::RefCell<BTreeMap<String, u32>>,
}

impl<'a> CountingStore<'a> {
    fn new(inner: &'a anvil_sqlite::SqliteStore) -> Self {
        Self {
            inner,
            reads: Default::default(),
        }
    }

    fn reads(&self, module: &str, category: &str) -> u32 {
        let key = format!("{module}/{category}");
        self.reads.borrow().get(&key).copied().unwrap_or(0)
    }

    fn reset(&self) {
        self.reads.borrow_mut().clear();
    }
}

impl anvil_core::Store for CountingStore<'_> {
    async fn device(&self) -> Result<DeviceId, StoreError> {
        self.inner.device().await
    }
    async fn reserve_stamp(&self, pt: u64) -> Result<Stamp, ApplyError> {
        self.inner.reserve_stamp(pt).await
    }
    async fn apply_local(&self, pt: u64, c: &[LocalChange]) -> Result<Vec<Write>, ApplyError> {
        self.inner.apply_local(pt, c).await
    }
    async fn apply(&self, batch: &[Write]) -> Result<Report, ApplyError> {
        self.inner.apply(batch).await
    }
    async fn writes_of(&self, record: &RecordId) -> Result<Vec<Write>, StoreError> {
        self.inner.writes_of(record).await
    }
    async fn state(&self, record: &RecordId) -> Result<Option<RecordState>, StoreError> {
        self.inner.state(record).await
    }
    async fn records(
        &self,
        module: &str,
        category: &str,
    ) -> Result<Vec<(RecordId, RecordState)>, StoreError> {
        *self
            .reads
            .borrow_mut()
            .entry(format!("{module}/{category}"))
            .or_default() += 1;
        self.inner.records(module, category).await
    }
    async fn writes_since(&self, from: Position) -> Result<Vec<(Position, Write)>, StoreError> {
        self.inner.writes_since(from).await
    }
    async fn watermark(&self, peer: DeviceId) -> Result<Option<Watermark>, StoreError> {
        self.inner.watermark(peer).await
    }
    async fn advance_watermark(&self, peer: DeviceId, to: Watermark) -> Result<(), StoreError> {
        self.inner.advance_watermark(peer, to).await
    }
}

/// Counts `read`, moves the pinned clock by `tick_ms` per read, delegates to the sim.
struct CountingForge {
    inner: Rc<SimForge>,
    clock: Rc<SimClock>,
    reads: Cell<u32>,
    tick_ms: Cell<u64>,
}

impl anvil_core::Forge for CountingForge {
    fn read<'a>(
        &'a self,
        kind: ForgeKind,
        locator: &'a str,
    ) -> LocalBoxFuture<'a, Result<ForgeObject, PortError>> {
        self.reads.set(self.reads.get() + 1);
        self.clock.advance(self.tick_ms.get());
        self.inner.read(kind, locator)
    }
}

struct RcForge(Rc<CountingForge>);

impl anvil_core::Forge for RcForge {
    fn read<'a>(
        &'a self,
        kind: ForgeKind,
        locator: &'a str,
    ) -> LocalBoxFuture<'a, Result<ForgeObject, PortError>> {
        self.0.read(kind, locator)
    }
}

/// A world whose forge counts and whose store counts, on one pinned clock.
struct Counted {
    f: Fx,
    forge: Rc<CountingForge>,
    clock: Rc<SimClock>,
}

fn counted(tag: &str) -> Counted {
    let (mut f, _) = world(tag, &[]);
    let clock = Rc::new(SimClock::new(1_768_485_900_000));
    let forge = Rc::new(CountingForge {
        inner: f.forge.clone(),
        clock: clock.clone(),
        reads: Cell::new(0),
        tick_ms: Cell::new(0),
    });
    let repo = SimRepo::default();
    repo.add("/r", "main", "h0");
    f.agents = Agents::new(repo, RcForge(forge.clone()))
        .with_launcher(f.sim.clone())
        .with_data(f.dir.clone());
    Counted { f, forge, clock }
}

impl Counted {
    /// One call on the counting store and the shared clock.
    fn call(
        &self,
        store: &CountingStore<'_>,
        who: anvil_core::Principal,
        name: &str,
        args: Value,
    ) -> Result<Value, ActionError> {
        let projects = super::super::chantier::tests::one_world(vec!["/r".into()]);
        let ctx = Context {
            projects,
            author: Author::UiUser,
            clock: &*self.clock,
            store: ModuleStore::new(store, "agents", Author::UiUser, &*self.clock),
            ai: None,
            principal: who,
        };
        let out = block_on(self.f.agents.execute(name, args, &ctx)).expect("ready");
        super::super::chantier::tests::as_declared(&self.f.agents, name, out)
    }

    fn list(&self, store: &CountingStore<'_>) -> Vec<Value> {
        let out = self
            .call(store, anvil_core::Principal::Pilot, LIST, val(&[], &[]))
            .expect("list");
        list(&out, "chantiers").to_vec()
    }

    /// Item `name`: a live work item with a review `acme/app#<n>` read as `state`.
    fn item(&self, name: &str, n: u32, review: Option<ForgeState>) {
        let f = &self.f;
        f.open(name, "planner").unwrap();
        if let Some(state) = review {
            let locator = format!("acme/app#{n}");
            f.put_field("chantier", name, "review", &locator);
            f.forge.put(ForgeKind::Review, &locator, object_at(state));
        }
    }

    fn end_item(&self, name: &str) {
        let mut rec = self.f.get(name);
        rec.end = End::Ended;
        self.f.put(name, &rec);
    }
}

fn five_items() -> Counted {
    let c = counted("vw-counts");
    c.item("a", 1, Some(ForgeState::Merged));
    c.item("b", 2, Some(ForgeState::Open));
    c.item("d", 3, Some(ForgeState::Merged));
    c.item("e", 4, Some(ForgeState::Merged));
    c.end_item("e");
    // `c` of the harness is the live item with no review
    c
}

fn row<'a>(rows: &'a [Value], name: &str) -> &'a Value {
    rows.iter().find(|r| text(r, "chantier") == name).unwrap()
}

fn condition(row: &Value) -> Option<String> {
    get(row, "blocking").map(|b| text(b, "condition"))
}

#[test]
fn wrappers_count_and_delegate() {
    let c = counted("vw-wrappers");
    c.item("a", 1, Some(ForgeState::Merged));
    let store = CountingStore::new(&c.f.store);
    let object = block_on(anvil_core::Forge::read(
        &*c.forge,
        ForgeKind::Review,
        "acme/app#1",
    ))
    .expect("ready")
    .expect("delegates to the sim");
    assert_eq!(object.state, ForgeState::Merged);
    assert_eq!(c.forge.reads.get(), 1);
    c.forge.tick_ms.set(6_000);
    let before = c.clock.now();
    let _ = block_on(anvil_core::Forge::read(
        &*c.forge,
        ForgeKind::Review,
        "acme/app#1",
    ));
    assert_eq!((c.forge.reads.get(), c.clock.now() - before), (2, 6_000));
    c.forge.inner.fail_next(PortError::Failed("x".into()));
    let failed = block_on(anvil_core::Forge::read(
        &*c.forge,
        ForgeKind::Review,
        "acme/app#1",
    ))
    .expect("ready");
    assert!(failed.is_err(), "fail_next goes through the wrapper");
    assert_eq!(store.reads("agents", "session"), 0);
    let items = block_on(anvil_core::Store::records(&store, "agents", "chantier"))
        .expect("ready")
        .expect("delegates to the store");
    assert_eq!(items.len(), 2, "`c` of the harness and `a`");
    assert_eq!(store.reads("agents", "chantier"), 1);
    assert_eq!(store.reads("agents", "session"), 0);
    store.reset();
    assert_eq!(store.reads("agents", "chantier"), 0);
}

#[test]
fn list_reads_forge_once_per_live_item_with_a_review() {
    let c = five_items();
    let store = CountingStore::new(&c.f.store);
    let rows = c.list(&store);
    assert_eq!(rows.len(), 5, "a, b, d, e and c");
    assert_eq!(c.forge.reads.get(), 3, "a, b, d: live with a review");
    assert_eq!(
        store.reads("agents", "session"),
        1,
        "one records read per list"
    );
    assert_eq!(store.reads("agents", "chantier"), 1);
    assert!(store.reads("anvil", "item") <= 1);
    store.reset();
    let _ = c.list(&store);
    assert_eq!(c.forge.reads.get(), 6, "no cache: three more");
    assert_eq!(store.reads("agents", "session"), 1);
    // the merged live item leads `merged_outside` in the row, the final one leads `ended`
    let rows = c.list(&store);
    for merged in ["a", "d"] {
        let r = condition(row(&rows, merged));
        assert_eq!(r.as_deref(), Some("merged_outside"), "{merged}");
    }
    assert_eq!(condition(row(&rows, "e")).as_deref(), Some("ended"));
    assert_ne!(
        condition(row(&rows, "b")).as_deref(),
        Some("merged_outside")
    );
}

#[test]
fn a_failed_forge_read_marks_only_that_row_unreadable() {
    let c = five_items();
    let store = CountingStore::new(&c.f.store);
    // a, b, d are read in name order: the first read (a, merged) fails, once
    c.f.forge.fail_next(PortError::Failed("down".into()));
    let rows = c.list(&store);
    assert_eq!(rows.len(), 5, "the loop is never cut by a failed read");
    assert_eq!(c.forge.reads.get(), 3, "the other reads still happen");
    let a = row(&rows, "a");
    assert_ne!(condition(a).as_deref(), Some("merged_outside"));
    assert!(
        !action_ids(a, "actions").contains(&"end".to_string()),
        "unreadable: no `end`"
    );
    let d = row(&rows, "d");
    assert_eq!(condition(d).as_deref(), Some("merged_outside"));
    assert!(action_ids(d, "actions").contains(&"end".to_string()));
}

#[test]
fn session_principal_list_makes_no_forge_read() {
    let c = five_items();
    // an unstarted identity: its token is not asked in-process (as `launch_as(Some("nobody"))`)
    let store = CountingStore::new(&c.f.store);
    let who = anvil_core::Principal::Agent {
        session: Some("nobody".into()),
    };
    let out = c
        .call(&store, who, LIST, val(&[], &[]))
        .expect("a session lists its project");
    assert_eq!(c.forge.reads.get(), 0);
    for r in list(&out, "chantiers") {
        assert_ne!(condition(r).as_deref(), Some("merged_outside"), "{r:?}");
        assert!(!action_ids(r, "actions").contains(&"end".to_string()));
    }
}

#[test]
fn list_budget_stops_reads_after_ten_seconds() {
    let c = five_items();
    c.forge.tick_ms.set(6_000);
    let store = CountingStore::new(&c.f.store);
    let rows = c.list(&store);
    // reads for a (at 0 s) and b (at 6 s) are made; d would start at 12 s, past the budget
    assert_eq!(c.forge.reads.get(), 2);
    assert_eq!(
        condition(row(&rows, "a")).as_deref(),
        Some("merged_outside")
    );
    let unread = row(&rows, "d");
    assert_ne!(
        condition(unread).as_deref(),
        Some("merged_outside"),
        "d is merged but not read"
    );
    assert!(!action_ids(unread, "actions").contains(&"end".to_string()));
    assert_eq!(rows.len(), 5, "every row is still served");
}

#[test]
fn show_makes_one_forge_read() {
    let c = five_items();
    let store = CountingStore::new(&c.f.store);
    let out = c
        .call(
            &store,
            anvil_core::Principal::Pilot,
            SHOW,
            val(&[("chantier", "a")], &[]),
        )
        .expect("show");
    assert_eq!(c.forge.reads.get(), 1, "one read for the fact and the view");
    assert_eq!(get(&out, "merged_outside"), Some(&Value::Bool(true)));
    assert_eq!(condition(&out).as_deref(), Some("merged_outside"));
    let _ = c.call(
        &store,
        anvil_core::Principal::Pilot,
        SHOW,
        val(&[("chantier", "e")], &[]),
    );
    assert_eq!(c.forge.reads.get(), 1, "a final item makes no read");
}

#[test]
fn list_row_equals_show_view_fields_for_each_item() {
    let c = five_items();
    plant(&c.f, "s-7", 1, RUNNING);
    let store = CountingStore::new(&c.f.store);
    let rows = c.list(&store);
    for name in ["a", "b", "d", "e", "c"] {
        let one = c
            .call(
                &store,
                anvil_core::Principal::Pilot,
                SHOW,
                val(&[("chantier", name)], &[]),
            )
            .expect("show");
        assert_eq!(view_part(row(&rows, name)), view_part(&one), "{name}");
    }
}

#[test]
fn list_groups_records_by_project_and_name() {
    let mut f = fx_builtin("vw-groups");
    let dirs = ["/r1", "/r2"];
    let repo = SimRepo::default();
    for d in dirs {
        repo.add(d, "main", "h0");
    }
    f.agents = Agents::new(repo, Shared(f.forge.clone()))
        .with_launcher(f.sim.clone())
        .with_data(f.dir.clone());
    f.projects = [("p1", "/r1"), ("p2", "/r2")]
        .map(|(n, r)| anvil_core::ProjectRef {
            name: n.into(),
            repos: vec![r.into()],
        })
        .to_vec();
    super::super::chantier::tests::accept_cards(&f.store, &["p1", "p2"]);
    for (project, repo) in [("p1", "/r1"), ("p2", "/r2")] {
        let ctx = f.ctx(None);
        let gate = f.agents.launch_gate(&ctx, "at-10", repo, "planner", None);
        let w = block_on(gate).expect("ready").expect("gate").writes;
        block_on(ctx.store.apply(&w)).unwrap().unwrap();
        let _ = project;
    }
    // a running record in the first project only
    for (k, v) in [("chantier", "at-10"), ("repo", "/r1"), ("role", "planner")]
        .into_iter()
        .chain(RUNNING.iter().copied())
        .chain([("attempt", "1")])
    {
        f.put_field("session", "s-7", k, v);
    }
    let out = f.run(LIST, &[], &[]).expect("list");
    let rows = list(&out, "chantiers");
    let by = |p: &str| {
        rows.iter()
            .find(|r| text(r, "project") == p)
            .unwrap_or_else(|| panic!("project {p}: {rows:?}"))
    };
    assert_eq!(condition(by("p1")).as_deref(), Some("working"));
    assert_eq!(condition(by("p2")).as_deref(), Some("launch_pending"));
}

#[test]
fn old_sheet_entry_validate_digest_equal_in_list_and_show() {
    let f = fx_builtin("vw-old-sheet");
    f.sheeted("Std = [\"crates/a/src/x.rs\"]\n");
    let s = f.run(SHOW, &[("chantier", "st-9")], &[]).unwrap();
    let out = f.run(LIST, &[], &[]).unwrap();
    let r = list(&out, "chantiers")
        .iter()
        .find(|r| text(r, "chantier") == "st-9")
        .unwrap();
    assert_eq!(
        text(&s, "sheet_digest"),
        "d74c0d24535d3a2c270898524497dafd68de7acf6305506e6233e8445e28dbc4"
    );
    assert_eq!(
        text(r, "digest"),
        text(&s, "digest"),
        "list reads it the same way"
    );
    let validate = |v: &Value| get(&row_named(v, "actions", "validate"), "expects").cloned();
    let want = validate(&s).expect("validate is listed");
    assert_eq!(text(&want, "digest"), text(&s, "digest"));
    assert_eq!(validate(r), Some(want));
}

#[test]
fn list_never_reads_the_head_of_a_copy() {
    // an injected `head` failure is taken by the first `head` call: still pending = not called
    let g = fx_builtin("vw-sheet-old");
    g.sheeted("Std = [\"crates/a/src/x.rs\"]\n");
    g.agents
        .repo
        .fail_next("head", PortError::Failed("pending".into()));
    let _ = g.run(LIST, &[], &[]).unwrap();
    let copy = g.dir.join("copy").to_string_lossy().into_owned();
    let pending = block_on(anvil_core::Repo::head(&g.agents.repo, &copy))
        .expect("ready")
        .is_err();
    assert!(pending);
}

// ---- T-8c: external facts, guard layer, call recipe ----

fn end_row_ids(f: &Fx) -> Vec<String> {
    action_ids(&shown(f), "actions")
}

#[test]
fn scenario_15_merged_at_validated_patch_end_gives_ended() {
    let f = finished("vw-15-ended", Some(ForgeState::Merged));
    let s = shown(&f);
    let b = get(&s, "blocking").expect("merged_outside");
    assert_eq!(
        (text(b, "condition").as_str(), text(b, "owner").as_str()),
        ("merged_outside", "pilot")
    );
    assert!(!has(b, "since"), "no fact holds a time");
    let end = row_named(&s, "actions", "end");
    assert_eq!(get(&end, "confirm"), Some(&Value::Bool(true)));
    let out = f
        .run(END_ACTION, &[("chantier", C)], &[])
        .expect("the row's expects are accepted");
    assert_eq!(text(&out, "end"), "ended");
    assert_eq!(f.get(C).end, End::Ended);
}

#[test]
fn scenario_15_merged_at_other_patch_end_gives_outside_cycle() {
    // a phase still open while the review is merged: the verdict of `Chantier::end_for`
    let (f, _) = world("vw-15-outside", &[]);
    plant(&f, "s-7", 1, RUNNING);
    f.put_field("chantier", C, "review", REVIEW_AT);
    f.forge
        .put(ForgeKind::Review, REVIEW_AT, object_at(ForgeState::Merged));
    let s = shown(&f);
    let b = get(&s, "blocking").expect("merged_outside leads");
    assert_eq!(text(b, "condition"), "merged_outside");
    assert_eq!(list(b, "detail").len(), 1, "working follows");
    let ids = action_ids(&s, "actions");
    let at = |id: &str| {
        ids.iter()
            .position(|x| x == id)
            .unwrap_or_else(|| panic!("{id} in {ids:?}"))
    };
    assert!(at("end") < at("abandon"), "end before abandon");
    let out = f
        .run(END_ACTION, &[("chantier", C)], &[])
        .expect("accepted");
    assert_eq!(text(&out, "end"), "outside_cycle");
}

#[test]
fn unreadable_pr_has_no_condition_and_no_end() {
    let f = finished("vw-unreadable", None);
    let s = shown(&f);
    assert!(!has(&s, "blocking"), "{:?}", get(&s, "blocking"));
    assert!(!end_row_ids(&f).contains(&"end".to_string()));
}

#[test]
fn end_with_pr_open_is_refused_chantier_not_ended() {
    let f = finished("vw-open", Some(ForgeState::Open));
    let s = shown(&f);
    assert!(!has(&s, "blocking"));
    assert!(!end_row_ids(&f).contains(&"end".to_string()), "not listed");
    let e = f
        .run(END_ACTION, &[("chantier", C)], &[])
        .expect_err("refused");
    assert_eq!(e.id(), "chantier_not_ended");
    assert_eq!(f.get(C).end, End::None);
}

#[test]
fn validate_with_wrong_digest_is_refused() {
    let (f, _) = world("vw-digest", &[]);
    let mut rec = f.get(C);
    rec = rec.submit("planner", "s-1", 5).unwrap().next;
    rec = rec.decide("validate", 6).unwrap().next;
    rec = rec.submit("devil-advocate", "s-1", 7).unwrap().next;
    f.put(C, &rec);
    let s = shown(&f);
    let validate = row_named(&s, "actions", "validate");
    let digest = text(get(&validate, "expects").unwrap(), "digest");
    assert_eq!(digest, text(&s, "digest"));
    assert_eq!(digest.len(), 64);
    let wrong = "0".repeat(64);
    let rev = f.get(C).rev();
    let e = f
        .run(
            DECIDE,
            &[
                ("chantier", C),
                ("option", "validate"),
                ("digest", wrong.as_str()),
            ],
            &[],
        )
        .expect_err("a wrong digest is refused");
    assert_eq!(e.id(), "gesture_changed");
    assert_eq!(f.get(C).rev(), rev, "nothing written");
    f.run(
        DECIDE,
        &[
            ("chantier", C),
            ("option", "validate"),
            ("digest", digest.as_str()),
        ],
        &[],
    )
    .expect("the row's digest is accepted");
}

/// The input a client builds from a row: `expects` as given, `option` when non-empty, `project`.
fn recipe(row: &Value, sheet_digest: &str) -> Value {
    let Some(Value::Object(expects)) = get(row, "expects") else {
        panic!("expects: {row:?}")
    };
    let mut input = expects.clone();
    let option = text(row, "option");
    if !option.is_empty() {
        input.insert("option".into(), Value::Str(option));
    }
    if text(row, "action") == "validate" && !sheet_digest.is_empty() {
        input.insert("sheet_digest".into(), Value::Str(sheet_digest.into()));
    }
    Value::Object(input)
}

#[test]
fn every_row_input_conforms_to_its_descriptor() {
    let mut worlds = Vec::new();
    let (f, _) = world("vw-recipe-owed", &[]);
    worlds.push(f);
    for (tag, fields) in [("running", RUNNING), ("ended", ENDED)] {
        let (f, _) = world(&format!("vw-recipe-{tag}"), &[]);
        plant(&f, "s-7", 1, fields);
        worlds.push(f);
    }
    let (f, _) = world("vw-recipe-lost", &[]);
    plant(
        &f,
        "s-7",
        1,
        &[("lost", "1"), ("lost_why", "declared"), ("lost_at", "2000")],
    );
    worlds.push(f);
    let (f, _) = world("vw-recipe-submitted", &[]);
    f.put(C, &f.get(C).submit("planner", "s-1", 5).unwrap().next);
    worlds.push(f);
    worlds.push(finished("vw-recipe-merged", Some(ForgeState::Merged)));
    let mut checked = 0;
    for f in worlds {
        let all = Module::<anvil_sqlite::SqliteStore>::actions(&f.agents);
        let s = shown(&f);
        let sheet = text(&s, "sheet_digest");
        for key in ["actions", "other_actions"] {
            for r in list(&s, key) {
                // a disabled row is not offered: no call is built from it (e.g. no named session, no `id`)
                if matches!(get(r, "enabled"), Some(Value::Bool(false))) {
                    continue;
                }
                let name = text(r, "name");
                let d = all
                    .iter()
                    .find(|a| a.name == name)
                    .unwrap_or_else(|| panic!("no descriptor for {name}"));
                let mut input = fill_defaults(d, recipe(r, &sheet)).expect("an object");
                if let Schema::Object(props) = &d.input
                    && props.iter().any(|p| p.name == "project")
                    && let Value::Object(o) = &mut input
                {
                    o.insert("project".into(), Value::Str("p".into()));
                }
                conforms(&d.input, &input)
                    .unwrap_or_else(|e| panic!("{}: {e} in {input:?}", text(r, "action")));
                checked += 1;
            }
        }
    }
    assert!(checked >= 30, "{checked} rows checked");
}

#[test]
fn a_mistyped_member_does_not_conform() {
    let f = fx_builtin("vw-recipe-negative");
    let all = Module::<anvil_sqlite::SqliteStore>::actions(&f.agents);
    let by = |n: &str| all.iter().find(|a| a.name == n).unwrap().clone();
    let decide = by(DECIDE);
    let ok = val(
        &[
            ("chantier", "c"),
            ("option", "resume"),
            ("extend_cap", "true"),
        ],
        &[],
    );
    let ok = fill_defaults(&decide, ok).unwrap();
    conforms(&decide.input, &ok).expect("the text `true` conforms");
    let Value::Object(mut o) = ok else { panic!() };
    o.insert("extend_cap".into(), Value::Bool(true));
    assert!(
        conforms(&decide.input, &Value::Object(o)).is_err(),
        "extend_cap as a bool"
    );
    let settle = by(SETTLE_ACTION);
    for answer in ["release", "keep"] {
        conforms(
            &settle.input,
            &val(&[("chantier", "c"), ("answer", answer)], &[]),
        )
        .expect(answer);
    }
    assert!(
        conforms(
            &settle.input,
            &val(&[("chantier", "c"), ("answer", "maybe")], &[])
        )
        .is_err()
    );
}

#[test]
fn holder_running_after_read_resume_refused_phase_transition_refused_rev_and_history_unchanged() {
    let (f, _) = world("vw-live-after", &[]);
    plant(&f, "s-7", 1, ENDED);
    let s = shown(&f);
    let resume = row_named(&s, "actions", "resume");
    let before = f.get(C);
    // a launch lands after the read: a holder is Running
    f.put_field("session", "s-7", "state", "active");
    let input = recipe(&resume, "");
    let Value::Object(o) = input else { panic!() };
    let e = f
        .run_as(None, DECIDE, Value::Object(o))
        .expect_err("refused");
    assert_eq!(e.id(), "phase_transition_refused");
    let after = f.get(C);
    assert_eq!(
        (after.rev(), after.history.len()),
        (before.rev(), before.history.len())
    );
}

#[test]
fn second_tab_grew_rev_any_w_row_refused_rev_stale() {
    let (f, _) = world("vw-second-tab", &[]);
    plant(&f, "s-7", 1, RUNNING);
    let s = shown(&f);
    let abandon = row_named(&s, "actions", "abandon");
    // another tab moves the item
    let reopen = row_named(&s, "actions", "reopen-sheet");
    let go = recipe(&reopen, "");
    let Value::Object(mut o) = go else { panic!() };
    o.insert("cites".into(), Value::List(vec![]));
    f.run_as(None, REOPEN, Value::Object(o))
        .expect("the other tab wins");
    let e = f
        .run_as(None, ABANDON_ACTION, recipe(&abandon, ""))
        .expect_err("the first tab is stale");
    assert_eq!(e.id(), "rev_stale");
    assert_eq!(f.get(C).end, End::None);
}

#[test]
fn session_cap_filled_after_read_resume_accepted_then_launch_refused_session_cap_reached() {
    let (f, _) = world("vw-cap", &[]);
    plant(&f, "s-7", 1, ENDED);
    f.run_as(
        None,
        "agents.settings.session-limit",
        object([("n_sessions", Value::Int(1))]),
    )
    .unwrap();
    let s = shown(&f);
    let resume = row_named(&s, "actions", "resume");
    // another session of the work item fills the cap after the read
    plant(&f, "s-8", 5, RUNNING);
    let Value::Object(mut o) = recipe(&resume, "") else {
        panic!()
    };
    o.insert("cites".into(), Value::List(vec![]));
    f.run_as(None, DECIDE, Value::Object(o))
        .expect("the transition is accepted");
    let after = shown(&f);
    let b = get(&after, "blocking").expect("a refused launch leads");
    assert_eq!(text(b, "condition"), "launch_refused");
    assert_eq!(
        text(get(&after, "launch_refused").unwrap(), "id"),
        "session_cap_reached"
    );
}

#[test]
fn settle_rows_are_accepted_and_a_stale_question_gives_no_row() {
    let (f, _) = world("vw-settle", &[]);
    let mut rec = f.get(C);
    rec.end = End::Ended;
    f.put(C, &rec);
    let plant_question = |id: &str, stored: StoredStatus| {
        let ops = [ItemOp::Create {
            id: Some(id.into()),
            kind: ItemType::PendingDecision,
            title: "Cleanup of c".into(),
            recipient: Recipient::Pilot,
            origin_object: None,
            parent: None,
            due: None,
            on_behalf_of_user: false,
            options: vec![
                ("release".into(), "Release".into()),
                ("keep".into(), "Keep".into()),
            ],
        }];
        let ctx = f.ctx(None);
        let w = record(
            "chantier",
            &f.at("chantier", C),
            vec![("question", id.to_string())],
        );
        block_on(super::super::super::pilot::write(&ctx, &w, &ops))
            .unwrap()
            .unwrap();
        if stored == StoredStatus::Done {
            let done = [ItemOp::SetStatus {
                id: id.into(),
                to: stored,
            }];
            block_on(super::super::super::pilot::write(&ctx, &w, &done))
                .unwrap()
                .unwrap();
        }
    };
    plant_question("cl-c-1", StoredStatus::Active);
    let s = shown(&f);
    let ids = action_ids(&s, "other_actions");
    assert_eq!(ids[5..], ["settle_release", "settle_keep"]);
    let release = row_named(&s, "other_actions", "settle_release");
    let out = f
        .run_as(None, SETTLE_ACTION, recipe(&release, ""))
        .expect("the row's expects are accepted");
    assert_eq!(text(&out, "chantier"), C);
    // the question is closed: its rows leave, the cleanup row takes their place
    let s = shown(&f);
    assert_eq!(action_ids(&s, "other_actions")[5..], ["clean_up"]);
    plant_question("cl-c-2", StoredStatus::Done);
    let s = shown(&f);
    assert_eq!(action_ids(&s, "other_actions")[5..], ["clean_up"]);
    let clean = row_named(&s, "other_actions", "clean_up");
    let out = f
        .run_as(None, END_ACTION, recipe(&clean, ""))
        .expect("the row's expects are accepted");
    assert_eq!(text(&out, "chantier"), C);
}

// ---- T-9: golden samples (RG-217-30, 31, 32, 39) ----

#[allow(clippy::duplicate_mod)] // the pure builders are also included by the agents tests
#[path = "../../../agents/tests/view_common/mod.rs"]
mod view_common;

use anvil_agents::chantier::End as GEnd;
use anvil_agents::reconcile::Prereq;
use anvil_core::{decode, encode};
use view_common::{
    Scene, all_validated, at10_code_in_progress, at10_code_to_validate, at10_resumed_citing,
    at12_sheet_to_validate, decision_cite, ended_item, pin, prereq, s0, with_holder,
};

const NOW: u64 = view_common::NOW;

/// The view fields of one situation as `list` and `show` serve them (RG-217-1..3, 27).
fn view_half(s: &Scene) -> Value {
    let v = anvil_agents::view::view(&s.facts());
    let mut out = super::super::super::view_fields(&v);
    out.push(("attempt", Value::Int(i64::from(v.attempt))));
    if let Some(n) = super::super::super::pr_of(&s.rec.review) {
        out.push(("pr", Value::Int(n as i64)));
    }
    object(out)
}

/// The canonical text of a golden: both halves from one situation, one trailing newline.
fn golden_text(s: &Scene) -> String {
    let half = view_half(s);
    format!(
        "{}\n",
        encode(&object([("list", half.clone()), ("show", half)]))
    )
}

fn check(name: &str, committed: &str, s: &Scene) {
    assert_eq!(golden_text(s), committed, "{name}");
}

fn with_review(mut s: Scene, review: &str) -> Scene {
    s.rec.review = review.into();
    s
}

fn running(attempt: u32) -> anvil_agents::view::RecordFact {
    with_holder("s-7", Some(attempt), anvil_agents::view::Life::Running)
}

fn life(life: anvil_agents::view::Life) -> Scene {
    Scene::of(at10_code_in_progress()).records(vec![with_holder("s-7", Some(7), life)])
}

fn since(t: u64) -> Option<anvil_agents::view::Since> {
    Some(anvil_agents::view::Since { since: Some(t) })
}

fn prereq_scene(cause: Prereq) -> Scene {
    let mut s = Scene::of(at10_code_in_progress()).refused("story_blocked", false);
    s.prerequisites = vec![prereq("st-12", cause)];
    s
}

fn observed() -> Scene {
    let mut r = running(7);
    r.observation_since = Some(1_768_485_500_000);
    Scene::of(at10_code_in_progress()).records(vec![r])
}

fn limited() -> Scene {
    let mut s = s0();
    s.limit = Some(anvil_agents::view::LimitFact {
        until: 1_768_492_800_000,
        since: Some(1_768_480_500_000),
    });
    s
}

macro_rules! goldens {
    ($($test:ident: $file:literal => $scene:expr;)*) => {
        $(
            #[test]
            fn $test() {
                let committed = include_str!(concat!("../../tests/golden/chantier_view/", $file, ".json"));
                check($file, committed, &$scene);
            }
        )*

        /// Every committed file with its text, in the order of the table.
        fn committed() -> Vec<(&'static str, &'static str)> {
            vec![$(($file, include_str!(concat!("../../tests/golden/chantier_view/", $file, ".json")))),*]
        }
    };
}

goldens! {
    golden_01_working: "01_working" => {
        let mut r = running(7);
        r.started_at = Some(view_common::t(7) + 5_000);
        Scene::of(at10_code_in_progress()).records(vec![r])
    };
    golden_02_working_correcting: "02_working_correcting" => {
        let mut s = Scene::of(at10_resumed_citing(&[decision_cite("d-subsets")])).known(&["d-subsets"]);
        s.records = vec![with_holder("s-11", Some(8), anvil_agents::view::Life::Running)];
        s
    };
    golden_03_waiting_pilot_sheet: "03_waiting_pilot_sheet" => {
        Scene::of(at12_sheet_to_validate()).records(vec![with_holder("s-9", Some(1), anvil_agents::view::Life::Running)])
    };
    golden_04_rejection_unknown: "04_rejection_unknown" => {
        let mut s = Scene::of(at10_code_to_validate());
        s.rejections = anvil_agents::view::Rejections::Unknown { since: Some(view_common::t(8)) };
        s
    };
    golden_05_rejection_outstanding: "05_rejection_outstanding" => {
        Scene::of(at10_code_to_validate()).known(&["d-subsets"])
    };
    golden_06_launch_pending: "06_launch_pending" => Scene::of(at10_code_in_progress());
    golden_07_launch_refused_transient: "07_launch_refused_transient" =>
        Scene::of(at10_code_in_progress()).refused("copy_failed", true);
    golden_07b_launch_refused_quota: "07b_launch_refused_quota" =>
        Scene::of(at10_code_in_progress()).refused("quota_economy", true);
    golden_08_launch_refused_escalation: "08_launch_refused_escalation" =>
        Scene::of(at10_code_in_progress()).refused("escalation_exhausted", false);
    golden_09_launch_refused_terminal: "09_launch_refused_terminal" =>
        Scene::of(at10_code_in_progress()).refused("repo_not_trusted", false);
    golden_10_no_live_session: "10_no_live_session" => life(anvil_agents::view::Life::Ended);
    golden_11_session_lost: "11_session_lost" => {
        let mut r = with_holder("s-7", Some(7), anvil_agents::view::Life::Lost);
        r.lost_since = Some(1_768_480_800_000);
        Scene::of(at10_code_in_progress()).records(vec![r])
    };
    golden_12_limit_until: "12_limit_until" => limited();
    golden_13_observation_unavailable: "13_observation_unavailable" => observed();
    golden_15_request_open: "15_request_open" => {
        let mut s = Scene::of(all_validated()).pr(anvil_agents::view::PrState::Open);
        s.request_open = since(1_768_485_000_000);
        s
    };
    golden_16_delivery_failed: "16_delivery_failed" => {
        let mut s = s0();
        s.delivery_failed = Some(anvil_agents::view::Since { since: None });
        s
    };
    golden_17a_prerequisite_open: "17a_prerequisite_open" => prereq_scene(Prereq::Open);
    golden_17b_prerequisite_abandoned: "17b_prerequisite_abandoned" => prereq_scene(Prereq::Abandoned);
    golden_17c_prerequisite_not_started: "17c_prerequisite_not_started" => prereq_scene(Prereq::NotStarted);
    golden_18_law_changed_since_plan: "18_law_changed_since_plan" => {
        let mut s = s0();
        s.law_changed_since_plan = true;
        s
    };
    golden_19_pr_patch_changed: "19_pr_patch_changed" => {
        let mut s = Scene::of(all_validated()).pr(anvil_agents::view::PrState::Open);
        s.patch_changed = Some(anvil_agents::view::Since { since: None });
        s
    };
    golden_20_merged_outside: "20_merged_outside" =>
        with_review(Scene::of(all_validated()).pr(anvil_agents::view::PrState::Merged), REVIEW_AT);
    golden_20b_merged_outside_code: "20b_merged_outside_code" => s0().pr(anvil_agents::view::PrState::Merged);
    golden_21a_ended: "21a_ended" => Scene::of(ended_item());
    golden_21a2_ended_question_open: "21a2_ended_question_open" => {
        let mut s = Scene::of(ended_item());
        s.question_open = true;
        s
    };
    golden_21b_outside_cycle: "21b_outside_cycle" =>
        Scene::of(pin(at10_code_in_progress().finish(GEnd::OutsideCycle, "pilot", 2)));
    golden_21c_abandoned: "21c_abandoned" =>
        Scene::of(pin(at10_code_in_progress().finish(GEnd::Abandoned, "pilot", 2)));
    golden_22_nothing_raised: "22_nothing_raised" =>
        Scene::of(all_validated()).pr(anvil_agents::view::PrState::Open);
    golden_24a_pr_present: "24a_pr_present" =>
        with_review(Scene::of(all_validated()).pr(anvil_agents::view::PrState::Open), REVIEW_AT);
    golden_24b_pr_absent: "24b_pr_absent" =>
        with_review(Scene::of(all_validated()).pr(anvil_agents::view::PrState::Open), "");
    golden_t1_rejection_vs_lost: "t1_rejection_vs_lost" =>
        life(anvil_agents::view::Life::Lost).known(&["d-subsets"]);
    golden_t2_merged_waiting_observation: "t2_merged_waiting_observation" => {
        let mut r = running(7);
        r.observation_since = Some(NOW - 1000);
        Scene::of(at10_code_to_validate()).records(vec![r]).pr(anvil_agents::view::PrState::Merged)
    };
    golden_t3_lost_vs_pending: "t3_lost_vs_pending" =>
        Scene::of(at10_code_in_progress())
            .records(vec![with_holder("s-3", Some(3), anvil_agents::view::Life::Lost)]);
    golden_t4_limit_vs_working: "t4_limit_vs_working" => {
        let mut s = s0();
        s.limit = Some(anvil_agents::view::LimitFact { until: NOW + 1, since: None });
        s
    };
    golden_t5_refused_vs_prerequisite: "t5_refused_vs_prerequisite" => prereq_scene(Prereq::Open);
}

/// File 23 is read through the real `list`: a row that does not decode has no view field.
#[test]
fn golden_23_unreadable_row() {
    let (f, _) = world("gd-23", &[]);
    f.put_field("chantier", C, "phases", "{broken");
    let row = row_of(&f);
    let keys = [
        "attempt",
        "blocking",
        "last_transition",
        "actions",
        "other_actions",
        "pr",
    ];
    let present = keys
        .iter()
        .filter_map(|k| get(&row, k).map(|v| (*k, v.clone())));
    let got = format!("{}\n", encode(&object([("list", object(present))])));
    let committed = include_str!("../../tests/golden/chantier_view/23_unreadable_row.json");
    assert_eq!(got, committed);
    for k in VIEW_KEYS {
        assert!(!has(&row, k), "{k}");
    }
    assert_eq!(committed, "{\"list\":{\"attempt\":0}}\n");
}

fn file(name: &str) -> Value {
    let text = committed()
        .into_iter()
        .find(|(n, _)| *n == name)
        .unwrap_or_else(|| panic!("no golden {name}"))
        .1;
    decode(text.trim_end()).unwrap_or_else(|| panic!("{name} is canonical JSON"))
}

fn show_half(name: &str) -> Value {
    get(&file(name), "show").expect("a show half").clone()
}

fn ids_of(name: &str, k: &str) -> Vec<String> {
    action_ids(&show_half(name), k)
}

#[test]
fn every_golden_is_canonical_with_one_trailing_newline() {
    for (name, text) in committed() {
        let body = text
            .strip_suffix('\n')
            .unwrap_or_else(|| panic!("{name}: no newline"));
        assert!(!body.ends_with('\n'), "{name}: one newline only");
        let v = decode(body).unwrap_or_else(|| panic!("{name}: not JSON"));
        assert_eq!(encode(&v), body, "{name}: canonical");
    }
}

#[test]
fn list_and_show_halves_are_equal_in_every_golden() {
    // `23_unreadable_row` has no show half: `golden_23_unreadable_row` reads it
    let files = committed();
    assert_eq!(files.len(), 35);
    for (name, _) in files {
        let v = file(name);
        let show = get(&v, "show").unwrap_or_else(|| panic!("{name}: no show half"));
        assert_eq!(get(&v, "list"), Some(show), "{name}");
    }
}

#[test]
fn every_golden_conforms_to_the_declared_output_schema() {
    let f = fx_builtin("gd-schema");
    let show = show_descriptor(&f);
    let props = out_props(&show);
    for (name, _) in committed() {
        let v = file(name);
        for half in ["list", "show"] {
            let Some(Value::Object(members)) = get(&v, half) else {
                continue;
            };
            let declared: Vec<Property> = props
                .iter()
                .filter(|p| members.contains_key(&p.name))
                .cloned()
                .collect();
            assert_eq!(
                declared.len(),
                members.len(),
                "{name}.{half}: a member is not declared"
            );
            conforms(&Schema::Object(declared), &Value::Object(members.clone()))
                .unwrap_or_else(|e| panic!("{name}.{half}: {e}"));
        }
    }
}

#[test]
fn golden_24a_pr_33_present_and_24b_absent() {
    assert_eq!(
        get(&show_half("24a_pr_present"), "pr"),
        Some(&Value::Int(33))
    );
    assert_eq!(
        get(&show_half("20_merged_outside"), "pr"),
        Some(&Value::Int(33))
    );
    assert!(!has(&show_half("24b_pr_absent"), "pr"));
}

#[test]
fn golden_20_has_no_since_and_end_before_abandon() {
    let blocking = get(&show_half("20_merged_outside"), "blocking")
        .unwrap()
        .clone();
    assert_eq!(text(&blocking, "condition"), "merged_outside");
    assert!(!has(&blocking, "since"));
    for name in ["20_merged_outside", "20b_merged_outside_code"] {
        let ids = ids_of(name, "actions");
        let at = |id: &str| ids.iter().position(|x| x == id).unwrap();
        assert!(at("end") < at("abandon"), "{name}: {ids:?}");
    }
}

#[test]
fn golden_08_lists_resume_extend_cap() {
    let want = [
        "resume",
        "resume_extend_cap",
        "reopen-sheet",
        "reopen-da",
        "reopen-skeleton",
        "reopen-code",
        "amend",
        "abandon",
    ];
    assert_eq!(ids_of("08_launch_refused_escalation", "actions"), want);
    for name in [
        "07_launch_refused_transient",
        "09_launch_refused_terminal",
        "06_launch_pending",
    ] {
        assert!(
            !ids_of(name, "actions").contains(&"resume_extend_cap".into()),
            "{name}"
        );
    }
}

/// `rebind` needs the change read now, which no golden has.
#[test]
fn golden_19_lists_rebind_only_with_patch_changed() {
    let with = ids_of("19_pr_patch_changed", "actions");
    assert_eq!(
        with,
        [
            "reopen-sheet",
            "reopen-da",
            "reopen-skeleton",
            "reopen-code",
            "reopen-review",
            "amend",
            "abandon"
        ]
    );
    assert_eq!(
        text(
            get(&show_half("19_pr_patch_changed"), "blocking").unwrap(),
            "condition"
        ),
        "pr_patch_changed"
    );
    for (name, _) in committed() {
        if let Some(show) = get(&file(name), "show")
            && name != "19_pr_patch_changed"
        {
            assert!(
                !action_ids(show, "actions").contains(&"rebind".into()),
                "{name}"
            );
        }
    }
}

#[test]
fn golden_10_has_no_since() {
    let b = get(&show_half("10_no_live_session"), "blocking")
        .unwrap()
        .clone();
    assert_eq!(text(&b, "condition"), "no_live_session");
    assert!(!has(&b, "since"));
}

#[test]
fn golden_21a_has_its_five_other_actions_then_its_cleanup() {
    assert_eq!(
        ids_of("21a_ended", "other_actions"),
        [
            "stop",
            "declare_lost",
            "declare_ended",
            "reconcile_now",
            "resume",
            "clean_up"
        ]
    );
    assert_eq!(
        ids_of("21a2_ended_question_open", "other_actions"),
        [
            "stop",
            "declare_lost",
            "declare_ended",
            "reconcile_now",
            "resume",
            "settle_release",
            "settle_keep"
        ]
    );
    let resume = row_named(&show_half("21a_ended"), "other_actions", "resume");
    assert_eq!(text(&resume, "reason"), "work_item_final");
    assert!(ids_of("21a_ended", "actions").is_empty());
}
