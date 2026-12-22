//! ST-221 (RG-221-2 to 6): a resume whose process started but whose delivery is uncertain. The
//! real Claude adapter runs a fake `claude` script that logs each resume call; no real tool.

use std::os::unix::fs::PermissionsExt;
use std::time::Duration;

use anvil_agents::adapters::claude_code::ClaudeCode;

use super::*;

const OVERCAP: &str = "head -c 1048577 /dev/zero | tr '\\0' a";
const SLEEP: &str = "sleep 5";
const OK: &str = "echo 'backgrounded · fk1 · woken'";

/// A world with a stopped session `s-1` (reference `fk1`) and a fake `claude` in `dir/fake`.
struct U {
    w: W,
    bin: String,
}

fn u(tag: &str, resume: &str) -> U {
    let w = w_with(tag, SimLauncher::new());
    let fake = w.dir.join("fake");
    std::fs::create_dir_all(&fake).unwrap();
    let d = fake.display();
    let script = format!(
        "#!/bin/sh\ncase \"$1\" in\n  --bg) [ \"$2\" = --resume ] && {{ echo \"$3\" >> {d}/resume.log; sh {d}/resume.sh; }} ;;\n  agents) echo '[{{\"id\":\"fk1\",\"name\":\"an-s-1\",\"kind\":\"background\",\"state\":\"stopped\"}}]' ;;\nesac\n"
    );
    let bin = fake.join("claude");
    std::fs::write(&bin, script).unwrap();
    std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o755)).unwrap();
    let u = U {
        w,
        bin: bin.display().to_string(),
    };
    u.script(resume);
    let copy = u.w.dir.join("work/c/s-1");
    std::fs::create_dir_all(&copy).unwrap();
    let fields = vec![
        ("chantier", "c".into()),
        ("role", "story-writer".into()),
        ("repo", "/w".into()),
        ("copy", copy.display().to_string()),
        ("tool", "claude".into()),
        ("tool_ref", "fk1".into()),
        ("state", "stopped".into()),
        ("digest", "d".into()),
    ];
    u.w.put("session", "s-1", fields);
    u.w.refresh();
    u
}

impl U {
    fn script(&self, body: &str) {
        std::fs::write(self.w.dir.join("fake/resume.sh"), body).unwrap();
    }

    fn calls(&self) -> usize {
        std::fs::read_to_string(self.w.dir.join("fake/resume.log"))
            .unwrap_or_default()
            .lines()
            .count()
    }

    fn call(&self, name: &str, kv: &[(&str, &str)]) -> Result<Value, ActionError> {
        let launcher =
            ClaudeCode::new(self.bin.clone()).with_launch_timeout(Duration::from_millis(300));
        let agents = Agents::new(SimRepo::default(), SimForge::default())
            .with_data(self.w.dir.clone())
            .with_launcher(launcher);
        let ctx = self.w.ctx();
        let args = super::super::super::chantier::tests::pilot_rev(&ctx, name, val(kv));
        let run: LocalBoxFuture<'_, _> = agents.execute(name, args, &ctx);
        block_on(run).expect("ready")
    }

    fn ticks(&self, n: usize) {
        for _ in 0..n {
            self.call("agents.session.refresh", &[]).expect("refresh");
        }
    }

    /// A pending push of the pilot for `s-1`.
    fn queue(&self, key: &str) {
        let text = format!("Anvil: message from the pilot: hello [{key}]");
        let fields = vec![
            ("session", "s-1".into()),
            ("origin", "pilot".into()),
            ("kind", "pilot".into()),
            ("text", text),
            ("state", "pending".into()),
            ("attempts", "0".into()),
            ("created_at", "1".into()),
        ];
        self.w.put("push", key, fields);
    }

    fn push(&self, key: &str, k: &str) -> String {
        self.w.field("push", key, k)
    }

