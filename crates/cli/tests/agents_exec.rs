//! ST-37 T-3, T-4, T-5, T-6: the executor through the real binary, real `sh`, real git
//! (matrix rows 1 to 26, 29, 31; PROP-ST37-1 to 6, 8, 9). The pilot's go is written straight
//! into the store (the go screen is ST-36); `interrupt` success is in-process, in the module.
mod support;

use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use anvil_core::{
    Actor, Author, Change, ItemOp, LocalChange, Recipient, RecordId, SimClock, Store, apply_items,
    ready,
};
use anvil_sqlite::{Options, SqliteStore};
use serde_json::Value as Json;
use support::agents::*;
use support::*;

const S1: &[(&str, &str)] = &[("ANVIL_SESSION", "s1")];

fn until(what: &str, mut ok: impl FnMut() -> bool) {
    let t0 = Instant::now();
    while !ok() {
        assert!(t0.elapsed() < Duration::from_secs(40), "timed out: {what}");
        std::thread::sleep(Duration::from_millis(50));
    }
}

impl Ctx {
    fn store_handle(&self) -> SqliteStore {
        SqliteStore::open(&self.store, &Options::default()).unwrap()
    }

    fn put_in(&self, category: &str, id: &str, field: &str, value: &str) {
        let lc = LocalChange {
            record: RecordId {
                module: "agents".into(),
                category: category.into(),
                id: id.into(),
            },
            change: Change::field(field, value.as_bytes()),
            author: Author::System,
        };
        self.tick.set(self.tick.get() + 100);
        let at = NOW + 50_000 + self.tick.get();
        ready(self.store_handle().apply_local(at, &[lc])).expect("put");
    }

    fn put(&self, id: &str, field: &str, value: &str) {
        self.put_in("gesture", id, field, value);
    }

    fn field(&self, id: &str, field: &str) -> String {
        let r = RecordId {
            module: "agents".into(),
            category: "gesture".into(),
            id: id.into(),
        };
        let st = ready(self.store_handle().state(&r)).unwrap().unwrap();
        st.text(field).unwrap_or_default()
    }

    /// A gesture whose command is `cmd`, deposited by session `s1`, with the pilot's go.
    fn granted(&self, title: &str, cmd: &str, extra: &[&str]) -> String {
        let id = self.deposit_cmd(title, cmd, extra);
        self.grant(&id);
        id
    }

    fn deposit_cmd(&self, title: &str, cmd: &str, extra: &[&str]) -> String {
        let flags = [
            &["--title", title, "--command", cmd, "--object", "other:x"][..],
            extra,
        ]
        .concat();
        let args = self.deposit_args("authorize", &flags);
        let (code, d) = self.with(&args, S1);
        assert_eq!(code, 0, "{d}");
        id_of(&d)
    }

    fn grant(&self, id: &str) {
        let fp = self.field(id, "fingerprint");
        let a = serde_json::json!({"at": 1, "fingerprint": fp}).to_string();
        self.put(id, "authorized", &a);
    }

    /// Seals the go of `id` for work item `item`, in a checkout no project owns.
    fn seal_origin(&self, id: &str, item: &str) {
        let mut l: Vec<String> = serde_json::from_str(&self.field(id, "fingerprint")).unwrap();
        l[7] = item.into();
        self.put(id, "fingerprint", &json!(l).to_string());
        self.grant(id);
    }

    fn run_cmd(&self, id: &str, vars: &[(&str, &str)], extra: &[&str]) -> Command {
        self.cmd(
            &[&["agents", "gesture", "run", "--gesture", id][..], extra].concat(),
            vars,
        )
    }

    /// `(exit code, data or error)` of `agents gesture run`.
    fn run(&self, id: &str, vars: &[(&str, &str)]) -> (i32, Json) {
        let r = support::run(&mut self.run_cmd(id, vars, &[]));
        let d = doc(&r);
        (r.code, if r.code == 0 { success(&d) } else { d })
    }

    fn reading(&self, id: &str) -> Json {
        let copy = self.copy();
        let (code, d) = self.with(
            &[
                "agents",
                "reply",
                "--gesture",
                id,
                "--tool",
                "claude",
                "--copy",
                &copy,
            ],
            S1,
        );
        assert_eq!(code, 0, "{d}");
        d
    }

    /// Waits for the run to be closed: `executing` cleared and an outcome written.
    fn settled(&self, id: &str) -> Json {
        until("outcome", || {
            self.field(id, "executing").is_empty() && !self.field(id, "last_outcome").is_empty()
        });
        serde_json::from_str(&self.field(id, "last_outcome")).unwrap()
    }

    fn running(&self, id: &str) {
        until("executing", || self.field(id, "executing").contains("pgid"));
    }

    fn log(&self, id: &str) -> String {
        let p = self
            .store
            .parent()
            .unwrap()
            .join("exec")
            .join(format!("{id}.log"));
        std::fs::read_to_string(p).unwrap_or_default()
    }

    fn set_d_exec(&self, secs: u32) {
        self.put_in("settings", "pilot", "d_exec_secs", &secs.to_string());
    }

    fn status(&self, id: &str) -> String {
        let d = self.ok(&["agents", "gesture", "show", "--id", id]);
        d["status"].as_str().unwrap().to_string()
    }

    /// Messages of the signals left so far, read or not.
    fn signals(&self) -> Vec<String> {
        let recs = ready(self.store_handle().records("anvil", "signal")).unwrap();
        recs.iter()
            .filter_map(|(_, st)| st.text("message"))
            .collect()
    }

    fn pilot_op(&self, op: ItemOp) {
        let clock = SimClock::new(NOW + 90_000 + self.tick.get());
        self.tick.set(self.tick.get() + 100);
        let (store, ops) = (self.store_handle(), [op]);
        let r = apply_items(
            &store,
            &clock,
            Author::CliUser,
            Actor::Pilot,
            vec![],
            &ops,
            &[],
        );
        ready(r).expect("pilot op");
    }

    fn refusal_of(&self, id: &str, vars: &[(&str, &str)]) -> String {
        let (code, d) = self.run(id, vars);
        assert_eq!(code, 1, "{d}");
        failure(&d).2
    }

    fn commit(&self, name: &str) {
        std::fs::write(self.copy.join(name), name).unwrap();
        git(&self.copy, &["add", name]);
        git(&self.copy, &["commit", "-q", "-m", name]);
    }
}

