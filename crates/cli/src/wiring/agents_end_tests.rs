//! Store-level tests of the end and the cleanup (ST-39 T-7; matrix rows 36 to 39, 41 to 49, 51 to
//! 68, 73; PROP-ST39-2 to 5). Ports are simulators; real git is in
//! `crates/cli/tests/agents_chantier.rs`.

use anvil_agents::adapters::docker::Docker;
use anvil_agents::chantier::{Alert, End};
use anvil_core::{Author, ForgeKind, ForgeObject, ForgeState, Module, PortError, check_pilot};

use super::super::chantier::tests::{Fx, fx, refused, txt};
use super::*;
use crate::store::block_on;

const REVIEW_AT: &str = "acme/app#7";

fn int_of(v: &Value, k: &str) -> i64 {
    let Value::Object(o) = v else {
        panic!("object")
    };
    match o.get(k) {
        Some(Value::Int(n)) => *n,
        other => panic!("{k}: {other:?}"),
    }
}

fn list_of(v: &Value, k: &str) -> Vec<String> {
    let Value::Object(o) = v else {
        panic!("object")
    };
    let Some(Value::List(items)) = o.get(k) else {
        panic!("{k}")
    };
    items
        .iter()
        .map(|i| match i {
            Value::Str(s) => s.clone(),
            other => format!("{other:?}"),
        })
        .collect()
}

fn review(state: ForgeState, head: &str) -> ForgeObject {
    ForgeObject {
        state,
        version: 1,
        head: Some(head.into()),
        base: None,
        passed: false,
    }
}

impl Fx {
    /// `c` with every phase validated and its review given, merged at head `h1`.
    fn merged(&self, c: &str) {
        self.up_to(c, 6);
        let kv = [("chantier", c), ("locator", REVIEW_AT)];
        self.run("agents.chantier.review", &kv, &[]).unwrap();
        self.agents.repo.add("/r", "main", "h0");
        self.merged_as_validated(c);
    }

    fn end(&self, c: &str) -> Result<Value, ActionError> {
        self.run(END, &[("chantier", c)], &[])
    }

    fn settle(&self, c: &str, answer: &str) -> Result<Value, ActionError> {
        self.run(SETTLE, &[("chantier", c), ("answer", answer)], &[])
    }

    /// A session record of `c` in `state` (`tool_ref` empty: a launch that crashed).
    fn session_in(&self, id: &str, c: &str, copy: &str, state: &str, tool_ref: &str) {
        for (k, v) in [
            ("chantier", c),
            ("repo", &self.repo_of(c)),
            ("role", "reviewer"),
            ("copy", copy),
            ("state", state),
            ("tool_ref", tool_ref),
        ] {
            self.put_field("session", id, k, v);
        }
        let dir = self.dir.join("sessions").join(id);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("mcp.json"), "{}").unwrap();
    }

    /// A copy of `c`: a worktree of `/r` at `head`, `bytes` of files, a stopped session.
    fn copy(&self, c: &str, id: &str, head: &str, bytes: usize) -> String {
        let data = self.dir.to_string_lossy();
        let path =
            std::path::PathBuf::from(anvil_agents::session::scoped_copy_path(&data, "p", c, id));
        std::fs::create_dir_all(&path).unwrap();
        std::fs::write(path.join("f"), vec![b'x'; bytes]).unwrap();
        let p = path.display().to_string();
        self.agents.repo.add(&p, "main", head);
        block_on(self.agents.repo.worktree_add("/r", &p, "b"))
            .unwrap()
            .unwrap();
        self.session_in(id, c, &p, "stopped", "fk");
        p
    }

    fn listed(&self) -> Vec<String> {
        block_on(self.agents.repo.worktree_list("/r"))
            .unwrap()
            .unwrap()
    }

    fn released(&self, session: &str) -> String {
        self.field("session", session, "released")
    }

    fn questions(&self) -> Vec<Item> {
        let all = self.items();
        all.into_iter()
            .filter(|i| i.id.starts_with("cl-"))
            .collect()
    }
}

#[test]
fn a_clean_merged_copy_is_returned_when_equal_or_an_ancestor_rows_46_47() {
    let f = fx("return");
    f.merged("c");
    f.copy("c", "s-1", "h1", 5);
    let anc = f.copy("c", "s-2", "h0", 7);
    f.agents.repo.add_ancestry(&anc, "h0", "h1");
    let out = f.end("c").unwrap();
    assert_eq!(txt(&out, "end"), "ended");
    assert_eq!(list_of(&out, "kept"), Vec::<String>::new());
    assert_eq!(f.listed(), Vec::<String>::new());
    assert_eq!(
        int_of(&out, "freed"),
        12,
        "freed is the sum of the copies' sizes"
    );
    assert_eq!(f.stored("c").freed, 12);
    assert_eq!(txt(&out, "question"), "");
}

