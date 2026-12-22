//! ST-149 (DA F-1): the gate recomputes with `diff.summarize`, so a review has to be resolved
//! there. Real dispatcher, real `diff` module, a real git clone registered under `acme/app`;
//! only the review is planted, as `diff.review` writes it (`diff/review/<pr>/<decision>`).

use std::path::{Path, PathBuf};
use std::process::Command;

use anvil_core::{
    Author, Change, LocalChange, ModuleStore, SimClock, Store, state_change, state_record,
};
use anvil_diff::verdict::{Review, State, key};
use anvil_sqlite::{Options, SqliteStore};

use super::*;
use crate::modules;
use crate::store::{block_on, wait};

const PR: &str = "acme/app#7";
const DECISION: &str = "public_api:src/a.rs";
const A: &str = "pub fn reconcile() -> u32 { 1 }\n";
const A2: &str = "pub fn reconcile() -> u32 { 1 }\npub fn extra() -> u32 { 2 }\n";

fn git(d: &Path, args: &[&str]) -> String {
    let o = Command::new("git")
        .current_dir(d)
        .args(["-c", "user.name=t", "-c", "user.email=t@t"])
        .args(["-c", "commit.gpgsign=false"])
        .args(args)
        .output()
        .unwrap();
    assert!(o.status.success(), "git {args:?}");
    String::from_utf8_lossy(&o.stdout).trim().to_string()
}

fn commit(d: &Path, rel: &str, text: &str) {
    std::fs::write(d.join(rel), text).unwrap();
    git(d, &["add", "-A"]);
    git(d, &["commit", "-q", "-m", "c"]);
}

/// `main` holds `src/a.rs`; branch `pr` adds a public function. Returns the clone and the head.
fn clone(tag: &str) -> (PathBuf, String) {
    let d = std::env::temp_dir().join(format!("anvil-st149-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(d.join("src")).unwrap();
    git(&d, &["init", "-q", "-b", "main"]);
    git(
        &d,
        &["remote", "add", "origin", "https://github.com/acme/app.git"],
    );
    std::fs::write(
        d.join("Cargo.toml"),
        "[package]\nname = \"fx\"\nversion = \"0.1.0\"\n",
    )
    .unwrap();
    std::fs::write(d.join("src/lib.rs"), "pub mod a;\n").unwrap();
    commit(&d, "src/a.rs", A);
    git(&d, &["checkout", "-q", "-b", "pr"]);
    commit(&d, "src/a.rs", A2);
    let head = git(&d, &["rev-parse", "HEAD"]);
    (d, head)
}

#[test]
fn a_rejected_review_fails_the_merge_through_the_real_summarize() {
    let (root, head) = clone("chain");
    let main = anvil_diff::checkout::main_tree(&root).unwrap();
    let store = SqliteStore::open(&root.join("a.db"), &Options::default()).unwrap();
    let device = wait(store.device()).unwrap();
    let on = LocalChange {
        record: state_record(device),
        change: state_change("diff", true),
        author: Author::System,
    };
    block_on(store.apply_local(1, &[on])).unwrap().unwrap();
    let clock = SimClock::new(1_000);
    let view = ModuleStore::new(&store, "diff", Author::UiUser, &clock);
    let path = main.to_string_lossy().into_owned();
    let planted = Change::field("path", path.as_bytes());
    block_on(view.apply(&[("clone".into(), "acme/app".into(), planted)]))
        .unwrap()
        .unwrap();
    let mods = modules::all();
    let catalog = modules::catalog(&mods, |m| m == "diff" || m == "prs").unwrap();
    let run = Run {
        catalog: &catalog,
        modules: &mods,
        store: &store,
        call: crate::call::call_as,
    };
    let merge = |extra: &str| {
        let input = format!(r#"{{"locator":"{PR}","head":"{head}"{extra}}}"#);
        let input = anvil_core::decode(&input).expect("input json");
        with_decision(&run, input)
    };

    // No review yet: the decision is there, undecided, and the merge passes.
    let out = merge("");
    assert_eq!(text(&out, "decision_state"), Some("pass"));
    let summarize = catalog
        .actions()
        .iter()
        .find(|a| a.name == "diff.summarize")
        .unwrap();
    let arg = anvil_core::decode(&format!(r#"{{"pr":"{PR}","head":"{head}"}}"#)).unwrap();
    let fresh = (run.call)(summarize, arg, Principal::Pilot, &mods, &store).expect("summarize");
    let row = match get(&fresh, "decisions") {
        Some(Value::List(l)) => l[0].clone(),
        other => panic!("decisions: {other:?}"),
    };
    assert_eq!(text(&row, "id"), Some(DECISION));
    assert_eq!(text(&row, "review"), Some("to_review"));
    let digest = text(&row, "digest").expect("digest").to_string();

    // The pilot rejects it: `diff.review` writes this record.
    let review = |state, reason: Option<&str>| Review {
        decision: DECISION.into(),
        state,
        reason: reason.map(String::from),
        head: head.clone(),
        digest: digest.clone(),
        summary: text(&row, "summary").unwrap().into(),
        at: 1,
        analysis: Some(anvil_diff::analyzers::indexed_version().into()),
    };
    let write = |r: Review| {
        let body = Change::field("body", &r.to_body());
        block_on(view.apply(&[("review".into(), key(PR, DECISION), body)]))
            .unwrap()
            .unwrap();
    };
    write(review(State::Rejected, Some("too wide")));
    let out = merge(r#","decision_state":"pass""#);
    assert_eq!(text(&out, "decision_state"), Some("fail"));
    assert_eq!(
        text(&out, "decision_rules"),
        Some("decision public_api:src/a.rs: too wide")
    );

    // Accepted afterwards (last review wins): the merge passes again.
    write(review(State::Accepted, None));
    assert_eq!(text(&merge(""), "decision_state"), Some("pass"));

    // The rejection was given on other words by another analysis: it still blocks (ST-225).
    let before = Review {
        digest: "0000000000000000".into(),
        head: "a".repeat(40),
        analysis: Some("1+extractor-0".into()),
        ..review(State::Rejected, Some("too wide"))
    };
    write(before.clone());
    let out = merge("");
    assert_eq!(text(&out, "decision_state"), Some("fail"));
    assert_eq!(
        text(&out, "decision_rules"),
        Some("decision public_api:src/a.rs, refused before this analysis: too wide")
    );
    // Given on this very analysis, then pushed over: the rule of ST-27.
    write(Review {
        analysis: Some(anvil_diff::analyzers::indexed_version().into()),
        ..before
    });
    assert_eq!(text(&merge(""), "decision_state"), Some("pass"));
    // A record nobody can read is not "no rejection".
    let bad = Change::field("body", b"{}");
    block_on(view.apply(&[("review".into(), key(PR, DECISION), bad)]))
        .unwrap()
        .unwrap();
    assert_eq!(text(&merge(""), "decision_state"), Some("fail"));
}