/// Kills the commands matching `pattern` on drop: a failing test leaves no `sleep` behind.
struct Reaper(&'static str);
impl Drop for Reaper {
    fn drop(&mut self) {
        let _ = Command::new("pkill").args(["-KILL", "-f", self.0]).output();
    }
}

#[test]
fn a_go_runs_once_in_the_copy_and_closes_the_gesture() {
    // rows 1, 18, 26; INV-ST37-2 (bytes, directory with a space), taken_at (ST-34 handoff)
    let c = ctx("ok");
    std::fs::create_dir_all(c.copy.join("sub dir")).unwrap();
    let id = c.granted(
        "run it",
        "pwd; printf 'a  b\\tc\\n'; cat; echo $0",
        &["--dir", "sub dir"],
    );
    let (code, d) = c.run(&id, &[]);
    assert_eq!((code, d["result"].as_str()), (0, Some("taken")), "{d}");
    let o = c.settled(&id);
    assert_eq!(
        (
            o["result"].as_str(),
            o["cause"].as_str(),
            o["code"].as_i64(),
            o["copy_changed"].as_bool()
        ),
        (Some("success"), Some("exited"), Some(0), Some(false))
    );
    let dir = std::fs::canonicalize(c.copy.join("sub dir")).unwrap();
    assert!(
        c.log(&id).contains(&format!("{}\n", dir.display())),
        "{}",
        c.log(&id)
    );
    assert!(
        c.log(&id).contains("a  b\tc\n"),
        "bytes of the command kept"
    );
    assert!(c.log(&id).starts_with("--- run "));
    assert_eq!(c.status(&id), "done");
    assert!(c.field(&id, "authorized").is_empty(), "consumed");
    assert!(
        !c.field(&id, "taken_at").is_empty(),
        "ST-34: the take is recorded"
    );
    let r = c.reading(&id);
    assert_eq!(r["state"], "done");
    assert_eq!(r["outcome"]["result"], "success");
}

#[test]
fn failure_keeps_the_go_unless_critical() {
    // rows 19, 20
    let c = ctx("fail");
    c.settings("[\"prod\"]");
    let calm = c.granted("calm", "exit 3", &[]);
    c.run(&calm, &[]);
    let o = c.settled(&calm);
    assert_eq!(
        (o["result"].as_str(), o["code"].as_i64()),
        (Some("failure"), Some(3))
    );
    assert!(!c.field(&calm, "authorized").is_empty(), "kept");
    assert_eq!(c.status(&calm), "active");
    // ST-61: show carries the outcome, and no lost run
    let shown = c.ok(&["agents", "gesture", "show", "--id", &calm]);
    assert_eq!(shown["outcome"]["result"], "failure");
    assert_eq!(shown["outcome"]["code"], 3);
    assert_eq!(shown["outcome"]["cause"], "exited");
    let stored: Json = serde_json::from_str(&c.field(&calm, "last_outcome")).unwrap();
    assert_eq!(shown["outcome"]["at"], stored["at"]);
    assert!(shown["outcome"]["at"].as_i64().unwrap() > 0);
    assert_eq!(shown["outcome"]["copy_changed"], stored["copy_changed"]);
    assert!(shown.get("run_lost").is_none());
    // asked again: runs again with no new go
    c.run(&calm, &[]);
    until("second run", || {
        c.log(&calm).matches("--- run").count() == 2
    });
    c.settled(&calm);

    let hot = c.granted("hot", "exit 3", &["--target", "prod"]);
    c.run(&hot, &[]);
    let o = c.settled(&hot);
    assert_eq!(o["result"], "failure");
    assert!(c.field(&hot, "authorized").is_empty(), "consumed");
    assert_eq!(c.status(&hot), "active", "still playable for the pilot");
    assert_eq!(c.refusal_of(&hot, &[]), "gesture_not_authorized");
    // an alert for the pilot, in both cases
    until("alerts", || {
        let all = c.signals().join("|");
        all.contains("hot: run failure (exited)") && all.contains("calm: run failure (exited)")
    });
}

#[test]
fn unreadable_settings_count_as_critical() {
    // row 24
    let c = ctx("badsettings");
    c.put_in("settings", "pilot", "critical_targets", "not json");
    let id = c.granted("calm", "exit 3", &[]);
    c.run(&id, &[]);
    assert_eq!(c.settled(&id)["result"], "failure");
    assert!(
        c.field(&id, "authorized").is_empty(),
        "consumed, the safe side"
    );
}

#[test]
fn the_duration_bound_stops_the_group_and_the_outcome_is_unknown() {
    // rows 21, 22
    let c = ctx("timeout");
    c.set_d_exec(1);
    c.settings("[\"prod\"]");
    let _reap = Reaper("sleep 3001");
    let hot = c.granted("hot", "sleep 3001 & sleep 3001", &["--target", "prod"]);
    let calm = c.granted("calm", "sleep 3001", &[]);
    for id in [&hot, &calm] {
        c.run(id, &[]);
        let o = c.settled(id);
        assert_eq!(
            (o["result"].as_str(), o["cause"].as_str()),
            (Some("unknown"), Some("timeout"))
        );
    }
    assert!(c.field(&hot, "authorized").is_empty());
    assert!(!c.field(&calm, "authorized").is_empty());
    assert_eq!(c.status(&calm), "active");
}

#[test]
fn a_commit_during_the_run_is_noted_not_cancelled() {
    // row 23
    let c = ctx("commit");
    let id = c.granted("commits", "git commit --allow-empty -q -m inside", &[]);
    c.run(&id, &[]);
    let o = c.settled(&id);
    assert_eq!(
        (o["result"].as_str(), o["copy_changed"].as_bool()),
        (Some("success"), Some(true))
    );
}

#[test]
fn the_command_sees_no_anvil_variable_and_no_terminal() {
    // INV-ST37-2 environment, row 10
    let c = ctx("env");
    let id = c.granted("env", "env; cat", &[]);
    c.run(&id, &[("ANVIL_SESSION", "s1"), ("ANVIL_SECRET", "x")]);
    let o = c.settled(&id);
    assert_eq!(o["result"], "success");
    let log = c.log(&id);
    assert!(!log.contains("ANVIL_"), "{log}");
    assert!(log.lines().any(|l| l == "GIT_TERMINAL_PROMPT=0"));
}

#[test]
fn eight_requests_at_once_give_one_run() {
    // row 12, PROP-ST37-1
    let c = ctx("race");
    let id = c.granted("slow", "sleep 2", &[]);
    let kids: Vec<_> = (0..8)
        .map(|_| {
            c.run_cmd(&id, &[], &[])
                .stdin(Stdio::null())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .unwrap()
        })
        .collect();
    let docs: Vec<Json> = kids
        .into_iter()
        .map(|k| serde_json::from_slice(&k.wait_with_output().unwrap().stdout).unwrap())
        .collect();
    let taken = docs.iter().filter(|d| d["ok"] == true).count();
    let busy = docs
        .iter()
        .filter(|d| d["error"]["id"] == "gesture_running")
        .count();
    assert_eq!((taken, busy), (1, 7), "{docs:?}");
    c.settled(&id);
    assert_eq!(c.log(&id).matches("--- run").count(), 1);
}

#[test]
fn a_moved_head_a_dirty_tracked_file_or_a_missing_copy_refuse_and_clear_the_go() {
    // rows 2, 3, 5
    let c = ctx("stale");
    let id = c.granted("moved", "touch ran.txt", &[]);
    c.commit("b.txt");
    assert_eq!(c.refusal_of(&id, &[]), "gesture_revision_stale");
    assert!(c.field(&id, "authorized").is_empty());
    assert!(c.field(&id, "stale").contains("head_moved"));
    assert!(!c.copy.join("ran.txt").exists());
    assert!(c.field(&id, "executing").is_empty());

    let c = ctx("dirty");
    let id = c.granted("dirty", "touch ran.txt", &[]);
    std::fs::write(c.copy.join("a.txt"), "changed").unwrap();
    assert_eq!(c.refusal_of(&id, &[]), "gesture_revision_stale");
    assert!(c.field(&id, "stale").contains("tracked_modified"));
    assert!(!c.copy.join("ran.txt").exists());

    let c = ctx("gone");
    let id = c.granted("gone", "touch ran.txt", &[]);
    std::fs::remove_dir_all(&c.copy).unwrap();
    assert_eq!(c.refusal_of(&id, &[]), "gesture_revision_stale");
    assert!(c.field(&id, "stale").contains("copy_missing"));
}

#[test]
fn an_untracked_file_does_not_stop_the_run() {
    // row 4: the residual risk is accepted
    let c = ctx("untracked");
    let id = c.granted("untracked", "echo fine", &[]);
    std::fs::write(c.copy.join("new.txt"), "x").unwrap();
    c.run(&id, &[]);
    assert_eq!(c.settled(&id)["result"], "success");
}

#[test]
fn nobody_else_may_ask() {
    // row 7, INV-ST37-3
    let c = ctx("who");
    copy_owned_by_b(&c);
    let id = c.granted("mine", "echo mine", &["--chantier", "x"]);
    for extra in [&[][..], &["--chantier", "beta"]] {
        assert_eq!(asked(&c, &id, extra), "gesture_not_yours", "{extra:?}");
    }
    assert!(c.log(&id).is_empty());
    // its work item is enough
    let own = ["--chantier", "x", "--project", "b"];
    assert_eq!(asked(&c, &id, &own), "");
    assert_eq!(c.settled(&id)["result"], "success");
}

#[test]
fn what_is_not_a_valid_go_refuses_with_its_reason() {
    // row 6, 11: absent, other fingerprint, recipient agent, stale marker, altered command
    let c = ctx("rule");
    let id = c.deposit_cmd("no go", "touch ran.txt", &[]);
    assert_eq!(c.refusal_of(&id, &[]), "gesture_not_authorized");
    c.put(&id, "authorized", r#"{"at":1,"fingerprint":"other"}"#);
    assert_eq!(c.refusal_of(&id, &[]), "gesture_not_authorized");

    let id = c.granted("altered", "touch ran.txt", &[]);
    c.put(&id, "command", "touch evil.txt");
    assert_eq!(c.refusal_of(&id, &[]), "gesture_not_authorized");

    let id = c.granted("sent back", "touch ran.txt", &[]);
    c.pilot_op(ItemOp::SetRecipient {
        id: id.clone(),
        to: Recipient::Agent,
    });
    assert_eq!(c.refusal_of(&id, &[]), "gesture_not_authorized");

    let id = c.granted("stale marker", "touch ran.txt", &[]);
    c.put(
        &id,
        "stale",
        r#"{"at":1,"reason":"head_moved","seen_head":"x"}"#,
    );
    assert_eq!(c.refusal_of(&id, &[]), "gesture_not_authorized");
    assert!(!c.copy.join("ran.txt").exists() && !c.copy.join("evil.txt").exists());
}

#[test]
fn a_reopened_blocker_refuses_and_keeps_the_go() {
    // row 8
    let c = ctx("blocked");
    let id = c.granted("later", "touch ran.txt", &[]);
    let flags = [
        "--title",
        "blocker",
        "--command",
        "x",
        "--object",
        "other:y",
        "--unblocks",
        id.as_str(),
    ];
    let (code, d) = c.with(&c.deposit_args("authorize", &flags), S1);
    assert_eq!(code, 0, "{d}");
    let (code, d) = c.run(&id, &[]);
    assert_eq!(code, 1);
    let e = &d["error"];
    assert_eq!(e["id"], "gesture_not_playable");
    assert_eq!(d["data"]["blockers"].as_array().unwrap().len(), 1, "{d}");
    assert!(!c.field(&id, "authorized").is_empty(), "kept");
    assert!(!c.copy.join("ran.txt").exists());
}

#[test]
fn a_copy_git_cannot_read_decides_nothing() {
    // row 9
    let c = ctx("git");
    let id = c.granted("unreadable", "touch ran.txt", &[]);
    std::fs::write(c.copy.join(".git").join("HEAD"), "garbage\n").unwrap();
    assert_eq!(c.refusal_of(&id, &[]), "gesture_copy_unreadable");
    assert!(!c.field(&id, "authorized").is_empty());
    assert!(c.field(&id, "stale").is_empty() && c.field(&id, "executing").is_empty());
}

#[test]
fn nothing_changes_under_a_running_command() {
    // INV-ST37-4: the guard, through a non-pilot action; the state reads `executing`
    let c = ctx("guard");
    let id = c.granted("guarded", "sleep 3", &[]);
    let _reap = Reaper("sleep 3$");
    c.run(&id, &[]);
    c.running(&id);
    let r = c.reading(&id);
    assert_eq!(r["state"], "executing");
    let copy = c.copy();
    let args = [
        "agents",
        "gesture",
        "resolve",
        "--gesture",
        &id,
        "--tool",
        "claude",
        "--copy",
        &copy,
        "--as",
        "withdrawn",
    ];
    let (code, d) = c.with(&args, S1);
    assert_eq!((code, failure(&d).2.as_str()), (1, "gesture_executing"));
    assert_eq!(c.refusal_of(&id, &[]), "gesture_running");
    c.settled(&id);
}

#[test]
fn a_dead_envelope_keeps_the_lease_and_recovery_closes_the_run() {
    // rows 13, 15, 16; PROP-ST37-2, 3
    let c = ctx("lost-alive");
    let id = c.granted("orphan", "touch ran.txt; sleep 4", &[]);
    c.run(&id, &[]);
    c.running(&id);
    let pat = format!("exec-envelope {id}");
    let k = Command::new("pkill")
        .args(["-KILL", "-f", &pat])
        .status()
        .unwrap();
    assert!(k.success(), "the envelope was running");
    // the command lives on: the lease is held, a take is refused, nothing is recovered
    assert_eq!(c.refusal_of(&id, &[]), "gesture_running");
    let d = c.ok(&["agents", "exec", "recover"]);
    assert_eq!(d["recovered"].as_array().unwrap().len(), 0);
    // reading: running, and what to do once the process is gone is not yet asked
    assert_eq!(c.reading(&id)["state"], "executing");
    // ST-61: the process lives, so the run is not lost
    let shown = c.ok(&["agents", "gesture", "show", "--id", &id]);
    assert!(shown.get("run_lost").is_none());
    until("command ended", || {
        let d = c.ok(&["agents", "exec", "recover"]);
        !d["recovered"].as_array().unwrap().is_empty()
    });
    let o: Json = serde_json::from_str(&c.field(&id, "last_outcome")).unwrap();
    assert_eq!(
        (o["result"].as_str(), o["cause"].as_str()),
        (Some("unknown"), Some("lost"))
    );
    assert!(c.field(&id, "executing").is_empty());
    // twice: one outcome
    let at = o["at"].clone();
    assert_eq!(
        c.ok(&["agents", "exec", "recover"])["recovered"]
            .as_array()
            .unwrap()
            .len(),
        0
    );
    assert_eq!(
        serde_json::from_str::<Json>(&c.field(&id, "last_outcome")).unwrap()["at"],
        at
    );
    // non-critical, so the go was kept
    assert!(!c.field(&id, "authorized").is_empty());
}

#[test]
fn a_request_that_recovers_a_lost_run_never_launches() {
    // rows 14, 11c; PROP-ST37-8
    let c = ctx("lost-gone");
    let _reap = Reaper("sleep 3002");
    let id = c.granted("vanished", "echo again; sleep 3002", &[]);
    c.run(&id, &[]);
    c.running(&id);
    let pgid = serde_json::from_str::<Json>(&c.field(&id, "executing")).unwrap()["pgid"]
        .as_i64()
        .unwrap();
    Command::new("pkill")
        .args(["-KILL", "-f", &format!("exec-envelope {id}")])
        .status()
        .unwrap();
    Command::new("kill")
        .args(["-KILL", "--", &format!("-{pgid}")])
        .status()
        .unwrap();
    // read-only: the reading says what to run
    until("lost reading", || {
        c.reading(&id)["next"]
            .as_str()
            .is_some_and(|n| n.contains("agents exec recover"))
    });
    assert!(
        c.field(&id, "last_outcome").is_empty(),
        "reading wrote nothing"
    );
    // ST-61: show says the run is lost and has no outcome yet
    let shown = c.ok(&["agents", "gesture", "show", "--id", &id]);
    assert_eq!(shown["run_lost"], true);
    assert!(shown.get("outcome").is_none());
    // the first answer that is not "running" is the recovery, and it launches nothing
    let mut answer = String::new();
    until("lease free", || {
        answer = c.refusal_of(&id, &[]);
        answer != "gesture_running"
    });
    assert_eq!(answer, "gesture_outcome_recovered");
    assert_eq!(c.log(&id).matches("--- run").count(), 1);
    let o: Json = serde_json::from_str(&c.field(&id, "last_outcome")).unwrap();
    assert_eq!(
        (o["result"].as_str(), o["cause"].as_str()),
        (Some("unknown"), Some("lost"))
    );
    assert!(c.field(&id, "executing").is_empty());
    let shown = c.ok(&["agents", "gesture", "show", "--id", &id]);
    assert_eq!(shown["outcome"]["result"], "unknown");
    assert_eq!(shown["outcome"]["cause"], "lost");
    assert!(shown.get("outcome").unwrap().get("code").is_none());
    assert!(shown.get("run_lost").is_none());
    // ST-72: asked again, the kept go is locked by the unknown outcome; recovering again changes nothing
    assert_eq!(c.refusal_of(&id, &[]), "gesture_outcome_unknown");
    assert_eq!(
        c.ok(&["agents", "exec", "recover"])["recovered"],
        serde_json::json!([])
    );
    assert_eq!(c.refusal_of(&id, &[]), "gesture_outcome_unknown");
    assert_eq!(c.log(&id).matches("--- run").count(), 1);
}

#[test]
fn the_wait_for_the_envelope_is_bounded() {
    // US-1: the requester answers `taking` after 10 s and reads the outcome later
    let c = ctx("taking");
    let id = c.granted("slow start", "echo late", &[]);
    let pause = c.store.parent().unwrap().join("pause");
    std::fs::write(&pause, "").unwrap();
    let t0 = Instant::now();
    let out = c
        .run_cmd(
            &id,
            &[("ANVIL_TEST_PAUSE_FILE", pause.to_str().unwrap())],
            &[],
        )
        .output()
        .unwrap();
    let d = success(&serde_json::from_slice::<Json>(&out.stdout).unwrap());
    assert_eq!(d["result"].as_str(), Some("taking"), "{d}");
    assert!(t0.elapsed() >= Duration::from_secs(10));
    std::fs::remove_file(&pause).unwrap();
    assert_eq!(c.settled(&id)["result"], "success");
}

/// Runs a gesture and changes it with `during` between the checks and the launch: nothing runs.
fn never_runs_when(tag: &str, during: impl FnOnce(&Ctx, &str)) {
    // row 11b, PROP-ST37-9
    let c = ctx(tag);
    let id = c.granted("raced", "touch ran.txt", &[]);
    let pause = c.store.parent().unwrap().join("pause");
    std::fs::write(&pause, "").unwrap();
    let mut k = c
        .run_cmd(
            &id,
            &[("ANVIL_TEST_PAUSE_FILE", pause.to_str().unwrap())],
            &[],
        )
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    until("the take reached the pause", || c.log_exists(&id));
    during(&c, &id);
    std::fs::remove_file(&pause).unwrap();
    let out = k.wait().unwrap();
    assert_eq!(out.code(), Some(1));
    std::thread::sleep(Duration::from_millis(300));
    assert!(!c.copy.join("ran.txt").exists());
    assert!(c.field(&id, "executing").is_empty());
}

#[test]
fn a_go_withdrawn_between_the_check_and_the_write_never_runs() {
    never_runs_when("recheck", |c, id| c.put(id, "authorized", ""));
}

#[test]
fn a_gesture_sealed_and_approved_again_after_the_checks_does_not_run_the_checked_order() {
    never_runs_when("recheck-seal", |c, id| c.seal_origin(id, "?"));
}

impl Ctx {
    fn log_exists(&self, id: &str) -> bool {
        self.store
            .parent()
            .unwrap()
            .join("exec")
            .join(format!("{id}.log"))
            .exists()
    }
}

#[test]
fn run_refuses_an_unknown_or_hostile_gesture_before_anything() {
    let c = ctx("unknown");
    for bad in ["nope", "../x", "g-0123456789abcdef"] {
        assert_eq!(c.refusal_of(bad, &[]), "gesture_unknown", "{bad}");
    }
    assert!(
        !c.store.parent().unwrap().join("exec").exists(),
        "no file was created"
    );
}

#[test]
fn interrupt_is_not_offered_to_the_cli() {
    // row 29, INV-ST37-7
    let c = ctx("pilotonly");
    let help = support::run(&mut c.cmd(&["agents", "gesture", "--help"], &[]));
    assert!(
        help.stdout.contains("run") && !help.stdout.contains("interrupt"),
        "{}",
        help.stdout
    );
    let r = support::run(&mut c.cmd(&["agents", "gesture", "interrupt", "--id", "g-1"], &[]));
    let d = doc(&r);
    assert_eq!((r.code, failure(&d).2.as_str()), (1, "pilot_only"));
}

#[test]
fn a_source_read_kept_during_the_run_is_applied_once_after_it() {
    // PROP-ST37-6 with a simulated writer: ST-34 has no writer for the field yet
    let c = ctx("pending");
    let id = c.granted("closing", "sleep 1; exit 2", &[]);
    c.run(&id, &[]);
    c.running(&id);
    c.put(&id, "pending_source_read", "closed");
    c.settled(&id);
    assert!(c.field(&id, "pending_source_read").is_empty());
    assert_eq!(c.status(&id), "done");

    let id = c.granted("untouched", "exit 2", &[]);
    c.run(&id, &[]);
    c.settled(&id);
    assert_eq!(c.status(&id), "active", "nothing pending: nothing applied");
}

#[test]
fn any_pending_source_read_other_than_closed_is_cleared_and_closes_nothing() {
    // ST-34/ST-37 contract (RG-ST37-4.2): `closed` closes the gesture, any other value only clears
    for value in ["open", "Closed", "done"] {
        let c = ctx("pending-other");
        let id = c.granted("other", "sleep 1; exit 2", &[]);
        c.run(&id, &[]);
        c.running(&id);
        c.put(&id, "pending_source_read", value);
        c.settled(&id);
        assert!(c.field(&id, "pending_source_read").is_empty(), "{value}");
        assert_eq!(c.status(&id), "active", "{value}");
    }
}

// ---- ST-72: no re-run on an unknown outcome ----

use serde_json::json;
use support::surfaces::{Env, Surface, cli::Cli, gui::Gui, mcp::Mcp};

impl Ctx {
    /// A non-critical (or `--target prod` critical) request whose run timed out: outcome unknown.
    /// The command appends a line to `runs.txt`, so `runs()` counts the launches.
    fn unknown_run(&self, n: u32, extra: &[&str]) -> String {
        self.set_d_exec(1);
        let id = self.granted("hang", &format!("echo x >> runs.txt; sleep {n}"), extra);
        self.run(&id, &[]);
        assert_eq!(self.settled(&id)["result"], "unknown");
        assert_eq!(self.runs(), 1);
        id
    }

    fn runs(&self) -> usize {
        std::fs::read_to_string(self.copy.join("runs.txt")).map_or(0, |t| t.lines().count())
    }

    fn outcome_at(&self, id: &str) -> i64 {
        serde_json::from_str::<Json>(&self.field(id, "last_outcome")).unwrap()["at"]
            .as_i64()
            .unwrap()
    }

    fn go_at(&self, id: &str, at: i64) {
        let fp = self.field(id, "fingerprint");
        self.put(
            id,
            "authorized",
            &json!({"at": at, "fingerprint": fp}).to_string(),
        );
    }

    fn env(&self, vars: &[(&str, &str)]) -> Env {
        Env {
            store: self.store.clone(),
            vars: vars
                .iter()
                .map(|(k, v)| ((*k).into(), (*v).into()))
                .collect(),
        }
    }

    /// `(exit code, refusal id or "")` of `agents.gesture.run` on a surface.
    fn run_on(&self, s: &dyn Surface, vars: &[(&str, &str)], id: &str) -> (u8, String) {
        let called = s.call(
            &self.env(vars),
            "agents.gesture.run",
            &json!({"gesture": id}),
        );
        let rid = called.doc["error"]["id"].as_str().unwrap_or("").to_string();
        (called.code, rid)
    }

    fn nothing_launched(&self, id: &str) {
        assert_eq!(self.runs(), 1, "no second launch");
        assert!(self.field(id, "executing").is_empty());
        assert!(
            !self.field(id, "authorized").is_empty(),
            "the go is untouched"
        );
        assert!(self.field(id, "stale").is_empty(), "no stale marker");
    }
}

#[test]
fn a_locked_request_is_refused_on_the_cli_the_session_and_the_page() {
    // PROP-ST72-1, matrix 3, 16
    let c = ctx("st72-surfaces");
    let _reap = Reaper("sleep 3011");
    let id = c.unknown_run(3011, &[]);
    let refused = (1, "gesture_outcome_unknown".to_string());
    assert_eq!(c.run_on(&Cli, &[], &id), refused, "cli");
    assert_eq!(c.run_on(&Cli, S1, &id), refused, "cli as the session");
    assert_eq!(c.run_on(&Mcp, S1, &id), refused, "mcp, as the session does");
    assert_eq!(
        c.run_on(&Gui, &[], &id),
        refused,
        "the page route, as the pilot"
    );
    c.nothing_launched(&id);
    // the session's reading: still `authorized`, and told not to run
    let r = c.reading(&id);
    assert_eq!(r["state"], "authorized");
    assert!(
        r["next"]
            .as_str()
            .unwrap()
            .starts_with("the last run's outcome is unknown or unreadable: do not run it again"),
        "{r}"
    );
}

#[test]
fn withdrawing_and_granting_again_unlocks() {
    // PROP-ST72-2, matrix 5, 9. The pilot's withdraw and grant need presence (the page's own
    // route), so they are written into the store as in the other tests of this file.
    let c = ctx("st72-unlock");
    let _reap = Reaper("sleep 3012");
    let id = c.unknown_run(3012, &[]);
    assert_eq!(c.run_on(&Cli, S1, &id).1, "gesture_outcome_unknown");
    c.put(&id, "authorized", "");
    assert_eq!(c.run_on(&Cli, S1, &id).1, "gesture_not_authorized");
    assert_eq!(c.run_on(&Mcp, S1, &id).1, "gesture_not_authorized");
    c.go_at(&id, c.outcome_at(&id) + 1000);
    assert_eq!(c.run_on(&Mcp, S1, &id), (0, String::new()));
    until("second launch", || c.runs() == 2);
}

#[test]
fn the_go_time_against_the_outcome_time_is_inclusive() {
    // matrix 4, 5: equal locks, one millisecond later runs; a failure outcome never locks
    let c = ctx("st72-boundary");
    let _reap = Reaper("sleep 3013");
    let id = c.unknown_run(3013, &[]);
    let at = c.outcome_at(&id);
    c.go_at(&id, at);
    assert_eq!(
        c.run_on(&Cli, S1, &id).1,
        "gesture_outcome_unknown",
        "equal times"
    );
    c.go_at(&id, at - 1);
    assert_eq!(
        c.run_on(&Cli, S1, &id).1,
        "gesture_outcome_unknown",
        "go older"
    );
    c.go_at(&id, at + 1);
    assert_eq!(c.run_on(&Cli, S1, &id), (0, String::new()), "go newer");
    until("second launch", || c.runs() == 2);
}

#[test]
fn a_critical_request_keeps_its_not_authorized_refusal_and_a_new_go_runs() {
    // matrix 6, 7
    let c = ctx("st72-critical");
    c.settings("[\"prod\"]");
    let _reap = Reaper("sleep 3014");
    let id = c.unknown_run(3014, &["--target", "prod"]);
    assert!(c.field(&id, "authorized").is_empty(), "consumed");
    assert_eq!(c.run_on(&Cli, S1, &id).1, "gesture_not_authorized");
    c.go_at(&id, c.outcome_at(&id) + 1);
    assert_eq!(c.run_on(&Cli, S1, &id), (0, String::new()));
    until("second launch", || c.runs() == 2);
}

#[test]
fn eight_requests_on_a_locked_request_all_refuse_and_launch_nothing() {
    // PROP-ST72-3, matrix 18
    let c = ctx("st72-race");
    let _reap = Reaper("sleep 3015");
    let id = c.unknown_run(3015, &[]);
    let kids: Vec<_> = (0..8)
        .map(|_| {
            c.run_cmd(&id, S1, &[])
                .stdin(Stdio::null())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .unwrap()
        })
        .collect();
    // the lease comes before the checks (RG-ST37-1.1): a loser of the lease is refused `gesture_running`
    let ids: Vec<String> = kids
        .into_iter()
        .map(|k| {
            let d: Json = serde_json::from_slice(&k.wait_with_output().unwrap().stdout).unwrap();
            d["error"]["id"].as_str().unwrap_or_default().to_string()
        })
        .collect();
    assert!(
        ids.iter()
            .all(|i| i == "gesture_outcome_unknown" || i == "gesture_running"),
        "{ids:?}"
    );
    assert!(
        ids.iter().any(|i| i == "gesture_outcome_unknown"),
        "the lease holder meets the lock: {ids:?}"
    );
    c.nothing_launched(&id);
}

#[test]
fn an_unknown_outcome_written_after_the_check_still_stops_the_launch() {
    // ST-72 race: another take ends unknown between this take's read and its launch
    let c = ctx("st72-race-recheck");
    let id = c.granted("raced", "echo x >> runs.txt", &[]);
    let pause = c.store.parent().unwrap().join("pause");
    std::fs::write(&pause, "").unwrap();
    let k = c
        .run_cmd(
            &id,
            &[("ANVIL_TEST_PAUSE_FILE", pause.to_str().unwrap())],
            &[],
        )
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    until("the take reached the pause", || c.log_exists(&id));
    let unknown = json!({"result": "unknown", "at": NOW + 900_000, "copy_changed": false, "cause": "timeout"});
    c.put(&id, "last_outcome", &unknown.to_string());
    std::fs::remove_file(&pause).unwrap();
    let d: Json = serde_json::from_slice(&k.wait_with_output().unwrap().stdout).unwrap();
    assert_eq!(d["error"]["id"], "gesture_outcome_unknown", "{d}");
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!(c.runs(), 0, "never launched");
    assert!(c.field(&id, "executing").is_empty());
}

#[test]
fn an_unreadable_outcome_with_a_go_held_fails_closed() {
    // A-3 after the independent review
    let c = ctx("st72-unreadable");
    let id = c.granted("garbled", "echo x >> runs.txt", &[]);
    c.put(&id, "last_outcome", "not json");
    assert_eq!(c.run_on(&Cli, S1, &id).1, "gesture_outcome_unknown");
    assert_eq!(c.runs(), 0);
    let r = c.reading(&id);
    assert_eq!(r["state"], "authorized");
    assert!(
        r["next"].as_str().unwrap().contains("do not run it again"),
        "{r}"
    );
}

#[test]
fn a_failed_run_with_the_go_kept_is_not_locked() {
    // matrix 2: the lock is for unknown only
    let c = ctx("st72-failure");
    let id = c.granted("fails", "echo x >> runs.txt; exit 3", &[]);
    c.run(&id, &[]);
    c.settled(&id);
    assert_eq!(c.run_on(&Cli, S1, &id), (0, String::new()));
    until("second launch", || c.runs() == 2);
}

#[test]
fn serve_start_closes_a_run_a_restart_cut() {
    // a gesture left `executing` with a free lease: serve's start recovers it, no request needed
    let c = ctx("serve-recover");
    let id = c.granted("cut", "exit 0", &[]);
    c.put(&id, "executing", r#"{"started":1}"#);
    let env = support::surfaces::Env {
        store: c.store.clone(),
        vars: vec![],
    };
    let _server = support::surfaces::gui::Server::start(&env, &[]);
    until("the cut run is closed", || {
        c.field(&id, "executing").is_empty()
    });
    let o: Json = serde_json::from_str(&c.field(&id, "last_outcome")).unwrap();
    assert_eq!(
        (o["result"].as_str(), o["cause"].as_str()),
        (Some("unknown"), Some("lost"))
    );
}

// ST-141: the hidden `exec-envelope` takes its identity from a single-use ticket, never from flags.

/// `(exit code, first stdout line)` of `anvil exec-envelope <id> --store <p> <flags>`, `stdin` piped.
fn envelope(c: &Ctx, id: &str, flags: &[&str], stdin: &str) -> (i32, String) {
    use std::io::Write;
    let store = c.store.display().to_string();
    let args = [&["exec-envelope", id, "--store", store.as_str()][..], flags].concat();
    let mut cmd = support::cmd(c.store.parent().unwrap(), &args);
    cmd.env_remove("ANVIL_SESSION")
        .env("ANVIL_TEST_NOW", (NOW + 10).to_string())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    let mut child = cmd.spawn().unwrap();
    let mut pipe = child.stdin.take().unwrap();
    let _ = pipe.write_all(stdin.as_bytes());
    drop(pipe);
    let out = child.wait_with_output().unwrap();
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    let first = text.lines().next().unwrap_or_default().to_string();
    (out.status.code().unwrap_or(-1), first)
}

fn put_ticket(c: &Ctx, tid: &str, gesture: &str, expires_at: u64) {
    for (f, v) in [
        ("gesture", gesture.to_string()),
        ("pilot", "true".into()),
        ("session", String::new()),
        ("chantier", String::new()),
        ("item", String::new()),
        ("expires_at", expires_at.to_string()),
    ] {
        c.put_in("exec_ticket", tid, f, &v);
    }
}

const TID: &str = "0123456789abcdef0123456789abcdef";

#[test]
fn the_envelope_without_a_valid_ticket_refuses_and_takes_nothing() {
    let c = ctx("ticket-none");
    let id = c.granted("no ticket", "touch ran.txt", &[]);
    for (flags, stdin) in [
        (&[][..], ""),
        (&["--as-pilot"][..], ""),
        (&["--as-pilot"][..], "ffffffffffffffffffffffffffffffff\n"),
    ] {
        let (code, line) = envelope(&c, &id, flags, stdin);
        assert!(
            line.starts_with("refused\texec_ticket_invalid\t"),
            "{flags:?} {stdin:?}: {line}"
        );
        assert_eq!(code, 1);
    }
    std::thread::sleep(Duration::from_millis(500));
    assert!(!c.copy.join("ran.txt").exists());
    assert!(c.field(&id, "executing").is_empty());
    assert!(c.field(&id, "last_outcome").is_empty());
}

#[test]
fn a_ticket_for_another_gesture_or_an_expired_one_is_refused() {
    let c = ctx("ticket-wrong");
    let id = c.granted("wrong ticket", "touch ran.txt", &[]);
    put_ticket(&c, TID, "someone-else", NOW + 30_000);
    let (code, line) = envelope(&c, &id, &[], &format!("{TID}\n"));
    assert_eq!(code, 1);
    assert!(line.starts_with("refused\texec_ticket_invalid\t"), "{line}");
    let late = "fedcba9876543210fedcba9876543210";
    put_ticket(&c, late, &id, NOW + 10);
    let (code, line) = envelope(&c, &id, &[], &format!("{late}\n"));
    assert_eq!(code, 1);
    assert!(line.starts_with("refused\texec_ticket_invalid\t"), "{line}");
    std::thread::sleep(Duration::from_millis(500));
    assert!(!c.copy.join("ran.txt").exists());
}

#[test]
fn a_valid_ticket_runs_the_gesture_once() {
    let c = ctx("ticket-once");
    let id = c.granted("ticketed", "touch ran.txt", &[]);
    put_ticket(&c, TID, &id, NOW + 30_000);
    let (code, line) = envelope(&c, &id, &[], &format!("{TID}\n"));
    assert_eq!((code, line.as_str()), (0, "taken"));
    c.settled(&id);
    assert!(c.copy.join("ran.txt").exists());
    let (code, line) = envelope(&c, &id, &[], &format!("{TID}\n"));
    assert_eq!(code, 1);
    assert!(line.starts_with("refused\texec_ticket_invalid\t"), "{line}");
}

/// ST-243 step 0 R-2: `exec-envelope` meets no action check, so a copy must not even take.
#[test]
fn the_envelope_runs_nothing_from_a_copy() {
    let c = ctx("ticket-copy");
    let id = c.granted("copied", "touch ran.txt", &[]);
    put_ticket(&c, TID, &id, NOW + 30_000);
    let there = c.store.parent().unwrap().join("copy");
    std::fs::create_dir_all(&there).unwrap();
    let copy = Ctx {
        store: there.join("anvil.db"),
        copy: c.copy.clone(),
        tick: Default::default(),
    };
    c.store_handle().backup_to(&copy.store).unwrap();
    let (code, line) = envelope(&copy, &id, &[], &format!("{TID}\n"));
    assert!(!c.copy.join("ran.txt").exists(), "{line}");
    assert_eq!(code, 1, "{line}");
    let (code, line) = envelope(&c, &id, &[], &format!("{TID}\n"));
    assert_eq!(
        (code, line.as_str()),
        (0, "taken"),
        "the original still runs"
    );
    c.settled(&id);
    assert!(c.copy.join("ran.txt").exists());
}

fn declare(c: &Ctx, project: &str, repo: &str) {
    let clock = SimClock::new(NOW);
    let ctx = anvil_memory::ops::Ctx::new(&clock, Author::UiUser, "declare");
    let (store, repos) = (c.store_handle(), [repo.to_string()]);
    ready(anvil_memory::ops::set_project(
        &store, &ctx, project, "employer", &repos,
    ))
    .unwrap();
}

/// The work item `x` of `project`, on `repo`.
fn plant_item(c: &Ctx, project: &str, repo: &str) {
    use anvil_agents::chantier::{Chantier, builtin_light};
    let key = anvil_agents::key::scoped(project, "x");
    let rec = Chantier::create(&builtin_light(), "system", 1);
    let own = [("project", project.to_string()), ("repo", repo.to_string())];
    for (k, v) in rec.fields().into_iter().chain(own) {
        c.put_in("chantier", &key, k, &v);
    }
}

/// Projects `a` and `b`, each holding a work item `x`, and an authorized gesture deposited by the
/// started session `s-b` of `b/x`.
fn two_projects_gesture(c: &Ctx) -> String {
    for p in ["a", "b"] {
        let repo = c.store.parent().unwrap().join(format!("r{p}"));
        std::fs::create_dir_all(&repo).unwrap();
        let repo = repo.to_str().unwrap().to_string();
        declare(c, p, &repo);
        plant_item(c, p, &repo);
        for (k, v) in [("chantier", "x"), ("repo", repo.as_str()), ("digest", "d")] {
            c.put_in("session", &format!("s-{p}"), k, v);
        }
    }
    let id = c.granted("ship b", "echo b >> ran.txt", &["--chantier", "x"]);
    c.put(&id, "session", "s-b");
    c.put(&id, "verified", "1");
    c.seal_origin(&id, &anvil_agents::key::scoped("b", "x"));
    id
}

#[test]
fn a_name_two_projects_hold_never_takes_the_go_of_the_other_one() {
    let c = ctx("twins");
    let id = two_projects_gesture(&c);
    let ask = |extra: &[&str]| {
        let r = support::run(&mut c.run_cmd(&id, &[("ANVIL_SESSION", "ext-1")], extra));
        (
            r.code,
            doc(&r)["error"]["id"].as_str().unwrap_or("").to_string(),
        )
    };
    let no = |id: &str| (1, id.to_string());
    assert_eq!(ask(&["--chantier", "x"]), no("name_ambiguous"));
    let other = ask(&["--chantier", "x", "--project", "a"]);
    assert_eq!(other, no("gesture_not_yours"));
    assert!(!c.copy.join("ran.txt").exists());
    assert!(
        !c.field(&id, "authorized").is_empty(),
        "the go is untouched"
    );
    // a project that does not hold the name never falls back on the name
    let typo = ask(&["--chantier", "x", "--project", "c"]);
    assert_eq!(typo.0, 1, "{typo:?}");
    assert_eq!(ask(&[]), no("gesture_not_yours"), "names no work item");
    // a gesture that names no chantier is still one of `b/x`
    c.put(&id, "chantier", "");
    let other = ask(&["--chantier", "x", "--project", "a"]);
    assert_eq!(other, no("gesture_not_yours"));
    c.put(&id, "chantier", "x");
    let own = ask(&["--chantier", "x", "--project", "b"]);
    assert_eq!(own, (0, String::new()));
    assert_eq!(c.settled(&id)["result"], "success");
}

#[test]
fn an_external_gesture_belongs_to_the_project_of_its_checkout() {
    // deposited by a session Anvil did not start, in the main copy of project `b`
    let c = ctx("twins-ext");
    copy_owned_by_b(&c);
    let id = c.granted("ship b", "echo b", &["--chantier", "x"]);
    let of = |p| asked(&c, &id, &["--chantier", "x", "--project", p]);
    assert_eq!(of("a"), "gesture_not_yours");
    assert_eq!(of("b"), "");
    assert_eq!(c.settled(&id)["result"], "success");
}

#[test]
fn an_external_gesture_that_names_no_chantier_answers_a_caller_that_names_none() {
    let c = ctx("twins-open");
    two_projects_gesture(&c);
    declare(&c, "b", &c.copy());
    let id = c.granted("open", "echo open", &[]);
    let ask = |extra: &[&str]| {
        let vars = [("ANVIL_SESSION", "ext-1")];
        support::run(&mut c.run_cmd(&id, &vars, extra)).code
    };
    assert_eq!(ask(&["--chantier", "x", "--project", "b"]), 1);
    assert_eq!(ask(&[]), 0);
    assert_eq!(c.settled(&id)["result"], "success");
}

#[test]
fn the_same_deposit_in_two_projects_is_two_gestures() {
    let c = ctx("twins-key");
    let other = c.store.parent().unwrap().join("other");
    std::fs::create_dir_all(&other).unwrap();
    std::fs::write(other.join("f"), "f").unwrap();
    for args in [
        &["init", "-q"][..],
        &["add", "f"],
        &["commit", "-q", "-m", "f"],
    ] {
        git(&other, args);
    }
    let other = other.to_str().unwrap().to_string();
    let deposit = |copy: &str| {
        let args = [
            "agents",
            "gesture",
            "authorize",
            "--tool",
            "claude",
            "--repo",
            "app",
            "--copy",
            copy,
            "--title",
            "ship",
            "--command",
            "make",
            "--object",
            "other:x",
            "--chantier",
            "x",
        ];
        let (code, d) = c.with(&args, S1);
        assert_eq!(code, 0, "{d}");
        id_of(&d)
    };
    // no project holds `x`: one deposit, whatever the copy
    assert_eq!(deposit(&c.copy()), deposit(&other));
    for (p, repo) in [("a", c.copy()), ("b", other.clone())] {
        declare(&c, p, &repo);
        plant_item(&c, p, &repo);
    }
    let (a, b) = (deposit(&c.copy()), deposit(&other));
    assert_ne!(a, b);
    assert_eq!(a, deposit(&c.copy()), "still idempotent");
}

#[test]
fn a_redeposited_gesture_runs_as_it_was_approved() {
    let c = ctx("again");
    let id = c.granted("again", "echo again", &[]);
    c.commit("next.txt");
    let copy = c.copy();
    let args = [
        "agents",
        "gesture",
        "authorize",
        "--tool",
        "claude",
        "--repo",
        "acme/app",
        "--copy",
        &copy,
        "--title",
        "again",
        "--command",
        "echo again",
        "--object",
        "other:x",
    ];
    let (code, d) = c.with(&args, S1);
    assert_eq!((code, id_of(&d)), (0, id.clone()), "{d}");
    assert_eq!(c.refusal_of(&id, S1), "gesture_not_authorized", "a new go");
    c.grant(&id);
    let (code, d) = c.run(&id, S1);
    assert_eq!(code, 0, "{d}");
    assert_eq!(c.settled(&id)["result"], "success");
}

#[test]
fn the_depositing_session_is_never_asked_for_a_project() {
    let c = ctx("twins-own");
    copy_owned_by_b(&c);
    let id = c.granted("own", "echo own", &["--chantier", "x"]);
    assert_eq!(asked(&c, &id, &["--chantier", "x"]), "name_ambiguous");
    let r = support::run(&mut c.run_cmd(&id, S1, &["--chantier", "x"]));
    assert_eq!(r.code, 0, "{}", r.stdout);
    assert_eq!(c.settled(&id)["result"], "success");
}

#[test]
fn a_known_work_item_is_no_go() {
    let c = ctx("twins-go");
    let id = two_projects_gesture(&c);
    let go = c.field(&id, "authorized");
    let own = || {
        let vars = [("ANVIL_SESSION", "ext-1")];
        let args = ["--chantier", "x", "--project", "b"];
        let r = support::run(&mut c.run_cmd(&id, &vars, &args));
        let id = doc(&r)["error"]["id"].as_str().unwrap_or("").to_string();
        (r.code, id)
    };
    let refused = (1, "gesture_not_authorized".to_string());
    c.put(&id, "authorized", "");
    assert_eq!(own(), refused, "no go");
    c.put(&id, "authorized", r#"{"at":1,"fingerprint":"other"}"#);
    assert_eq!(own(), refused, "the go of another order");
    // the go is on this gesture, whose stored order is no longer the one it sealed
    c.put(&id, "authorized", &go);
    for (field, other) in [("command", "echo z >> ran.txt"), ("target", "prod")] {
        let was = c.field(&id, field);
        c.put(&id, field, other);
        assert_eq!(own(), refused, "{field}");
        c.put(&id, field, &was);
    }
    assert!(!c.copy.join("ran.txt").exists(), "nothing ran");
    assert_eq!(own(), (0, String::new()));
    assert_eq!(c.settled(&id)["result"], "success");
}

#[test]
fn a_redeposit_from_another_copy_passes_the_gesture_to_its_session() {
    let c = ctx("handover");
    copy_owned_by_b(&c);
    let id = c.granted("hand", "touch ran.txt", &["--chantier", "x"]);
    let other = c.store.parent().unwrap().join("other");
    std::fs::create_dir_all(&other).unwrap();
    std::fs::write(other.join("f"), "f").unwrap();
    for args in [
        &["init", "-q"][..],
        &["add", "f"],
        &["commit", "-q", "-m", "f"],
    ] {
        git(&other, args);
    }
    let copy = other.to_str().unwrap();
    declare(&c, "b", copy);
    let args = [
        "agents",
        "gesture",
        "authorize",
        "--tool",
        "claude",
        "--repo",
        "app",
        "--copy",
        copy,
        "--title",
        "hand",
        "--command",
        "touch ran.txt",
        "--object",
        "other:x",
        "--chantier",
        "x",
    ];
    let s2 = &[("ANVIL_SESSION", "s2")][..];
    let (code, d) = c.with(&args, s2);
    assert_eq!((code, id_of(&d)), (0, id.clone()), "{d}");
    let now = ["session", "copy", "verified", "authorized"].map(|f| c.field(&id, f));
    assert_eq!(now, ["s2", copy, "0", ""].map(String::from));
    c.grant(&id);
    let (code, d) = c.run(&id, s2);
    assert_eq!(code, 0, "{d}");
    assert_eq!(c.settled(&id)["result"], "success");
    assert!(other.join("ran.txt").exists() && !c.copy.join("ran.txt").exists());
}

/// `b` owns the copy and holds `x`; `a` holds `x` too, on another repository.
fn copy_owned_by_b(c: &Ctx) {
    let other = c.store.parent().unwrap().join("ra");
    std::fs::create_dir_all(&other).unwrap();
    for (p, repo) in [("a", other.to_str().unwrap()), ("b", c.copy().as_str())] {
        declare(c, p, repo);
        plant_item(c, p, repo);
    }
}

/// The copy's repository passes from `b` to `a`.
fn move_copy_to_a(c: &Ctx) {
    let other = c.store.parent().unwrap().join("rb");
    std::fs::create_dir_all(&other).unwrap();
    declare(c, "b", other.to_str().unwrap());
    declare(c, "a", &c.copy());
}

fn asked(c: &Ctx, id: &str, extra: &[&str]) -> String {
    let r = support::run(&mut c.run_cmd(id, &[("ANVIL_SESSION", "ext-1")], extra));
    doc(&r)["error"]["id"].as_str().unwrap_or("").to_string()
}

#[test]
fn a_go_dies_when_its_repository_changes_project() {
    for (n, extra) in [&["--chantier", "x"][..], &[]].into_iter().enumerate() {
        let c = ctx(&format!("moved-{n}"));
        copy_owned_by_b(&c);
        let id = c.granted("moved", "touch ran.txt", extra);
        assert_eq!(c.reading(&id)["state"], "authorized");
        move_copy_to_a(&c);
        let r = c.reading(&id);
        assert_eq!(
            (&r["state"], &r["stale"]["reason"]),
            (&json!("stale"), &json!("origin_changed"))
        );
        // even the session that deposited it, for which the pilot gave the go
        assert_eq!(c.refusal_of(&id, S1), "gesture_revision_stale");
        assert_eq!(c.field(&id, "authorized"), "");
        // the repository coming back revives nothing
        copy_owned_by_b(&c);
        assert_eq!(c.refusal_of(&id, S1), "gesture_not_authorized");
        assert!(!c.copy.join("ran.txt").exists());
        // deposited again from the same head, it can be approved again
        assert_eq!(c.deposit_cmd("moved", "touch ran.txt", extra), id);
        c.grant(&id);
        assert_eq!(c.run(&id, S1).0, 0);
        assert_eq!(c.settled(&id)["result"], "success");
    }
}

#[test]
fn a_gesture_whose_work_item_cannot_be_resolved_is_refused_never_matched_by_name() {
    // approved as such: neither the name nor the session that deposited it
    let c = ctx("lost-item");
    let id = c.granted("never", "echo never", &["--chantier", "alpha"]);
    let named = asked(&c, &id, &["--chantier", "alpha"]);
    assert_eq!(named, "gesture_identity_unresolved");
    assert_eq!(c.refusal_of(&id, S1), "gesture_identity_unresolved");
    assert!(c.log(&id).is_empty());
    assert!(!c.field(&id, "authorized").is_empty(), "the go is kept");
    // the authenticated pilot, with that go
    put_ticket(&c, TID, &id, NOW + 30_000);
    let (code, line) = envelope(&c, &id, &[], &format!("{TID}\n"));
    assert_eq!((code, line.as_str()), (0, "taken"));
    assert_eq!(c.settled(&id)["result"], "success");
    assert!(c.log(&id).contains("never"));
}

#[test]
fn a_go_whose_work_item_is_lost_is_cleared_whoever_asks() {
    let own = &["--chantier", "x", "--project", "b"][..];
    let callers = [(S1, &[][..]), (&[("ANVIL_SESSION", "ext-1")], own)];
    for (n, (vars, extra)) in callers.into_iter().enumerate() {
        let c = ctx(&format!("lost-go-{n}"));
        copy_owned_by_b(&c);
        let id = c.granted("lost", "touch ran.txt", &["--chantier", "x"]);
        let other = c.store.parent().unwrap().join("rb");
        std::fs::create_dir_all(&other).unwrap();
        declare(&c, "b", other.to_str().unwrap());
        let ask = || {
            let r = support::run(&mut c.run_cmd(&id, vars, extra));
            failure(&doc(&r)).2
        };
        assert_eq!(ask(), "gesture_revision_stale");
        assert_eq!(c.field(&id, "authorized"), "");
        assert!(c.field(&id, "stale").contains("origin_changed"));
        // the repository coming back revives nothing
        copy_owned_by_b(&c);
        assert_eq!(ask(), "gesture_not_authorized");
        assert!(!c.copy.join("ran.txt").exists());
    }
}

/// Every run tried while the repository is another project's, the ones refused before the origin
/// is reached included.
#[test]
fn any_run_tried_after_a_move_clears_the_go() {
    let ext = &[("ANVIL_SESSION", "ext-1")][..];
    let x = &["--chantier", "x"][..];
    // (caller, its flags, scope of the gesture, the refusal without a move)
    let cases = [
        (ext, x, "draft", "name_ambiguous"),
        (S1, &[][..], "merge", "merge_not_pinned"),
    ];
    for (n, (vars, extra, scope, before)) in cases.into_iter().enumerate() {
        let c = ctx(&format!("tried-{n}"));
        copy_owned_by_b(&c);
        let id = c.granted("tried", "touch ran.txt", x);
        c.put(&id, "scope", scope);
        let ask = || {
            let r = support::run(&mut c.run_cmd(&id, vars, extra));
            failure(&doc(&r)).2
        };
        assert_eq!(ask(), before);
        assert!(!c.field(&id, "authorized").is_empty(), "the go is kept");
        move_copy_to_a(&c);
        assert_eq!(ask(), "gesture_revision_stale", "{before}");
        assert_eq!(c.field(&id, "authorized"), "", "{before}");
        assert!(!c.copy.join("ran.txt").exists());
    }
}

#[test]
fn a_go_given_before_the_origin_was_sealed_runs_nothing_until_deposited_again() {
    let c = ctx("old-go");
    let id = c.granted("old", "touch ran.txt", &[]);
    let sealed: Vec<String> = serde_json::from_str(&c.field(&id, "fingerprint")).unwrap();
    let old = [&sealed[..7], &sealed[sealed.len() - 1..]].concat();
    c.put(&id, "fingerprint", &json!(old).to_string());
    c.grant(&id);
    let r = c.reading(&id);
    assert_eq!(
        (&r["state"], &r["stale"]["reason"]),
        (&json!("stale"), &json!("origin_changed"))
    );
    // deposited again from the same head: same gesture, the old go is gone
    assert_eq!(c.deposit_cmd("old", "touch ran.txt", &[]), id);
    assert_eq!(c.field(&id, "authorized"), "");
    assert_eq!(c.refusal_of(&id, S1), "gesture_not_authorized");
    assert!(!c.copy.join("ran.txt").exists());
    c.grant(&id);
    assert_eq!(c.run(&id, S1).0, 0);
    assert_eq!(c.settled(&id)["result"], "success");
}

// ---- the merge of a pull request (ST-208 N-a) ----

/// Stands for the head of the reviewed branch in what the fixture writes and reads back.
const HEAD: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
/// The same for the commit of `main` it forks from.
const BASE: &str = "cccccccccccccccccccccccccccccccccccccccc";
const MOVED: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

/// A `gh` that never reaches GitHub. It reads the pull request from `pull.json`, logs each merge
/// with its token in `merges`, then answers `code`; `after.json` is the pull request from then on.
const FAKE_GH: &str = r#"#!/bin/sh
at=$(pwd)
cd "$FAKE_GH_DIR" || exit 9
case "$*" in
  "auth token --user "*) echo "tok-$4" ;;
  "api repos/acme/app/pulls/36") echo r >> reads; cat pull.json || { echo "gh: down (HTTP 502)" >&2; exit 1; } ;;
  "api graphql "*) cat rules.json || { echo "gh: down (HTTP 502)" >&2; exit 1; } ;;
  "api -X "*)
    echo "$GH_TOKEN|$GITHUB_TOKEN$GH_ENTERPRISE_TOKEN$GITHUB_ENTERPRISE_TOKEN$GH_HOST|$*" >> merges
    echo "$at" > cwd
    rm -f pull.json; [ -f after.json ] && mv after.json pull.json
    [ -f slow ] && exec sleep 30
    exit "$(cat code)" ;;
  *) echo "gh: Not Found (HTTP 404)" >&2; exit 1 ;;