#[test]
fn a_copy_not_proven_lands_in_one_question_with_its_reason_rows_48_49_52_54() {
    let f = fx("kept");
    f.merged("c");
    let other = f.copy("c", "s-1", "h9", 1);
    let dirty = f.copy("c", "s-2", "h1", 1);
    f.agents.repo.set_clean(&dirty, false);
    let live = f.copy("c", "s-4", "h1", 1);
    f.session_in("s-4", "c", &live, "active", "fk4");
    let gone = f.copy("c", "s-5", "h1", 1);
    let out = f.end("c").unwrap();
    let kept = list_of(&out, "kept");
    let has = |p: &str, why: &str| kept.contains(&format!("copy {p}: {why}"));
    assert!(has(&other, "not_proven"), "{kept:?}");
    assert!(has(&dirty, "changes"), "{kept:?}");
    assert!(has(&live, "session_live"), "{kept:?}");
    assert!(!kept.iter().any(|k| k.contains(&gone)), "{kept:?}");
    assert!(!f.listed().contains(&gone));
    // one question, with the count in its title
    let q = f.questions();
    assert_eq!(q.len(), 1);
    assert_eq!(q[0].id, "cl-c-1");
    assert!(q[0].title.starts_with("Cleanup of c: "), "{}", q[0].title);
    assert_eq!(txt(&out, "question"), "cl-c-1");
    assert_eq!(f.stored("c").question, "cl-c-1");
}

#[test]
fn an_authorized_go_keeps_the_copy_and_a_running_one_survives_the_accord_rows_52_53() {
    let f = fx("go");
    f.merged("c");
    let go = f.copy("c", "s-1", "h1", 1);
    let run = f.copy("c", "s-2", "h1", 1);
    for (id, copy, field, value) in [
        ("g-1", &go, "authorized", "{\"at\":1,\"fingerprint\":\"F\"}"),
        ("g-2", &run, "executing", "{\"started\":1}"),
    ] {
        f.put_field("gesture", id, "copy", copy);
        f.put_field("gesture", id, field, value);
        plant_item(&f, id);
    }
    let out = f.end("c").unwrap();
    let kept = list_of(&out, "kept");
    assert!(
        kept.contains(&format!("copy {go}: go_authorized")),
        "{kept:?}"
    );
    assert!(
        kept.contains(&format!("copy {run}: go_running")),
        "{kept:?}"
    );
    // the accord covers the authorized go, never the running one (rows 53, 75)
    let after = f.settle("c", "release").unwrap();
    assert_eq!(list_of(&after, "kept"), [format!("copy {run}: go_running")]);
    assert_eq!(f.listed(), [run]);
}

/// The item that makes a gesture record active.
fn plant_item(f: &Fx, id: &str) {
    let ctx = f.ctx(None);
    let op = ItemOp::Create {
        id: Some(id.into()),
        kind: ItemType::Gesture,
        title: "g".into(),
        recipient: Recipient::Pilot,
        origin_object: None,
        parent: None,
        due: None,
        on_behalf_of_user: false,
        options: vec![],
    };
    block_on(ctx.store.apply_items(&[], &[op]))
        .unwrap()
        .unwrap();
}

#[test]
fn the_end_waits_for_the_review_and_names_the_reason_rows_38_39_68() {
    let f = fx("not-ended");
    f.merged("c");
    f.forge
        .put(ForgeKind::Review, REVIEW_AT, review(ForgeState::Open, "h1"));
    let e = f.end("c").unwrap_err();
    assert_eq!(e.id(), "chantier_not_ended");
    assert!(e.message().contains("not merged"), "{}", e.message());
    // forge unreachable: not ended, reason unreadable, nothing written
    f.forge.fail_next(PortError::Unreachable);
    let e = f.end("c").unwrap_err();
    assert_eq!(e.id(), "chantier_not_ended");
    assert!(e.message().contains("unreadable"), "{}", e.message());
    assert_eq!(f.get("c").end, End::None);
    // a phase left and no review merged
    f.up_to("d", 5);
    let e = f.end("d").unwrap_err();
    assert!(
        e.message().contains("review is in_progress"),
        "{}",
        e.message()
    );
}

#[test]
fn no_main_review_and_all_phases_validated_ends_row_38() {
    let f = fx("no-review");
    f.up_to("c", 6);
    f.agents.repo.add("/r", "main", "h0");
    f.session_in("s-1", "c", "", "stopped", "fk");
    f.docker.add_project("s-1");
    let out = f.end("c").unwrap();
    assert_eq!(txt(&out, "end"), "ended");
    // the first end frees without a merge to read (RG-240-5)
    freed(&f);
}

#[test]
fn a_merge_outside_the_cycle_ends_with_an_alert_and_closes_the_item_rows_37_73() {
    let f = fx("outside");
    f.merged("c");
    f.up_to("d", 5);
    f.agents.repo.add("/r", "main", "h0");
    // d: review in progress, merged in the forge anyway
    f.run(
        "agents.chantier.review",
        &[("chantier", "d"), ("locator", REVIEW_AT)],
        &[],
    )
    .unwrap();
    let sub = f.get("d").submit("reviewer", "s", 9).unwrap();
    let ctx = f.ctx(None);
    block_on(f.agents.write_step(&ctx, "d", &f.dir, &f.stored("d"), &sub))
        .unwrap()
        .unwrap();
    let item = f.stored("d").decision;
    assert_eq!(f.item_status(&item), Some(StoredStatus::Active));
    let out = f.end("d").unwrap();
    assert_eq!(txt(&out, "end"), "outside_cycle");
    assert_eq!(f.get("d").end, End::OutsideCycle);
    assert_eq!(f.get("d").alert, Alert::CycleBypassed);
    assert_eq!(f.item_status(&item), Some(StoredStatus::Done), "superseded");
    assert_eq!(f.stored("d").decision, "");
    let shown = f
        .run("agents.chantier.show", &[("chantier", "d")], &[])
        .unwrap();
    assert_eq!(txt(&shown, "alert"), "cycle_bypassed");
}

