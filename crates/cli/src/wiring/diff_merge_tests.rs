//! ST-223 T-8, T-9: the one merge verdict on the real paths. The actions run through the real
//! dispatch (`call::call_as`, the page's route), over a real clone and store, with a fake `gh`
//! first on `PATH`. The gesture run by an agent is in `tests/agents_exec.rs`.

use anvil_codegraph::rust::items::sha256_hex;
use anvil_core::{
    ActionError, Author, LocalChange, Principal, SimClock, Store, Value, state_change, state_record,
};
use anvil_diff::verdict::{Review, State, key};

use super::interpret_tests::{Fx, at, commit, fixture_in, list, obj, opt, s, txt};
use crate::modules;
use crate::serve::tests_go::pilot_page;
use crate::store::{block_on, wait};

const PR: &str = "o/r#7";
/// The body of the pull request on the fake GitHub.
const BODY: &str = "b1";

/// What GitHub says of pull request `n`, with the listing of the same one for `prs.refresh`.
struct Live {
    head: String,
    base: String,
    base_ref: String,
    body: String,
}

impl Live {
    fn graphql(&self, n: u32) -> String {
        let node = format!(
            r#"{{"number":{n},"title":"T","state":"OPEN","isDraft":false,"isCrossRepository":false,"additions":1,"deletions":1,"updatedAt":"x","headRefName":"feat","headRefOid":"{}","baseRefName":"{}","baseRefOid":"{}","body":"{}","mergeable":"MERGEABLE","mergeStateStatus":"CLEAN","reviewDecision":null,"author":{{"login":"me"}},"repository":{{"nameWithOwner":"o/r"}},"mergeCommit":null,"files":{{"nodes":[]}},"changedFiles":0,"commits":{{"nodes":[{{"commit":{{"statusCheckRollup":{{"state":"SUCCESS"}}}}}}]}}}}"#,
            self.head, self.base_ref, self.base, self.body
        );
        format!(
            r#"{{"data":{{"viewer":{{"login":"me"}},"a":{{"issueCount":1,"nodes":[{node}]}},"r":{{"issueCount":0,"nodes":[]}},"m":{{"issueCount":0,"nodes":[]}},"repository":{{"pullRequest":{node}}}}}}}"#
        )
    }

    fn rest(&self) -> String {
        format!(
            r#"{{"state":"open","merged":false,"updated_at":"2026-12-05T10:00:00Z","head":{{"sha":"{}"}},"base":{{"ref":"{}"}}}}"#,
            self.head, self.base_ref
        )
    }
}

impl Fx {
    fn live(&self) -> Live {
        let f = self.forge.borrow().clone().unwrap();
        Live {
            head: f.head,
            base: f.base,
            base_ref: f.base_ref,
            body: BODY.into(),
        }
    }

    fn gh(&self) -> std::path::PathBuf {
        self.dir.join("bin")
    }

    /// GitHub now answers `live`; nothing is read again until asked.
    fn serve_live(&self, live: &Live) {
        let put = |name: &str, text: String| std::fs::write(self.gh().join(name), text).unwrap();
        put("pr.json", live.graphql(7));
        put("other.json", live.graphql(8));
        put("rest.json", live.rest());
    }

    /// The merge calls made so far.
    fn merges(&self) -> String {
        std::fs::read_to_string(self.gh().join("merges")).unwrap_or_default()
    }

    fn switch(&self, module: &str, on: bool) {
        let device = wait(self.store.device()).unwrap();
        let c = LocalChange {
            record: state_record(device),
            change: state_change(module, on),
            author: Author::System,
        };
        block_on(self.store.apply_local(1_000_000, &[c]))
            .unwrap()
            .unwrap();
    }

    /// The action as the dispatch runs it, merge verdict included.
    fn act(&self, name: &str, input: Value, who: Principal) -> Result<Value, ActionError> {
        let modules = modules::all();
        let all = modules.iter().flat_map(|m| m.actions());
        let action = { all }.find(|a| a.name == name).expect(name);
        crate::call::call_as(&action, input, who, &modules, &self.store)
    }

    fn pilot(&self, name: &str, input: Value) -> Result<Value, ActionError> {
        self.act(name, input, Principal::Pilot)
    }

    /// The last snapshot of `prs` says what GitHub says now.
    fn refresh(&self) {
        let input = obj(&[("environment", s("personal")), ("force", s("yes"))]);
        self.pilot("prs.refresh", input).unwrap();
    }

    /// The report of the head, `d-five` and `d-thirty` explaining both changed lines.
    fn told(&self) {
        self.explained(&self.h1, &[("d-five", &[5]), ("d-thirty", &[30])]);
    }

    /// `report` and `review_version` as the pilot reads them now.
    fn seen(&self) -> (Value, Value) {
        let all = self.reviews();
        let report = opt(&all, "report").cloned().unwrap_or(s("none"));
        (report, at(&all, "review_version").clone())
    }

    fn merge_input(&self) -> Value {
        let (report, version) = self.seen();
        obj(&[
            ("environment", s("personal")),
            ("locator", s(PR)),
            ("head", s(&self.forge_head_now())),
            ("base", s("main")),
            ("title", s("T")),
            ("message", s("")),
            ("report", report),
            ("review_version", version),
        ])
    }

