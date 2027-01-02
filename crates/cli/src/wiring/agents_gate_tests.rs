//! ST-197 T-4, T-5: the submit gate reads tasks from the store; lock and zone are written by the
//! hand-over (RG-197-23, RG-197-26).

use std::cell::RefCell;
use std::rc::Rc;

use anvil_codegraph::rust::items::sha256_hex;
use anvil_core::{
    ApplyError, DeviceId, LocalChange, Position, RecordId, Report, Stamp, StoreError, Watermark,
    Write,
};

use super::super::{strongest_zone, zones};
use super::*;

const LAW: &str = include_str!("../../../ctdd/tests/laws/pricing.law");
const SPEC: &str = include_str!("../../../ctdd/tests/laws/pricing.spec");
const LAW_SHEET: &str = "**T-1 t**\n- Rules: REF-01\n- Files: crates/a/src/x.rs\n- Reuse: y\n";
/// The later sheet revision, citing RG-9-2; the commits hold `STALE_SHEET`, which does not.
const SKELETON_SHEET: &str = "**RG-9-1 x**\n**RG-9-2 y**\n**T-1 t**\n- Rules: RG-9-1, RG-9-2\n- Files: crates/a/src/x.rs\n- Reuse: y\n";
const TEST_FILE: &str = "crates/a/tests/t.rs";
const TEST: &str = "// CTDD: RG-9-2\n#[test]\nfn t1() {\n    assert_eq!(1, 1);\n}\n";
/// The manifest of the copy's tiny package (RG-252-6): a sealed test runs only in its package.
const MANIFEST: &str =
    "[package]\nname = \"a\"\nversion = \"0.0.0\"\nedition = \"2021\"\n\n[workspace]\n";
/// target/, Cargo.lock and *.log never make the copy dirty: the sealed test builds in it.
const GITIGNORE: &str = "target/\nCargo.lock\n*.log\n";
const OWN: &str = ".ctdd/stories/ST-9/zones.toml";
const STATE_FILE: &str = ".ctdd/stories/ST-9/state.json";

fn p(name: &str) -> String {
    anvil_agents::key::scoped("p", name)
}

/// Field `k` of the record `st-9` of `cat` in project `p`; `""` when absent.
fn of_story(f: &Fx, cat: &str, k: &str) -> String {
    f.field(cat, &p("st-9"), k)
}

impl Fx {
    /// `st-9` with `phase` in progress, the earlier phases validated, entries at `bases`.
    fn at_phase(&self, phase: &str, bases: &[(&str, &str)]) {
        let mut rec = self.get("st-9");
        let at = rec.phases.iter().position(|x| x.name == phase).unwrap();
        for (i, x) in rec.phases.iter_mut().enumerate() {
            x.state = match i.cmp(&at) {
                std::cmp::Ordering::Less => P::Validated,
                std::cmp::Ordering::Equal => P::InProgress,
                std::cmp::Ordering::Greater => P::Closed,
            };
        }
        for (name, base) in bases {
            let mut e = entry("submitted", name, "s-0");
            e.base = (*base).into();
            rec.history.push(e);
            rec.history.push(entry("validated", name, "pilot"));
        }
        self.put("st-9", &rec);
    }

    /// A session `id` in the copy of `st-9`, launched at `base`.
    fn copy_session(&self, id: &str, role: &str, phase: &str, base: &str) {
        self.keyed(id, "st-9", role, phase, 1);
        let copy = self.dir.join("copy").to_string_lossy().into_owned();
        self.put_field("session", id, "copy", &copy);
        self.put_field("session", id, "base", base);
    }

    fn copy_text(&self, file: &str) -> String {
        std::fs::read_to_string(self.dir.join("copy").join(file)).unwrap()
    }
}

/// `st-9` at `skeleton`, its session `s-3`, the laws in the copy: the submit seals them.
fn skeleton_ready(tag: &str) -> Fx {
    let f = fx_builtin(tag);
    f.sheet_repo(STD_X);
    f.sheet_doc(LAW_SHEET);
    f.write_copy(STATE_FILE, "{}\n");
    f.write_copy("laws/pricing.law", LAW);
    f.write_copy("laws/pricing.spec", SPEC);
    let head = f.commit_copy("skeleton");
    f.at_phase("skeleton", &[("sheet", COMMIT)]);
    f.copy_session("s-3", "skeleton", "skeleton", &head);
    f
}

fn law_lock() -> serde_json::Value {
    serde_json::json!({"tests": [], "files": [
        ["laws/pricing.law", sha256_hex(LAW.as_bytes())],
        ["laws/pricing.spec", sha256_hex(SPEC.as_bytes())],
    ]})
}

fn stored_lock(f: &Fx) -> serde_json::Value {
    let text = of_story(f, "story_lock", "lock");
    assert_ne!(text, "", "no story_lock record");
    serde_json::from_str(&text).unwrap()
}

/// Writes of the categories a hand-over touches.
fn handover_writes(f: &Fx) -> usize {
    let all = block_on(anvil_core::Store::writes_since(&f.store, Position::START))
        .unwrap()
        .unwrap();
    let ours = ["chantier", "story_lock", "story_plan", "push"];
    all.iter()
        .filter(|(_, w)| ours.contains(&w.record.category.as_str()))
        .count()
}

/// Records the categories of each batch.
struct Batches<'a> {
    inner: &'a anvil_sqlite::SqliteStore,
    seen: RefCell<Vec<Vec<String>>>,
}