    /// The session is as before: stopped, not lost, reference and copy kept.
    fn session_is_untouched(&self) {
        let row = self.w.session_row("s-1");
        assert_eq!(txt(&row, "state"), "stopped");
        for k in ["lost", "lost_why", "lost_at"] {
            assert_eq!(self.w.field("session", "s-1", k), "", "{k}");
        }
        assert_eq!(self.w.field("session", "s-1", "tool_ref"), "fk1");
        assert!(std::path::Path::new(&self.w.field("session", "s-1", "copy")).is_dir());
    }
}

fn unconfirmed_once(tag: &str, resume: &str) {
    let u = u(tag, resume);
    u.queue("push-1");
    u.ticks(4);
    assert_eq!(u.calls(), 1, "the tool was called once, not once per tick");
    assert_eq!(u.push("push-1", "state"), "unconfirmed");
    assert_eq!(u.push("push-1", "attempts"), "0");
    assert!(u.push("push-1", "text").contains("hello"));
    assert!(!u.push("push-1", "unconfirmed_at").is_empty());
    assert!(!u.push("push-1", "error").is_empty());
    u.session_is_untouched();
    let row = u.w.session_row("s-1");
    assert_eq!(
        (
            num(&row, "pending_replies"),
            num(&row, "unconfirmed_replies")
        ),
        (0, 1)
    );
    let listed = u.w.pushes();
    assert_eq!(txt(&listed[0], "state"), "unconfirmed");
    assert!(!txt(&listed[0], "unconfirmed_at").is_empty());
    // a reconcile run later does not wake it again either
    u.call("agents.reconcile", &[]).expect("reconcile");
    u.ticks(2);
    assert_eq!(u.calls(), 1);
}

#[test]
fn a_timeout_after_start_keeps_the_push_unconfirmed_and_the_tool_is_called_once() {
    unconfirmed_once("timeout", SLEEP);
}

#[test]
fn output_over_the_cap_after_start_keeps_the_push_unconfirmed_and_the_tool_is_called_once() {
    unconfirmed_once("overcap", OVERCAP);
}

#[test]
fn a_direct_resume_keeps_its_prompt_as_an_unconfirmed_push() {
    let u = u("direct", SLEEP);
    let e = u
        .call(
            "agents.session.resume",
            &[("id", "s-1"), ("prompt", "keep going")],
        )
        .expect_err("uncertain");
    assert_eq!(e.id(), "delivery_unconfirmed");
    let pushes = u.w.pushes();
    assert_eq!(pushes.len(), 1);
    assert_eq!(txt(&pushes[0], "state"), "unconfirmed");
    assert_eq!(txt(&pushes[0], "text"), "keep going");
    u.session_is_untouched();
    u.ticks(3);
    assert_eq!(u.calls(), 1);
}

#[test]
fn a_direct_resume_without_a_prompt_is_refused_and_restores_the_state() {
    let u = u("direct-bare", SLEEP);
    let e = u
        .call("agents.session.resume", &[("id", "s-1")])
        .expect_err("uncertain");
    assert_eq!(e.id(), "delivery_unconfirmed");
    assert!(u.w.pushes().is_empty());
    u.session_is_untouched();
}

#[test]
fn resolve_resend_delivers_once_more_and_resolve_delivered_does_not() {
    let u = u("resolve", SLEEP);
    u.queue("push-1");
    u.ticks(2);
    assert_eq!(u.calls(), 1);
    u.script(OK);
    let out = u
        .call(
            "agents.push.resolve",
            &[("id", "push-1"), ("outcome", "resend")],
        )
        .expect("resolved");
    assert_eq!(
        (txt(&out, "id"), txt(&out, "state")),
        ("push-1".into(), "pending".into())
    );
    assert_eq!(u.push("push-1", "unconfirmed_at"), "");
    u.ticks(2);
    assert_eq!(u.calls(), 2, "the pilot's resend is one more delivery");
    assert_eq!(u.push("push-1", "state"), "delivered");

    u.script(SLEEP);
    u.queue("push-2");
    u.ticks(2);
    assert_eq!(u.push("push-2", "state"), "unconfirmed");
    let before = u.calls();
    let out = u
        .call(
            "agents.push.resolve",
            &[("id", "push-2"), ("outcome", "delivered")],
        )
        .expect("resolved");
    assert_eq!(txt(&out, "state"), "delivered");
    assert_eq!(u.push("push-2", "via"), "pilot");
    assert!(!u.push("push-2", "delivered_at").is_empty());
    u.ticks(2);
    assert_eq!(u.calls(), before, "nothing was sent");
}