    fn forge_head_now(&self) -> String {
        self.forge.borrow().as_ref().unwrap().head.clone()
    }

    fn merge(&self) -> Result<Value, ActionError> {
        self.pilot("prs.merge", self.merge_input())
    }

    fn gate(&self) -> Value {
        let input = obj(&[("pr", s(PR)), ("head", s(&self.forge_head_now()))]);
        self.pilot("diff.gate", input).unwrap()
    }

    fn override_on(
        &self,
        seen: (Value, Value),
        codes: &[&str],
        reason: &str,
    ) -> Result<Value, String> {
        let input = obj(&[
            ("pr", s(PR)),
            ("head", s(&self.forge_head_now())),
            ("report", seen.0),
            ("review_version", seen.1),
            ("codes", Value::List(codes.iter().map(|c| s(c)).collect())),
            ("reason", s(reason)),
        ]);
        let out = self.pilot("diff.override", input);
        out.map_err(|e| e.id().to_string())
    }

    fn override_with(&self, codes: &[&str], reason: &str) -> Result<Value, String> {
        self.override_on(self.seen(), codes, reason)
    }

    /// A question on a block of the report: the review row refuses, `request_open`.
    fn question(&self, text: &str) {
        self.explained(&self.h1, &[("d-five", &[5])]);
        self.judge("d-five", "accepted", None).unwrap();
        self.ask_block(text);
    }

    fn ask_block(&self, text: &str) {
        let block = list(&self.reviews(), "blocks")[0].clone();
        let input = [
            ("pr", s(PR)),
            ("head", s(&self.forge_head_now())),
            ("block", block),
            ("question", s(text)),
        ];
        self.pilot("diff.ask", obj(&input)).unwrap();
    }

    /// A merge gesture deposited by a session on `objects`; its id.
    fn gesture(&self, scope: &str, objects: &[&str]) -> String {
        let repo = self.repo.to_string_lossy().into_owned();
        let title = format!("{scope} {}", objects.join(" "));
        let mut fields = vec![
            ("tool", s("claude")),
            ("repo", s(&repo)),
            ("copy", s(&repo)),
            ("scope", s(scope)),
            ("title", s(&title)),
            (
                "object",
                Value::List(objects.iter().map(|o| s(o)).collect()),
            ),
        ];
        // a merge names its pull request and carries no command
        if scope != "merge" {
            fields.push(("command", s("make release")));
        }
        let input = obj(&fields);
        let who = Principal::Agent {
            session: Some("s1".into()),
        };
        txt(
            &self.act("agents.gesture.authorize", input, who).unwrap(),
            "id",
        )
    }

    fn grant(&self, id: &str) -> Result<Value, ActionError> {
        let show = self
            .pilot("agents.gesture.show", obj(&[("id", s(id))]))
            .unwrap();
        let input = obj(&[
            ("id", s(id)),
            ("fingerprint", s(&txt(&show, "fingerprint"))),
            ("head", s(&self.forge_head_now())),
            ("target_branch", s("main")),
        ]);
        self.pilot("agents.gesture.grant", input)
    }

    /// A rejection `diff.review` recorded, never resolved.
    fn old_refusal(&self) {
        let r = Review {
            decision: "d-old".into(),
            state: State::Rejected,
            reason: None,
            head: "a".repeat(40),
            digest: "x".into(),
            summary: "Old".into(),
            at: 5,
            analysis: None,
        };
        let body = String::from_utf8(r.to_body()).unwrap();
        self.write("review", &key(PR, "d-old"), "body", &body);
    }
}

const ZONES: &str = ".ctdd/stories/x/zones.toml";

/// Everything these scenes change is `Std`: stored importance stays the model's, residuals warn.
const STD: (&str, &str) = (ZONES, "Std = [\"src/**\", \"Cargo.toml\"]\n");

/// A zones file that covers none of the changed paths.
const DOCS_ONLY: (&str, &str) = (ZONES, "Std = [\"docs/**\"]\n");

/// The fixture of the review, on a fake GitHub, the modules on and the account bound.
fn scene(tag: &str) -> Fx {
    scene_with(tag, &[STD])
}

fn scene_with(tag: &str, base: &[(&str, &str)]) -> Fx {
    let fx = fixture_in(tag, base);
    fx.forge.borrow_mut().as_mut().unwrap().body_hash = sha256_hex(BODY.as_bytes());
    let gh = fx.gh();
    std::fs::create_dir_all(&gh).unwrap();
    let script = format!(
        r#"#!/bin/sh
cd '{}' || exit 9
case "$*" in
  "auth token --user "*) echo "tok-$4" ;;
  "api repos/o/r/pulls/"*) cat rest.json ;;
  "api graphql "*"number: 8)"*) cat other.json ;;
  "api graphql "*) cat pr.json || exit 1
    if [ -f next.json ]; then mv next.json pr.json; fi ;;
  "api -X PUT "*) printf '%s\n' "$*" >> merges
    printf '{{"merged":true,"sha":"%s"}}' dddddddddddddddddddddddddddddddddddddddd ;;
  *) echo "gh: Not Found (HTTP 404)" >&2; exit 1 ;;
