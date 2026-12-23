//! ST-53 T-1: the merge guard and the grammars (matrix rows 4 to 15, 25, 26, 41; INV-ST53-1, 2, 10).

use anvil_prs::{
    CheckState, Checked, Mergeable, Pr, PrState, Refusal, blocker, decide, head_ok, held_back,
    login_ok, message_ok, parse_locator, title_ok,
};

const HEAD: &str = "0123456789abcdef0123456789abcdef01234567";

/// A guard row: the id it must give and the change that triggers it.
type Row = (&'static str, Box<dyn Fn(&mut Pr)>);

fn pr() -> Pr {
    Pr {
        locator: "acme/app#7".into(),
        title: "t".into(),
        author: "a".into(),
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
        roles: vec![],
        additions: 0,
        deletions: 0,
        updated_at: String::new(),
        merge_sha: None,
        files: vec![],
        changed_files: 0,
        paths_truncated: false,
        base_oid: String::new(),
        body_hash: String::new(),
    }
}

fn dec(p: &Pr, head: &str) -> Result<Checked, Refusal> {
    decide(p, head, "main", None, None)
}

fn id(r: Result<Checked, Refusal>) -> &'static str {
    r.map_or_else(|r| r.id(), |_| "ok")
}

#[test]
fn a_clean_open_pull_request_at_the_seen_head_merges() {
    assert_eq!(dec(&pr(), HEAD), Ok(Checked::NotAvailable));
    assert_eq!(blocker(&pr()), None);
}

#[test]
fn each_row_of_the_guard_refuses_with_its_own_id() {
    let rows: Vec<Row> = vec![
        ("pr_not_open", Box::new(|p| p.state = PrState::Merged)),
        ("pr_not_open", Box::new(|p| p.state = PrState::Closed)),
        ("pr_head_moved", Box::new(|p| p.head = "f".repeat(40))),
        ("pr_draft", Box::new(|p| p.draft = true)),
        (
            "pr_conflict",
            Box::new(|p| p.mergeable = Mergeable::Conflicting),
        ),
        (
            "pr_mergeability_unknown",
            Box::new(|p| p.mergeable = Mergeable::Unknown),
        ),
        (
            "pr_checks_failed",
            Box::new(|p| p.checks = CheckState::Failure),
        ),
        (
            "pr_checks_pending",
            Box::new(|p| p.checks = CheckState::Pending),
        ),
        (
            "pr_checks_missing",
            Box::new(|p| p.checks = CheckState::None),
        ),
        ("pr_behind", Box::new(|p| p.merge_state = "behind".into())),
        ("pr_blocked", Box::new(|p| p.merge_state = "blocked".into())),
        (
            "pr_blocked",
            Box::new(|p| p.merge_state = "unstable".into()),
        ),
        ("pr_blocked", Box::new(|p| p.merge_state = "dirty".into())),
        ("pr_blocked", Box::new(|p| p.merge_state = "unknown".into())),
    ];
    for (want, edit) in rows {
        let mut p = pr();
        edit(&mut p);
        assert_eq!(id(dec(&p, HEAD)), want);
    }
}

#[test]
fn the_first_failing_row_wins() {
    let mut p = pr();
    p.state = PrState::Merged;
    p.head = "f".repeat(40);
    p.draft = true;
    assert_eq!(id(dec(&p, HEAD)), "pr_not_open");
    p.state = PrState::Open;
    assert_eq!(id(dec(&p, HEAD)), "pr_head_moved");
    p.head = HEAD.into();
    p.mergeable = Mergeable::Conflicting;
    p.checks = CheckState::Failure;
    assert_eq!(id(dec(&p, HEAD)), "pr_draft");
    p.draft = false;
    assert_eq!(id(dec(&p, HEAD)), "pr_conflict");
    p.mergeable = Mergeable::Unknown;
    assert_eq!(id(dec(&p, HEAD)), "pr_mergeability_unknown");
    p.mergeable = Mergeable::Mergeable;
    p.merge_state = "behind".into();
    assert_eq!(id(dec(&p, HEAD)), "pr_checks_failed");
    p.checks = CheckState::Success;
    assert_eq!(id(dec(&p, HEAD)), "pr_behind");
}

#[test]
fn the_screen_blocker_is_the_guard_refusal() {
    // INV-ST53-2
    let edits: Vec<fn(&mut Pr)> = vec![
        |p| p.draft = true,
        |p| p.mergeable = Mergeable::Conflicting,
        |p| p.checks = CheckState::Pending,
        |p| p.merge_state = "behind".into(),
    ];
    for edit in edits {
        let mut p = pr();
        edit(&mut p);
        assert_eq!(blocker(&p), dec(&p, HEAD).err());
    }
}