esac
"#;

fn pull(state: &str, head: &str, base: &str) -> String {
    let (word, merged) = match state {
        "merged" => ("closed", true),
        w => (w, false),
    };
    json!({"state": word, "merged": merged, "updated_at": "2026-12-05T10:00:00Z",
        "head": {"sha": head}, "base": {"ref": base}})
    .to_string()
}

/// What GitHub says of pull request 36: whether its checks pass, and what its rules answer.
fn rules(mergeable: &str, checks: &str, state: &str) -> String {
    rules_of("OPEN", "main", mergeable, checks, state)
}

fn rules_of(pr: &str, base: &str, mergeable: &str, checks: &str, state: &str) -> String {
    let node = json!({
        "number": 36, "title": "t", "state": pr, "isDraft": false, "isCrossRepository": false,
        "additions": 1, "deletions": 1, "updatedAt": "x", "headRefName": "h", "headRefOid": HEAD,
        "baseRefName": base, "baseRefOid": BASE, "body": "b", "mergeable": mergeable,
        "mergeStateStatus": state, "reviewDecision": null, "author": null,
        "repository": {"nameWithOwner": "acme/app"}, "mergeCommit": null,
        "files": {"nodes": []}, "changedFiles": 0,
        "commits": {"nodes": [{"commit": {"statusCheckRollup": {"state": checks}}}]}
    });
    // one answer for the read of the pull request and for the listing of `prs.refresh`
    let none = json!({"issueCount": 0, "nodes": []});
    json!({"data": {"viewer": {"login": "alice"}, "a": {"issueCount": 1, "nodes": [node]},
        "r": none, "m": none, "repository": {"pullRequest": node}}})
    .to_string()
}