esac
"#,
        gh.display()
    );
    std::fs::write(gh.join("gh"), script).unwrap();
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(gh.join("gh"), std::fs::Permissions::from_mode(0o755)).unwrap();
    let path = std::env::var("PATH").unwrap_or_default();
    // nextest runs each test in its own process
    unsafe { std::env::set_var("PATH", format!("{}:{path}", gh.display())) };
    // the code cache follows this variable: nothing is written beside another store
    unsafe { std::env::set_var("ANVIL_STORE", fx.dir.join("s.db")) };
    fx.serve_live(&fx.live());
    for m in ["agents", "diff", "prs"] {
        fx.switch(m, true);
    }
    let clock = SimClock::new(1_000_000);
    let mem = anvil_memory::ops::Ctx::new(&clock, Author::UiUser, "declare");
    let repos = [fx.repo.to_string_lossy().into_owned()];
    anvil_core::ready(anvil_memory::ops::set_project(
        &fx.store, &mem, "p", "personal", &repos,
    ))
    .unwrap();
    let account = anvil_core::ModuleStore::new(&fx.store, "prs", Author::UiUser, &fx.clock);
    let login = anvil_core::Change::field("login", b"me");
    block_on(account.apply(&[("account".into(), "personal".into(), login)]))
        .unwrap()
        .unwrap();
    fx.refresh();
    fx
}

/// `dimension code...` of each refused row of a `diff.gate` answer or a `merge_refused`.
fn refused_rows(v: &Value) -> Vec<String> {
    let rows = list(v, "rows").iter();
    let refused = rows.filter(|r| txt(r, "state") == "refused");
    let one = |r: &Value| {
        let codes = list(r, "reasons").iter().map(|x| txt(x, "code"));
        let codes: Vec<String> = codes.collect();
        format!("{} {}", txt(r, "dimension"), codes.join(" "))
    };
    refused.map(one).collect()
}

/// The refused rows of a `merge_refused`.
fn refused(r: Result<Value, ActionError>) -> Vec<String> {
    let e = r.expect_err("not refused");
    assert_eq!(e.id(), "merge_refused", "{}", e.message());
    refused_rows(e.data().expect("rows"))
}

/// The dimensions of the refused rows.
fn refusing(r: Result<Value, ActionError>) -> Vec<String> {
    let all = refused(r);
    let first = |x: &String| x.split(' ').next().unwrap_or_default().to_string();
    all.iter().map(first).collect()
}

fn id_of(r: Result<Value, ActionError>) -> String {
    r.expect_err("not refused").id().to_string()
}

const OWED: [&str; 1] = ["rejections rejection_outstanding"];

// ---- `prs.merge` over the page's route

#[test]
fn over_http_a_refused_decision_stops_the_merge_until_it_is_accepted() {
    let fx = scene("merge-http");
    fx.told();
    fx.judge("d-five", "rejected", Some("no")).unwrap();
    let store = fx.dir.join("s.db");
    let send = |fx: &Fx| {
        let input = to_json(&fx.merge_input());
        pilot_page(&store, "prs.merge", &input)
    };
    let out = send(&fx);
    assert_eq!(out["error"]["id"], "merge_refused", "{out}");
    let rows = out["data"]["rows"].as_array().expect("rows");
    let row = |d: &str| rows.iter().find(|r| r["dimension"] == d).expect("row");
    assert_eq!(row("rejections")["state"], "refused");
    assert_eq!(
        row("rejections")["reasons"][0]["code"],
        "rejection_outstanding"
    );
    assert_eq!(row("rejections")["reasons"][0]["override_allowed"], false);
    // the wire format the Review screen reads
    assert!(
        row("rejections")["reasons"][0]["text"]
            .as_str()
            .is_some_and(|t| !t.is_empty())
    );
    assert_eq!(out["data"]["pr"], PR);
    assert_eq!(fx.merges(), "");
    fx.judge("d-five", "accepted", None).unwrap();
    let out = send(&fx);
    assert_eq!(out["ok"], true, "{out}");
    let merges = fx.merges();
    assert_eq!(
        merges.lines().filter(|l| l.contains("api -X PUT")).count(),
        1
    );
    assert!(merges.contains(&format!("sha={}", fx.h1)), "{merges}");
}

/// The action inputs of these tests hold texts, integers, lists and objects only.
fn to_json(v: &Value) -> String {
    anvil_core::encode(v)
}

#[test]
fn over_http_an_override_merges_and_is_written_in_the_commit() {
    let fx = scene("merge-http-over");
    fx.question("Why?");
    let store = fx.dir.join("s.db");
    let send = |fx: &Fx| pilot_page(&store, "prs.merge", &to_json(&fx.merge_input()));
    let out = send(&fx);
    assert_eq!(out["error"]["id"], "merge_refused", "{out}");
    assert_eq!(fx.merges(), "");
    fx.override_with(&["request_open"], "answered by phone")
        .unwrap();
    let out = send(&fx);
    assert_eq!(out["ok"], true, "{out}");
    let merges = fx.merges();
    assert!(merges.contains("commit_message="), "{merges}");
    assert!(merges.contains("answered by phone"), "{merges}");
    assert!(merges.contains("request_open"), "{merges}");
}

