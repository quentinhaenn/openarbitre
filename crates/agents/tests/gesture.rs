//! Gesture rules, matrices US-1, US-3, US-4, US-5, US-6 (ST-33 T-3).

use anvil_agents::gesture::*;
use anvil_agents::refusal::*;
use anvil_agents::settings::Settings;
use anvil_core::Recipient;
use proptest::prelude::*;

const COPY: &str = "/work/copy";
const REVIEW: &str = "code_review:acme/app#36";

fn base(form: Form) -> Deposit {
    let mut d = Deposit::new(form);
    d.title = "Merge PR #36 of the app".into();
    d.tool = "claude".into();
    d.repo = "app".into();
    d.copy = COPY.into();
    d
}

fn auth() -> Deposit {
    let mut d = base(Form::Authorize);
    d.command = "gh pr merge 36".into();
    d.objects = vec![REVIEW.into()];
    d
}

/// A merge names its pull request and carries no command (ST-208 N-a).
fn merge() -> Deposit {
    let mut d = auth();
    d.scope = "merge".into();
    d.command = String::new();
    d
}

fn by_hand() -> Deposit {
    let mut d = base(Form::ByHand);
    d.title = "Create the secret in the console".into();
    d.steps = vec!["open it".into(), "paste it".into(), "save".into()];
    d.address = "https://console.example.com/x".into();
    d.category = "secret".into();
    d
}

fn decision() -> Deposit {
    let mut d = base(Form::Decision);
    d.title = "Choose the rollout".into();
    d.question = "Which rollout?".into();
    d.options = vec!["b=slow".into(), "a=fast".into()];
    d
}

fn run(d: &Deposit) -> Result<Gesture, Refusal> {
    check(d, &Settings::default())
}

/// `(error id, field)` of a refusal.
fn why(d: &Deposit) -> (&'static str, String) {
    let r = run(d).expect_err("refused");
    (r.id, r.field)
}

fn present(head: &str, clean: bool) -> CopyFacts {
    CopyFacts::Present {
        head: head.into(),
        tracked_clean: clean,
    }
}

#[test]
fn nominal_authorize_defaults() {
    let g = run(&auth()).unwrap();
    assert_eq!(
        (g.scope.as_str(), g.target.as_str()),
        ("production", "repo")
    );
    assert_eq!(g.category, "approval");
    assert_eq!(g.objects[0].to_text(), REVIEW);
    assert_eq!(g.form.item_type().as_str(), "gesture");
}

#[test]
fn title_rule() {
    for t in ["PR #33", "#1094", "", "  ", "abcdefghijklmnopqrst"] {
        let mut d = auth();
        d.title = t.into();
        assert_eq!(why(&d), (TITLE_UNCLEAR, "title".into()), "{t:?}");
    }
    let mut d = auth();
    d.title = "Merge PR #33 of anvil".into();
    assert!(run(&d).is_ok());
    d.title = "abc".into();
    assert!(run(&d).is_ok(), "3 letters pass");
    d.title = "ab 12".into();
    assert!(run(&d).is_err(), "2 letters refused");
    d.title = "abcdefghijklmnopqrs".into();
    assert!(run(&d).is_ok(), "19-character token passes");
    d.title = "Merge\u{1b}[31m the \u{202e}app".into();
    assert_eq!(run(&d).unwrap().title, "Merge the app");
}

#[test]
fn command_rules() {
    let with = |c: &str| {
        let mut d = auth();
        d.command = c.into();
        d
    };
    for c in [
        "",
        "   ",
        "gh \u{1b}[0m x",
        "gh \u{202e}x",
        "gh\ru",
        "gh\u{2028}x",
    ] {
        assert_eq!(why(&with(c)), (FORM_INVALID, "command".into()), "{c:?}");
    }
    assert_eq!(run(&with(&"a".repeat(4096))).unwrap().command.len(), 4096);
    assert_eq!(why(&with(&"a".repeat(4097))).1, "command");
    let multi = "gh pr merge 36\r\n  --squash\n\tnext";
    assert_eq!(run(&with(multi)).unwrap().command, multi);
}