#[test]
fn a_second_end_returns_nothing_twice_and_keeps_one_question_row_61() {
    let f = fx("twice");
    f.merged("c");
    let kept = f.copy("c", "s-1", "h9", 3);
    f.copy("c", "s-2", "h1", 4);
    let first = f.end("c").unwrap();
    // the clean copy and the two stopped sessions go; the unproven copy waits
    assert_eq!(int_of(&first, "released"), 3);
    assert_eq!(
        list_of(&first, "kept"),
        [format!("copy {kept}: not_proven")]
    );
    let again = f.end("c").unwrap();
    assert_eq!(int_of(&again, "released"), 0);
    assert_eq!(int_of(&again, "freed"), 0);
    assert_eq!(f.questions().len(), 1);
    assert_eq!(txt(&again, "question"), "cl-c-1");
    assert_eq!(f.stored("c").freed, 4, "freed is counted once");
}

#[test]
fn the_verdict_is_read_at_the_return_not_at_the_decision_row_59() {
    let f = fx("push");
    f.merged("c");
    let copy = f.copy("c", "s-1", "h9", 2);
    let first = f.end("c").unwrap();
    assert_eq!(
        list_of(&first, "kept"),
        [format!("copy {copy}: not_proven")]
    );
    // the pilot pushes: the copy now equals the review head
    f.agents.repo.set_head(&copy, "h1");
    let again = f.end("c").unwrap();
    assert_eq!(list_of(&again, "kept"), Vec::<String>::new());
    assert_eq!(f.listed(), Vec::<String>::new());
    assert_eq!(
        f.questions().len(),
        1,
        "the question stays; nothing second is opened"
    );
    assert_eq!(f.stored("c").freed, 2);
}

/// A forge that is down: every read fails, unlike a review that is not there.
struct Down;

impl anvil_core::Forge for Down {
    fn read<'a>(
        &'a self,
        _: ForgeKind,
        _: &'a str,
    ) -> anvil_core::LocalBoxFuture<'a, Result<ForgeObject, PortError>> {
        Box::pin(std::future::ready(Err(PortError::Unreachable)))
    }
}

#[test]
fn a_forge_failure_at_the_return_keeps_the_copy_unreadable_row_60() {
    let mut f = fx("forge-down");
    f.merged("c");
    let copy = f.copy("c", "s-1", "h1", 1);
    // the end is already settled by a first call that kept nothing back
    f.agents.repo.set_clean(&copy, false);
    f.end("c").unwrap();
    f.agents.repo.set_clean(&copy, true);
    // every read of the review fails: once for the item, once for the copy
    f.agents.forge = Box::new(Down);
    let out = f.end("c").unwrap();
    assert_eq!(list_of(&out, "kept"), [format!("copy {copy}: unreadable")]);
    assert_eq!(f.listed(), [copy]);
}

#[test]
fn settle_release_never_removes_a_dirty_copy_and_removes_an_unpushed_clean_one_rows_62_63() {
    let f = fx("settle");
    f.merged("c");
    let dirty = f.copy("c", "s-1", "h1", 1);
    f.agents.repo.set_clean(&dirty, false);
    let unpushed = f.copy("c", "s-2", "h9", 1);
    f.end("c").unwrap();
    let out = f.settle("c", "release").unwrap();
    assert_eq!(list_of(&out, "kept"), [format!("copy {dirty}: changes")]);
    assert_eq!(f.listed(), [dirty], "the dirty copy is intact");
    assert!(!f.listed().contains(&unpushed));
    assert_eq!(f.questions()[0].stored, StoredStatus::Done);
    assert_eq!(f.stored("c").question, "");
}

#[test]
fn a_refusal_of_the_removal_keeps_the_copy_as_changes_rows_50_62() {
    // what real git does to a copy with untracked files (`worktree remove` without force)
    let f = fx("refuses");
    f.merged("c");
    let copy = f.copy("c", "s-1", "h1", 1);
    let why = PortError::Failed("contains modified or untracked files".into());
    f.agents.repo.fail_next("worktree_remove", why);
    let out = f.end("c").unwrap();
    assert_eq!(list_of(&out, "kept"), [format!("copy {copy}: changes")]);
    assert_eq!(f.listed(), [copy.as_str()]);
    // and the accord does not change that: the removal is tried again and refused again
    f.agents
        .repo
        .fail_next("worktree_remove", PortError::Failed("again".into()));
    let out = f.settle("c", "release").unwrap();
    assert_eq!(list_of(&out, "kept"), [format!("copy {copy}: changes")]);
    assert_eq!(f.listed(), [copy.as_str()]);
    f.agents
        .repo
        .fail_next("worktree_remove", PortError::Unreachable);
    let out = f.end("c").unwrap();
    assert_eq!(list_of(&out, "kept"), [format!("copy {copy}: unreadable")]);
}