#[test]
fn the_merge_takes_no_verdict_from_its_caller() {
    let modules = modules::all();
    let all = modules.iter().flat_map(|m| m.actions());
    let merge = { all }.find(|a| a.name == "prs.merge").unwrap();
    let anvil_core::Schema::Object(props) = merge.input else {
        panic!("an object")
    };
    let names: Vec<&str> = props.iter().map(|p| p.name.as_str()).collect();
    assert!(names.contains(&"report") && names.contains(&"review_version"));
    let decided: Vec<&&str> = names
        .iter()
        .filter(|n| n.starts_with("decision_"))
        .collect();
    assert_eq!(decided, Vec::<&&str>::new());
}

#[test]
fn a_merge_is_for_the_report_and_the_acts_the_pilot_saw() {
    let fx = scene("merge-seen");
    fx.told();
    let seen = fx.merge_input();
    fx.judge("d-five", "accepted", None).unwrap();
    assert_eq!(id_of(fx.pilot("prs.merge", seen)), "report_not_current");
    let Value::Object(mut other) = fx.merge_input() else {
        panic!()
    };
    other.insert("report".into(), s("another"));
    let other = Value::Object(other);
    assert_eq!(id_of(fx.pilot("prs.merge", other)), "report_not_current");
    assert_eq!(fx.merges(), "");
    fx.merge().unwrap();
}

#[test]
fn a_merge_that_does_not_say_what_the_pilot_saw_is_refused() {
    // RG-22: `report` and `review_version` are required
    let fx = scene("merge-unsaid");
    fx.told();
    for missing in ["report", "review_version"] {
        let Value::Object(mut input) = fx.merge_input() else {
            panic!()
        };
        input.remove(missing);
        let e = fx.pilot("prs.merge", Value::Object(input));
        assert_eq!(id_of(e), "report_not_current", "{missing}");
    }
    assert_eq!(fx.merges(), "");
}

#[test]
fn over_http_an_old_refusal_blocks_until_the_pilot_settles_it() {
    let fx = scene("merge-old-settled");
    // a change `diff.summary` has a decision for
    let toml = "[package]\nname = \"x\"\nversion = \"0.1.0\"\n[dependencies]\nserde = \"1\"\n";
    let head = commit(&fx.repo, &[("Cargo.toml", toml)]);
    fx.move_to(&head);
    fx.serve_live(&fx.live());
    fx.refresh();
    fx.report(&head);
    for d in list(&fx.reviews(), "decisions") {
        fx.judge(&txt(d, "id"), "accepted", None).unwrap();
    }
    // the record `diff.review` wrote, on the very decision the summary shows
    let at_head = [("pr", s(PR)), ("head", s(&head))];
    let summary = || fx.call("diff.summary", obj(&at_head), None).unwrap();
    let shown = list(&summary(), "decisions")[0].clone();
    let id = txt(&shown, "id");
    let old = Review {
        decision: id.clone(),
        state: State::Rejected,
        reason: Some("said long ago".into()),
        head: head.clone(),
        digest: txt(&shown, "digest"),
        summary: "Old".into(),
        at: 5,
        analysis: None,
    };
    let body = String::from_utf8(old.to_body()).unwrap();
    fx.write("review", &key(PR, &id), "body", &body);
    assert_eq!(txt(&list(&summary(), "decisions")[0], "review"), "rejected");
    let store = fx.dir.join("s.db");
    let send = |fx: &Fx| pilot_page(&store, "prs.merge", &to_json(&fx.merge_input()));
    let out = send(&fx);
    assert_eq!(out["error"]["id"], "merge_refused", "{out}");
    let text = out["data"].to_string();
    assert!(text.contains("objection_open"), "{text}");
    assert_eq!(fx.merges(), "");
    let input = [
        ("pr", s(PR)),
        ("objection", s(&id)),
        ("outcome", s("settled")),
        ("reason", s("fixed since")),
    ];
    fx.pilot("diff.objection.resolve", obj(&input)).unwrap();
    let out = send(&fx);
    assert_eq!(out["ok"], true, "{out}");
    assert_eq!(
        fx.merges()
            .lines()
            .filter(|l| l.contains("api -X PUT"))
            .count(),
        1
    );
}

#[test]
fn what_moved_on_github_since_the_report_stops_the_merge() {
    let fx = scene("merge-moved");
    fx.told();
    let input = fx.merge_input();
    let moved = |change: &dyn Fn(&mut Live)| {
        let mut live = fx.live();
        change(&mut live);
        fx.serve_live(&live);
        refusing(fx.pilot("prs.merge", input.clone()))
    };
    // a push between the report and the merge
    assert_eq!(moved(&|l| l.head = fx.h2.clone()), ["freshness"]);
    // the base gained a commit, was retargeted, the description was edited
    assert_eq!(moved(&|l| l.base = fx.h2.clone()), ["freshness"]);
    assert_eq!(moved(&|l| l.base_ref = "release".into()), ["freshness"]);
    assert_eq!(moved(&|l| l.body = "b2".into()), ["freshness"]);
    // unreadable is refused, never passed
    std::fs::remove_file(fx.gh().join("pr.json")).unwrap();
    std::fs::remove_file(fx.gh().join("rest.json")).unwrap();
    let e = fx.pilot("prs.merge", input.clone()).unwrap_err();
    assert_eq!(e.id(), "merge_refused", "{}", e.message());
    assert!(refusing(Err(e)).contains(&"freshness".to_string()));
    assert_eq!(fx.merges(), "");
    fx.serve_live(&fx.live());
    fx.merge().unwrap();
}