/// A merge gesture of pull request 36, its repository in the employer environment of `alice`.
struct Merge {
    c: Ctx,
    id: String,
    gh: std::path::PathBuf,
    path: String,
    /// The commits `HEAD` and `BASE` stand for.
    head: String,
    base: String,
}

impl Merge {
    /// Pull request 36 changes `a.txt` to `two`, reviewed and reported.
    fn new(tag: &str) -> Self {
        Self::on(tag, "a.txt", "two\n")
    }

    /// The same, the branch writing `text` in `file`.
    fn on(tag: &str, file: &str, text: &str) -> Self {
        let c = ctx(tag);
        c.own_repo();
        let gh = c.store.parent().unwrap().join("bin");
        std::fs::create_dir_all(&gh).unwrap();
        write_exec(&gh.join("gh"), FAKE_GH, &[]);
        let path = std::env::var("PATH").unwrap_or_default();
        let rev = |at: &str| {
            let out = Command::new("git")
                .arg("-C")
                .arg(&c.copy)
                .args(["rev-parse", at])
                .output()
                .unwrap();
            String::from_utf8_lossy(&out.stdout).trim().to_string()
        };
        let base = rev("HEAD");
        let origin = "https://github.com/acme/app";
        git(&c.copy, &["remote", "add", "origin", origin]);
        git(&c.copy, &["switch", "-q", "-c", "h"]);
        std::fs::write(c.copy.join(file), text).unwrap();
        git(&c.copy, &["add", file]);
        git(&c.copy, &["commit", "-qm", "two"]);
        let head = rev("HEAD");
        for module in ["prs", "diff"] {
            c.ok(&["module", "enable", "--module", module]);
        }
        let m = Merge {
            path: format!("{}:{path}", gh.display()),
            id: String::new(),
            c,
            gh,
            head,
            base,
        };
        m.put_prs("account", &[("login", "alice")]);
        m.file("pull.json", &pull("open", HEAD, "main"));
        m.file("rules.json", &rules("MERGEABLE", "SUCCESS", "CLEAN"));
        m.file("code", "0");
        let real = std::fs::canonicalize(&m.c.copy).unwrap();
        let copy = real.to_string_lossy().into_owned();
        m.put("diff", "clone", "acme/app", "path", &copy);
        m.cli(&["prs", "refresh", "--environment", "employer"]);
        m.cli(&["diff", "report", "--pr", PR36, "--head", &m.head]);
        let args = [
            &["agents", "gesture", "authorize", "--tool", "claude"][..],
            &["--repo", &copy, "--copy", &copy, "--scope", "merge"],
            &["--title", "Merge PR 36 of app"],
            &["--object", "code_review:acme/app#36"],
        ]
        .concat();
        let (code, d) = m.c.with(&args, S1);
        assert_eq!(code, 0, "{d}");
        Merge { id: id_of(&d), ..m }
    }