#[test]
fn settle_keep_closes_the_item_and_returns_nothing_row_64() {
    let f = fx("keep");
    f.merged("c");
    let copy = f.copy("c", "s-1", "h9", 1);
    f.end("c").unwrap();
    let out = f.settle("c", "keep").unwrap();
    assert_eq!(int_of(&out, "released"), 0);
    assert_eq!(f.listed(), [copy]);
    assert_eq!(f.questions()[0].stored, StoredStatus::Done);
    // answered: a second answer is refused, and a later end opens a new question
    assert_eq!(refused(f.settle("c", "keep")), "phase_transition_refused");
    f.end("c").unwrap();
    assert_eq!(f.questions().len(), 2);
    assert_eq!(f.stored("c").question, "cl-c-2");
}

#[test]
fn abandon_is_final_and_lists_every_copy_as_not_proven_rows_41_51() {
    let f = fx("abandon");
    f.up_to("c", 2);
    f.agents.repo.add("/r", "main", "h0");
    f.run(
        "agents.chantier.review",
        &[("chantier", "c"), ("locator", REVIEW_AT)],
        &[],
    )
    .unwrap();
    f.forge
        .put(ForgeKind::Review, REVIEW_AT, review(ForgeState::Open, "h1"));
    let copy = f.copy("c", "s-1", "h1", 1);
    let out = f.run(ABANDON, &[("chantier", "c")], &[]).unwrap();
    assert_eq!(txt(&out, "end"), "abandoned");
    assert_eq!(list_of(&out, "kept"), [format!("copy {copy}: not_proven")]);
    assert_eq!(f.get("c").end, End::Abandoned);
    assert_eq!(
        refused(f.run(ABANDON, &[("chantier", "c")], &[])),
        "chantier_ended"
    );
}

#[test]
fn a_stopped_session_is_returned_a_live_or_reserved_one_is_not_rows_54_55_56() {
    let f = fx("sessions");
    f.merged("c");
    let dir = |id: &str| f.dir.join("sessions").join(id);
    f.session_in("s-stopped", "c", "", "stopped", "fk1");
    // no reference: a launch that may have started (ST-216 RG-216-16, F-6); it stays
    f.session_in("s-crashed", "c", "", "", "");
    f.session_in("s-live", "c", "", "active", "fk2");
    let out = f.end("c").unwrap();
    let mut kept = list_of(&out, "kept");
    kept.sort();
    assert_eq!(
        kept,
        [
            "session s-crashed: session_live",
            "session s-live: session_live"
        ]
    );
    assert_eq!(int_of(&out, "released"), 1);
    assert!(!dir("s-stopped").exists());
    assert!(dir("s-crashed").exists() && dir("s-live").exists());
    assert_eq!(f.released("s-stopped"), "1");
    assert_eq!(
        (f.released("s-crashed"), f.released("s-live")),
        ("".into(), "".into())
    );
    // a released session is not listed again
    let again = f.end("c").unwrap();
    assert_eq!(int_of(&again, "released"), 0);
}

#[test]
fn end_keeps_lost_and_reserved_copies_session_live() {
    let f = fx("lost-kept");
    f.merged("c");
    let lost = f.copy("c", "s-1", "h1", 1);
    let reserved = f.copy("c", "s-2", "h1", 1);
    let ended = f.copy("c", "s-3", "h1", 1);
    for (id, fields) in [
        ("s-1", [("tool_ref", ""), ("state", ""), ("lost", "1")]),
        ("s-2", [("tool_ref", ""), ("state", ""), ("lost", "")]),
    ] {
        for (k, v) in fields {
            f.put_field("session", id, k, v);
        }
    }
    let out = f.end("c").unwrap();
    let kept = list_of(&out, "kept");
    for want in [
        format!("copy {lost}: session_live"),
        format!("copy {reserved}: session_live"),
        "session s-1: session_live".to_string(),
        "session s-2: session_live".to_string(),
    ] {
        assert!(kept.contains(&want), "{want} in {kept:?}");
    }
    let listed = f.listed();
    assert!(
        listed.contains(&lost) && listed.contains(&reserved),
        "{listed:?}"
    );
    assert!(
        !listed.contains(&ended),
        "the ended session's copy is returned"
    );
    assert_eq!(
        (f.released("s-1"), f.released("s-2")),
        ("".into(), "".into())
    );
    assert_eq!(f.released("s-3"), "1");
    assert!(f.dir.join("sessions").join("s-1").exists());
}

#[test]
fn a_compose_project_named_after_a_copy_goes_down_without_volumes_rows_57_58_66() {
    let f = fx("compose");
    f.merged("c");
    f.copy("c", "s-1", "h1", 1);
    f.copy("c", "s-2", "h1", 1);
    for p in ["s-1", "s-2", "foreign"] {
        f.docker.add_project(p);
    }
    let out = f.end("c").unwrap();
    assert_eq!(f.docker.downs(), ["s-1", "s-2"]);
    assert_eq!(f.docker.projects().unwrap(), ["foreign"]);
    assert_eq!(
        int_of(&out, "released"),
        6,
        "two projects, two copies, two sessions"
    );
}

#[test]
fn a_failing_down_keeps_that_project_and_the_others_continue_row_58() {
    let f = fx("down-fails");
    f.merged("c");
    f.copy("c", "s-1", "h1", 1);
    f.docker.add_project("s-1");
    f.docker.set_down_error(Some("daemon"));
    let out = f.end("c").unwrap();
    assert_eq!(list_of(&out, "kept"), ["compose s-1: unreadable"]);
    assert_eq!(
        f.listed(),
        Vec::<String>::new(),
        "the copy and the session still went"
    );
    assert_eq!(f.questions().len(), 1);
}