#[test]
fn a_pull_request_without_a_report_does_not_merge() {
    let fx = scene("merge-none");
    assert!(refusing(fx.merge()).contains(&"freshness".to_string()));
    assert_eq!(fx.merges(), "");
}

#[test]
fn an_old_refusal_and_an_unreadable_record_stop_the_merge() {
    let fx = scene("merge-old");
    fx.told();
    fx.old_refusal();
    let input = fx.merge_input();
    let stop = refused(fx.pilot("prs.merge", input.clone()));
    assert_eq!(stop, ["rejections objection_open"]);
    fx.write("review-log", &format!("{PR}/d-five/9"), "body", "{nope");
    let stop = refused(fx.pilot("prs.merge", input));
    assert!(
        stop.contains(&"rejections rejections_unknown".to_string()),
        "{stop:?}"
    );
    assert_eq!(fx.merges(), "");
}

#[test]
fn an_unavailable_report_with_a_refusal_needs_both_gestures() {
    // D-10: the override of the analysis and the acknowledgement of the refusal are two acts
    let fx = scene("merge-unavailable");
    fx.told();
    fx.judge("d-five", "rejected", Some("no")).unwrap();
    let head = fx.too_large();
    fx.move_to(&head);
    fx.serve_live(&fx.live());
    fx.refresh();
    fx.report(&head);
    let analysis = |fx: &Fx| {
        let rows = refused_rows(&fx.gate());
        let row = rows.iter().find(|r| r.starts_with("analysis "));
        row.map(|r| r.split(' ').nth(1).unwrap().to_string())
    };
    let code = analysis(&fx).expect("an unavailable report refuses");
    assert_eq!(refusing(fx.merge()), ["rejections", "analysis"]);
    fx.override_with(&[&code], "too large to analyse").unwrap();
    assert_eq!(refused(fx.merge()), OWED, "the override alone");
    fx.judge("d-five", "acknowledged", Some("read by hand"))
        .unwrap();
    // the acknowledgement moved the version: the override is void
    assert_eq!(
        refusing(fx.merge()),
        ["analysis"],
        "the acknowledgement alone"
    );
    fx.override_with(&[&code], "too large to analyse").unwrap();
    fx.merge().unwrap();
}

// ---- `diff.gate`

/// A work item with every phase validated, on `PR`, whose validated change was never recorded.
fn validated_item(fx: &Fx) {
    use anvil_agents::chantier::{Chantier, builtin_full};
    let mut rec = Chantier::create(&builtin_full(), "system", 1);
    while let Some(n) = rec.current() {
        let role = rec.phases[n].roles[0].clone();
        let sent = rec.submit(&role, "s-1", 1).unwrap().next;
        rec = sent.decide("validate", 1).map_or(sent, |d| d.next);
    }
    rec.review = PR.into();
    let agents = anvil_core::ModuleStore::new(&fx.store, "agents", Author::UiUser, &fx.clock);
    let repo = ("repo", fx.repo.to_string_lossy().into_owned());
    let field = |(k, v): (&str, String)| {
        let change = anvil_core::Change::field(k, v.as_bytes());
        ("chantier".to_string(), "c".to_string(), change)
    };
    let all: Vec<_> = rec.fields().into_iter().chain([repo]).map(field).collect();
    block_on(agents.apply(&all)).unwrap().unwrap();
}

#[test]
fn a_change_that_cannot_be_compared_with_the_validated_one_does_not_merge() {
    let fx = scene("merge-cycle");
    fx.told();
    fx.judge("d-five", "accepted", None).unwrap();
    validated_item(&fx);
    assert_eq!(
        refused_rows(&fx.gate()),
        ["cycle cycle_refused cycle_refused checks_absent"]
    );
    assert_eq!(refusing(fx.merge()), ["cycle"]);
    assert_eq!(fx.merges(), "");
}

#[test]
fn a_locator_the_verdict_cannot_read_never_reaches_the_merge() {
    let fx = scene("merge-locator");
    fx.told();
    fx.judge("d-five", "accepted", None).unwrap();
    let Value::Object(mut input) = fx.merge_input() else {
        panic!()
    };
    input.insert("locator".into(), s("o/r#18446744073709551616"));
    let r = fx.pilot("prs.merge", Value::Object(input));
    assert_eq!(id_of(r), "pr_input_invalid");
    assert_eq!(fx.merges(), "");
}

#[test]
fn the_gate_says_what_the_merge_will_do() {
    let fx = scene("merge-gate");
    fx.told();
    fx.judge("d-five", "rejected", Some("no")).unwrap();
    let seen = fx.gate();
    assert_eq!(at(&seen, "enforced"), &Value::Bool(true));
    assert_eq!(at(&seen, "merges"), &Value::Bool(false));
    assert_eq!(refused_rows(&seen), OWED);
    let names: Vec<String> = list(&seen, "rows")
        .iter()
        .map(|r| txt(r, "dimension"))
        .collect();
    assert_eq!(
        names,
        [
            "cycle",
            "freshness",
            "rejections",
            "invariants",
            "laws",
            "tests",
            "analysis",
            "review",
            "residuals"
        ]
    );
    fx.judge("d-five", "accepted", None).unwrap();
    let seen = fx.gate();
    assert_eq!(at(&seen, "merges"), &Value::Bool(true));
    assert_eq!(refused_rows(&seen), [""; 0]);
}