    fn real(&self, text: &str) -> String {
        text.replace(HEAD, &self.head).replace(BASE, &self.base)
    }

    fn file(&self, name: &str, text: &str) {
        std::fs::write(self.gh.join(name), self.real(text)).unwrap();
    }

    fn put(&self, module: &str, category: &str, id: &str, field: &str, value: &str) {
        let lc = LocalChange {
            record: RecordId {
                module: module.into(),
                category: category.into(),
                id: id.into(),
            },
            change: Change::field(field, self.real(value).as_bytes()),
            author: Author::UiUser,
        };
        ready(self.c.store_handle().apply_local(NOW, &[lc])).expect("put");
    }

    /// A command of the CLI on the fake GitHub; its data.
    fn cli(&self, args: &[&str]) -> Json {
        let vars = [
            ("PATH", self.path.as_str()),
            ("FAKE_GH_DIR", self.gh.to_str().unwrap()),
        ];
        let (code, d) = self.c.with(args, &vars);
        assert_eq!(code, 0, "{args:?}: {d}");
        d
    }

    /// Fields of the record `prs/<category>/employer`.
    fn put_prs(&self, category: &str, fields: &[(&str, &str)]) {
        for (k, v) in fields {
            self.put("prs", category, "employer", k, v);
        }
    }

