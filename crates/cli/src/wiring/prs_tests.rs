//! Module `prs` against the simulated forge and a real store (ST-53 T-3; matrix rows 1, 4, 5,
//! 14, 19 to 22, 24, 37 to 43, 47 to 59). The window and the gate: `serve/gate.rs`, `tests/serve.rs`.

use std::rc::Rc;

use anvil_core::{ActionError, Author, Context, Module, ModuleStore, SimClock, Value};
use anvil_prs::sim::{Script, SimPullForge};
use anvil_prs::{
    AccountError, Check, CheckState, ItemState, Listing, MergeAnswer, MergeError, Mergeable, Pr,
    PrState, PullForge, ReadError, Role, Token,
};
use anvil_sqlite::SqliteStore;

use super::*;
use crate::store::block_on;

const HEAD: &str = "0123456789abcdef0123456789abcdef01234567";
const OTHER: &str = "ffffffffffffffffffffffffffffffffffffffff";
const LOC: &str = "acme/app#7";

/// The simulator, shared with the module under test.
struct Shared(Rc<SimPullForge>, Rc<std::cell::Cell<bool>>);

impl PullForge for Shared {
    fn token(&self, login: &str) -> Result<Token, AccountError> {
        self.0.token(login)
    }
    fn list(&self, t: &Token) -> Result<Listing, ReadError> {
        assert!(!self.1.get(), "a read reached the forge: list");
        self.0.list(t)
    }
    fn get(&self, t: &Token, l: &str) -> Result<Pr, ReadError> {
        self.0.get(t, l)
    }
    fn merge(
        &self,
        t: &Token,
        l: &str,
        h: &str,
        title: &str,
        message: &str,
    ) -> Result<MergeAnswer, MergeError> {
        self.0.merge(t, l, h, title, message)
    }
}

fn clean() -> Pr {
    Pr {
        locator: LOC.into(),
        title: "Fix".into(),
        author: "agent".into(),
        base: "main".into(),
        head_ref: "x".into(),
        head: HEAD.into(),
        state: PrState::Open,
        draft: false,
        cross_repo: false,
        mergeable: Mergeable::Mergeable,
        merge_state: "clean".into(),
        checks: CheckState::Success,
        items: vec![],
        review: String::new(),
        roles: vec![Role::Assignee],
        additions: 1,
        deletions: 0,
        updated_at: "2026-12-07T10:00:00Z".into(),
        merge_sha: None,
        files: vec![],
        changed_files: 0,
        paths_truncated: false,
        base_oid: String::new(),
    }
}

struct Fixture {
    sim: Rc<SimPullForge>,
    /// While set, `list` panics (R-SNAP-1).
    deny: Rc<std::cell::Cell<bool>>,
    prs: Prs,
    store: SqliteStore,
    clock: SimClock,
}