#[test]
fn resources_lists_rows_space_outside_and_an_unavailable_kind_rows_42_43_44() {
    let f = fx("resources");
    f.merged("c");
    f.copy("c", "s-1", "h1", 10);
    f.copy("c", "s-2", "h9", 30);
    f.docker.add_project("s-1");
    f.docker.add_project("elsewhere");
    let out = f.run(RESOURCES, &[("chantier", "c")], &[]).unwrap();
    let Value::Object(o) = &out else { panic!() };
    let Some(Value::List(rows)) = o.get("resources") else {
        panic!()
    };
    // 1 project, 2 copies, 2 sessions
    assert_eq!(rows.len(), 5);
    assert_eq!(int_of(&out, "space"), 40);
    let text = |r: &Value, k: &str| txt(r, k);
    let verdicts: Vec<(String, String)> = rows
        .iter()
        .map(|r| (text(r, "kind"), text(r, "verdict")))
        .collect();
    assert!(verdicts.contains(&("copy".into(), "recoverable".into())));
    assert!(verdicts.contains(&("copy".into(), "kept: not_proven".into())));
    let outside = list_of_objects(&out, "outside");
    assert_eq!(outside, ["compose elsewhere"]);
    // nothing was touched by a listing
    assert_eq!(f.docker.downs(), Vec::<String>::new());
    f.docker.set_unavailable(true);
    let out = f.run(RESOURCES, &[("chantier", "c")], &[]).unwrap();
    assert_eq!(list_of(&out, "unavailable"), ["compose"]);
    let Value::Object(o) = &out else { panic!() };
    let Some(Value::List(rows)) = o.get("resources") else {
        panic!()
    };
    assert!(rows.iter().all(|r| txt(r, "kind") != "compose"));
}

fn list_of_objects(v: &Value, k: &str) -> Vec<String> {
    let Value::Object(o) = v else { panic!() };
    let Some(Value::List(rows)) = o.get(k) else {
        panic!()
    };
    rows.iter()
        .map(|r| format!("{} {}", txt(r, "kind"), txt(r, "id")))
        .collect()
}

#[test]
fn an_unreadable_docker_at_the_end_is_reported_not_taken_for_none_row_44() {
    let f = fx("no-docker");
    f.merged("c");
    f.docker.set_unavailable(true);
    let out = f.end("c").unwrap();
    assert_eq!(list_of(&out, "unavailable"), ["compose"]);
}

#[test]
fn a_foreign_copy_outside_the_data_directory_is_never_listed_or_returned_row_66() {
    let f = fx("foreign");
    f.merged("c");
    f.agents.repo.add("/elsewhere/copy", "main", "h1");
    block_on(f.agents.repo.worktree_add("/r", "/elsewhere/copy", "x"))
        .unwrap()
        .unwrap();
    // and a copy of another work item is not this one's
    let theirs = f.copy("other", "s-9", "h1", 1);
    let out = f.end("c").unwrap();
    assert_eq!(int_of(&out, "released"), 0);
    let mut want = vec!["/elsewhere/copy".to_string(), theirs];
    want.sort();
    assert_eq!(f.listed(), want);
}

#[test]
fn the_end_actions_flags_and_the_phase_order_of_a_release() {
    let f = fx("flags");
    let all = Module::<anvil_sqlite::SqliteStore>::actions(&f.agents);
    for n in [SETTLE, ABANDON, END] {
        let a = all.iter().find(|a| a.name == n).expect(n);
        assert!(a.pilot_only && a.mutating, "{n}");
        assert_eq!(
            check_pilot(a, Author::CliUser).unwrap_err().id(),
            "pilot_only"
        );
    }
    let list = all.iter().find(|a| a.name == RESOURCES).unwrap();
    assert!(!list.pilot_only && !list.mutating);
    assert_eq!(refused(f.end("ghost")), "chantier_unknown");
    assert_eq!(refused(f.settle("ghost", "keep")), "chantier_unknown");
    f.up_to("c", 1);
    assert_eq!(refused(f.settle("c", "keep")), "phase_transition_refused");
}
/// The `by` of the `ended` entry of `c` after `end` ran as `principal` (ST-105 T-4).
fn ended_by(principal: anvil_core::Principal) -> String {
    let (res, f) = end_as(principal);
    res.unwrap();
    let h = f.get("c").history;
    h.iter()
        .rev()
        .find(|e| e.kind == "ended")
        .unwrap()
        .by
        .clone()
}

fn end_as(principal: anvil_core::Principal) -> (Result<Value, ActionError>, Fx) {
    static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let f = fx(&format!("ended-by-{n}"));
    f.up_to("c", 6);
    f.agents.repo.add("/r", "main", "h0");
    f.clock.advance(1);
    let author = Author::UiUser;
    let ctx = Context {
        projects: super::super::chantier::tests::one_world(vec!["/r".into()]),
        author,
        clock: &f.clock,
        store: ModuleStore::new(&f.store, "agents", author, &f.clock),
        ai: None,
        principal,
    };
    let args = Value::Object(
        [
            ("chantier".to_string(), Value::Str("c".into())),
            ("rev".to_string(), Value::Int(f.get("c").rev() as i64)),
        ]
        .into_iter()
        .collect(),
    );
    let run: LocalBoxFuture<'_, _> = f.agents.execute(END, args, &ctx);
    (block_on(run).expect("ready"), f)
}