#[test]
fn executable_path() {
    let with = |c: &str| {
        let mut d = auth();
        d.command = c.into();
        run(&d).is_ok()
    };
    assert!(!with("/tmp/x.sh"));
    assert!(!with("~/x.sh"));
    assert!(!with("../x.sh"));
    assert!(!with("a/../../x.sh"));
    assert!(!with("/work/copy/../other/x"));
    assert!(with("/work/copy/bin/x.sh"));
    assert!(with("./x.sh"));
    assert!(with("gh pr merge 36"));
}

#[test]
fn scope_rules() {
    let with = |scope: &str| {
        let mut d = auth();
        d.scope = scope.into();
        d
    };
    assert_eq!(why(&with("staging")), (SCOPE_INVALID, "scope".into()));
    for s in ["draft", "preprod"] {
        assert_eq!(run(&with(s)).unwrap().scope, s, "accepted without settings");
    }
    let mut d = merge();
    d.objects = vec!["ci_run:acme/app/runs/9".into()];
    assert_eq!(why(&d), (SCOPE_INVALID, "scope".into()));
    d.objects = vec![];
    assert_eq!(why(&d), (OBJECT_INVALID, "object".into()));
    let critical = Settings::from_text(Some(r#"["prod"]"#)).unwrap();
    let mut d = with("preprod");
    d.target = "prod".into();
    assert_eq!(check(&d, &critical).unwrap_err().id, SCOPE_INVALID);
    d.target = String::new();
    d.command = "deploy prod now".into();
    assert_eq!(check(&d, &critical).unwrap_err().id, SCOPE_INVALID);
    d.command = "deploy product now".into();
    assert!(check(&d, &critical).is_ok(), "whole word only");
    d.scope = "production".into();
    d.target = "prod".into();
    assert!(check(&d, &critical).is_ok());
}

#[test]
fn objects_rules() {
    let mut d = auth();
    d.scope = "draft".into();
    d.objects = vec![];
    assert!(run(&d).is_ok(), "optional for draft");
    for bad in [
        "code_review:36",
        "code_review:acme/app#0",
        "code_review:acme/app#x",
        "ci_run:acme/app/9",
        "other:",
        "wat:x",
        "noseparator",
        "code_review:acme/app#1@v\u{7}",
    ] {
        d.objects = vec![bad.into()];
        assert_eq!(why(&d), (OBJECT_INVALID, "object".into()), "{bad}");
    }
    d.objects = vec!["other:anything goes@v1".into(), "ci_run:a/b/runs/12".into()];
    let g = run(&d).unwrap();
    assert_eq!(g.objects[0].version, "v1");
    assert_eq!(g.objects[0].locator, "anything goes");
    d.objects = vec![format!("other:{}", "x".repeat(201))];
    assert_eq!(why(&d).0, OBJECT_INVALID);
}

#[test]
fn by_hand_rules() {
    let g = run(&by_hand()).unwrap();
    assert_eq!(
        (g.steps.len(), g.address.as_str()),
        (3, "https://console.example.com/x")
    );
    for n in [0, 1, 5] {
        let mut d = by_hand();
        d.steps = (0..n).map(|i| format!("s{i}")).collect();
        assert_eq!(why(&d), (FORM_INVALID, "steps".into()), "{n}");
    }
    for n in [2, 4] {
        let mut d = by_hand();
        d.steps = (0..n).map(|i| format!("s{i}")).collect();
        assert!(run(&d).is_ok(), "{n}");
    }
    let mut d = by_hand();
    d.steps[0] = "  ".into();
    assert_eq!(why(&d).0, FORM_INVALID);
    d = by_hand();
    for (a, reason) in [
        ("http://x.io", "not https"),
        ("", "absent"),
        ("https://u@x.io", "user info"),
        ("https://x.io:8443", "port"),
        ("https://1.2.3.4/x", "an IP address"),
        ("https://localhost", "not a domain name"),
        ("https://x .io", "control character or space"),
    ] {
        d.address = a.into();
        let g = run(&d).unwrap();
        assert_eq!(
            (g.address.as_str(), g.address_dropped.as_str()),
            ("", reason),
            "{a}"
        );
    }
    d.address = "https://x.io:443/p?q#f".into();
    assert_eq!(run(&d).unwrap().address, "https://x.io:443/p?q#f");
}

#[test]
fn decision_rules() {
    let g = run(&decision()).unwrap();
    assert_eq!(
        g.options,
        [("a".into(), "fast".into()), ("b".into(), "slow".into())]
    );
    assert_eq!(
        (g.category.as_str(), g.form.item_type().as_str()),
        ("decision", "pending_decision")
    );
    for o in [
        vec!["a=x"],
        vec!["a=x", "c=y"],
        vec!["b=x", "c=y"],
        vec!["a=x", "a=y"],
        vec!["a=x", "B=y"],
        vec!["a=x", "b="],
        vec!["a=x", "b"],
    ] {
        let mut d = decision();
        d.options = o.iter().map(|s| s.to_string()).collect();
        assert_eq!(why(&d), (FORM_INVALID, "options".into()), "{o:?}");
    }
    let mut d = decision();
    d.question = " ".into();
    assert_eq!(why(&d), (FORM_INVALID, "question".into()));
}

#[test]
fn form_by_category_matrix() {
    let forms = [Form::Authorize, Form::ByHand, Form::Decision];
    let allowed = |f: Form, c: &str| match f {
        Form::Authorize => c == "approval",
        Form::Decision => c == "decision",
        Form::ByHand => ["console", "strong_auth", "secret", "approval"].contains(&c),
    };
    for f in forms {
        for c in CATEGORIES {
            let mut d = match f {
                Form::Authorize => auth(),
                Form::ByHand => by_hand(),
                Form::Decision => decision(),
            };
            d.category = c.into();
            assert_eq!(run(&d).is_ok(), allowed(f, c), "{f:?} {c}");
        }
    }
}

#[test]
fn category_defaults_and_recipient() {
    let mut d = by_hand();
    d.category = String::new();
    assert_eq!(why(&d), (CATEGORY_INVALID, "category".into()));
    d.category = "bogus".into();
    assert_eq!(why(&d).0, CATEGORY_INVALID);
    let mut d = by_hand();
    d.recipient = Recipient::Agent;
    d.category = String::new();
    assert_eq!(run(&d).unwrap().category, "");
    d.category = "secret".into();
    assert_eq!(why(&d).0, CATEGORY_INVALID);
}

#[test]
fn copy_path_and_dir() {
    for c in ["../x", "x", "", "/a\u{7}b"] {
        let mut d = auth();
        d.copy = c.into();
        assert_eq!(why(&d), (COPY_INVALID, "copy".into()), "{c:?}");
    }
    let mut d = auth();
    d.dir = "../x".into();
    assert_eq!(why(&d), (COPY_INVALID, "dir".into()));
    d.dir = "sub/./dir".into();
    assert_eq!(run(&d).unwrap().rel_dir, "sub/dir");
}

#[test]
fn rule_order_is_fixed() {
    let mut d = auth();
    d.title = "#1".into();
    d.command = String::new();
    d.copy = "rel".into();
    assert_eq!(why(&d).0, TITLE_UNCLEAR);
    d.title = "Merge PR #36 of the app".into();
    assert_eq!(why(&d), (FORM_INVALID, "command".into()));
    d.command = "gh x".into();
    d.scope = "nope".into();
    d.objects = vec!["bad".into()];
    assert_eq!(why(&d).0, SCOPE_INVALID);
    d.scope = String::new();
    assert_eq!(why(&d).0, OBJECT_INVALID);
    d.objects = vec![REVIEW.into()];
    d.category = "secret".into();
    assert_eq!(why(&d).0, CATEGORY_INVALID);
    d.category = String::new();
    assert_eq!(why(&d).0, COPY_INVALID);
}

#[test]
fn tool_and_repo_required() {
    let mut d = auth();
    d.tool = " ".into();
    assert_eq!(why(&d), (FORM_INVALID, "tool".into()));
    d = auth();
    d.repo = String::new();
    assert_eq!(why(&d), (FORM_INVALID, "repo".into()));
}

#[test]
fn seal_applies_copy_facts() {
    let g = run(&auth()).unwrap();
    let reason = |f: &CopyFacts| g.clone().seal(f).unwrap_err();
    assert_eq!(
        reason(&CopyFacts::Absent),
        Refusal::new(COPY_INVALID, "copy", "absent")
    );
    assert_eq!(
        reason(&present("h1", false)).reason,
        "tracked files modified"
    );
    let sealed = g.clone().seal(&present("h1", true)).unwrap();
    assert_eq!(sealed.revision, "h1");
    assert_eq!(
        sealed.fingerprint,
        r#"["gh pr merge 36","production","repo","app","/work/copy","h1",".","","",""]"#
    );
    let mut d = auth();
    d.revision = "old".into();
    let r = run(&d).unwrap().seal(&present("new", true)).unwrap_err();
    assert_eq!(
        (r.field.as_str(), r.reason.as_str()),
        ("revision", "old is not the head new")
    );
    d.revision = "new".into();
    assert!(run(&d).unwrap().seal(&present("new", true)).is_ok());
}

// CTDD: ST-208 N-a
#[test]
fn a_merge_carries_no_command() {
    let g = run(&merge()).unwrap();
    assert_eq!((g.scope.as_str(), g.command.as_str()), ("merge", ""));
    for c in ["gh pr merge 36 --match-head-commit h1", " "] {
        let mut d = merge();
        d.command = c.into();
        assert_eq!(why(&d), (MERGE_NOT_PINNED, "command".into()), "{c:?}");
    }
    for scope in ["", "draft", "preprod", "production"] {
        let mut d = merge();
        d.scope = scope.into();
        assert_eq!(why(&d), (FORM_INVALID, "command".into()), "{scope:?}");
    }
}

// CTDD: ST-208 N-a: with no command, only the object tells two merges apart
#[test]
fn a_merge_go_is_for_one_pull_request() {
    let sealed = |object: &str| {
        let mut d = merge();
        d.objects = vec![object.into()];
        run(&d).unwrap().seal(&present("h1", true)).unwrap()
    };
    assert_eq!(
        sealed("code_review:acme/app#36@v1").fingerprint,
        r#"["","merge","repo","app","/work/copy","h1",".","","","code_review:acme/app#36@v1"]"#
    );
    assert_ne!(
        sealed(REVIEW).fingerprint,
        sealed("code_review:acme/app#37").fingerprint
    );
    assert_ne!(
        sealed(REVIEW).key(),
        sealed("code_review:acme/app#37").key()
    );
}

#[test]
fn seal_by_hand_and_decision_skip_dirty_and_revision() {
    for d in [by_hand(), decision()] {
        let mut d = d;
        d.revision = "stale".into();
        let g = run(&d).unwrap().seal(&present("h", false)).unwrap();
        assert_eq!((g.revision.as_str(), g.fingerprint.as_str()), ("h", ""));
        assert_eq!(
            run(&d)
                .unwrap()
                .seal(&CopyFacts::Absent)
                .unwrap_err()
                .reason,
            "absent"
        );
    }
}

#[test]
fn a_go_holds_for_the_origin_it_was_sealed_for_only() {
    let origin = |item: WorkItem, project: &str| Origin {
        item,
        project: project.into(),
    };
    let key = |k: &str| WorkItem::Key(k.into());
    let all = [
        origin(WorkItem::None, ""),
        origin(WorkItem::None, "b"),
        origin(WorkItem::Unresolved, ""),
        origin(WorkItem::Unresolved, "b"),
        origin(key("p-b/x"), "b"),
        origin(key("p-b/x"), "a"),
        origin(key("p-a/x"), "b"),
    ];
    for (i, sealed) in all.iter().enumerate() {
        let mut g = run(&auth()).unwrap();
        g.origin = sealed.clone();
        let fp = g.seal(&present("h1", true)).unwrap().fingerprint;
        for (j, now) in all.iter().enumerate() {
            assert_eq!(now.holds(&fp), i == j, "{sealed:?} then {now:?}");
        }
    }
    // sealed before origins were, or unreadable
    let old = r#"["gh pr merge 36","production","repo","app","/work/copy","h1",".",""]"#;
    for fp in [old, "", "F1"] {
        assert!(!all[0].holds(fp), "{fp}");
    }
}

#[test]
fn fingerprint_carries_version_seen() {
    let mut d = auth();
    d.objects = vec![format!("{REVIEW}@abc")];
    let g = run(&d).unwrap().seal(&present("h", true)).unwrap();
    assert!(g.fingerprint.ends_with(r#""abc"]"#), "{}", g.fingerprint);
}

#[test]
fn key_ignores_session_revision_unblocks_and_pins_content() {
    let k = |d: &Deposit| run(d).unwrap().key();
    let of = |item: WorkItem| {
        let mut g = run(&auth()).unwrap();
        g.origin.item = item;
        g.key()
    };
    let key = |k: &str| of(WorkItem::Key(k.into()));
    assert_eq!(of(WorkItem::None), k(&auth()));
    assert_eq!(of(WorkItem::Unresolved), k(&auth()), "no key to tell");
    assert_ne!(key("p-a/x"), key("p-b/x"), "one deposit, two work items");
    assert_ne!(key("p-a/x"), k(&auth()));
    let a = auth();
    let mut b = auth();
    b.revision = "anything".into();
    assert_eq!(k(&a), k(&b));
    b.command = "gh pr merge 37".into();
    assert_ne!(k(&a), k(&b));
    let mut c = auth();
    c.chantier = "ch1".into();
    c.copy = "/other".into();
    let mut e = auth();
    e.chantier = "ch1".into();
    assert_eq!(k(&c), k(&e), "chantier replaces the copy in the key");
    assert_ne!(k(&a), k(&c));
    let mut f = auth();
    f.category = "approval".into();
    assert_eq!(k(&a), k(&f), "default category is the same key");
}

#[test]
fn raw_key_is_computable_for_garbage() {
    let mut d = auth();
    d.title = "\u{1b}[31m#".into();
    d.objects = vec!["??".into()];
    let one = d.raw_key(&["x".into()]);
    assert_eq!(one, d.raw_key(&["x".into()]));
    assert_ne!(one, d.raw_key(&[]));
    assert!(!one.contains('\u{1b}'));
}

proptest! {
    #[test]
    fn control_or_invisible_in_command_refuses_in_title_strips(
        c in prop::sample::select(vec!['\u{7}', '\u{1b}', '\u{202e}', '\u{200b}', '\u{2028}', '\u{0}', '\u{85}'])
    ) {
        let mut d = auth();
        d.command = format!("gh {c} pr");
        prop_assert_eq!(why(&d).0, FORM_INVALID);
        let mut d = auth();
        d.title = format!("Merge {c}the app");
        prop_assert_eq!(run(&d).unwrap().title, "Merge the app");
    }

    #[test]
    fn check_is_stable(t in "[A-Za-z #0-9]{0,30}") {
        let mut d = auth();
        d.title = t;
        prop_assert_eq!(run(&d), run(&d));
    }
}