    /// The pilot's go on `HEAD` into `main`.
    fn grant(&self) {
        self.grant_head(HEAD);
    }

    fn grant_head(&self, head: &str) {
        let fp = self.c.field(&self.id, "fingerprint");
        let head = self.real(head);
        let a = json!({"at": 1, "fingerprint": fp, "head": head, "target_branch": "main"});
        self.c.put(&self.id, "authorized", &a.to_string());
    }

    /// The machine's own tokens are set: no call may use them.
    fn run_with(&self, more: &[(&str, &str)]) -> Command {
        let dir = self.gh.to_str().unwrap();
        let own = [
            ("PATH", self.path.as_str()),
            ("FAKE_GH_DIR", dir),
            ("GH_TOKEN", "ambient"),
            ("GITHUB_TOKEN", "ambient"),
            ("GH_ENTERPRISE_TOKEN", "ambient"),
            ("GITHUB_ENTERPRISE_TOKEN", "ambient"),
            ("GH_HOST", "ghe.example.com"),
        ];
        self.c.run_cmd(&self.id, &[&own[..], more].concat(), &[])
    }

    fn run(&self) -> (i32, Json) {
        let r = support::run(&mut self.run_with(&[]));
        (r.code, doc(&r))
    }

    fn merges(&self) -> String {
        let all = std::fs::read_to_string(self.gh.join("merges")).unwrap_or_default();
        all.replace(&self.head, HEAD)
    }