#[test]
fn end_names_pilot_without_session() {
    use anvil_core::Principal::{Agent, LocalCli, Pilot};
    assert_eq!(ended_by(Pilot), "pilot");
    assert_eq!(ended_by(LocalCli), "pilot");
    assert_eq!(ended_by(Agent { session: None }), "pilot");
}

#[test]
fn end_names_session() {
    let p = anvil_core::Principal::Agent {
        session: Some("s1".into()),
    };
    // RG-208-25: a session never ends a work item
    let (res, f) = end_as(p);
    assert_eq!(refused(res), "not_pilot_action");
    assert!(f.get("c").history.iter().all(|e| e.kind != "ended"));
}

/// `end` of `c` as the pilot, `rev` as given (`None`: absent, not filled in by the harness).
fn end_at(f: &Fx, rev: Option<i64>) -> Result<Value, ActionError> {
    let mut args = super::super::chantier::tests::val(&[("chantier", "c")], &[]);
    if let (Value::Object(o), Some(r)) = (&mut args, rev) {
        o.insert("rev".into(), Value::Int(r));
    }
    let ctx = f.ctx(None);
    block_on(f.agents.execute(END, args, &ctx)).expect("ready")
}

/// Ended `c` (rev 15: its end entry at 15, sent at rev 14) with one kept copy that a cleanup pass would now release.
fn ended_with_a_kept_copy(tag: &str) -> (Fx, String) {
    let f = fx(tag);
    f.merged("c");
    let copy = f.copy("c", "s-1", "h1", 1);
    f.agents.repo.set_clean(&copy, false);
    f.end("c").unwrap();
    f.agents.repo.set_clean(&copy, true);
    assert_eq!(f.get("c").history.len(), 15);
    (f, copy)
}

fn untouched(f: &Fx, copy: &str, items: usize) {
    assert_eq!(f.listed(), [copy], "no cleanup ran");
    assert_eq!(f.get("c").history.len(), 15, "no history entry");
    assert_eq!(f.stored("c").freed, 0, "nothing freed");
    assert_eq!(f.items().len(), items, "no question or notification");
}

#[test]
fn end_on_an_ended_item_with_an_absent_or_stale_rev_has_no_effect_rg_208_7() {
    let (f, copy) = ended_with_a_kept_copy("end-ended-rev");
    let items = f.items().len();
    let e = end_at(&f, None).unwrap_err();
    assert_eq!((e.id(), untouched(&f, &copy, items)).0, "input_invalid");
    for stale in [0, 3, 13, 16] {
        let e = end_at(&f, Some(stale)).unwrap_err();
        assert_eq!(e.id(), "rev_stale", "rev {stale}");
        untouched(&f, &copy, items);
    }
}

#[test]
fn end_on_an_ended_item_replays_at_the_recorded_rev_and_at_the_current_one_rg_208_9() {
    let (f, _) = ended_with_a_kept_copy("end-ended-replay");
    // the recorded end was sent at rev 14; the current rev is 15 (a cleanup retry)
    for ok in [14, 15] {
        let out = end_at(&f, Some(ok)).unwrap();
        assert_eq!(txt(&out, "end"), "ended");
        assert_eq!(f.get("c").history.len(), 15, "no new entry at rev {ok}");
    }
    assert!(
        f.listed().is_empty(),
        "the legitimate retry still cleans up"
    );
}

#[test]
fn an_end_replayed_twice_cleans_up_once_and_the_second_pass_does_nothing_rg_208_9() {
    let (f, copy) = ended_with_a_kept_copy("end-replay-twice");
    end_at(&f, Some(14)).unwrap();
    assert!(f.listed().is_empty(), "the first replay released the copy");
    let (items, freed) = (f.items().len(), f.stored("c").freed);
    assert_eq!(freed, 1, "{copy}: one byte freed");
    let out = end_at(&f, Some(14)).unwrap();
    assert_eq!(int_of(&out, "released"), 0);
    assert_eq!(f.stored("c").freed, 1, "freed not counted twice");
    assert_eq!(f.items().len(), items, "no second question or notification");
    assert_eq!(f.get("c").history.len(), 15);
}

#[test]
fn an_abandon_replayed_keeps_the_copy_asks_nothing_new_and_writes_no_entry_rg_208_9() {
    let f = fx("abandon-replay");
    f.up_to("c", 2);
    f.agents.repo.add("/r", "main", "h0");
    f.run(
        "agents.chantier.review",
        &[("chantier", "c"), ("locator", REVIEW_AT)],
        &[],
    )
    .unwrap();
    f.forge
        .put(ForgeKind::Review, REVIEW_AT, review(ForgeState::Open, "h1"));
    let copy = f.copy("c", "s-1", "h1", 1);
    let sent_at = f.get("c").history.len() as i64;
    f.run(ABANDON, &[("chantier", "c")], &[]).unwrap();
    let (len, items) = (f.get("c").history.len(), f.items().len());
    for _ in 0..2 {
        let mut args = super::super::chantier::tests::val(&[("chantier", "c")], &[]);
        if let Value::Object(o) = &mut args {
            o.insert("rev".into(), Value::Int(sent_at));
        }
        let out = f.run_as(None, ABANDON, args).unwrap();
        assert_eq!(txt(&out, "end"), "abandoned");
        assert_eq!(list_of(&out, "kept"), [format!("copy {copy}: not_proven")]);
    }
    assert_eq!(f.get("c").history.len(), len, "no new entry");
    assert_eq!(f.items().len(), items, "no second question");
    assert_eq!(f.listed(), [copy], "an abandoned copy is never removed");
}