// ---- overrides

#[test]
fn an_override_lifts_what_it_names_and_nothing_that_came_later() {
    let fx = scene("merge-over");
    fx.question("Why?");
    assert_eq!(refused(fx.merge()), ["review request_open"]);
    let bad = |codes: &[&str], reason: &str| fx.override_with(codes, reason).unwrap_err();
    assert_eq!(bad(&[], "ok"), "override_not_allowed");
    assert_eq!(
        bad(&["request_open", "stale"], "ok"),
        "override_not_allowed"
    );
    assert_eq!(bad(&["request_open"], ""), "review_reason_invalid");
    // the reason ends up on a line of the commit message
    assert_eq!(bad(&["request_open"], "a\nb"), "review_reason_invalid");
    let version = at(&fx.reviews(), "review_version").clone();
    fx.override_with(&["request_open"], "answered by phone")
        .unwrap();
    assert_eq!(at(&fx.reviews(), "review_version"), &version, "not counted");
    assert_eq!(at(&fx.gate(), "merges"), &Value::Bool(true));
    // any later act voids it
    fx.ask_block("And this?");
    assert_eq!(refused(fx.merge()), ["review request_open"]);
    assert_eq!(fx.merges(), "");
}

#[test]
fn no_override_reaches_a_refusal_even_beside_an_overridden_row() {
    let fx = scene("merge-over-refusal");
    fx.question("Why?");
    fx.judge("d-five", "rejected", Some("no")).unwrap();
    let both = refused(fx.merge());
    assert_eq!(
        both,
        ["rejections rejection_outstanding", "review request_open"]
    );
    let tried = fx.override_with(&["rejection_outstanding"], "in a hurry");
    assert_eq!(tried.unwrap_err(), "override_not_allowed");
    fx.override_with(&["request_open"], "answered").unwrap();
    assert_eq!(refused(fx.merge()), OWED);
}

#[test]
fn an_override_is_for_the_report_on_screen() {
    let fx = scene("merge-over-stale");
    fx.question("Why?");
    let seen = fx.seen();
    fx.ask_block("And this?");
    let e = fx.override_on(seen, &["request_open"], "ok").unwrap_err();
    assert_eq!(e, "report_not_current");
    let (_, version) = fx.seen();
    let e = fx
        .override_on((s("another"), version), &["request_open"], "ok")
        .unwrap_err();
    assert_eq!(e, "report_not_current");
}

// ---- gestures

#[test]
fn a_go_is_refused_given_and_overridden() {
    let fx = scene("merge-grant");
    fx.question("Why?");
    let id = fx.gesture("merge", &["code_review:o/r#7"]);
    let other = fx.gesture("production", &["code_review:o/r#7"]);
    fx.judge("d-five", "rejected", Some("no")).unwrap();
    assert_eq!(
        refused(fx.grant(&id)),
        ["rejections rejection_outstanding", "review request_open"]
    );
    assert_eq!(refusing(fx.grant(&other)), ["rejections", "review"]);
    fx.judge("d-five", "accepted", None).unwrap();
    assert_eq!(refused(fx.grant(&id)), ["review request_open"]);
    fx.override_with(&["request_open"], "answered").unwrap();
    fx.grant(&id).unwrap();
    fx.grant(&other).unwrap();
}

#[test]
fn a_go_on_a_reviewed_change_is_given() {
    let fx = scene("merge-grant-pass");
    fx.told();
    fx.judge("d-five", "accepted", None).unwrap();
    let id = fx.gesture("merge", &["code_review:o/r#7"]);
    fx.grant(&id).unwrap();
}

#[test]
fn every_pull_request_of_a_merge_or_production_gesture_is_judged() {
    let fx = scene("merge-two");
    fx.told();
    let two = ["code_review:o/r#7", "code_review:o/r#8"];
    // the second one has no report
    let e = fx.grant(&fx.gesture("production", &two)).unwrap_err();
    assert_eq!(e.id(), "merge_refused", "{}", e.message());
    assert_eq!(txt(e.data().unwrap(), "pr"), "o/r#8");
    let behind = ["other:deploy", "code_review:o/r#8"];
    let e = fx.grant(&fx.gesture("production", &behind));
    assert_eq!(id_of(e), "merge_refused");
    fx.grant(&fx.gesture("production", &["other:deploy", "code_review:o/r#7"]))
        .unwrap();
}

#[test]
fn with_review_switched_off_nothing_merges_and_the_remedy_is_named() {
    let fx = scene("merge-off");
    fx.told();
    let input = fx.merge_input();
    let id = fx.gesture("merge", &["code_review:o/r#7"]);
    fx.switch("diff", false);
    let e = fx.pilot("prs.merge", input).unwrap_err();
    assert_eq!(e.id(), "diff_module_off", "{}", e.message());
    assert!(e.message().contains("diff"), "{}", e.message());
    assert_eq!(id_of(fx.grant(&id)), "diff_module_off");
    assert_eq!(fx.merges(), "");
}