#[test]
fn after_a_resend_a_certain_failure_retries_and_a_new_uncertainty_needs_the_pilot() {
    let u = u("resend-cycle", SLEEP);
    u.queue("push-1");
    u.ticks(1);
    let resend = || {
        u.call(
            "agents.push.resolve",
            &[("id", "push-1"), ("outcome", "resend")],
        )
        .expect("resolved");
    };
    resend();
    u.script("echo boom >&2; exit 1");
    u.ticks(2);
    assert_eq!(u.push("push-1", "state"), "pending");
    assert_eq!(u.push("push-1", "attempts"), "2");
    assert_eq!(
        u.calls(),
        3,
        "a certain failure is retried by the ordinary path"
    );
    u.script(SLEEP);
    u.ticks(1);
    assert_eq!(u.push("push-1", "state"), "unconfirmed");
    let calls = u.calls();
    u.ticks(3);
    assert_eq!(u.calls(), calls, "no retry after a new uncertain outcome");
    resend();
    assert_eq!(u.push("push-1", "attempts"), "0");
}

#[test]
fn resolve_refuses_an_unknown_a_settled_and_a_badly_worded_push() {
    let u = u("resolve-refused", OK);
    u.queue("push-1");
    let id = |kv: &[(&str, &str)]| {
        u.call("agents.push.resolve", kv)
            .expect_err("refused")
            .id()
            .to_string()
    };
    assert_eq!(
        id(&[("id", "nope"), ("outcome", "delivered")]),
        "push_unknown"
    );
    assert_eq!(
        id(&[("id", "push-1"), ("outcome", "delivered")]),
        "push_not_unconfirmed"
    );
    u.w.put("push", "push-1", vec![("state", "unconfirmed".into())]);
    assert_eq!(
        id(&[("id", "push-1"), ("outcome", "maybe")]),
        "outcome_invalid"
    );
}

#[test]
fn a_non_zero_exit_is_still_a_failed_try_that_may_retry() {
    let u = u("exit1", "echo boom >&2; exit 1");
    u.queue("push-1");
    u.ticks(1);
    assert_eq!(u.push("push-1", "state"), "pending");
    assert_eq!(u.push("push-1", "attempts"), "1");
    assert_eq!(u.push("push-1", "unconfirmed_at"), "");
}

#[test]
fn a_tick_on_a_stale_snapshot_cannot_deliver_a_push_that_settled_meanwhile() {
    let u = u("stale", SLEEP);
    u.queue("push-1");
    u.ticks(1);
    assert_eq!(u.push("push-1", "state"), "unconfirmed");
    // the session is back to stopped: only the push state stands between a second tool call and it
    let (agents, ctx) = (u.w.agents(), u.w.ctx());
    let plan = Plan::Pending(State::Stopped, "push-1".into());
    let e = block_on(agents.reserve_resume(&ctx, "s-1", None, plan))
        .expect("ready")
        .expect_err("settled");
    assert_eq!(e.id(), "push_settled");
    assert!(!u.push("push-1", "error").contains("push_settled"));
    assert_eq!(u.calls(), 1);
}

#[test]
fn another_pending_push_waits_while_the_session_has_an_unconfirmed_one() {
    let u = u("held", SLEEP);
    u.queue("push-1");
    u.ticks(1);
    u.script(OK);
    u.queue("push-2");
    u.ticks(3);
    assert_eq!(
        u.calls(),
        1,
        "push-2 must not wake a session with an unconfirmed message"
    );
    assert_eq!(u.push("push-2", "state"), "pending");
    u.call(
        "agents.push.resolve",
        &[("id", "push-1"), ("outcome", "delivered")],
    )
    .expect("resolved");
    u.ticks(2);
    assert_eq!(
        (u.calls(), u.push("push-2", "state").as_str()),
        (2, "delivered")
    );
}