#[test]
fn a_replayed_end_after_the_pilot_settled_asks_again_what_is_still_kept_f_1() {
    let f = fx("end-settled-replay");
    f.merged("c");
    let copy = f.copy("c", "s-1", "h9", 1); // not merged: kept
    f.end("c").unwrap();
    let sent_at = f.get("c").history.len() as i64 - 1;
    f.settle("c", "keep").unwrap();
    assert_eq!(f.questions().len(), 1);
    end_at(&f, Some(sent_at)).unwrap();
    assert_eq!(f.stored("c").question, "cl-c-2");
    assert_eq!(f.questions().len(), 2);
    assert_eq!(f.listed(), [copy]);
    assert_eq!(f.get("c").history.len() as i64, sent_at + 1, "no new entry");
}

#[test]
fn a_replayed_abandon_after_the_pilot_settled_asks_again_f_1() {
    let f = fx("abandon-settled-replay");
    f.up_to("c", 2);
    f.agents.repo.add("/r", "main", "h0");
    f.run(
        "agents.chantier.review",
        &[("chantier", "c"), ("locator", REVIEW_AT)],
        &[],
    )
    .unwrap();
    f.forge
        .put(ForgeKind::Review, REVIEW_AT, review(ForgeState::Open, "h1"));
    f.copy("c", "s-1", "h1", 1);
    let sent_at = f.get("c").history.len() as i64;
    f.run(ABANDON, &[("chantier", "c")], &[]).unwrap();
    f.settle("c", "keep").unwrap();
    let len = f.get("c").history.len();
    let mut args = super::super::chantier::tests::val(&[("chantier", "c")], &[]);
    if let Value::Object(o) = &mut args {
        o.insert("rev".into(), Value::Int(sent_at));
    }
    f.run_as(None, ABANDON, args).unwrap();
    assert_eq!(f.stored("c").question, "cl-c-2");
    assert_eq!(f.questions().len(), 2);
    assert_eq!(f.get("c").history.len(), len, "no new entry");
}

// ---- ST-240: only the pilot ends; an ended item frees nothing on an old merge ----

#[test]
fn only_the_authenticated_pilot_ends_a_work_item_rg_240_1() {
    use anvil_core::Principal::{Agent, LocalCli, Pilot, UntrustedClient};
    let f = fx("end-who");
    let all = Module::<anvil_sqlite::SqliteStore>::actions(&f.agents);
    let end = all.iter().find(|a| a.name == END).expect("declared");
    let session = Some("s-1".to_string());
    for who in [
        LocalCli,
        Agent { session: None },
        Agent { session },
        UntrustedClient,
    ] {
        let e = anvil_core::check_principal(end, &who).unwrap_err();
        assert_eq!(e.id(), "pilot_only", "{who:?}");
    }
    assert!(anvil_core::check_principal(end, &Pilot).is_ok());
}

/// `c` recorded as `end` by the system, no cleanup pass yet: the stopped session `s-1`, its
/// copy gone, and its container. The review is merged.
fn ended_by_the_close(tag: &str, end: End) -> Fx {
    let f = fx(tag);
    f.merged("c");
    f.session_in("s-1", "c", "", "stopped", "fk");
    f.docker.add_project("s-1");
    let rec = f.get("c").finish(end, "system", 2);
    f.put("c", &rec);
    f
}

/// Nothing of `ended_by_the_close` was freed.
fn held(f: &Fx) {
    assert_eq!(f.docker.downs(), Vec::<String>::new());
    assert_eq!(f.released("s-1"), "");
}

fn freed(f: &Fx) {
    assert_eq!(f.docker.downs(), ["s-1"]);
    assert_eq!(f.released("s-1"), "1");
}

#[test]
fn an_ended_item_frees_containers_and_sessions_once_the_merge_is_read_again_rg_240_2() {
    for end in [End::Ended, End::OutsideCycle] {
        let f = ended_by_the_close("again-merged", end);
        let out = f.end("c").unwrap();
        assert_eq!(int_of(&out, "released"), 2, "{end:?}");
        assert_eq!(list_of(&out, "kept"), Vec::<String>::new());
        freed(&f);
    }
}

#[test]
fn an_ended_item_whose_review_does_not_read_frees_nothing_rg_240_3() {
    for end in [End::Ended, End::OutsideCycle] {
        let f = ended_by_the_close("again-down", end);
        let down = || PortError::Failed("rate limit".into());
        let both = ["compose s-1: unreadable", "session s-1: unreadable"];
        f.forge.fail_next(down());
        let out = f.end("c").unwrap();
        assert_eq!(list_of(&out, "kept"), both);
        assert_eq!(f.questions().len(), 1);
        // the pilot's answer does not replace a review that does not read
        f.forge.fail_next(down());
        let out = f.settle("c", "release").unwrap();
        assert_eq!(list_of(&out, "kept"), both);
        held(&f);
        // the forge answers again: the next `end` frees them
        f.end("c").unwrap();
        freed(&f);
    }
}

