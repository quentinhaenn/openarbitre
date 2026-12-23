//! ST-53 T-2: the `gh` adapter of `PullForge` (matrix rows 5, 16 to 19, 23, 24, 26, 28, 37 to 39;
//! INV-ST53-5, 8, 9). Real argument vectors, a fake `gh` script for the process behaviour.
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use super::{GhPulls, get_argv, list_argv, merge_argv, parse_get, parse_listing, token_argv};
use anvil_prs::{
    AccountError, CheckState, ItemState, MergeError, Mergeable, PrState, PullForge, ReadError,
    Role, Token,
};

const HEAD: &str = "0123456789abcdef0123456789abcdef01234567";
const LIST: &str = include_str!("fixtures/pulls_list.json");

fn tmp() -> PathBuf {
    static N: AtomicUsize = AtomicUsize::new(0);
    let d = std::env::temp_dir().join(format!(
        "anvil-pulls-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// Executable script, retried while a parallel fork still holds the write fd (ETXTBSY).
fn write_exec(path: &std::path::Path, body: &str) {
    std::fs::write(path, body).unwrap();
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
    for _ in 0..100 {
        match std::process::Command::new(path).arg("probe").output() {
            Err(e) if e.kind() == std::io::ErrorKind::ExecutableFileBusy => {
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            _ => break,
        }
    }
}

/// A fake `gh` that logs, per call, its arguments and the token variables it was given, then
/// runs `body`. Returns the adapter and the log path.
fn fake(body: &str) -> (GhPulls, PathBuf) {
    fake_ms(body, 2_000)
}

fn fake_ms(body: &str, read_ms: u64) -> (GhPulls, PathBuf) {
    let d = tmp();
    let (bin, log) = (d.join("gh"), d.join("log"));
    let script = format!(
        "#!/bin/sh\n[ \"$1\" = probe ] && exit 0\n\
         echo \"ARGS $@\" >> '{l}'\n\
         echo \"GH_TOKEN=${{GH_TOKEN-unset}} GITHUB_TOKEN=${{GITHUB_TOKEN-unset}} GH_ENTERPRISE_TOKEN=${{GH_ENTERPRISE_TOKEN-unset}}\" >> '{l}'\n{body}\n",
        l = log.display()
    );
    write_exec(&bin, &script);
    (GhPulls::with_bin(bin.to_str().unwrap(), read_ms, 300), log)
}

fn say(json: &str) -> String {
    format!("cat <<'EOF'\n{json}\nEOF")
}

fn log_of(p: &std::path::Path) -> String {
    std::fs::read_to_string(p).unwrap_or_default()
}

#[test]
fn the_merge_call_is_a_merge_commit_bound_to_the_head_with_an_explicit_message() {
    // INV-ST53-8, row 24
    let a = merge_argv("acme/app#7", HEAD, Some(("Fix login", ""))).unwrap();
    assert_eq!(
        a,
        [
            "api",
            "-X",
            "PUT",
            "repos/acme/app/pulls/7/merge",
            "-f",
            "merge_method=merge",
            "-f",
            &format!("sha={HEAD}"),
            "-f",
            "commit_title=Fix login",
            "-f",
            "commit_message="
        ]
    );
}

// CTDD: ST-208 N-a: the merge of a gesture says its method and its head, nothing else
#[test]
fn a_merge_without_words_leaves_the_message_to_github() {
    let a = merge_argv("acme/app#7", HEAD, None).unwrap();
    let sha = format!("sha={HEAD}");
    let want = [
        "api",
        "-X",
        "PUT",
        "repos/acme/app/pulls/7/merge",
        "-f",
        "merge_method=merge",
        "-f",
        &sha,
    ];
    assert_eq!(a, want);
    assert!(merge_argv("acme/app#7", "", None).is_err());
}

#[test]
fn free_text_is_only_ever_a_raw_field_never_a_file_reference() {
    // INV-ST53-5, row 23: `-F` would read `@/etc/hosts` into the commit message.
    let a = merge_argv(
        "acme/app#7",
        HEAD,
        Some(("@/etc/hosts", "@/etc/hosts\n-F x=@y")),
    )
    .unwrap();
    assert!(!a.iter().any(|x| x == "-F" || x.starts_with("-F")), "{a:?}");
    let at = a
        .iter()
        .position(|x| x == "commit_title=@/etc/hosts")
        .unwrap();
    assert_eq!(a[at - 1], "-f");
    let at = a
        .iter()
        .position(|x| x.starts_with("commit_message=@/etc"))
        .unwrap();
    assert_eq!(a[at - 1], "-f");
    for v in [list_argv(), get_argv("acme/app#7").unwrap()] {
        assert!(!v.iter().any(|x| x == "-F"), "{v:?}");
    }
}

#[test]
fn a_bad_locator_head_or_login_never_reaches_a_process() {
    // row 26
    for bad in ["../x#1", "a/b#01", "a/b#1\"){x}", "a b/c#1", "a/b"] {
        assert!(merge_argv(bad, HEAD, Some(("t", ""))).is_err(), "{bad}");
        assert!(get_argv(bad).is_err(), "{bad}");
    }
    assert!(merge_argv("a/b#1", "abc", Some(("t", ""))).is_err());
    assert!(merge_argv("a/b#1", &HEAD.to_uppercase(), Some(("t", ""))).is_err());
    assert!(token_argv("--user").is_err());
    assert!(token_argv("-x").is_err());
    assert_eq!(
        token_argv("pilot").unwrap(),
        ["auth", "token", "--user", "pilot"]
    );
}

#[test]
fn the_list_is_one_graphql_call_with_both_searches() {
    let a = list_argv();
    assert_eq!(&a[..3], ["api", "graphql", "-f"]);
    assert!(a[3].starts_with("query=query($qa: String!, $qr: String!, $qm: String!)"));
    assert_eq!(a[5], "qa=is:pr is:open archived:false assignee:@me");
    assert_eq!(a[7], "qr=is:pr is:open archived:false review-requested:@me");
    assert_eq!(a[9], "qm=is:pr is:open archived:false author:@me");
    assert_eq!(a.len(), 10);
}

#[test]
fn the_get_call_inlines_the_validated_locator() {
    let a = get_argv("acme/app#7").unwrap();
    assert!(
        a[3].contains(r#"repository(owner: "acme", name: "app") { pullRequest(number: 7)"#),
        "{a:?}"
    );
    assert!(a[3].contains("fragment F on PullRequest"));
}

#[test]
fn the_listing_merges_the_two_searches_by_locator_and_keeps_both_roles() {
    // rows 27, 31, 32, 11
    let l = parse_listing(LIST).unwrap();
    assert_eq!(l.viewer, "pilot");
    assert!(!l.truncated);
    let ids: Vec<&str> = l.prs.iter().map(|p| p.locator.as_str()).collect();
    assert_eq!(
        ids,
        ["acme/app#10", "acme/app#11", "acme/lib#3", "acme/app#12"]
    );
    let p = &l.prs[0];
    assert_eq!(
        p.roles,
        [Role::Assignee, Role::ReviewRequested, Role::Authored]
    );
    assert_eq!(l.prs[3].roles, [Role::Authored]);
    assert_eq!((p.additions, p.deletions), (18, 4));
    assert_eq!(
        (p.head_ref.as_str(), p.head.as_str()),
        ("an/login/s-aaaaaaaaaaaa", HEAD)
    );
    assert_eq!(p.checks, CheckState::Success);
    assert_eq!(p.items.len(), 2);
    assert_eq!(
        (
            p.items[0].name.as_str(),
            p.items[0].state,
            p.items[1].name.as_str()
        ),
        ("ci", ItemState::Success, "lint")
    );
    assert_eq!(
        (p.mergeable, p.merge_state.as_str(), p.review.as_str()),
        (Mergeable::Mergeable, "clean", "approved")
    );
    assert!(!p.cross_repo && !p.draft);
}

#[test]
fn drafts_forks_missing_checks_and_control_characters() {
    let l = parse_listing(LIST).unwrap();
    let d = &l.prs[1];
    assert!(d.draft && d.cross_repo);
    assert_eq!(d.checks, CheckState::None);
    assert_eq!(d.mergeable, Mergeable::Unknown);
    assert_eq!(d.title, "Draft from a fork");
    assert_eq!(d.roles, [Role::Assignee]);
}

#[test]
fn a_failing_or_running_check_makes_the_rollup_failure_and_items_keep_their_states() {
    let l = parse_listing(LIST).unwrap();
    let p = &l.prs[2];
    assert_eq!(p.checks, CheckState::Failure);
    assert_eq!(p.mergeable, Mergeable::Conflicting);
    assert_eq!(p.merge_state, "dirty");
    assert_eq!(p.roles, [Role::ReviewRequested]);
    let states: Vec<ItemState> = p.items.iter().map(|c| c.state).collect();
    assert_eq!(states, [ItemState::Failure, ItemState::Pending]);
}

#[test]
fn more_matches_than_rows_is_truncated() {
    // row 28
    let more = LIST.replace("\"issueCount\":2", "\"issueCount\":51");
    assert!(parse_listing(&more).unwrap().truncated);
}

#[test]
fn graphql_errors_and_garbage_are_failures() {
    assert!(matches!(parse_listing("nope"), Err(ReadError::Failed(_))));
    let e = r#"{"data":null,"errors":[{"message":"Bad credentials"}]}"#;
    assert_eq!(
        parse_listing(e),
        Err(ReadError::Failed("Bad credentials".into()))
    );
    assert_eq!(
        parse_get(r#"{"data":{"repository":{"pullRequest":null}}}"#),
        Err(ReadError::NotFound)
    );
}

#[test]
fn a_merged_pull_request_carries_its_merge_commit() {
    let node = LIST.split("\"r\":").next().unwrap();
    assert!(node.contains("\"mergeCommit\":null"));
    let one = r#"{"data":{"repository":{"pullRequest":{"number":4,"title":"t","state":"MERGED","isDraft":false,"isCrossRepository":false,"additions":1,"deletions":1,"updatedAt":"x","headRefName":"h","headRefOid":"0123456789abcdef0123456789abcdef01234567","baseRefName":"main","mergeable":"UNKNOWN","mergeStateStatus":"UNKNOWN","reviewDecision":null,"author":null,"repository":{"nameWithOwner":"acme/app"},"mergeCommit":{"oid":"deadbeef"},"commits":{"nodes":[]}}}}}"#;
    let p = parse_get(one).unwrap();
    assert_eq!(
        (p.state, p.merge_sha.as_deref()),
        (PrState::Merged, Some("deadbeef"))
    );
    assert_eq!(p.author, "ghost");
}

#[test]
fn the_token_goes_to_the_child_as_gh_token_only_and_never_in_an_argument() {
    // rows 37 to 39, INV-ST53-9. The ambient variables are set here on purpose.
    // SAFETY: only fake `gh` scripts of this file read them, and no other test of this binary
    // reads these variables.
    unsafe {
        std::env::set_var("GH_TOKEN", "ambient-1");
        std::env::set_var("GITHUB_TOKEN", "ambient-2");
        std::env::set_var("GH_ENTERPRISE_TOKEN", "ambient-3");
    }
    let (gh, log) = fake(&format!(
        "if [ \"$1\" = auth ]; then echo tok-employer; exit 0; fi\n{}",
        say(LIST)
    ));
    let token = gh.token("pilot").unwrap();
    assert_eq!(token.expose(), "tok-employer");
    gh.list(&token).unwrap();
    let text = log_of(&log);
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines[0], "ARGS auth token --user pilot");
    let env: Vec<&str> = lines
        .iter()
        .copied()
        .filter(|l| l.starts_with("GH_TOKEN="))
        .collect();
    assert_eq!(
        env,
        [
            "GH_TOKEN=unset GITHUB_TOKEN=unset GH_ENTERPRISE_TOKEN=unset",
            "GH_TOKEN=tok-employer GITHUB_TOKEN=unset GH_ENTERPRISE_TOKEN=unset"
        ]
    );
    assert!(
        lines
            .iter()
            .any(|l| l.starts_with("ARGS api graphql -f query="))
    );
    let leaked = lines
        .iter()
        .any(|l| l.contains("tok-employer") && !l.starts_with("GH_TOKEN="));
    assert!(!leaked, "{text}");
}

#[test]
fn a_login_that_is_not_signed_in_gives_no_token() {
    // row 38
    let (gh, _) = fake("echo 'no oauth token found for pilot' >&2; exit 1");
    assert!(
        matches!(gh.token("pilot"), Err(AccountError::Unavailable(m)) if m.contains("no oauth token"))
    );
    let (gh, _) = fake("true");
    assert!(matches!(
        gh.token("pilot"),
        Err(AccountError::Unavailable(_))
    ));
    assert!(matches!(gh.token("-x"), Err(AccountError::Unavailable(_))));
}

fn merge_with(body: &str) -> (Result<String, MergeError>, String) {
    let (gh, log) = fake(body);
    let r = gh
        .merge(&Token::new("t"), "acme/app#7", HEAD, "Fix", "msg")
        .map(|a| a.merge_sha);
    (r, log_of(&log))
}

#[test]
fn a_merge_answer_with_a_sha_is_merged_and_the_call_carries_the_head() {
    let (r, log) = merge_with(&say(
        r#"{"sha":"cafe","merged":true,"message":"Pull Request successfully merged"}"#,
    ));
    assert_eq!(r, Ok("cafe".into()));
    assert!(
        log.contains(&format!("-f sha={HEAD}")) && log.contains("-f merge_method=merge"),
        "{log}"
    );
}

#[test]
fn github_statuses_map_to_their_merge_errors() {
    // rows 5, 16 to 18
    let fail = |msg: &str| format!("echo '{msg}' >&2; exit 1");
    assert_eq!(
        merge_with(&fail(
            "gh: Head branch was modified. Review and try the merge again. (HTTP 409)"
        ))
        .0,
        Err(MergeError::HeadMoved)
    );
    let (r, _) = merge_with(&fail("gh: Pull Request is not mergeable (HTTP 405)"));
    assert!(matches!(r, Err(MergeError::Refused(m)) if m.contains("not mergeable")));
    let (r, _) = merge_with(&fail(
        "gh: Merge commits are not allowed on this repository. (HTTP 422)",
    ));
    assert!(matches!(r, Err(MergeError::Refused(_))));
    assert_eq!(
        merge_with(&fail(
            "gh: Must have admin rights to Repository. (HTTP 403)"
        ))
        .0,
        Err(MergeError::Forbidden)
    );
    assert_eq!(
        merge_with(&fail("gh: Not Found (HTTP 404)")).0,
        Err(MergeError::NotFound)
    );
}

#[test]
fn a_timeout_or_an_unreadable_answer_is_unknown_never_a_failure_or_a_success() {
    // rows 19 to 21
    let t = Instant::now();
    assert_eq!(merge_with("sleep 5").0, Err(MergeError::Unknown));
    assert!(t.elapsed().as_secs() < 3);
    assert_eq!(merge_with(&say("not json")).0, Err(MergeError::Unknown));
    assert_eq!(
        merge_with(&say(r#"{"merged":false}"#)).0,
        Err(MergeError::Unknown)
    );
    assert_eq!(
        merge_with("echo 'something odd' >&2; exit 1").0,
        Err(MergeError::Unknown)
    );
}

#[test]
fn a_missing_gh_is_unreachable() {
    let gh = GhPulls::with_bin("/nonexistent/gh", 500, 500);
    assert!(matches!(
        gh.token("pilot"),
        Err(AccountError::Unavailable(_))
    ));
    assert_eq!(gh.list(&Token::new("t")), Err(ReadError::Unreachable));
    let r = gh.merge(&Token::new("t"), "acme/app#7", HEAD, "t", "");
    assert_eq!(r, Err(MergeError::Unreachable));
}

// ST-179: the list-only query and the file paths.

fn node_with(files: usize, changed: u64) -> String {
    let nodes: Vec<String> = (0..files)
        .map(|i| format!(r#"{{"path":"src/f{i}.rs"}}"#))
        .collect();
    format!(
        r#"{{"data":{{"viewer":{{"login":"me"}},
        "a":{{"issueCount":1,"nodes":[{{"number":7,"title":"t","state":"OPEN","headRefOid":"{HEAD}",
          "baseRefOid":"b0b0","changedFiles":{changed},"repository":{{"nameWithOwner":"acme/app"}},
          "files":{{"nodes":[{}]}}}}]}},
        "r":{{"issueCount":0,"nodes":[]}},"m":{{"issueCount":0,"nodes":[]}}}}}}"#,
        nodes.join(",")
    )
}

#[test]
fn the_list_query_asks_for_files_and_the_get_query_does_not() {
    let q = &list_argv()[3];
    for want in ["files(first: 100)", "changedFiles", "baseRefOid", "path"] {
        assert!(q.contains(want), "{want}");
    }
    let g = &get_argv("acme/app#7").unwrap()[3];
    assert!(!g.contains("files(") && !g.contains("changedFiles"), "{g}");
}

#[test]
fn a_pull_request_of_130_files_keeps_100_paths_and_is_flagged() {
    let l = parse_listing(&node_with(130, 130)).unwrap();
    let pr = &l.prs[0];
    assert_eq!(pr.files.len(), 100);
    assert_eq!(pr.files[0], "src/f0.rs");
    assert_eq!(pr.changed_files, 130);
    assert!(pr.paths_truncated);
    assert_eq!(pr.base_oid, "b0b0");
    let few = parse_listing(&node_with(3, 3)).unwrap();
    assert!(!few.prs[0].paths_truncated);
    assert_eq!(few.prs[0].files, ["src/f0.rs", "src/f1.rs", "src/f2.rs"]);
}

#[test]
fn a_timeout_retries_the_list_once_with_20_files() {
    let ok = node_with(2, 2);
    let body = format!(
        "case \"$*\" in *'files(first: 100)'*) sleep 3;; *) {}\n;; esac",
        say(&ok)
    );
    let (g, log) = fake_ms(&body, 400);
    let l = g.list(&Token::new("t")).expect("second call answers");
    assert_eq!(l.prs[0].files.len(), 2);
    let log = log_of(&log);
    assert_eq!(log.matches("ARGS").count(), 2, "{log}");
    assert!(log.contains("files(first: 20)"), "{log}");
}

#[test]
fn a_skipped_or_neutral_check_is_not_a_success_and_the_rollup_stays_githubs() {
    // ST-220 C-1
    let one = r#"{"data":{"repository":{"pullRequest":{"number":4,"title":"t","state":"OPEN","headRefOid":"0123456789abcdef0123456789abcdef01234567","repository":{"nameWithOwner":"acme/app"},"commits":{"nodes":[{"commit":{"statusCheckRollup":{"state":"SUCCESS","contexts":{"nodes":[
        {"name":"ci","status":"COMPLETED","conclusion":"SUCCESS"},
        {"name":"deploy","status":"COMPLETED","conclusion":"SKIPPED"},
        {"name":"lint","status":"COMPLETED","conclusion":"NEUTRAL"},
        {"name":"slow","status":"COMPLETED","conclusion":"CANCELLED"},
        {"name":"run","status":"IN_PROGRESS","conclusion":null},
        {"context":"legacy","state":"SUCCESS"}]}}}}]}}}}}"#;
    let p = parse_get(one).unwrap();
    assert_eq!(p.checks, CheckState::Success);
    let states: Vec<ItemState> = p.items.iter().map(|c| c.state).collect();
    assert_eq!(
        states,
        [
            ItemState::Success,
            ItemState::Skipped,
            ItemState::Neutral,
            ItemState::Failure,
            ItemState::Pending,
            ItemState::Success
        ]
    );
}