// ---- strict cases

#[test]
fn a_high_decision_nobody_accepted_refuses_with_or_without_a_zones_file() {
    let cases: [(&str, &[(&str, &str)]); 2] = [
        ("merge-high-none", &[]),
        ("merge-high-uncovered", &[DOCS_ONLY]),
    ];
    for (tag, base) in cases {
        let fx = scene_with(tag, base);
        fx.told();
        fx.judge("d-five", "accepted", None).unwrap();
        // `d-thirty` is stored `high`: a path nothing declares is `Full`
        let rows = refused(fx.merge());
        assert_eq!(rows, ["review high_not_accepted"], "{tag}");
        assert_eq!(fx.merges(), "", "{tag}");
        fx.override_with(&["high_not_accepted"], "read by hand")
            .unwrap();
        fx.merge().unwrap();
    }
}

#[test]
fn an_unexplained_line_a_zones_file_does_not_cover_counts_as_full() {
    let fx = scene_with("merge-residual-uncovered", &[DOCS_ONLY]);
    fx.explained(&fx.h1, &[("d-five", &[5])]);
    fx.judge("d-five", "accepted", None).unwrap();
    assert_eq!(refused(fx.merge()), ["residuals unexplained_full_zone"]);
    assert_eq!(fx.merges(), "");
}

#[test]
fn an_unexplained_line_without_any_zones_file_only_warns() {
    let fx = scene_with("merge-residual-none", &[]);
    fx.explained(&fx.h1, &[("d-five", &[5])]);
    fx.judge("d-five", "accepted", None).unwrap();
    let seen = fx.gate();
    let rows = list(&seen, "rows").iter();
    let row = { rows }.find(|r| txt(r, "dimension") == "residuals");
    let row = row.expect("the residuals row");
    assert_eq!(txt(row, "state"), "warning");
    assert_eq!(txt(&list(row, "reasons")[0], "code"), "unexplained");
    fx.merge().unwrap();
}

#[test]
fn what_changes_between_the_verdict_and_the_merge_call_is_not_merged() {
    // RG-22: the merge reads the pull request again after the verdict
    let fx = scene("merge-race");
    fx.told();
    type Change<'a> = (&'a str, &'a dyn Fn(&mut Live));
    let changes: [Change<'_>; 4] = [
        ("head", &|l| l.head = fx.h2.clone()),
        ("base branch", &|l| l.base_ref = "release".into()),
        ("base commit", &|l| l.base = fx.h2.clone()),
        ("description", &|l| l.body = "b2".into()),
    ];
    let mut merged = Vec::new();
    for (what, change) in changes {
        fx.serve_live(&fx.live());
        let input = fx.merge_input();
        let mut live = fx.live();
        change(&mut live);
        let next = fx.gh().join("next.json");
        std::fs::write(&next, live.graphql(7)).unwrap();
        let out = fx.pilot("prs.merge", input);
        assert!(!next.exists(), "{what}: the pull request was not read");
        if out.is_ok() || !fx.merges().is_empty() {
            merged.push(what);
        }
        let _ = std::fs::remove_file(fx.gh().join("merges"));
    }
    assert_eq!(merged, [""; 0], "merged although these changed");
}

#[test]
fn a_violated_invariant_refuses_the_merge() {
    let rule = "format = 1\n\n[[invariant]]\nname = \"core-no-std\"\ndescription = \"d\"\nfrom = \"rust:demo_core\"\nnever_imports = [\"rust:std\"]\n";
    let base = [
        STD,
        (".anvil/invariants.toml", rule),
        (
            "Cargo.toml",
            "[package]\nname = \"demo_core\"\nversion = \"0.1.0\"\n",
        ),
        ("src/lib.rs", "#![no_std]\n"),
    ];
    let fx = scene_with("merge-invariant", &base);
    let used = "#![no_std]\nextern crate std;\nuse std::fmt;\n";
    let head = commit(&fx.repo, &[("src/lib.rs", used)]);
    fx.move_to(&head);
    fx.serve_live(&fx.live());
    fx.refresh();
    fx.report(&head);
    for d in list(&fx.reviews(), "decisions") {
        fx.judge(&txt(d, "id"), "accepted", None).unwrap();
    }
    let rows = refused(fx.merge());
    assert!(
        rows.contains(&"invariants invariant_violated".to_string()),
        "{rows:?}"
    );
    assert_eq!(fx.merges(), "");
}

// ---- ST-245: the merge finds the work item that was never told its pull request