    fn show(&self) -> Json {
        let d = self.c.ok(&["agents", "gesture", "show", "--id", &self.id]);
        serde_json::from_str(&d.to_string().replace(&self.head, HEAD)).unwrap()
    }
}

const PR36: &str = "acme/app#36";

const PUT: &str = "api -X PUT repos/acme/app/pulls/36/merge -f merge_method=merge -f sha=";

#[test]
fn a_merge_go_runs_the_one_fixed_call_as_the_account_of_its_repository() {
    let m = Merge::new("merge-ok");
    m.file("after.json", &pull("merged", HEAD, "main"));
    m.grant();
    let (code, d) = m.run();
    assert_eq!(code, 0, "{d}");
    let o = m.c.settled(&m.id);
    assert_eq!(
        (o["result"].as_str(), o["cause"].as_str()),
        (Some("success"), Some("exited"))
    );
    assert_eq!(m.merges(), format!("tok-alice||{PUT}{HEAD}\n"));
    let cwd = std::fs::read_to_string(m.gh.join("cwd")).unwrap();
    assert_eq!(cwd, "/\n", "never in the copy an agent writes");
    assert_eq!(m.c.signals(), Vec::<String>::new());
    assert_eq!(m.c.status(&m.id), "done");
    assert!(!m.c.log(&m.id).contains("tok-alice"), "no token in the log");
}

#[test]
fn a_pull_request_that_moved_since_the_go_is_not_merged() {
    for (tag, now, reason, word) in [
        ("head", pull("open", MOVED, "main"), "pr_head_moved", MOVED),
        (
            "base",
            pull("open", HEAD, "release"),
            "target_moved",
            "release",
        ),
    ] {
        let m = Merge::new(&format!("merge-moved-{tag}"));
        m.grant();
        m.file("pull.json", &now);
        let (code, d) = m.run();
        assert_eq!(
            (code, failure(&d).2.as_str()),
            (1, "gesture_revision_stale")
        );
        assert!(d.to_string().contains(word), "{d}");
        assert_eq!(m.merges(), "", "{tag}");
        assert_eq!(m.c.field(&m.id, "authorized"), "", "{tag}");
        assert_eq!(m.show()["stale_reason"], reason);
    }
}

/// The call itself would let an administrator's account through (`gh pr merge` does not).
#[test]
fn a_pull_request_its_branch_s_rules_hold_back_is_not_merged() {
    let cases = [
        ("blocked", "MERGEABLE", "FAILURE", "BLOCKED", "pr_blocked"),
        ("behind", "MERGEABLE", "SUCCESS", "BEHIND", "pr_behind"),
        ("dirty", "CONFLICTING", "SUCCESS", "DIRTY", "pr_conflict"),
        (
            "unknown",
            "UNKNOWN",
            "SUCCESS",
            "UNKNOWN",
            "pr_mergeability_unknown",
        ),
    ];
    for (tag, mergeable, checks, state, want) in cases {
        let m = Merge::new(&format!("merge-rules-{tag}"));
        m.grant();
        m.file("rules.json", &rules(mergeable, checks, state));
        let (code, d) = m.run();
        assert_eq!((code, failure(&d).2.as_str()), (1, want), "{d}");
        assert_eq!(m.merges(), "", "{tag}");
        assert_ne!(m.c.field(&m.id, "authorized"), "", "{tag}: the go is kept");
        // lifted: the same go merges
        m.file("rules.json", &rules("MERGEABLE", "SUCCESS", "CLEAN"));
        assert_eq!(m.run().0, 0, "{tag}");
        m.c.settled(&m.id);
        assert_eq!(m.merges().lines().count(), 1, "{tag}");
    }
    let m = Merge::new("merge-rules-unread");
    m.grant();
    std::fs::remove_file(m.gh.join("rules.json")).unwrap();
    let (code, d) = m.run();
    assert_eq!((code, failure(&d).2.as_str()), (1, "patch_unreadable"));
    assert_eq!(m.merges(), "");
}

/// Merged or closed between two reads: said as such, not as "not computed yet".
#[test]
fn a_pull_request_that_is_no_longer_open_is_not_merged_again() {
    for (state, word) in [("MERGED", "already merged"), ("CLOSED", "closed")] {
        let m = Merge::new(&format!("merge-over-{word}").replace(' ', "-"));
        m.grant();
        let over = rules_of(state, "main", "UNKNOWN", "SUCCESS", "UNKNOWN");
        m.file("rules.json", &over);
        let (code, d) = m.run();
        assert_eq!((code, failure(&d).2.as_str()), (1, "pr_not_open"));
        assert!(d.to_string().contains(word), "{d}");
        assert_eq!(m.merges(), "", "{state}");
    }
}

/// Moved between the two reads of one run: the next run says where it went.
#[test]
fn a_pull_request_that_moves_during_the_checks_is_not_merged() {
    let m = Merge::new("merge-moving");
    m.grant();
    let moved = rules_of("OPEN", "release", "MERGEABLE", "SUCCESS", "CLEAN");
    m.file("rules.json", &moved);
    let (code, d) = m.run();
    assert_eq!((code, failure(&d).2.as_str()), (1, "patch_unreadable"));
    assert_eq!(m.merges(), "");
}

/// A check the branch does not require is the pilot's call.
#[test]
fn a_failing_check_the_branch_does_not_require_holds_nothing_back() {
    let m = Merge::new("merge-unstable");
    m.file("rules.json", &rules("MERGEABLE", "FAILURE", "UNSTABLE"));
    m.grant();
    assert_eq!(m.run().0, 0);
    m.c.settled(&m.id);
    assert_eq!(m.merges().lines().count(), 1);
}

/// GitHub can merge and lose its answer: the pull request says what happened.
#[test]
fn a_merge_call_that_fails_is_judged_by_the_pull_request() {
    let cases = [
        ("done", Some(pull("merged", HEAD, "main")), "success"),
        ("other", Some(pull("merged", MOVED, "main")), "failure"),
        ("open", Some(pull("open", HEAD, "main")), "failure"),
        ("down", None, "unknown"),
    ];
    for (tag, after, want) in cases {
        let m = Merge::new(&format!("merge-fail-{tag}"));
        m.file("code", "1");
        if let Some(a) = &after {
            m.file("after.json", a);
        }
        m.grant();
        assert_eq!(m.run().0, 0, "{tag}");
        let o = m.c.settled(&m.id);
        assert_eq!(o["result"], want, "{tag}: {o}");
        assert_eq!(m.merges().lines().count(), 1, "{tag}");
    }
}

/// The window GitHub leaves open: it binds the head of a merge, not its target.
#[test]
fn a_merge_into_another_branch_than_the_go_s_alerts_the_pilot() {
    let m = Merge::new("merge-elsewhere");
    m.file("after.json", &pull("merged", HEAD, "release"));
    m.grant();
    assert_eq!(m.run().0, 0);
    assert_eq!(m.c.settled(&m.id)["result"], "success");
    until("the alert", || {
        let all = m.c.signals().join("|");
        all.contains("Merge PR 36 of app: merged into release, the go was for main")
    });
}

#[test]
fn a_merge_whose_branch_cannot_be_read_back_alerts_the_pilot() {
    let m = Merge::new("merge-unread-back");
    m.grant();
    assert_eq!(m.run().0, 0);
    assert_eq!(m.c.settled(&m.id)["result"], "success");
    until("the alert", || {
        let all = m.c.signals().join("|");
        all.contains(
            "Merge PR 36 of app: merged, but its branch could not be checked; the go was for main",
        )
    });
}