#[test]
fn an_already_merged_pull_request_says_so() {
    let mut p = pr();
    p.state = PrState::Merged;
    let r = dec(&p, HEAD).unwrap_err();
    assert_eq!(r.message(), "the pull request is already merged");
    p.state = PrState::Closed;
    assert_eq!(
        dec(&p, HEAD).unwrap_err().message(),
        "the pull request is closed"
    );
}

#[test]
fn locators() {
    assert_eq!(parse_locator("acme/app#7"), Some(("acme", "app", "7")));
    assert_eq!(
        parse_locator("a.b/c_d-e#120"),
        Some(("a.b", "c_d-e", "120"))
    );
    for bad in [
        "../x#1",
        "a/b#01",
        "a/b#0",
        "a/b#",
        "a/b",
        "a#1",
        "a/b#1x",
        "a b/c#1",
        "a/b/c#1",
        "./b#1",
        "a/..#1",
        "a/b#-1",
        "",
        // 2^64: the merge verdict cannot read it, so the merge must not either
        "a/b#18446744073709551616",
    ] {
        assert_eq!(parse_locator(bad), None, "{bad}");
    }
}

#[test]
fn heads() {
    assert!(head_ok(HEAD));
    assert!(!head_ok(&HEAD[..39]));
    assert!(!head_ok(&format!("{HEAD}0")));
    assert!(!head_ok(&HEAD.to_uppercase()));
    assert!(!head_ok(&format!("g{}", &HEAD[1..])));
}

#[test]
fn titles_and_messages() {
    assert!(title_ok("x"));
    assert!(title_ok(&"é".repeat(256)));
    assert!(!title_ok(""));
    assert!(!title_ok(&"x".repeat(257)));
    assert!(!title_ok("a\nb"));
    assert!(!title_ok("a\tb"));
    assert!(message_ok(""));
    assert!(message_ok("line one\n\nline two"));
    assert!(message_ok(&"x".repeat(20_000)));
    assert!(!message_ok(&"x".repeat(20_001)));
    assert!(!message_ok("a\0b"));
}

#[test]
fn logins() {
    assert!(login_ok("a"));
    assert!(login_ok("quentin-haenn"));
    assert!(login_ok(&"a".repeat(39)));
    for bad in ["", "-x", "x-", "a b", "a_b", "--user", "a/b", "é"] {
        assert!(!login_ok(bad), "{bad}");
    }
    assert!(!login_ok(&"a".repeat(40)));
}

// CTDD: M-b (docs/contract/ST-208.md): `main` and `release` can be at one commit
#[test]
fn a_pull_request_that_goes_elsewhere_than_shown_is_refused() {
    let to = |p: &Pr, base: &str| decide(p, HEAD, base, None, None);
    let mut p = pr();
    assert_eq!(to(&p, "main"), Ok(Checked::NotAvailable));
    p.base = "release".into();
    let r = to(&p, "main").unwrap_err();
    assert_eq!(r.id(), "pr_target_moved");
    assert!(r.message().contains("release"), "{}", r.message());
    // said before what blocks it, after what is no longer the same commit or open
    p.draft = true;
    assert_eq!(id(to(&p, "main")), "pr_target_moved");
    p.head = "f".repeat(40);
    assert_eq!(id(to(&p, "main")), "pr_head_moved");
}

// CTDD: ST-208 N-a: the pilot's go covers a check the branch does not require, nothing else
#[test]
fn what_holds_back_an_authorized_merge_is_the_blocker_without_its_checks() {
    let mut p = pr();
    for checks in [
        CheckState::Failure,
        CheckState::Pending,
        CheckState::None,
        CheckState::Success,
    ] {
        p.checks = checks;
        for (state, want) in [
            ("clean", None),
            ("unstable", None),
            ("behind", Some("pr_behind")),
            ("blocked", Some("pr_blocked")),
            ("a word GitHub adds", Some("pr_blocked")),
        ] {
            p.merge_state = state.into();
            assert_eq!(held_back(&p).map(|r| r.id()), want, "{checks:?} {state}");
        }
    }
    p.merge_state = "clean".into();
    p.mergeable = Mergeable::Unknown;
    assert_eq!(held_back(&p).unwrap().id(), "pr_mergeability_unknown");
    p.mergeable = Mergeable::Conflicting;
    assert_eq!(held_back(&p).unwrap().id(), "pr_conflict");
    p.draft = true;
    assert_eq!(held_back(&p).unwrap().id(), "pr_draft");
    p.state = PrState::Closed;
    assert_eq!(held_back(&p).unwrap().id(), "pr_not_open");
    // the merge from Review still refuses the unstable state
    let mut p = pr();
    p.merge_state = "unstable".into();
    assert_eq!(blocker(&p).unwrap().id(), "pr_blocked");
}