/// Work item `name` in `repo`, no review, no phase validated, its session on `branch`.
fn unnamed_item(fx: &Fx, repo: &std::path::Path, name: &str, session: &str, branch: &str) {
    use anvil_agents::chantier::{Chantier, builtin_full};
    let rec = Chantier::create(&builtin_full(), "system", 1);
    let agents = anvil_core::ModuleStore::new(&fx.store, "agents", Author::UiUser, &fx.clock);
    let repo = repo.to_string_lossy().into_owned();
    let field = |cat: &str, id: &str, k: &str, v: &str| {
        let change = anvil_core::Change::field(k, v.as_bytes());
        (cat.to_string(), id.to_string(), change)
    };
    let mut all: Vec<_> = rec
        .fields()
        .into_iter()
        .map(|(k, v)| field("chantier", name, k, &v))
        .collect();
    all.push(field("chantier", name, "repo", &repo));
    let attempt = rec.attempt().to_string();
    for (k, v) in [
        ("chantier", name),
        ("repo", &repo),
        ("branch", branch),
        ("attempt", &attempt),
        ("role", "story-writer"),
        ("state", "active"),
    ] {
        all.push(field("session", session, k, v));
    }
    block_on(agents.apply(&all)).unwrap().unwrap();
}

/// A change that merges but for its cycle: reported, decided.
fn reviewed(tag: &str) -> Fx {
    let fx = scene(tag);
    fx.told();
    fx.judge("d-five", "accepted", None).unwrap();
    fx
}

#[test]
fn a_merge_is_refused_while_a_phase_is_open_before_any_round_named_the_pull_request() {
    let fx = reviewed("merge-found");
    unnamed_item(&fx, &fx.repo, "c", "s-1", "feat");
    assert_eq!(
        refused_rows(&fx.gate()),
        ["cycle cycle_refused checks_absent"]
    );
    assert_eq!(refusing(fx.merge()), ["cycle"]);
    assert_eq!(fx.merges(), "");
}

#[test]
fn a_merge_that_two_work_items_could_own_is_refused() {
    let fx = reviewed("merge-shared");
    unnamed_item(&fx, &fx.repo, "st-alpha", "s-1", "feat");
    unnamed_item(&fx, &fx.repo, "st-beta", "s-2", "feat");
    assert_eq!(refusing(fx.merge()), ["cycle"]);
    let why = cycle_texts(fx.merge());
    for word in ["agents.chantier.review", "st-alpha", "st-beta"] {
        assert!(why.contains(word), "{word}: {why}");
    }
    assert_eq!(fx.merges(), "");
}

#[test]
fn a_merge_is_refused_when_the_origin_of_a_concerned_work_item_cannot_be_read() {
    let fx = reviewed("merge-no-origin");
    let bare = fx.dir.join("bare");
    std::fs::create_dir_all(&bare).unwrap();
    unnamed_item(&fx, &bare, "c", "s-1", "feat");
    assert_eq!(refusing(fx.merge()), ["cycle"]);
    assert_eq!(fx.merges(), "");
}

#[test]
fn a_work_item_on_another_branch_does_not_stop_the_merge() {
    let fx = reviewed("merge-other-branch");
    unnamed_item(&fx, &fx.repo, "c", "s-1", "an/c/s-1");
    assert_eq!(refused_rows(&fx.gate()), Vec::<String>::new());
    fx.merge().unwrap();
}

#[test]
fn a_pull_request_from_a_fork_is_no_work_items_by_its_branch() {
    let fx = reviewed("merge-fork");
    unnamed_item(&fx, &fx.repo, "c", "s-1", "feat");
    let live = fx.live().graphql(7);
    let fork = live.replace("\"isCrossRepository\":false", "\"isCrossRepository\":true");
    std::fs::write(fx.gh().join("pr.json"), fork).unwrap();
    fx.refresh();
    assert_eq!(refused_rows(&fx.gate()), Vec::<String>::new());
}

/// What the refused cycle row of a merge says.
fn cycle_texts(r: Result<Value, ActionError>) -> String {
    let e = r.expect_err("not refused");
    let rows = list(e.data().expect("rows"), "rows").iter();
    let cycle = rows.filter(|r| txt(r, "dimension") == "cycle");
    let texts = cycle.flat_map(|r| list(r, "reasons").iter().map(|x| txt(x, "text")));
    texts.collect::<Vec<_>>().join(" | ")
}

#[test]
fn a_merge_is_refused_when_the_work_item_of_the_branch_names_another_pull_request() {
    let fx = reviewed("merge-renamed");
    unnamed_item(&fx, &fx.repo, "st-old", "s-1", "feat");
    let agents = anvil_core::ModuleStore::new(&fx.store, "agents", Author::UiUser, &fx.clock);
    let named = anvil_core::Change::field("review", b"o/r#9");
    block_on(agents.apply(&[("chantier".into(), "st-old".into(), named)]))
        .unwrap()
        .unwrap();
    assert_eq!(refusing(fx.merge()), ["cycle"]);
    let why = cycle_texts(fx.merge());
    for word in ["st-old", "o/r#9", "agents.chantier.review"] {
        assert!(why.contains(word), "{word}: {why}");
    }
    assert_eq!(fx.merges(), "");
}

#[test]
fn a_fork_merges_past_the_work_item_of_its_branch_name() {
    let fx = reviewed("merge-fork-real");
    unnamed_item(&fx, &fx.repo, "c", "s-1", "feat");
    let live = fx.live().graphql(7);
    let fork = live.replace("\"isCrossRepository\":false", "\"isCrossRepository\":true");
    std::fs::write(fx.gh().join("pr.json"), fork).unwrap();
    fx.refresh();
    fx.merge().unwrap();
    assert_ne!(fx.merges(), "");
}