impl anvil_core::Store for Batches<'_> {
    async fn device(&self) -> Result<DeviceId, StoreError> {
        self.inner.device().await
    }
    async fn reserve_stamp(&self, pt: u64) -> Result<Stamp, ApplyError> {
        self.inner.reserve_stamp(pt).await
    }
    async fn apply_local(&self, pt: u64, c: &[LocalChange]) -> Result<Vec<Write>, ApplyError> {
        let cats = c.iter().map(|x| x.record.category.clone()).collect();
        self.seen.borrow_mut().push(cats);
        self.inner.apply_local(pt, c).await
    }
    async fn apply(&self, batch: &[Write]) -> Result<Report, ApplyError> {
        let cats = batch.iter().map(|x| x.record.category.clone()).collect();
        self.seen.borrow_mut().push(cats);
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

/// An accepted submit of session `id`; returns the batches that wrote `category`.
fn batches_writing(f: &Fx, id: &str, category: &str) -> Vec<Vec<String>> {
    let now = f.get("st-9").attempt().to_string();
    f.put_field("session", id, "attempt", &now);
    f.put_field("session", id, "state", "active");
    let by = f.rec_of(id);
    let spy = Batches {
        inner: &f.store,
        seen: RefCell::default(),
    };
    let base = f.ctx(None);
    let ctx = Context {
        projects: base.projects,
        author: base.author,
        clock: &f.clock,
        store: ModuleStore::new(&spy, "agents", base.author, &f.clock),
        ai: None,
        principal: base.principal.clone(),
    };
    block_on(f.agents.submit_by(&by, "st-9", &ctx))
        .expect("ready")
        .expect("accepted");
    let seen = spy.seen.borrow();
    seen.iter()
        .filter(|b| b.iter().any(|c| c == category))
        .cloned()
        .collect()
}

/// The next submit fails at the hand-over: the work item moves between the two steps.
fn move_in_the_gap(f: &Rc<Fx>) {
    let g = f.clone();
    let done = std::cell::Cell::new(false);
    f.agents.set_seam(move |at| {
        if at == "prechecked" && !done.replace(true) {
            let mut rec = g.get("st-9");
            rec.history.push(entry("law_saved", "", "pilot"));
            g.put("st-9", &rec);
        }
    });
}

// ---- T-4: tasks ----

// CTDD: RG-197-10, RG-197-26
#[test]
fn the_tasks_of_the_store_gate_the_code_submit_not_the_state_json_of_the_commit() {
    let f = fx_builtin("gate-tasks");
    f.validated(STD_X, "light");
    f.code_session();
    // the state file is part of the launch base: it is not a change of this submit
    let rebase = |state: &str| {
        f.write_copy(STATE_FILE, state);
        let at = f.commit_copy("state");
        f.put_field("session", "s-2", "base", &at);
    };
    rebase(r#"{"tasks":{"T-1":{"status":"done"}}}"#);
    f.write_copy("crates/a/src/x.rs", "fn x() {}\n");
    f.commit_copy("code");
    f.task("T-1", "todo");
    let why = f.submit_as("s-2").unwrap_err();
    assert_eq!(why.id(), "precheck_failed");
    let m = why.message();
    assert!(m.contains("tasks_not_done story_task:T-1:0"), "{m}");
    rebase(r#"{"tasks":{"T-1":{"status":"todo"}}}"#);
    f.write_copy("crates/a/src/x.rs", "fn x() { 1; }\n");
    f.commit_copy("more code");
    f.task("T-1", "done");
    let out = f.submit_as("s-2").unwrap();
    assert_eq!(txt(&out, "state"), "to_validate");
}

// CTDD: RG-197-10: the tasks are read again under the lock
#[test]
fn a_task_reopened_or_added_during_the_prechecks_refuses_the_code_submit() {
    for (tag, id) in [("gate-gap-reopen", "T-1"), ("gate-gap-add", "T-2")] {
        let f = Rc::new(fx_builtin(tag));
        f.validated(STD_X, "light");
        f.code_session();
        f.write_copy("crates/a/src/x.rs", "fn x() {}\n");
        f.commit_copy("code");
        f.task("T-1", "done");
        let g = f.clone();
        f.agents.set_seam(move |at| {
            if at == "prechecked" {
                g.task(id, "in_progress");
            }
        });
        let before = handover_writes(&f);
        let why = f.submit_as("s-2").unwrap_err();
        assert_eq!(why.id(), "precheck_failed");
        let want = format!("tasks_not_done story_task:{id}:0");
        assert!(why.message().contains(&want), "{}", why.message());
        assert_eq!(handover_writes(&f), before, "nothing written");
    }
}

// CTDD: RG-197-10
#[test]
fn only_the_tasks_of_this_story_in_this_project_count() {
    let f = fx_builtin("gate-tasks-scope");
    f.validated(STD_X, "light");
    f.code_session();
    f.write_copy("crates/a/src/x.rs", "fn x() {}\n");
    f.commit_copy("code");
    f.task_of("q", "st-9", "T-1", "done");
    f.task_of("p", "st-8", "T-1", "done");
    let why = f.submit_as("s-2").unwrap_err();
    let m = why.message();
    assert!(m.contains("tasks_not_done story_task:*:0"), "{m}");
    f.task("T-1", "done");
    f.task_of("p", "st-8", "T-2", "todo");
    f.task_of("q", "st-9", "T-2", "todo");
    let out = f.submit_as("s-2").unwrap();
    assert_eq!(txt(&out, "state"), "to_validate");
}

// ---- T-4: zone ----

// CTDD: RG-197-23
#[test]
fn strongest_zone_is_the_strictest_of_the_named_files_and_empty_when_none_is_listed() {
    let toml = "Full = [\"f.rs\"]\nStd = [\"s.rs\"]\nGen = [\"g.rs\"]\n";
    let z = zones::parse(&[("zones.toml", toml)]).unwrap();
    for (files, want) in [
        (&["g.rs"][..], "gen"),
        (&["g.rs", "s.rs"], "std"),
        (&["s.rs", "f.rs", "g.rs"], "full"),
        // a file the story does not list is Full by omission
        (&["s.rs", "new.rs"], "full"),
        (&["new.rs"], ""),
        (&[], ""),
    ] {
        assert_eq!(strongest_zone(&strs(files), &z), want, "{files:?}");
    }
}

/// `st-9` at `sheet` with its own `zones.toml`, the sheet naming `x.rs` and `w.rs`.
fn sheet_ready(tag: &str, own: &str) -> Fx {
    let f = fx_builtin(tag);
    f.sheet_repo("Std = [\"crates/a/src/x.rs\"]\nGen = [\"crates/a/src/w.rs\"]\n");
    let two = SHEET.replace("crates/a/src/x.rs", "crates/a/src/x.rs, crates/a/src/w.rs");
    f.sheet_doc(&two);
    f.write_copy(OWN, own);
    f.commit_copy("zones");
    f
}

const BOTH_STD: &str = "Std = [\"crates/a/src/x.rs\", \"crates/a/src/w.rs\"]\n";

// CTDD: RG-197-23
#[test]
fn a_sheet_submit_stores_the_strongest_zone_of_the_storys_zones() {
    let x = "\"crates/a/src/x.rs\"";
    let w = "\"crates/a/src/w.rs\"";
    for (tag, own, want) in [
        ("std", BOTH_STD.to_string(), "std"),
        ("gen", format!("Gen = [{x}, {w}]\n"), "gen"),
        ("one-full", format!("Std = [{x}]\nFull = [{w}]\n"), "full"),
        ("unlisted", format!("Std = [{x}]\n"), "full"),
    ] {
        let f = sheet_ready(&format!("gate-zone-{tag}"), &own);
        f.submit_as("s-1").unwrap();
        assert_eq!(of_story(&f, "story_plan", "zone"), want, "{tag}");
    }
}

// CTDD: RG-197-23, RG-197-26
#[test]
fn a_refused_sheet_submit_writes_no_zone_and_an_accepted_one_writes_it_with_the_entry() {
    let f = Rc::new(sheet_ready("gate-zone-refused", BOTH_STD));
    f.sheet_doc("**T-1 bare**\n");
    assert_eq!(refused(f.submit_as("s-1")), "precheck_failed");
    assert_eq!(of_story(&f, "story_plan", "zone"), "");
    f.sheet_doc(SHEET);
    move_in_the_gap(&f);
    assert_eq!(refused(f.submit_as("s-1")), "phase_changed");
    assert_eq!(of_story(&f, "story_plan", "zone"), "");
    let batches = batches_writing(&f, "s-1", "story_plan");
    assert_eq!(batches.len(), 1);
    assert!(batches[0].iter().any(|c| c == "chantier"), "{batches:?}");
    assert_eq!(of_story(&f, "story_plan", "zone"), "std");
}

// CTDD: RG-197-23
#[test]
fn a_later_sheet_submit_updates_the_zone_and_keeps_the_plan() {
    let f = sheet_ready("gate-zone-later", BOTH_STD);
    f.put_field("story_plan", &p("st-9"), "effort", "high");
    f.submit_as("s-1").unwrap();
    assert_eq!(of_story(&f, "story_plan", "zone"), "std");
    let mut rec = f.get("st-9");
    rec.phases[0].state = P::InProgress;
    f.put("st-9", &rec);
    f.write_copy(OWN, "Full = [\"crates/a/src/x.rs\"]\n");
    f.commit_copy("full now");
    f.submit_as("s-1").unwrap();
    assert_eq!(of_story(&f, "story_plan", "zone"), "full");
    assert_eq!(of_story(&f, "story_plan", "effort"), "high");
}

// ---- T-5: lock ----

// CTDD: RG-197-11, RG-197-26
#[test]
fn an_accepted_skeleton_submit_writes_the_lock_with_the_entry_and_nothing_in_the_copy() {
    let f = skeleton_ready("gate-lock-ok");
    let batches = batches_writing(&f, "s-3", "story_lock");
    assert_eq!(batches.len(), 1, "one batch writes the lock");
    assert!(batches[0].iter().any(|c| c == "chantier"), "{batches:?}");
    assert_eq!(stored_lock(&f), law_lock());
    assert_eq!(of_story(&f, "story_lock", "project"), "p");
    assert_eq!(f.copy_text(STATE_FILE), "{}\n");
}

// CTDD: RG-197-26
#[test]
fn a_skeleton_submit_refused_at_the_hand_over_leaves_no_lock() {
    let f = Rc::new(skeleton_ready("gate-lock-refused"));
    move_in_the_gap(&f);
    assert_eq!(refused(f.submit_as("s-3")), "phase_changed");
    assert_eq!(of_story(&f, "story_lock", "lock"), "");
    assert_eq!(f.copy_text(STATE_FILE), "{}\n");
    f.submit_as("s-3").unwrap();
    assert_eq!(stored_lock(&f), law_lock());
}

// CTDD: RG-197-26
#[test]
fn a_replayed_skeleton_submit_writes_nothing_more() {
    let f = skeleton_ready("gate-lock-replay");
    f.submit_as("s-3").unwrap();
    assert_eq!(stored_lock(&f), law_lock());
    let before = handover_writes(&f);
    assert_eq!(refused(f.submit_as("s-3")), "phase_transition_refused");
    assert_eq!(handover_writes(&f), before);
}

// CTDD: RG-197-26: a cited rule with no tagged test gives an empty lock, the bounds still hold
#[test]
fn a_cited_rule_with_no_tagged_test_still_bounds_the_code_submit() {
    let f = fx_builtin("gate-untagged");
    f.sheet_repo(STD_X);
    f.sheet_doc(SKELETON_SHEET);
    f.write_copy(
        "crates/a/tests/t.rs",
        "#[test]\nfn t() {\n    assert_eq!(1, 1);\n}\n",
    );
    let base = f.commit_copy("skeleton");
    f.at_phase("code", &[("sheet", COMMIT), ("skeleton", &base)]);
    f.copy_session("s-4", "codeur", "code", &base);
    f.task("T-1", "done");
    f.write_copy("crates/a/src/x.rs", "fn x() {}\n");
    f.write_copy("crates/a/tests/t.rs", "#[test]\nfn t() {}\n");
    f.commit_copy("code");
    let why = f.submit_as("s-4").unwrap_err();
    assert_eq!(why.id(), "precheck_failed");
    let want = "file_outside crates/a/tests/t.rs:0";
    assert!(why.message().contains(want), "{}", why.message());
}

// CTDD: RG-197-26: nothing is sealed, so a malformed spec at the base does not matter
#[test]
fn a_story_that_cites_no_rule_keeps_the_glue_files_free() {
    let f = fx_builtin("gate-empty-lock");
    f.sheet_repo(STD_X);
    f.write_copy("laws/pricing.spec", "not a spec\n");
    f.sheet_doc(&LAW_SHEET.replace("- Rules: REF-01\n", "- Rules:\n"));
    let base = f.commit_copy("skeleton");
    f.at_phase("code", &[("sheet", COMMIT), ("skeleton", &base)]);
    f.copy_session("s-4", "codeur", "code", &base);
    f.task("T-1", "done");
    f.write_copy("crates/a/src/lib.rs", "mod x;\n");
    f.write_copy("crates/a/src/x.rs", "fn x() {}\n");
    f.commit_copy("code");
    let out = f.submit_as("s-4").unwrap();
    assert_eq!(txt(&out, "state"), "to_validate");
}

// CTDD: RG-197-11
#[test]
fn a_later_skeleton_that_cites_no_rule_empties_the_lock_record() {
    let f = skeleton_ready("gate-lock-emptied");
    plant_lock(&f, "old");
    f.sheet_doc(&LAW_SHEET.replace("- Rules: REF-01\n", "- Rules:\n"));
    f.submit_as("s-3").unwrap();
    assert_eq!(
        stored_lock(&f),
        serde_json::json!({"tests": [], "files": []})
    );
}

/// `st-9` at `code`, tasks done: a test tagged by a rule that only the sheet at the skeleton
/// base cites; the code session `s-2` launched at that base.
fn code_ready(tag: &str) -> Fx {
    let f = fx_builtin(tag);
    f.sheet_repo(STD_X);
    f.sheet_doc(SKELETON_SHEET);
    // a real tiny package: the sealed test really runs and passes at the head (RG-252-6)
    f.write_copy("crates/a/Cargo.toml", MANIFEST);
    f.write_copy("crates/a/src/lib.rs", "");
    f.write_copy(TEST_FILE, TEST);
    f.write_copy(".gitignore", GITIGNORE);
    let skeleton = f.commit_copy("skeleton");
    f.at_phase("code", &[("sheet", COMMIT), ("skeleton", &skeleton)]);
    f.copy_session("s-2", "codeur", "code", &skeleton);
    f.task("T-1", "done");
    f
}

fn plant_lock(f: &Fx, body_hash: &str) {
    let lock = serde_json::json!({
        "tests": [{"symbol": format!("{TEST_FILE}#t1"), "body_hash": body_hash}],
        "files": [],
    });
    f.put_field("story_lock", &p("st-9"), "lock", &lock.to_string());
    f.put_field("story_lock", &p("st-9"), "project", "p");
}

fn hash_of(src: &str) -> String {
    let index = anvil_codegraph::extract_rust(src);
    let t1 = index.symbols.iter().find(|s| s.symbol_id == "t1").unwrap();
    t1.body_hash.clone()
}

/// The code commit weakens the sealed test and drops its rule from the sheet; returns the test.
fn weaken(f: &Fx) -> String {
    let edited = TEST.replace("1, 1", "2, 2");
    f.write_copy(TEST_FILE, &edited);
    f.write_copy(".ctdd/stories/ST-9/01_story.md", SHEET);
    f.commit_copy("weaken");
    edited
}

fn assert_sealed_changed(f: &Fx) {
    let why = f.submit_as("s-2").unwrap_err();
    assert_eq!(why.id(), "precheck_failed");
    let m = why.message();
    assert!(m.contains("sealed_changed crates/a/tests/t.rs#t1:0"), "{m}");
}

// CTDD: RG-197-26
#[test]
fn a_test_changed_after_the_skeleton_is_refused_with_no_lock_record() {
    let f = code_ready("gate-code-norecord");
    weaken(&f);
    assert_sealed_changed(&f);
    assert_eq!(of_story(&f, "story_lock", "lock"), "");
}

// CTDD: RG-197-26
#[test]
fn a_lock_record_that_matches_the_weakened_test_changes_nothing() {
    let f = code_ready("gate-code-tampered");
    let edited = weaken(&f);
    plant_lock(&f, &hash_of(&edited));
    assert_sealed_changed(&f);
}

// CTDD: RG-197-26: the sealed test passes, so a code submit that ran it as red would refuse.
#[test]
fn an_untouched_sealed_test_passes_whatever_the_lock_record_says() {
    let f = code_ready("gate-code-ok");
    plant_lock(&f, "bogus");
    f.write_copy("crates/a/src/x.rs", "fn x() {}\n");
    f.commit_copy("code");
    let out = f.submit_as("s-2").unwrap();
    assert_eq!(txt(&out, "state"), "to_validate");
}

// ---- fail closed ----

fn assert_refused_and_nothing_written(f: &Fx, id: &str) {
    let before = handover_writes(f);
    assert_eq!(refused(f.submit_as(id)), "precheck_failed");
    assert_eq!(handover_writes(f), before);
}

// CTDD: RG-197-26
#[test]
fn a_skeleton_base_that_is_not_a_commit_of_the_copy_refuses_the_code_submit() {
    let f = code_ready("gate-closed-base");
    weaken(&f);
    let mut rec = f.get("st-9");
    for e in rec.history.iter_mut().filter(|e| e.phase == "skeleton") {
        e.base = "f".repeat(40);
    }
    f.put("st-9", &rec);
    assert_refused_and_nothing_written(&f, "s-2");
}

// CTDD: RG-197-26
#[test]
fn a_skeleton_submit_whose_head_tree_cannot_be_read_is_refused() {
    let f = skeleton_ready("gate-closed-head");
    let copy = f.dir.join("copy").to_string_lossy().into_owned();
    f.agents.repo.set_head(&copy, &"f".repeat(40));
    assert_refused_and_nothing_written(&f, "s-3");
    assert_eq!(of_story(&f, "story_lock", "lock"), "");
}

// CTDD: RG-197-26: readable and no test tagged by a cited rule is no refusal.
#[test]
fn a_readable_skeleton_base_with_no_tagged_test_passes_the_code_submit() {
    let f = fx_builtin("gate-closed-untagged");
    f.sheet_repo(STD_X);
    f.sheet_doc(SKELETON_SHEET);
    f.write_copy(TEST_FILE, "#[test]\nfn t1() {}\n");
    let skeleton = f.commit_copy("skeleton");
    f.at_phase("code", &[("sheet", COMMIT), ("skeleton", &skeleton)]);
    f.copy_session("s-2", "codeur", "code", &skeleton);
    f.task("T-1", "done");
    f.write_copy("crates/a/src/x.rs", "fn x() {}\n");
    f.commit_copy("code");
    let out = f.submit_as("s-2").unwrap();
    assert_eq!(txt(&out, "state"), "to_validate");
}

// ---- ST-197 T-11: the prechecks and the submission digest read the revisions ----

/// `sha256(COMMIT "\n" docs)`, `docs` the sha256 of `kind \0 sha256(text) \0` per latest revision.
const D_SHEET: &str = "3b3ae202488c9a59b47d6e42a613d28c7d543628a91dd827325a1e465da3685b";
/// The same with a `da` revision `no findings\n`.
const D_DA: &str = "67af0d18f4a8bed008721aaae5dd5d23dae9f285e447cb41a8e85144ada63772";
/// The same with a `da` revision `one finding\n`.
const D_DA2: &str = "f08446e53dad950bf6d0946660c3b863584c8e90ac44a5f2d883288d2a72dca3";

fn submitted_digest(f: &Fx) -> String {
    let rec = f.get("st-9");
    let e = rec.history.iter().rev().find(|e| e.kind == "submitted");
    e.expect("a submitted entry").digest.clone()
}

/// The digest `show` gives, checked equal to the one of `list`.
fn shown_digest(f: &Fx) -> String {
    let shown = f.run(SHOW, &[("chantier", "st-9")], &[]).unwrap();
    let all = f.run("agents.chantier.list", &[], &[]).unwrap();
    let Value::Object(o) = &all else { panic!() };
    let Some(Value::List(rows)) = o.get("chantiers") else {
        panic!("{all:?}")
    };
    let row = rows.iter().find(|r| txt(r, "chantier") == "st-9").unwrap();
    assert_eq!(txt(row, "digest"), txt(&shown, "digest"), "list and show");
    txt(&shown, "digest")
}

fn validate_with(f: &Fx, digest: &str) -> Result<Value, ActionError> {
    let kv = [
        ("chantier", "st-9"),
        ("option", "validate"),
        ("digest", digest),
    ];
    f.run(DECIDE, &kv, &[])
}

/// `st-9` at `phase` (`da` or `review`) with its sheet revision, session `s-9` in the copy.
fn doc_phase(tag: &str, phase: &str, role: &str) -> Fx {
    let f = fx_builtin(tag);
    f.sheet_repo(STD_X);
    f.at_phase(phase, &[("sheet", COMMIT)]);
    f.copy_session("s-9", role, phase, COMMIT);
    f
}

// CTDD: RG-252-11
#[test]
fn a_sheet_that_works_alone_and_cites_no_rule_is_refused_at_its_hand_over() {
    // the forms are there but unreadable: no `**T-<k>` line, so no rule would ever be sealed
    let f = fx_builtin("sheet-unread");
    f.sheet_repo(STD_X);
    f.sheet_doc("## Rules\nRG-9-1 x\n## Tasks\nT-1 y, rules RG-9-1\n");
    let mut rec = f.get("st-9");
    rec.intent = "Run the cycle alone".into();
    f.put("st-9", &rec);
    let e = f.submit_as("s-1").expect_err("a sheet nobody can read");
    assert_eq!(e.id(), "precheck_failed");
    for part in ["no_rule_cited", "**RG-9-<m>", "**T-<k>", "- Rules:"] {
        assert!(e.message().contains(part), "{part}: {}", e.message());
    }
    assert_eq!(
        f.get("st-9").history.len(),
        rec.history.len(),
        "nothing moved"
    );
    // without an intention nor a delegation, as before
    let f = fx_builtin("sheet-unread-before");
    f.sheet_repo(STD_X);
    f.sheet_doc("## Rules\nRG-9-1 x\n## Tasks\nT-1 y, rules RG-9-1\n");
    f.submit_as("s-1").expect("accepted as before");
}

// CTDD: RG-197-20
#[test]
fn the_sheet_submission_digest_binds_the_head_and_the_sheet_revision() {
    let f = fx_builtin("doc-digest-sheet");
    f.sheet_repo(STD_X);
    f.submit_as("s-1").unwrap();
    assert_eq!(submitted_digest(&f), D_SHEET);
    assert_eq!(shown_digest(&f), D_SHEET);
    validate_with(&f, D_SHEET).unwrap();
    assert_eq!(f.get("st-9").phases[0].state, P::Validated);
}

// CTDD: RG-197-20
#[test]
fn a_da_submission_digest_binds_the_sheet_and_the_da_revision() {
    let f = doc_phase("doc-digest-da", "da", "devil-advocate");
    f.doc("da", "no findings\n");
    f.submit_as("s-9").unwrap();
    assert_eq!(submitted_digest(&f), D_DA);
    assert_eq!(shown_digest(&f), D_DA);
    validate_with(&f, D_DA).unwrap();
    assert_eq!(f.get("st-9").phases[1].state, P::Validated);
}

// CTDD: RG-197-20
#[test]
fn after_a_resume_and_a_new_revision_the_old_digest_is_refused() {
    let f = doc_phase("doc-digest-resume", "da", "devil-advocate");
    f.doc("da", "no findings\n");
    f.submit_as("s-9").unwrap();
    f.run(DECIDE, &[("chantier", "st-9"), ("option", "resume")], &[])
        .unwrap();
    f.doc("da", "one finding\n");
    f.submit_as("s-9").unwrap();
    assert_eq!(submitted_digest(&f), D_DA2);
    assert_eq!(refused(validate_with(&f, D_DA)), "gesture_changed");
    assert_eq!(f.get("st-9").phases[1].state, P::ToValidate);
    validate_with(&f, D_DA2).unwrap();
}

// CTDD: RG-197-3, RG-197-20
#[test]
fn a_revision_landing_after_the_prechecks_is_doc_changed_by_its_first_kind() {
    for (tag, landing, want) in [
        ("sheet", &["sheet"][..], "sheet"),
        ("da", &["da"][..], "da"),
        ("review", &["review"][..], "review"),
        ("both", &["da", "sheet"][..], "sheet"),
    ] {
        let f = Rc::new(doc_phase(&format!("doc-gap-{tag}"), "da", "devil-advocate"));
        f.doc("da", "no findings\n");
        let g = f.clone();
        f.agents.set_seam(move |at| {
            if at == "prechecked" {
                for kind in landing {
                    g.doc(kind, "later\n");
                }
            }
        });
        let before = handover_writes(&f);
        let why = f.submit_as("s-9").unwrap_err();
        assert_eq!(why.id(), "doc_changed", "{tag}");
        let Some(data) = why.data() else {
            panic!("{why:?}")
        };
        assert_eq!(txt(data, "field"), want, "{tag}");
        assert_eq!(handover_writes(&f), before, "no entry, no push: {tag}");
    }
}

// CTDD: RG-197-20
#[test]
fn a_da_or_review_hand_over_with_no_revision_of_its_kind_is_refused() {
    for (phase, role) in [("da", "devil-advocate"), ("review", "reviewer")] {
        let f = doc_phase(&format!("doc-missing-{phase}"), phase, role);
        let before = handover_writes(&f);
        let why = f.submit_as("s-9").unwrap_err();
        assert_eq!(why.id(), "precheck_failed", "{phase}");
        let want = format!("document_missing {phase}:0");
        assert!(why.message().contains(&want), "{}", why.message());
        assert_eq!(handover_writes(&f), before, "{phase}");
        f.doc(phase, "no findings\n");
        assert_eq!(txt(&f.submit_as("s-9").unwrap(), "state"), "to_validate");
    }
}

// CTDD: RG-197-10
#[test]
fn with_no_sheet_revision_the_sheet_skeleton_and_code_submits_are_sheet_missing() {
    let phases = [
        ("sheet", "planner"),
        ("skeleton", "skeleton"),
        ("code", "codeur"),
    ];
    for (n, (phase, role)) in phases.into_iter().enumerate() {
        let f = fx_builtin(&format!("doc-nosheet-{phase}"));
        f.bare_repo(STD_X);
        // a complete sheet in the commit is not a sheet
        f.write_copy(".ctdd/stories/ST-9/01_story.md", SHEET);
        let base = f.commit_copy("sheet in the commit");
        let bases = [("sheet", base.as_str()), ("skeleton", base.as_str())];
        f.at_phase(phase, &bases[..n.min(2)]);
        f.copy_session("s-9", role, phase, &base);
        f.task("T-1", "done");
        let why = f.submit_as("s-9").unwrap_err();
        assert_eq!(why.id(), "precheck_failed", "{phase}");
        assert!(why.message().contains("sheet_missing"), "{}", why.message());
    }
}

// CTDD: RG-197-12
#[test]
fn a_cycle_document_committed_in_the_own_story_folder_refuses_the_sheet_submit() {
    let f = fx_builtin("doc-repo-sheet");
    f.sheet_repo(STD_X);
    f.write_copy(".ctdd/stories/ST-9/02_specs.md", "x\n");
    f.commit_copy("a cycle document");
    let why = f.submit_as("s-1").unwrap_err();
    assert_eq!(why.id(), "precheck_failed");
    let want = "cycle_doc_in_repo .ctdd/stories/ST-9/02_specs.md:0";
    assert!(why.message().contains(want), "{}", why.message());
}

// CTDD: RG-197-12
#[test]
fn zones_mutants_and_another_storys_folder_pass_the_sheet_submit() {
    let f = fx_builtin("doc-repo-exempt");
    f.sheet_repo(STD_X);
    f.write_copy(OWN, STD_X);
    f.write_copy(".ctdd/stories/ST-9/mutants_equivalents.toml", "\n");
    f.write_copy(".ctdd/stories/ST-8/01_story.md", "x\n");
    f.commit_copy("hand-edited files");
    assert_eq!(txt(&f.submit_as("s-1").unwrap(), "state"), "to_validate");
}

// CTDD: RG-197-12
#[test]
fn at_code_the_own_folder_is_cycle_doc_in_repo_and_another_folder_file_not_planned() {
    let f = fx_builtin("doc-repo-code");
    f.validated(STD_X, "light");
    f.code_session();
    f.task("T-1", "done");
    f.write_copy(".ctdd/stories/ST-9/01_story.md", "edited\n");
    f.write_copy(OWN, STD_X);
    f.write_copy(".ctdd/stories/ST-8/notes.md", "x\n");
    f.commit_copy("code");
    let why = f.submit_as("s-2").unwrap_err();
    assert_eq!(why.id(), "precheck_failed");
    let m = why.message();
    let own = "cycle_doc_in_repo .ctdd/stories/ST-9/01_story.md:0";
    assert!(m.contains(own), "{m}");
    let other = "file_not_planned .ctdd/stories/ST-8/notes.md:0";
    assert!(m.contains(other), "{m}");
    assert!(!m.contains("zones.toml"), "{m}");
}

// CTDD: RG-197-12
#[test]
fn an_empty_or_a_deleted_cycle_document_is_found_at_the_sheet_submit() {
    let f = fx_builtin("doc-repo-empty");
    f.sheet_repo(STD_X);
    f.write_copy(".ctdd/stories/ST-9/02_specs.md", "");
    std::fs::remove_file(f.dir.join("copy/.ctdd/stories/ST-9/01_story.md")).unwrap();
    f.commit_copy("one empty, one deleted");
    let why = f.submit_as("s-1").unwrap_err();
    for file in ["01_story.md", "02_specs.md"] {
        let want = format!("cycle_doc_in_repo .ctdd/stories/ST-9/{file}:0");
        assert!(why.message().contains(&want), "{}", why.message());
    }
}

#[test]
fn a_file_deleted_outside_the_plan_is_file_not_planned_at_the_code_submit() {
    let f = fx_builtin("gate-deleted");
    f.validated(STD_X, "light");
    f.code_session();
    f.task("T-1", "done");
    let other = "crates/b/src/y.rs";
    f.write_copy(other, "fn y() {}\n");
    let base = f.commit_copy("another crate");
    f.put_field("session", "s-2", "base", &base);
    f.write_copy("crates/a/src/x.rs", "fn x() {}\n");
    std::fs::remove_file(f.dir.join("copy").join(other)).unwrap();
    f.commit_copy("code");
    let why = f.submit_as("s-2").unwrap_err();
    assert_eq!(why.id(), "precheck_failed");
    let want = format!("file_not_planned {other}:0");
    assert!(why.message().contains(&want), "{}", why.message());
}

/// The coder asks the pilot (verdict `pilot`): a file out of the plan is shown as a warning and
/// the phase waits for the pilot; without the verdict it stays a refusal.
#[test]
fn a_file_out_of_the_plan_is_a_warning_when_the_coder_asks_the_pilot() {
    let f = fx_builtin("gate-asks-pilot");
    f.validated(
        "Std = [\"crates/a/src/x.rs\", \"crates/a/src/y.rs\"]\n",
        "light",
    );
    f.code_session();
    f.task("T-1", "done");
    f.write_copy("crates/a/src/x.rs", "fn x() {}\n");
    f.write_copy("crates/a/src/y.rs", "fn y() {}\n");
    f.commit_copy("code");
    assert_eq!(refused(f.submit_as("s-2")), "precheck_failed");
    let said = |note: &str| {
        let (by, ctx) = (f.rec_of("s-2"), f.ctx(None));
        let sent = f.agents.submit_said_by(&by, "st-9", "pilot", note, &ctx);
        block_on(sent).expect("ready")
    };
    // the other prechecks still refuse
    f.task("T-1", "in_progress");
    assert_eq!(refused(said("y.rs is the route")), "precheck_failed");
    f.task("T-1", "done");
    // a critical file in a light cycle is still refused
    f.write_copy("crates/b/src/z.rs", "fn z() {}\n");
    f.commit_copy("critical");
    assert_eq!(refused(said("z.rs too")), "precheck_failed");
    std::fs::remove_file(f.dir.join("copy/crates/b/src/z.rs")).unwrap();
    f.commit_copy("critical out");
    said("y.rs is the route").expect("handed to the pilot");
    let rec = f.get("st-9");
    let code = rec.phases.iter().find(|p| p.name == "code").unwrap();
    assert_eq!(code.state, P::ToValidate);
    let last = rec.history.last().unwrap();
    assert_eq!(last.warnings, ["file_not_planned crates/a/src/y.rs:0"]);
}

/// Validates the waiting phase with the digest `show` gives.
fn approve(f: &Fx) {
    let digest = shown_digest(f);
    let mut kv = vec![
        ("chantier", "st-9"),
        ("option", "validate"),
        ("digest", digest.as_str()),
    ];
    if f.get("st-9").phases[0].state == P::ToValidate {
        kv.push(("cycle", "full"));
    }
    f.run(DECIDE, &kv, &[]).unwrap();
}

// CTDD: RG-197-26: no history written by hand, only submits and decisions
#[test]
fn the_lock_binds_the_code_phase_reached_by_real_hand_overs() {
    let f = fx_builtin("gate-real");
    f.sheet_repo(STD_X);
    f.sheet_doc(LAW_SHEET);
    f.write_copy("laws/pricing.law", LAW);
    f.write_copy("laws/pricing.spec", SPEC);
    // the laws were there before the story
    let base = f.commit_copy("laws");
    f.put_field("session", "s-1", "base", &base);
    f.submit_as("s-1").unwrap();
    approve(&f);
    f.copy_session("s-5", "devil-advocate", "da", &base);
    f.doc("da", "no findings\n");
    f.submit_as("s-5").unwrap();
    approve(&f);
    f.copy_session("s-6", "skeleton", "skeleton", &base);
    f.write_copy("crates/a/src/x.rs", "fn x() {}\n");
    let skeleton = f.commit_copy("skeleton");
    f.submit_as("s-6").unwrap();
    approve(&f);
    f.copy_session("s-7", "codeur", "code", &skeleton);
    f.task("T-1", "done");
    f.write_copy("laws/pricing.law", &format!("{LAW}\n"));
    f.commit_copy("a sealed law changed");
    let why = f.submit_as("s-7").unwrap_err();
    assert_eq!(why.id(), "precheck_failed");
    let want = "law_locked laws/pricing.law:0";
    assert!(why.message().contains(want), "{}", why.message());
}

// CTDD: RG-197-20: a document of an earlier attempt is not handed over again
#[test]
fn a_review_or_da_done_again_needs_a_new_revision() {
    for (phase, role) in [("da", "devil-advocate"), ("review", "reviewer")] {
        let f = doc_phase(&format!("doc-again-{phase}"), phase, role);
        f.doc(phase, "no findings\n");
        f.submit_as("s-9").unwrap();
        f.run(DECIDE, &[("chantier", "st-9"), ("option", "resume")], &[])
            .unwrap();
        let why = f.submit_as("s-9").unwrap_err();
        let want = format!("document_missing {phase}:0");
        assert!(why.message().contains(&want), "{}", why.message());
        f.doc(phase, "no findings\n");
        f.submit_as("s-9").unwrap();
    }
}

// CTDD: RG-197-20
#[test]
fn a_da_or_review_whose_head_cannot_be_read_is_refused() {
    for (phase, role) in [("da", "devil-advocate"), ("review", "reviewer")] {
        let f = doc_phase(&format!("doc-nohead-{phase}"), phase, role);
        f.doc(phase, "no findings\n");
        f.put_field("session", "s-9", "copy", "/nowhere");
        let before = handover_writes(&f);
        assert_eq!(refused(f.submit_as("s-9")), "precheck_failed", "{phase}");
        assert_eq!(handover_writes(&f), before, "{phase}");
    }
}

// CTDD: RG-197-26: back to the sheet, then Light: the lock of the dropped skeleton is gone
#[test]
fn a_cycle_with_no_skeleton_any_more_has_no_lock() {
    let f = code_ready("gate-dropped");
    let mut rec = f.get("st-9");
    rec.phases
        .retain(|p| !matches!(p.name.as_str(), "da" | "skeleton"));
    f.put("st-9", &rec);
    weaken(&f);
    // the cycle document `weaken` commits is refused on its own account
    std::fs::remove_file(f.dir.join("copy/.ctdd/stories/ST-9/01_story.md")).unwrap();
    git(
        &f.dir.join("copy"),
        &["checkout", "-q", "HEAD~1", "--", ".ctdd"],
    );
    f.commit_copy("no cycle document");
    let out = f.submit_as("s-2").unwrap();
    assert_eq!(txt(&out, "state"), "to_validate");
}

// CTDD: RG-197-26: fail closed
#[test]
fn a_skeleton_handed_over_with_no_commit_refuses_the_code_submit() {
    let f = code_ready("gate-no-commit");
    let mut rec = f.get("st-9");
    for e in rec.history.iter_mut().filter(|e| e.phase == "skeleton") {
        e.base = String::new();
    }
    f.put("st-9", &rec);
    f.write_copy("crates/a/src/x.rs", "fn x() {}\n");
    f.commit_copy("code");
    assert_refused_and_nothing_written(&f, "s-2");
}

// ---- ST-208 T-17a: the change a submission records ----

/// `code_ready` with its code on a branch, `main` left where it is: the copy, `main`, the head.
fn code_on_a_branch(tag: &str) -> (Fx, std::path::PathBuf, String, String) {
    let f = code_ready(tag);
    let copy = f.dir.join("copy");
    let main = rev(&copy);
    git(&copy, &["switch", "-q", "-c", "work"]);
    f.write_copy("crates/a/src/x.rs", "fn x() {}\n");
    let head = f.commit_copy("code");
    (f, copy, main, head)
}

fn last_change(f: &Fx) -> (String, Option<anvil_agents::change::Change>) {
    let rec = f.get("st-9");
    let e = rec.history.iter().rev().find(|e| e.kind == "submitted");
    let e = e.expect("a submission");
    (e.head.clone(), e.change.clone())
}

// CTDD: RG-208-22
#[test]
fn a_submission_records_the_change_its_head_brings_to_main() {
    let (f, copy, main, head) = code_on_a_branch("change-submit");
    f.submit_as("s-2").unwrap();
    let (at, change) = last_change(&f);
    let change = change.expect("a change");
    assert_eq!((at, &change.merge_base), (head.clone(), &main));
    let read = super::super::change::read_change(&copy, &main, &head).unwrap();
    assert_eq!(change.target, "main");
    let target = change.target.clone();
    assert_eq!(change, anvil_agents::change::Change { target, ..read });
}

// CTDD: ST-208 T-a: with a pull request, what counts is the branch it merges into
#[test]
fn a_submission_with_a_pull_request_records_what_it_brings_to_its_target() {
    use anvil_core::ForgeState::Open;
    let (f, copy, main, first) = code_on_a_branch("change-release");
    f.write_copy("crates/a/src/x.rs", "fn x() {}\nfn z() {}\n");
    let head = f.commit_copy("code, again");
    let bare = f.dir.join("origin.git");
    let to = bare.to_str().unwrap();
    git(&f.dir, &["init", "-q", "--bare", to]);
    let url = "https://github.com/acme/app.git";
    git(&copy, &["remote", "add", "origin", url]);
    git(&copy, &["config", &format!("url.{to}.insteadOf"), url]);
    let refs = [
        format!("{main}:refs/heads/main"),
        format!("{first}:refs/heads/release"),
    ];
    git(&copy, &["push", "-q", "origin", &refs[0], &refs[1]]);
    let mut rec = f.get("st-9");
    rec.review = "acme/app#7".into();
    f.put("st-9", &rec);

    let before = handover_writes(&f);
    f.forge.fail_next(anvil_core::PortError::Unreachable);
    assert_eq!(f.submit_as("s-2").unwrap_err().id(), "precheck_failed");
    f.pull("acme/app#7", Open, None);
    assert_eq!(f.submit_as("s-2").unwrap_err().id(), "precheck_failed");
    f.pull("acme/app#7", Open, Some("nowhere"));
    assert_eq!(f.submit_as("s-2").unwrap_err().id(), "precheck_failed");
    assert_eq!(handover_writes(&f), before, "nothing written");

    f.pull("acme/app#7", Open, Some("release"));
    f.submit_as("s-2").unwrap();
    let (at, change) = last_change(&f);
    let change = change.expect("a change");
    assert_eq!((at, change.target.as_str()), (head.clone(), "release"));
    assert_eq!(change.merge_base, first);
    let read = |t: &str| super::super::change::read_change(&copy, t, &head).unwrap();
    assert_eq!(change.patch, read(&first).patch);
    assert_ne!(change.patch, read(&main).patch);
}

// CTDD: RG-208-21: a commit that lands after the prechecks is not what was submitted
#[test]
fn the_change_recorded_is_the_one_the_prechecks_saw() {
    let (f, copy, main, head) = code_on_a_branch("change-gap");
    let f = Rc::new(f);
    let g = f.clone();
    f.agents.set_seam(move |at| {
        if at == "prechecked" {
            g.write_copy("crates/a/src/x.rs", "fn unchecked() {}\n");
            g.commit_copy("too late");
        }
    });
    f.submit_as("s-2").unwrap();
    assert_ne!(rev(&copy), head, "a commit did land");
    let mut read = super::super::change::read_change(&copy, &main, &head).unwrap();
    read.target = "main".into();
    assert_eq!(last_change(&f), (head, Some(read)));
}

// CTDD: RG-208-22, O-13
#[test]
fn a_change_that_cannot_be_read_refuses_the_submission() {
    let (f, copy, ..) = code_on_a_branch("change-unreadable");
    git(&copy, &["branch", "-m", "main", "trunk"]);
    let before = handover_writes(&f);
    let why = f.submit_as("s-2").unwrap_err();
    assert_eq!(why.id(), "precheck_failed");
    let m = why.message();
    assert!(m.contains("the change identity cannot be read"), "{m}");
    assert_eq!(handover_writes(&f), before, "nothing written");
}