#[test]
fn a_merge_call_cut_by_the_time_limit_is_judged_by_the_pull_request() {
    for (tag, state, want) in [("done", "merged", "success"), ("open", "open", "unknown")] {
        let m = Merge::new(&format!("merge-slow-{tag}"));
        m.c.set_d_exec(1);
        m.file("slow", "");
        m.file("after.json", &pull(state, HEAD, "main"));
        m.grant();
        assert_eq!(m.run().0, 0, "{tag}");
        let o = m.c.settled(&m.id);
        assert_eq!(
            (o["result"].as_str(), o["cause"].as_str()),
            (Some(want), Some("timeout")),
            "{tag}"
        );
    }
}

/// A go for another commit given while the first one is being checked.
#[test]
fn a_go_replaced_after_the_checks_does_not_merge() {
    let m = Merge::new("merge-race");
    m.grant();
    let pause = m.c.store.parent().unwrap().join("pause");
    std::fs::write(&pause, "").unwrap();
    let vars = [("ANVIL_TEST_PAUSE_FILE", pause.to_str().unwrap())];
    let mut k = m
        .run_with(&vars)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    // the take reads the go before the pull request
    until("the pull request is read", || m.gh.join("reads").exists());
    m.grant_head(MOVED);
    std::fs::remove_file(&pause).unwrap();
    assert_eq!(k.wait().unwrap().code(), Some(1));
    assert_eq!(m.merges(), "");
    assert_eq!(m.c.field(&m.id, "executing"), "");
}

#[test]
fn a_sandbox_store_merges_nothing() {
    let m = Merge::new("merge-sandbox");
    m.grant();
    let marker = m.c.store.with_file_name("sandbox");
    std::fs::write(marker, "anvil-sandbox v1\n").unwrap();
    let (code, d) = m.run();
    assert_eq!(
        (code, failure(&d).2.as_str()),
        (1, "gesture_exec_unavailable")
    );
    assert_eq!(m.merges(), "");
    assert_eq!(m.c.field(&m.id, "executing"), "");
}

/// T-f: the branch and the head come from the last refresh of the pull requests, no forge call.
#[test]
fn a_merge_gesture_shows_what_its_go_is_for() {
    let m = Merge::new("merge-show");
    std::fs::remove_file(m.gh.join("pull.json")).unwrap();
    let read = |d: &Json| ["target_branch", "head", "command"].map(|k| d[k].clone());
    // the fixture refreshed once for its report: start from a list without this pull request
    let none = json!({"prs": [], "truncated": false, "viewer": "alice"}).to_string();
    m.put_prs(
        "snapshot",
        &[("body", &none), ("account", "alice"), ("fetched_at", "1")],
    );
    assert_eq!(read(&m.show()), [Json::Null, Json::Null, Json::Null]);
    let row = |n: u32, head: &str, base: &str| json!({"locator": format!("acme/app#{n}"), "head": head, "base": base, "state": "open"});
    let rows = json!([row(35, HEAD, "main"), row(36, MOVED, "release")]);
    let body = json!({"prs": rows, "truncated": false, "viewer": "alice"}).to_string();
    let snap = |account: &str| {
        m.put_prs(
            "snapshot",
            &[
                ("body", body.as_str()),
                ("account", account),
                ("fetched_at", "1"),
            ],
        );
    };
    snap("bob");
    assert_eq!(read(&m.show())[1], Json::Null, "another account's list");
    snap("alice");
    let shown =
        |branch: &str, head: &str| [json!(branch), json!(head), json!(format!("gh {PUT}{head}"))];
    assert_eq!(read(&m.show()), shown("release", MOVED));
    // once given, the go is what is shown
    m.grant();
    assert_eq!(read(&m.show()), shown("main", HEAD));
    // a go of an earlier version holds no head: none is made up
    let fp = m.c.field(&m.id, "fingerprint");
    let old = json!({"at": 1, "fingerprint": fp, "target_branch": "main"});
    m.c.put(&m.id, "authorized", &old.to_string());
    assert_eq!(read(&m.show())[1], Json::Null);
}

/// GitHub's names ignore case.
#[test]
fn a_pull_request_named_in_another_case_is_found_in_the_last_refresh() {
    let m = Merge::new("merge-case");
    let row = json!({"locator": "Acme/App#36", "head": HEAD, "base": "main", "state": "open"});
    let body = json!({"prs": [row], "truncated": false, "viewer": "alice"}).to_string();
    let snap = [
        ("body", body.as_str()),
        ("account", "alice"),
        ("fetched_at", "1"),
    ];
    m.put_prs("snapshot", &snap);
    assert_eq!(m.show()["head"], HEAD);
    // once merged, the list says nothing of what was merged
    m.file("after.json", &pull("merged", HEAD, "main"));
    m.grant();
    assert_eq!(m.run().0, 0);
    m.c.settled(&m.id);
    assert_eq!(m.c.status(&m.id), "done");
    assert_eq!(m.show()["head"], Json::Null);
}

// ---- ST-223: the merge verdict on the gesture run (RG-20 b, RG-21, RG-23)

/// The refused run: nothing merged, and the outcome of the gesture says why.
fn refused_run(m: &Merge, id: &str) -> Json {
    let (code, d) = m.run();
    assert_eq!(code, 1, "{d}");
    assert_eq!(failure(&d).2, id, "{d}");
    assert_eq!(m.merges(), "");
    // the lease is released and the go is not consumed
    assert_eq!(m.c.field(&m.id, "executing"), "");
    assert_ne!(m.c.field(&m.id, "authorized"), "");
    let outcome = m.c.field(&m.id, "last_outcome");
    assert!(outcome.contains(id), "outcome: {outcome:?}");
    d
}

#[test]
fn a_refusal_given_between_the_go_and_the_run_stops_the_run() {
    let m = Merge::new("merge-late-refusal");
    m.grant();
    let old = anvil_diff::verdict::Review {
        decision: "d-old".into(),
        state: anvil_diff::verdict::State::Rejected,
        reason: None,
        head: m.head.clone(),
        digest: "x".into(),
        summary: "Old".into(),
        at: 5,
        analysis: None,
    };
    let body = String::from_utf8(old.to_body()).unwrap();
    let key = anvil_diff::verdict::key(PR36, "d-old");
    m.put("diff", "review", &key, "body", &body);
    let d = refused_run(&m, "merge_refused");
    let text = d.to_string();
    assert!(text.contains("objection_open"), "{text}");
}

#[test]
fn a_run_with_review_switched_off_merges_nothing_and_the_same_go_merges_once_it_is_on() {
    let m = Merge::new("merge-diff-off");
    m.file("after.json", &pull("merged", HEAD, "main"));
    m.grant();
    m.c.ok(&["module", "disable", "--module", "diff"]);
    refused_run(&m, "diff_module_off");
    m.c.ok(&["module", "enable", "--module", "diff"]);
    let (code, d) = m.run();
    assert_eq!(code, 0, "{d}");
    m.c.settled(&m.id);
    assert_eq!(m.merges(), format!("tok-alice||{PUT}{HEAD}\n"));
}

/// A change too large to analyse: the analysis row alone refuses, and may be overridden.
fn unanalysable(tag: &str) -> Merge {
    let big: String = (0..60_000).map(|i| format!("row {i}\n")).collect();
    let m = Merge::on(tag, "a.txt", &big);
    m.file("after.json", &pull("merged", HEAD, "main"));
    m
}

const WHY: &str = "read by hand";

/// The record of `diff.override` on what the gate refuses; a pilot action no CLI can call.
fn lift(m: &Merge) {
    let gate = m.cli(&["diff", "gate", "--pr", PR36, "--head", &m.head]);
    let rows = gate["rows"].as_array().expect("rows");
    let refused: Vec<&Json> = rows.iter().filter(|r| r["state"] == "refused").collect();
    assert_eq!(refused.len(), 1, "{gate}");
    assert_eq!(refused[0]["dimension"], "analysis");
    let code = refused[0]["reasons"][0]["code"].as_str().unwrap();
    let seen = m.cli(&["diff", "reviews", "--pr", PR36]);
    let body = json!({"at": NOW, "codes": [code], "head": m.head, "reason": WHY,
        "report": seen["report"], "version": seen["review_version"]});
    m.put(
        "diff",
        "override",
        &format!("{PR36}/{NOW}"),
        "body",
        &body.to_string(),
    );
}

/// The outcome of the run under way, once it is over and names the override.
fn kept(m: &Merge) -> String {
    until("the override in the outcome", || {
        m.c.field(&m.id, "executing").is_empty() && m.c.field(&m.id, "last_outcome").contains(WHY)
    });
    m.c.field(&m.id, "last_outcome")
}

#[test]
fn an_overridden_refusal_lets_the_same_go_merge_and_is_kept_with_its_outcome() {
    let m = unanalysable("merge-run-over");
    m.grant();
    refused_run(&m, "merge_refused");
    lift(&m);
    let (code, d) = m.run();
    assert_eq!(code, 0, "{d}");
    let outcome = kept(&m);
    assert!(outcome.contains("success"), "{outcome}");
    assert_eq!(m.merges(), format!("tok-alice||{PUT}{HEAD}\n"));
}

#[test]
fn the_override_is_in_the_outcome_of_a_gesture_that_never_ran_before() {
    let m = unanalysable("merge-run-first");
    lift(&m);
    m.grant();
    let (code, d) = m.run();
    assert_eq!(code, 0, "{d}");
    let outcome = kept(&m);
    assert!(outcome.contains("success"), "{outcome}");
}

#[test]
fn the_override_is_never_written_in_the_outcome_of_an_earlier_run() {
    let m = unanalysable("merge-run-earlier");
    m.grant();
    refused_run(&m, "merge_refused");
    let earlier = m.c.field(&m.id, "last_outcome");
    lift(&m);
    // the merge call hangs until the time limit: this run has no outcome yet
    m.file("slow", "");
    m.c.set_d_exec(10);
    let (code, d) = m.run();
    assert_eq!(code, 0, "{d}");
    m.c.running(&m.id);
    assert_eq!(m.c.field(&m.id, "last_outcome"), earlier);
    kept(&m);
}

#[test]
fn a_decision_the_pilot_rejects_after_the_go_stops_the_run() {
    let toml = "[package]\nname = \"x\"\nversion = \"0.1.0\"\n[dependencies]\nserde = \"1\"\n";
    let m = Merge::on("merge-late-verdict", "Cargo.toml", toml);
    m.grant();
    let seen = m.cli(&["diff", "reviews", "--pr", PR36]);
    let decision = &seen["decisions"][0];
    let id = decision["id"].as_str().expect("a decision of the report");
    // the record of `diff.verdict`, a pilot action no CLI can call
    let body = json!({"at": NOW, "contents": [], "decision": id, "head": m.head, "reason": "no",
        "report": seen["report"], "review_revision": decision["review_revision"],
        "snapshot": {}, "verdict": "rejected"});
    let key = format!("{PR36}/{id}/{NOW}");
    m.put("diff", "review-log", &key, "body", &body.to_string());
    let owed = m.cli(&["diff", "reviews", "--pr", PR36]);
    assert_eq!(owed["rejections"]["carriers"][0]["id"], id, "{owed}");
    let text = refused_run(&m, "merge_refused").to_string();
    assert!(text.contains("rejection_outstanding"), "{text}");
}