fn fixture(tag: &str) -> Fixture {
    let dir = std::env::temp_dir().join(format!("anvil-prs-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let sim = Rc::new(SimPullForge::default());
    sim.sign_in("emp");
    sim.sign_in("per");
    sim.put(clean());
    let deny = Rc::new(std::cell::Cell::new(false));
    Fixture {
        prs: Prs::new(Shared(sim.clone(), deny.clone())),
        deny,
        sim,
        store: crate::store::open(&dir.join("s.db")).expect("store"),
        clock: SimClock::new(5_000),
    }
}

fn obj(kv: &[(&str, &str)]) -> Value {
    Value::Object(
        kv.iter()
            .map(|(k, v)| (k.to_string(), Value::Str(v.to_string())))
            .collect(),
    )
}

impl Fixture {
    fn run(&self, action: &str, input: Value) -> Result<Value, ActionError> {
        self.as_author(Author::UiUser, action, input)
    }

    fn as_author(&self, author: Author, action: &str, input: Value) -> Result<Value, ActionError> {
        let ctx = Context {
            projects: &[],
            author,
            clock: &self.clock,
            store: ModuleStore::new(&self.store, "prs", author, &self.clock),
            ai: None,
            principal: match author {
                Author::UiUser => anvil_core::Principal::Pilot,
                Author::CliUser => anvil_core::Principal::LocalCli,
                _ => anvil_core::Principal::Agent { session: None },
            },
        };
        block_on(Module::<SqliteStore>::execute(
            &self.prs, action, input, &ctx,
        ))
        .expect("store")
    }

    fn bind(&self, env: &str, login: &str) {
        self.run(
            "prs.account.set",
            obj(&[("environment", env), ("login", login)]),
        )
        .expect("bound");
    }

    fn merge_with(&self, extra: &[(&str, &str)]) -> Result<Value, ActionError> {
        let mut kv = vec![
            ("environment", "employer"),
            ("locator", LOC),
            ("head", HEAD),
            ("title", "Merge #7"),
            ("message", "body"),
        ];
        kv.extend_from_slice(extra);
        self.run("prs.merge", obj(&kv))
    }

    fn merge(&self) -> Result<Value, ActionError> {
        self.merge_with(&[])
    }

    fn merges(&self) -> Vec<(String, anvil_core::RecordState)> {
        let view = ModuleStore::new(&self.store, "prs", Author::UiUser, &self.clock);
        block_on(view.records("merge"))
            .expect("store")
            .expect("records")
    }

    fn calls(&self, op: &str) -> usize {
        self.sim.calls().iter().filter(|c| c.op == op).count()
    }
}

const EMP: &[(&str, &str)] = &[("environment", "employer")];

impl Fixture {
    /// `prs.refresh` for `employer`.
    fn refresh(&self, force: bool) -> Result<Value, ActionError> {
        let mut kv = EMP.to_vec();
        if force {
            kv.push(("force", "yes"));
        }
        self.run("prs.refresh", obj(&kv))
    }

    fn list(&self) -> Value {
        self.run("prs.list", obj(EMP)).expect("list")
    }

    fn rows(&self) -> Vec<Value> {
        let Value::List(rows) = field(&self.list(), "prs") else {
            panic!("rows")
        };
        rows
    }

    fn listing(&self, prs: Vec<Pr>) {
        let viewer = "emp".to_string();
        self.sim.set_listing(
            "emp",
            Listing {
                viewer,
                prs,
                truncated: false,
            },
        );
    }

    /// Every stored field of the snapshot of `employer`, as one text.
    fn snapshot_text(&self) -> String {
        let view = ModuleStore::new(&self.store, "prs", Author::UiUser, &self.clock);
        let st = block_on(view.state("snapshot", "employer"))
            .expect("store")
            .expect("state")
            .expect("snapshot");
        ["body", "status", "account"]
            .iter()
            .filter_map(|k| st.text(k))
            .collect::<Vec<_>>()
            .join("\n")
    }
}

fn id(r: Result<Value, ActionError>) -> String {
    r.map_or_else(|e| e.id().to_string(), |_| "ok".into())
}

fn field(v: &Value, k: &str) -> Value {
    let Value::Object(o) = v else {
        panic!("object")
    };
    o.get(k).cloned().unwrap_or_else(|| panic!("no {k}"))
}

#[test]
fn clean_merge_uses_the_employer_account_and_leaves_a_record() {
    let f = fixture("clean");
    f.bind("employer", "emp");
    f.bind("personal", "per");
    let out = f.merge().expect("merged");
    assert_eq!(field(&out, "merge_sha"), Value::Str(format!("m{HEAD}")));
    assert_eq!(field(&out, "recorded"), Value::Bool(true));
    assert_eq!(
        field(&out, "decision_check"),
        Value::Str("not_available".into())
    );
    let calls = f.sim.calls();
    assert!(calls.iter().all(|c| c.login == "emp"), "{calls:?}");
    let last = calls.last().expect("merge call");
    assert_eq!(
        (last.op, last.title.as_str(), last.message.as_str()),
        ("merge", "Merge #7", "body")
    );
    let records = f.merges();
    assert_eq!(records.len(), 1);
    let (rid, state) = &records[0];
    assert_eq!(rid, &format!("employer/{LOC}@{HEAD}"));
    assert_eq!(state.text("method").as_deref(), Some("merge"));
    assert_eq!(state.text("environment").as_deref(), Some("employer"));
    assert_eq!(state.text("override_reason"), None);
}

#[test]
fn the_list_of_an_environment_is_read_with_its_own_account() {
    let f = fixture("list");
    f.bind("employer", "emp");
    f.bind("personal", "per");
    f.run("prs.refresh", obj(&[("environment", "personal")]))
        .expect("refresh");
    assert_eq!(
        f.sim
            .calls()
            .iter()
            .map(|c| c.login.as_str())
            .collect::<Vec<_>>(),
        ["per"]
    );
}

#[test]
fn without_an_account_nothing_reaches_the_forge() {
    let f = fixture("unset");
    assert_eq!(id(f.merge()), "pr_account_unset");
    assert_eq!(
        id(f.run("prs.list", obj(&[("environment", "employer")]))),
        "pr_account_unset"
    );
    f.bind("employer", "nobody");
    assert_eq!(id(f.merge()), "pr_account_unavailable");
    assert!(f.sim.calls().is_empty());
    assert!(f.merges().is_empty());
}

#[test]
fn account_set_rejects_a_bad_login_and_writes_nothing() {
    let f = fixture("login");
    for bad in ["-x", &"a".repeat(40), "a b", ""] {
        let r = f.run(
            "prs.account.set",
            obj(&[("environment", "employer"), ("login", bad)]),
        );
        assert_eq!(id(r), "pr_input_invalid", "{bad:?}");
    }
    let listed = f.run("prs.account.list", obj(&[])).expect("list");
    let Value::List(rows) = field(&listed, "accounts") else {
        panic!("list")
    };
    assert_eq!(rows.len(), 2);
    assert!(
        rows.iter()
            .all(|r| matches!(r, Value::Object(o) if !o.contains_key("login")))
    );
}

#[test]
fn account_set_and_merge_are_pilot_only() {
    let f = fixture("pilot");
    let all = Module::<SqliteStore>::actions(&f.prs);
    let only: Vec<_> = all
        .iter()
        .filter(|a| a.pilot_only)
        .map(|a| a.name.as_str())
        .collect();
    assert_eq!(
        only,
        [
            "prs.account.set",
            "prs.account.connect",
            "prs.account.connection",
            "prs.merge"
        ]
    );
    let read: Vec<_> = all
        .iter()
        .filter(|a| !a.mutating)
        .map(|a| a.name.as_str())
        .collect();
    assert_eq!(
        read,
        [
            "prs.account.list",
            "prs.account.logins",
            "prs.list",
            "prs.version"
        ]
    );
    let refresh = all
        .iter()
        .find(|a| a.name == "prs.refresh")
        .expect("refresh");
    assert!(refresh.mutating && !refresh.pilot_only);
    let refused = anvil_core::check_pilot(&all[2], Author::Assistant).expect_err("refused");
    assert_eq!(refused.id(), "pilot_only");
}

#[test]
fn a_stale_head_is_refused_before_any_merge_call() {
    let f = fixture("stale");
    f.bind("employer", "emp");
    let other = "f".repeat(40);
    let r = f.merge_with(&[("head", other.as_str())]);
    assert_eq!(id(r), "pr_head_moved");
    assert_eq!(f.calls("merge"), 0);
    assert!(f.merges().is_empty());
}

#[test]
fn a_head_that_moves_during_the_call_is_refused_by_github() {
    let f = fixture("race");
    f.bind("employer", "emp");
    f.sim.race_after_next_get(&"e".repeat(40));
    assert_eq!(id(f.merge()), "pr_head_moved");
    assert_eq!(f.calls("merge"), 1);
    assert_eq!(f.sim.state_of(LOC), Some(PrState::Open));
    assert!(f.merges().is_empty());
}

#[test]
fn a_second_merge_is_refused_and_the_record_stays_single() {
    let f = fixture("twice");
    f.bind("employer", "emp");
    f.merge().expect("first");
    let r = f.merge().expect_err("second");
    assert_eq!(
        (r.id(), r.message()),
        ("pr_not_open", "the pull request is already merged")
    );
    assert_eq!(f.merges().len(), 1);
    assert_eq!(f.calls("merge"), 1);
}

#[test]
fn a_lost_answer_is_settled_by_reading_again() {
    let f = fixture("unknown");
    f.bind("employer", "emp");
    f.sim.script_merge(Script::UnknownApplied);
    let out = f.merge().expect("merged after re-read");
    assert_eq!(field(&out, "merge_sha"), Value::Str(format!("m{HEAD}")));

    let g = fixture("unknown2");
    g.bind("employer", "emp");
    g.sim.script_merge(Script::UnknownLost);
    assert_eq!(id(g.merge()), "pr_merge_unconfirmed");
}

#[test]
fn github_refusals_map_to_their_ids() {
    for (e, want) in [
        (MergeError::Refused("nope".into()), "pr_merge_refused"),
        (MergeError::Forbidden, "pr_forbidden"),
        (MergeError::HeadMoved, "pr_head_moved"),
        (MergeError::NotFound, "pr_not_found"),
    ] {
        let f = fixture("map");
        f.bind("employer", "emp");
        f.sim.script_merge(Script::Fail(e));
        assert_eq!(id(f.merge()), want);
        assert!(f.merges().is_empty());
    }
}

#[test]
fn inputs_are_checked_and_the_message_goes_through_literally() {
    let f = fixture("input");
    f.bind("employer", "emp");
    for bad in [
        [("locator", "../x#1")],
        [("locator", "a/b#01")],
        [("head", "ABC")],
        [("title", "a\nb")],
        [("title", "")],
    ] {
        assert_eq!(id(f.merge_with(&bad)), "pr_input_invalid", "{bad:?}");
    }
    assert!(f.sim.calls().is_empty());
    f.merge_with(&[("message", "@/etc/hosts")]).expect("merged");
    assert_eq!(f.sim.calls().last().expect("call").message, "@/etc/hosts");
    let g = fixture("empty");
    g.bind("employer", "emp");
    g.merge_with(&[("message", "")]).expect("merged");
    assert_eq!(g.sim.calls().last().expect("call").message, "");
}

#[test]
fn a_passing_verdict_merges_and_says_checked() {
    let f = fixture("pass");
    f.bind("employer", "emp");
    let out = f.merge_with(&[("decision_state", "pass")]).expect("merged");
    assert_eq!(field(&out, "decision_check"), Value::Str("checked".into()));
}

#[test]
fn a_failed_verdict_refuses_and_names_the_rules() {
    let f = fixture("fail");
    f.bind("employer", "emp");
    let e = f
        .merge_with(&[("decision_state", "fail"), ("decision_rules", "a\nb")])
        .expect_err("refused");
    assert_eq!(e.id(), "pr_decision_failed");
    assert!(e.message().contains('a') && e.message().contains('b'));
    assert!(e.message().contains("Merge anyway"));
    assert_eq!(f.calls("merge"), 0);
    assert!(f.merges().is_empty());
    let u = fixture("unreadable");
    u.bind("employer", "emp");
    assert_eq!(
        id(u.merge_with(&[("decision_state", "unreadable")])),
        "pr_decision_unreadable"
    );
}

#[test]
fn merge_anyway_merges_with_the_reason_on_the_pr_and_in_the_record() {
    let f = fixture("override");
    f.bind("employer", "emp");
    let reason = "hotfix, rule a is being rewritten";
    let out = f
        .merge_with(&[
            ("decision_state", "fail"),
            ("decision_rules", "a\nb"),
            ("override_reason", reason),
        ])
        .expect("merged");
    assert_eq!(
        field(&out, "decision_check"),
        Value::Str("overridden".into())
    );
    let sent = f.sim.calls().last().expect("call").message.clone();
    assert_eq!(
        sent,
        format!("body\n\nDecision-Override: {reason}\nDecision-Check: fail (a, b)")
    );
    let (_, state) = &f.merges()[0];
    assert_eq!(state.text("override_reason").as_deref(), Some(reason));
    assert_eq!(state.text("override_check").as_deref(), Some("fail"));
}

#[test]
fn a_blank_or_malformed_reason_is_refused() {
    for reason in ["", "   ", "\t", "two\nlines", &"x".repeat(501)] {
        let f = fixture("blank");
        f.bind("employer", "emp");
        let r = f.merge_with(&[
            ("decision_state", "fail"),
            ("decision_rules", "a"),
            ("override_reason", reason),
        ]);
        assert_eq!(id(r), "pr_override_reason_invalid", "{reason:?}");
        assert_eq!(f.calls("merge"), 0);
    }
}

#[test]
fn an_unreadable_summary_can_be_overridden() {
    let f = fixture("unreadable-override");
    f.bind("employer", "emp");
    f.merge_with(&[
        ("decision_state", "unreadable"),
        ("override_reason", "urgent"),
    ])
    .expect("merged");
    assert!(
        f.sim
            .calls()
            .last()
            .expect("call")
            .message
            .ends_with("Decision-Check: unreadable")
    );
}

/// ST-243, merge-check.md: a check that was not made asks for a reason, and the record says so.
#[test]
fn a_check_that_was_not_made_needs_a_reason_kept_in_the_commit_and_the_journal() {
    let f = fixture("not-made");
    f.bind("employer", "emp");
    let state = ("decision_state", "not_made");
    assert_eq!(id(f.merge_with(&[state])), "pr_decision_not_made");
    for blank in ["", "   ", "\u{200B}"] {
        let r = f.merge_with(&[state, ("override_reason", blank)]);
        assert_eq!(id(r), "pr_override_reason_invalid", "{blank:?}");
    }
    assert_eq!(f.calls("merge"), 0);
    let out = f
        .merge_with(&[state, ("override_reason", "read by hand")])
        .expect("merged");
    assert_eq!(
        field(&out, "decision_check"),
        Value::Str("overridden".into())
    );
    assert_eq!(
        f.sim.calls().last().expect("call").message,
        "body\n\nDecision-Override: read by hand\nDecision-Check: not made (diff module off)"
    );
    let (_, merge) = &f.merges()[0];
    assert_eq!(
        merge.text("override_reason").as_deref(),
        Some("read by hand")
    );
    assert_eq!(merge.text("override_check").as_deref(), Some("not_made"));
}

#[test]
fn a_reason_with_a_pass_or_no_verdict_leaves_no_trace() {
    for state in [Some("pass"), None] {
        let f = fixture("reason-pass");
        f.bind("employer", "emp");
        let mut extra = vec![("override_reason", "just in case")];
        if let Some(s) = state {
            extra.push(("decision_state", s));
        }
        f.merge_with(&extra).expect("merged");
        assert_eq!(f.sim.calls().last().expect("call").message, "body");
        assert_eq!(f.merges()[0].1.text("override_reason"), None);
    }
}

#[test]
fn merge_anyway_does_not_pass_another_row() {
    let mut cases: Vec<(Pr, &str, &str)> = Vec::new();
    let mut draft = clean();
    draft.draft = true;
    cases.push((draft, HEAD, "pr_draft"));
    let mut failing = clean();
    failing.checks = CheckState::Failure;
    cases.push((failing, HEAD, "pr_checks_failed"));
    cases.push((clean(), OTHER, "pr_head_moved"));
    for (pr, head, want) in cases {
        let f = fixture("other-rows");
        f.bind("employer", "emp");
        f.sim.put(pr);
        let r = f.merge_with(&[
            ("head", head),
            ("decision_state", "fail"),
            ("decision_rules", "a"),
            ("override_reason", "urgent"),
        ]);
        assert_eq!(id(r), want);
        assert_eq!(f.calls("merge"), 0);
    }
}

#[test]
fn a_list_carries_roles_and_the_reason_a_merge_is_blocked() {
    let f = fixture("rows");
    f.bind("employer", "emp");
    let mut behind = clean();
    behind.merge_state = "behind".into();
    f.sim.set_listing(
        "emp",
        Listing {
            viewer: "emp".into(),
            prs: vec![clean(), behind],
            truncated: true,
        },
    );
    f.refresh(false).expect("refresh");
    let out = f.list();
    assert_eq!(field(&out, "truncated"), Value::Bool(true));
    let Value::List(rows) = field(&out, "prs") else {
        panic!("list")
    };
    assert_eq!(
        field(&rows[0], "roles"),
        Value::List(vec![Value::Str("assignee".into())])
    );
    assert!(matches!(&rows[0], Value::Object(o) if !o.contains_key("blocker")));
    assert_eq!(field(&rows[1], "blocker"), Value::Str("pr_behind".into()));
}

#[test]
fn a_forge_that_cannot_be_reached_leaves_a_failed_status_and_no_rows() {
    let f = fixture("down");
    f.bind("employer", "emp");
    f.sim.fail_list(ReadError::Unreachable);
    let out = f.refresh(false).expect("a failed fetch is an answer");
    assert_eq!(
        field(&out, "status"),
        Value::Str("failed:GitHub cannot be reached".into())
    );
    let l = f.list();
    assert_eq!(field(&l, "prs"), Value::List(vec![]));
    assert_eq!(
        field(&l, "status"),
        Value::Str("failed:GitHub cannot be reached".into())
    );
}
/// A forge whose merge answers "unknown" after the pull request became `after` on GitHub.
struct After(Rc<SimPullForge>, Pr);

impl PullForge for After {
    fn token(&self, login: &str) -> Result<Token, AccountError> {
        self.0.token(login)
    }
    fn list(&self, t: &Token) -> Result<Listing, ReadError> {
        self.0.list(t)
    }
    fn get(&self, t: &Token, l: &str) -> Result<Pr, ReadError> {
        self.0.get(t, l)
    }
    fn merge(
        &self,
        _: &Token,
        _: &str,
        _: &str,
        _: &str,
        _: &str,
    ) -> Result<MergeAnswer, MergeError> {
        self.0.put(self.1.clone());
        Err(MergeError::Unknown)
    }
}

#[test]
fn a_lost_answer_is_ours_only_for_the_head_seen_and_with_a_merge_commit() {
    let merged = |head: &str, sha: Option<&str>| Pr {
        state: PrState::Merged,
        head: head.into(),
        merge_sha: sha.map(Into::into),
        files: vec![],
        changed_files: 0,
        paths_truncated: false,
        base_oid: String::new(),
        ..clean()
    };
    for (after, ok) in [
        (merged(HEAD, Some("m1")), true),
        (merged(HEAD, None), false),
        (merged(HEAD, Some("")), false),
        (merged(OTHER, Some("m1")), false),
    ] {
        let mut f = fixture("confirm");
        f.bind("employer", "emp");
        f.prs = Prs::new(After(f.sim.clone(), after.clone()));
        let r = f.merge();
        assert_eq!(
            id(r.clone()),
            if ok { "ok" } else { "pr_merge_unconfirmed" },
            "{after:?}"
        );
        assert_eq!(f.merges().len(), usize::from(ok), "{after:?}");
        if ok {
            assert_eq!(field(&r.unwrap(), "merge_sha"), Value::Str("m1".into()));
        }
    }
}
/// A fake `gh` that prints a code then signs `login` in; starts the connect for `env`.
fn connected(f: &mut Fixture, env: &str, login: &str) {
    use std::os::unix::fs::PermissionsExt;
    let d = std::env::temp_dir().join(format!("anvil-prs-connect-{}-{login}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    let bin = d.join("gh");
    let acct = format!(r#"{{"state":"success","active":true,"login":"{login}"}}"#);
    let sh = format!(
        r#"#!/bin/sh
case "$1 $2" in
"auth status") if [ -e {d}/ok ]; then echo '{{"hosts":{{"github.com":[{acct}]}}}}'; else echo '{{"hosts":{{}}}}'; fi;;
"auth login") echo 'code: AB12-CD34' >&2; touch {d}/ok;;
esac
"#,
        d = d.display()
    );
    std::fs::write(&bin, sh).unwrap();
    std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o755)).unwrap();
    std::thread::sleep(std::time::Duration::from_millis(50));
    let prs = std::mem::replace(&mut f.prs, Prs::new(Shared(f.sim.clone(), f.deny.clone())));
    f.prs = prs.with_connect(Connect::with_bin(bin.to_str().unwrap(), 5_000, 2_000));
    f.run("prs.account.connect", obj(&[("environment", env)]))
        .expect("started");
}

fn status(f: &Fixture) -> Value {
    for _ in 0..250 {
        let s = f
            .as_author(Author::UiUser, "prs.account.connection", obj(&[]))
            .expect("status");
        if field(&s, "state") != Value::Str("running".into()) {
            return s;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    panic!("still running")
}

#[test]
fn connect_reports_the_login_and_binds_nothing_itself() {
    let mut f = fixture("connect");
    connected(&mut f, "employer", "emp-login");
    let s = status(&f);
    assert_eq!(field(&s, "state"), Value::Str("done".into()));
    assert_eq!(field(&s, "login"), Value::Str("emp-login".into()));
    assert_eq!(field(&s, "environment"), Value::Str("employer".into()));
    let listed = f.run("prs.account.list", obj(&[])).expect("list");
    let Value::List(rows) = field(&listed, "accounts") else {
        panic!("list")
    };
    assert!(
        rows.iter()
            .all(|r| matches!(r, Value::Object(o) if !o.contains_key("login")))
    );
}

#[test]
fn connect_status_and_its_one_time_code_are_for_the_interface_only() {
    // The catalogue refuses a pilot action to any author but the interface (check_pilot).
    let f = fixture("connect-author");
    let all = Module::<SqliteStore>::actions(&f.prs);
    let d = all
        .iter()
        .find(|a| a.name == "prs.account.connection")
        .expect("descriptor");
    assert!(d.pilot_only);
    for a in [Author::Assistant, Author::CliUser, Author::System] {
        let e = anvil_core::check_pilot(d, a).expect_err("refused");
        assert_eq!(e.id(), "pilot_only", "{a:?}");
    }
    assert!(anvil_core::check_pilot(d, Author::UiUser).is_ok());
}

#[test]
fn a_login_bound_to_the_other_environment_is_refused() {
    let mut f = fixture("connect-other");
    f.bind("personal", "Same-Login");
    connected(&mut f, "employer", "same-login");
    let s = status(&f);
    assert_eq!(field(&s, "state"), Value::Str("failed".into()));
    assert_eq!(
        field(&s, "refusal"),
        Value::Str("login_other_environment".into())
    );
    assert!(matches!(&s, Value::Object(o) if !o.contains_key("login")));
}

#[test]
fn gh_logins_lists_the_signed_in_accounts_and_is_not_pilot_only() {
    use std::os::unix::fs::PermissionsExt;
    let mut f = fixture("logins");
    let d = std::env::temp_dir().join(format!("anvil-prs-logins-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    let bin = d.join("gh");
    let json = r#"{"hosts":{"github.com":[{"state":"success","active":true,"login":"ann"},{"state":"success","active":false,"login":"bob"},{"state":"error","active":false,"login":"gone"}]}}"#;
    std::fs::write(&bin, format!("#!/bin/sh\necho '{json}'\n")).unwrap();
    std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o755)).unwrap();
    std::thread::sleep(std::time::Duration::from_millis(50));
    let prs = std::mem::replace(&mut f.prs, Prs::new(Shared(f.sim.clone(), f.deny.clone())));
    f.prs = prs.with_connect(Connect::with_bin(bin.to_str().unwrap(), 5_000, 2_000));
    let r = f.run("prs.account.logins", obj(&[])).expect("logins");
    let Value::List(rows) = field(&r, "logins") else {
        panic!("logins")
    };
    let got: Vec<_> = rows
        .iter()
        .map(|r| (field(r, "login"), field(r, "active")))
        .collect();
    assert_eq!(
        got,
        [
            (Value::Str("ann".into()), Value::Bool(true)),
            (Value::Str("bob".into()), Value::Bool(false))
        ]
    );
}

#[test]
fn a_login_bound_to_the_other_environment_cannot_be_set() {
    let f = fixture("set-other");
    f.bind("personal", "Same-Login");
    let e = f
        .run(
            "prs.account.set",
            obj(&[("environment", "employer"), ("login", "same-login")]),
        )
        .expect_err("refused");
    assert_eq!(e.id(), "login_other_environment");
    f.bind("personal", "same-login");
}

// ST-165 T-4 red test: `review_requested` on each row of `prs.list`.

#[test]
fn a_row_says_whether_the_bound_account_review_is_requested() {
    let f = fixture("review-requested");
    f.bind("employer", "emp");
    let mut asked = clean();
    asked.roles = vec![Role::Authored, Role::ReviewRequested];
    let mut other = clean();
    other.locator = "acme/app#8".into();
    f.sim.set_listing(
        "emp",
        Listing {
            viewer: "emp".into(),
            prs: vec![clean(), asked, other],
            truncated: false,
        },
    );
    f.refresh(false).expect("refresh");
    let out = f.list();
    let Value::List(rows) = field(&out, "prs") else {
        panic!("list")
    };
    let flags: Vec<Value> = rows.iter().map(|r| field(r, "review_requested")).collect();
    assert_eq!(
        flags,
        [Value::Bool(false), Value::Bool(true), Value::Bool(false)]
    );
}

// ST-179: the PR snapshot (R-SNAP-1, 3, 5, 8, 9).

#[test]
fn list_and_version_read_the_snapshot_only_and_an_empty_store_says_never() {
    let f = fixture("snap-never");
    f.bind("employer", "emp");
    f.deny.set(true);
    let l = f.list();
    assert_eq!(field(&l, "prs"), Value::List(vec![]));
    assert_eq!(field(&l, "fetched_at"), Value::Int(0));
    assert_eq!(field(&l, "snapshot_version"), Value::Int(0));
    assert_eq!(field(&l, "status"), Value::Str("never".into()));
    let v = f.run("prs.version", obj(EMP)).expect("version");
    assert_eq!(field(&v, "snapshot_version"), Value::Int(0));
    assert_eq!(field(&v, "fetched_at"), Value::Int(0));
    assert_eq!(field(&v, "status"), Value::Str("never".into()));
    assert_eq!(f.calls("list"), 0);
}

#[test]
fn refresh_then_list_shows_the_prs_and_a_failed_refresh_keeps_them() {
    let f = fixture("snap-keep");
    f.bind("employer", "emp");
    f.listing(vec![clean()]);
    let r = f.refresh(false).expect("refresh");
    assert_eq!(field(&r, "ran"), Value::Bool(true));
    f.deny.set(true);
    let l = f.list();
    let Value::List(rows) = field(&l, "prs") else {
        panic!("rows")
    };
    assert_eq!(rows.len(), 1);
    assert_eq!(field(&rows[0], "locator"), Value::Str(LOC.into()));
    assert_eq!(field(&l, "snapshot_version"), Value::Int(1));
    assert_eq!(field(&l, "fetched_at"), Value::Int(5_000));
    assert_eq!(field(&l, "status"), Value::Str("ok".into()));
    f.deny.set(false);
    f.sim.fail_list(ReadError::Failed("rate limited".into()));
    f.clock.advance(1_000);
    let r = f.refresh(true).expect("a failed fetch is an answer");
    assert_eq!(
        field(&r, "status"),
        Value::Str("failed:rate limited".into())
    );
    let l = f.list();
    assert_eq!(f.rows().len(), 1);
    assert_eq!(field(&l, "fetched_at"), Value::Int(5_000));
    assert_eq!(field(&l, "snapshot_version"), Value::Int(1));
    assert_eq!(
        field(&l, "status"),
        Value::Str("failed:rate limited".into())
    );
}

#[test]
fn refresh_skips_under_the_max_age_runs_after_it_and_force_overrides() {
    let f = fixture("snap-age");
    f.bind("employer", "emp");
    assert_eq!(field(&f.refresh(false).unwrap(), "ran"), Value::Bool(true));
    f.clock.advance(119_999);
    assert_eq!(field(&f.refresh(false).unwrap(), "ran"), Value::Bool(false));
    assert_eq!(f.calls("list"), 1);
    assert_eq!(field(&f.refresh(true).unwrap(), "ran"), Value::Bool(true));
    f.clock.advance(120_000);
    assert_eq!(field(&f.refresh(false).unwrap(), "ran"), Value::Bool(true));
    assert_eq!(f.calls("list"), 3);
}

#[test]
fn the_version_rises_only_when_the_listing_changes() {
    let f = fixture("snap-version");
    f.bind("employer", "emp");
    f.listing(vec![clean()]);
    f.refresh(false).unwrap();
    f.clock.advance(200_000);
    f.refresh(false).unwrap();
    let v = f.run("prs.version", obj(EMP)).unwrap();
    assert_eq!(field(&v, "snapshot_version"), Value::Int(1));
    assert_eq!(field(&v, "fetched_at"), Value::Int(205_000));
    let mut other = clean();
    other.title = "Changed".into();
    f.listing(vec![other]);
    f.clock.advance(200_000);
    f.refresh(false).unwrap();
    let v = f.run("prs.version", obj(EMP)).unwrap();
    assert_eq!(field(&v, "snapshot_version"), Value::Int(2));
}

#[test]
fn a_merge_writes_the_snapshot_through_without_listing_again() {
    let f = fixture("snap-merge");
    f.bind("employer", "emp");
    f.listing(vec![clean()]);
    f.refresh(false).unwrap();
    f.clock.advance(1_000);
    f.merge().expect("merged");
    assert_eq!(f.calls("list"), 1);
    assert_eq!(
        f.calls("get"),
        1,
        "the merge still reads the live pull request"
    );
    f.deny.set(true);
    let l = f.list();
    let Value::List(rows) = field(&l, "prs") else {
        panic!("rows")
    };
    assert_eq!(field(&rows[0], "state"), Value::Str("merged".into()));
    assert!(matches!(&rows[0], Value::Object(o) if !o.contains_key("blocker")));
    assert_eq!(field(&l, "snapshot_version"), Value::Int(2));
    assert_eq!(
        field(&l, "fetched_at"),
        Value::Int(5_000),
        "a write-through is not a fetch"
    );
}

#[test]
fn no_token_reaches_a_snapshot_body_or_status() {
    let f = fixture("snap-token");
    f.bind("employer", "emp");
    f.sim
        .fail_list(ReadError::Failed("denied ghp_x with Bearer y".into()));
    f.refresh(false).expect("answer");
    let text = f.snapshot_text();
    assert!(text.contains("failed:"), "{text}");
    assert!(
        !text.contains("ghp_x") && !text.contains("Bearer y"),
        "{text}"
    );
    let mut leaky = clean();
    leaky.title = "ghp_x".into();
    f.listing(vec![leaky]);
    f.clock.advance(200_000);
    let r = f.refresh(false).expect("answer");
    assert!(matches!(field(&r, "status"), Value::Str(s) if s.starts_with("failed:")));
    assert!(!f.snapshot_text().contains("ghp_x"));
}

#[test]
fn rebinding_the_account_drops_the_snapshot_but_the_same_login_keeps_it() {
    let f = fixture("snap-rebind");
    f.sim.sign_in("emp2");
    f.bind("employer", "emp");
    f.listing(vec![clean()]);
    f.refresh(false).unwrap();
    f.bind("employer", "emp");
    assert_eq!(f.rows().len(), 1);
    f.bind("employer", "emp2");
    f.deny.set(true);
    assert_eq!(f.rows().len(), 0);
    assert_eq!(field(&f.list(), "status"), Value::Str("never".into()));
    f.bind("employer", "emp");
    assert_eq!(f.rows().len(), 0, "the record is gone, not hidden");
}

#[test]
fn starting_a_connect_drops_the_snapshot_of_that_environment() {
    let mut f = fixture("snap-connect");
    f.bind("employer", "emp");
    f.listing(vec![clean()]);
    f.refresh(false).unwrap();
    connected(&mut f, "employer", "emp");
    assert_eq!(field(&f.list(), "status"), Value::Str("never".into()));
}

#[test]
fn the_merge_answer_names_the_head_branch_st_197() {
    // ST-197 RG-197-13: `with_close` matches the work item on it.
    let f = fixture("head-ref");
    f.bind("employer", "emp");
    let out = f.merge().expect("merged");
    assert_eq!(field(&out, "head_ref"), Value::Str("x".into()));
}

#[test]
fn a_skipped_check_is_served_as_skipped_and_adds_no_blocker() {
    // ST-220 C-1: the guard reads the rollup, the items say what each check said
    let f = fixture("skipped");
    f.bind("employer", "emp");
    let mut p = clean();
    let item = |name: &str, state| Check {
        name: name.into(),
        state,
    };
    p.items = vec![
        item("ci", ItemState::Success),
        item("deploy", ItemState::Skipped),
        item("lint", ItemState::Neutral),
    ];
    f.sim.set_listing(
        "emp",
        Listing {
            viewer: "emp".into(),
            prs: vec![p],
            truncated: false,
        },
    );
    f.refresh(false).expect("refresh");
    let Value::List(rows) = field(&f.list(), "prs") else {
        panic!("list")
    };
    let Value::List(items) = field(&rows[0], "items") else {
        panic!("items")
    };
    let states: Vec<Value> = items.iter().map(|i| field(i, "state")).collect();
    assert_eq!(
        states,
        ["success", "skipped", "neutral"].map(|s| Value::Str(s.into()))
    );
    assert_eq!(field(&rows[0], "checks"), Value::Str("success".into()));
    assert!(matches!(&rows[0], Value::Object(o) if !o.contains_key("blocker")));
}