#[test]
fn an_ended_item_whose_review_is_not_merged_waits_for_the_pilots_answer_rg_240_3() {
    let f = ended_by_the_close("again-open", End::Ended);
    let open = review(ForgeState::Open, "h1");
    f.forge.put(ForgeKind::Review, REVIEW_AT, open);
    let out = f.end("c").unwrap();
    assert_eq!(
        list_of(&out, "kept"),
        ["compose s-1: not_proven", "session s-1: not_proven"]
    );
    held(&f);
    f.settle("c", "release").unwrap();
    freed(&f);
}

#[test]
fn an_ended_item_that_names_no_review_waits_for_the_pilots_answer_rg_240_3() {
    let f = ended_by_the_close("again-none", End::Ended);
    let mut rec = f.get("c");
    rec.review.clear();
    f.put("c", &rec);
    let out = f.end("c").unwrap();
    assert_eq!(
        list_of(&out, "kept"),
        ["compose s-1: not_proven", "session s-1: not_proven"]
    );
    held(&f);
    f.settle("c", "release").unwrap();
    freed(&f);
}

#[test]
fn an_item_closed_outside_the_cycle_frees_nothing_without_a_merge_rg_240_3() {
    let cases = [
        ("open", Some(ForgeState::Open)),
        ("closed", Some(ForgeState::Closed)),
        ("absent", None),
    ];
    for (tag, state) in cases {
        let f = ended_by_the_close(&format!("outside-{tag}"), End::OutsideCycle);
        match state {
            Some(s) => f.forge.put(ForgeKind::Review, REVIEW_AT, review(s, "h1")),
            None => {
                let mut rec = f.get("c");
                rec.review = "acme/app#404".into();
                f.put("c", &rec);
            }
        }
        let out = f.end("c").unwrap();
        assert_eq!(
            list_of(&out, "kept"),
            ["compose s-1: not_proven", "session s-1: not_proven"],
            "{tag}"
        );
        held(&f);
    }
}

// `Clean up` is `end` on an item the close ended: it is sent with the `rev` the page showed
#[test]
fn clean_up_with_an_old_rev_is_refused_and_frees_nothing_rg_240_2() {
    let f = ended_by_the_close("cleanup-stale", End::Ended);
    let before_the_close = f.get("c").history.len() as i64 - 1;
    let e = end_at(&f, Some(before_the_close)).unwrap_err();
    assert_eq!(e.id(), "rev_stale");
    held(&f);
}

#[test]
fn an_ended_item_whose_review_no_longer_exists_waits_for_the_pilots_answer_rg_240_3() {
    let f = ended_by_the_close("again-gone", End::Ended);
    let mut rec = f.get("c");
    rec.review = "acme/app#404".into();
    f.put("c", &rec);
    let out = f.end("c").unwrap();
    assert_eq!(
        list_of(&out, "kept"),
        ["compose s-1: not_proven", "session s-1: not_proven"]
    );
    f.settle("c", "release").unwrap();
    freed(&f);
}

#[test]
fn resources_of_an_ended_item_say_what_a_pass_would_do_rg_240_6() {
    let f = ended_by_the_close("again-list", End::Ended);
    let verdicts = |f: &Fx| {
        let out = f.run(RESOURCES, &[("chantier", "c")], &[]).unwrap();
        let Value::Object(o) = &out else { panic!() };
        let Some(Value::List(rows)) = o.get("resources") else {
            panic!()
        };
        let rows = rows.iter().map(|r| (txt(r, "kind"), txt(r, "verdict")));
        rows.collect::<Vec<_>>()
    };
    let both = |v: &str| {
        let row = |k: &str| (k.to_string(), v.to_string());
        vec![row("compose"), row("session")]
    };
    assert_eq!(verdicts(&f), both("recoverable"));
    let open = review(ForgeState::Open, "h1");
    f.forge.put(ForgeKind::Review, REVIEW_AT, open);
    assert_eq!(verdicts(&f), both("kept: not_proven"));
    f.forge.fail_next(PortError::Unreachable);
    assert_eq!(verdicts(&f), both("kept: unreadable"));
    held(&f);
}

#[test]
fn a_live_session_of_an_ended_item_keeps_its_own_reason_rg_240_3() {
    let f = ended_by_the_close("again-live", End::Ended);
    f.session_in("s-1", "c", "", "active", "fk");
    let open = review(ForgeState::Open, "h1");
    f.forge.put(ForgeKind::Review, REVIEW_AT, open);
    let out = f.end("c").unwrap();
    assert_eq!(
        list_of(&out, "kept"),
        ["compose s-1: not_proven", "session s-1: session_live"]
    );
    // the pilot's answer never ends a live session
    let out = f.settle("c", "release").unwrap();
    assert_eq!(list_of(&out, "kept"), ["session s-1: session_live"]);
}

#[test]
fn an_abandoned_item_has_no_merge_to_wait_for_rg_240_5() {
    let f = ended_by_the_close("again-abandoned", End::Abandoned);
    // the forge is down: nothing waits for it
    f.forge.fail_next(PortError::Unreachable);
    let out = f.end("c").unwrap();
    assert_eq!(list_of(&out, "kept"), Vec::<String>::new());
    freed(&f);
}
