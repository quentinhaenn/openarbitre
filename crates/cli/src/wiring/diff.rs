//! Module `diff`: `diff.check` (ST-22), `diff.summarize`, `diff.summary`, `diff.hook.install`
//! (ST-64). Every rule lives in `anvil-diff`; this file owns the store records, the clone
//! registry and the one `git fetch` (`summarize --pr`).

use std::cell::Cell;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use anvil_codegraph::{Cache, EXTRACTOR_VERSION, FileIndex, Stats, blob_sha, extract_rust};
use anvil_core::{
    ActionDescriptor, ActionError, Change, Context, Field, LocalBoxFuture, LoggedAs, Module,
    ModuleStore, Output, Problem, RecordId, Schema, Status, Store, StoreError, Value,
};
use anvil_diff::analyzers::indexed_version;
use anvil_diff::summary::Summary;
use anvil_diff::verdict::{self, Review, Unreadable};
use anvil_diff::{checkout, comparison, hook, repo};
use anvil_sources::forge::pr_locator;

use super::foundation::{object, prop, string, text};
use crate::store::{map_apply, map_store};

pub struct Diff;

const SUMMARY: &str = "summary";
/// Derived comparison records, id = comparison key (ST-206 RG-27).
const COMPARISON: &str = "comparison";
const CLONE: &str = "clone";
const REVIEW: &str = "review";
const FETCH_DEADLINE: Duration = Duration::from_secs(60);

fn refusal(id: &str, message: impl Into<String>) -> ActionError {
    ActionError::refusal(id, message)
}

fn head_ok(h: &str) -> bool {
    h.len() == 40 && h.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

fn current_dir() -> Result<PathBuf, ActionError> {
    std::env::current_dir()
        .map_err(|_| anvil_diff::report::repository_unreadable("cannot read the working directory"))
}

/// `diff.summarize` and `diff.summary` answers: the contract keys.
fn output() -> Schema {
    anvil_diff::summary::output_schema()
}

/// `diff.summary` answers: the contract keys and their age.
fn summary_output() -> Schema {
    let Schema::Object(mut props) = output() else {
        unreachable!("the summary schema is an object")
    };
    let words = |w: &[&str]| Schema::Enum(w.iter().map(|w| w.to_string()).collect());
    props.push(prop(
        "freshness",
        "Whether the summary still describes the head, computed at each read.",
        true,
        words(&["current", "stale", "unknown"]),
    ));
    props.push(prop(
        "stale_because",
        "What is known to differ; present only when stale.",
        false,
        Schema::List(Box::new(words(&["base", "analysis"]))),
    ));
    Schema::Object(props)
}

fn summarize_output() -> Schema {
    let Schema::Object(mut props) = output() else {
        unreachable!("the summary schema is an object")
    };
    props.push(prop(
        "written",
        "Whether a record was written (false when an identical one existed or --base was given).",
        true,
        Schema::Boolean,
    ));
    Schema::Object(props)
}

fn present(st: Option<anvil_core::RecordState>) -> Option<anvil_core::RecordState> {
    st.filter(|s| matches!(s.status, Status::Present))
}

/// The stored summary of `head`, if the record decodes and says `head` (INV-ST64-6).
async fn stored<S: Store>(
    view: &ModuleStore<'_, S>,
    head: &str,
) -> Result<Option<Summary>, ActionError> {
    let st = present(view.state(SUMMARY, head).await.map_err(map_store)?);
    let body = st.and_then(|s| s.text("body"));
    Ok(body.and_then(|b| Summary::from_body(head, b.as_bytes())))
}

/// Decisions of the stored summary of `head` by the current analysis, if any (ST-181, ST-225).
pub(super) async fn decision_count<S: Store>(view: &ModuleStore<'_, S>, head: &str) -> Option<u64> {
    let summary = stored(view, head).await.ok()??;
    if summary.analysis.as_deref() != Some(indexed_version()) {
        return None;
    }
    Some(summary.decisions?.len() as u64)
}

/// Writes the record unless an identical one exists; `true` when written (RG-ST64-4).
async fn store<S: Store>(view: &ModuleStore<'_, S>, s: &Summary) -> Result<bool, ActionError> {
    let body = s.to_body();
    let old = present(view.state(SUMMARY, &s.head).await.map_err(map_store)?);
    if old
        .and_then(|o| o.text("body"))
        .is_some_and(|t| t.as_bytes() == body)
    {
        return Ok(false);
    }
    let change = Change::field("body", &body);
    view.apply(&[(SUMMARY.into(), s.head.clone(), change)])
        .await
        .map_err(map_apply)?;
    Ok(true)
}

/// Records the main working tree of the clone at `root` under its GitHub origin (RG-ST64-8).
async fn register<S: Store>(view: &ModuleStore<'_, S>, root: &Path) {
    let Some((owner, repo)) = checkout::origin_repo(root) else {
        return;
    };
    let Ok(main) = checkout::main_tree(root) else {
        return;
    };
    let (id, path) = (
        format!("{owner}/{repo}"),
        main.to_string_lossy().into_owned(),
    );
    let known = present(view.state(CLONE, &id).await.ok().flatten()).and_then(|s| s.text("path"));
    if known.as_deref() != Some(path.as_str()) {
        let _ = view
            .apply(&[(CLONE.into(), id, Change::field("path", path.as_bytes()))])
            .await;
    }
}

/// The registered clone of `owner/repo`, re-verified: a directory, main working tree, same origin.
pub(super) async fn clone_of<S: Store>(
    view: &ModuleStore<'_, S>,
    owner: &str,
    repo: &str,
) -> Result<PathBuf, ActionError> {
    let key = (owner.to_ascii_lowercase(), repo.to_ascii_lowercase());
    let not_local = || {
        refusal(
            "pr_not_local",
            format!(
                "no local clone of {owner}/{repo} is registered; run `anvil diff summarize` inside it"
            ),
        )
    };
    let id = format!("{}/{}", key.0, key.1);
    let st = present(view.state(CLONE, &id).await.map_err(map_store)?);
    let path = st
        .and_then(|s| s.text("path"))
        .map(PathBuf::from)
        .ok_or_else(not_local)?;
    clone_is(&path, &key).then_some(path).ok_or_else(not_local)
}

/// Whether `path` is the main tree of the clone of `key` (lowercased `(owner, repo)`).
fn clone_is(path: &Path, key: &(String, String)) -> bool {
    path.is_dir()
        && checkout::origin_repo(path).as_ref() == Some(key)
        && checkout::main_tree(path).ok().as_deref() == Some(path)
}

/// `git fetch origin <refspec>` in `root`, with a deadline. A refspec with no destination moves no
/// ref, only `FETCH_HEAD` (RG-ST64-7.2).
pub(super) fn fetch(root: &Path, refspec: &str) -> Result<(), String> {
    let mut c = Command::new("git");
    c.current_dir(root)
        .args([
            "-c",
            "core.fsmonitor=false",
            "fetch",
            "--no-tags",
            "--quiet",
            "origin",
        ])
        .arg(refspec)
        .env("GIT_TERMINAL_PROMPT", "0")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    for var in [
        "GIT_DIR",
        "GIT_WORK_TREE",
        "GIT_INDEX_FILE",
        "GIT_COMMON_DIR",
        "GIT_PREFIX",
    ] {
        c.env_remove(var);
    }
    let mut child = c.spawn().map_err(|e| format!("cannot run git ({e})"))?;
    let start = Instant::now();
    loop {
        match child.try_wait().map_err(|e| e.to_string())? {
            Some(s) if s.success() => return Ok(()),
            Some(s) => return Err(format!("git fetch failed ({s})")),
            None if start.elapsed() > FETCH_DEADLINE => {
                let _ = child.kill();
                let _ = child.wait();
                return Err("git fetch timed out".into());
            }
            None => std::thread::sleep(Duration::from_millis(20)),
        }
    }
}

/// The head of `summarize --pr`: `head` when already in the clone, else the fetched one (which `head` must equal).
fn pull_head(root: &Path, n: u64, head: Option<&str>) -> Result<String, ActionError> {
    let gone = || {
        refusal(
            "head_unavailable",
            "the pull request head is neither in the clone nor fetchable",
        )
    };
    comparison::guards(root).map_err(|e| refusal(e.id(), format!("{e:?}")))?;
    if let Some(h) = head.filter(|h| checkout::has_commit(root, h)) {
        return Ok(h.into());
    }
    fetch(root, &format!("refs/pull/{n}/head")).map_err(|_| gone())?;
    let fetched = checkout::commit_sha(root, "FETCH_HEAD").ok_or_else(gone)?;
    match head {
        Some(h) if h != fetched => Err(gone()),
        _ => Ok(fetched),
    }
}

fn pr_invalid() -> ActionError {
    refusal(
        "pr_input_invalid",
        "pr must be <owner>/<repo>#<n> and head 40 lowercase hex characters",
    )
}

fn with_written(v: Value, written: bool) -> Value {
    let Value::Object(mut m) = v else {
        unreachable!("a summary is an object")
    };
    m.insert("written".into(), Value::Bool(written));
    Value::Object(m)
}

/// Runs `f` on the indexer of the blob cache at `db`; also the cache's `Stats` (ST-119).
/// A cache that cannot open means everything is parsed.
fn with_cached_index<T>(db: &Path, f: impl FnOnce(&dyn Fn(&str) -> FileIndex) -> T) -> (T, Stats) {
    let cache = Cache::open(db, EXTRACTOR_VERSION).ok();
    let stats = Cell::new(Stats::default());
    let index = |text: &str| {
        let sha = blob_sha(text.as_bytes());
        let mut s = stats.get();
        if let Some(found) = cache.as_ref().and_then(|c| c.get(&sha, "rust")) {
            s.hits += 1;
            stats.set(s);
            return found;
        }
        let found = extract_rust(text);
        if let Some(c) = &cache {
            c.put(&sha, "rust", &found);
        }
        s.parsed += 1;
        stats.set(s);
        found
    };
    let out = f(&index);
    (out, stats.get())
}

/// `anvil_diff::summarize_with` indexing through the blob cache at `db`; also the cache's `Stats`.
fn summarize_cached(
    root: &Path,
    head: Option<&str>,
    base: Option<&str>,
    db: &Path,
) -> Result<(anvil_diff::Computed, Stats), ActionError> {
    let (computed, stats) = with_cached_index(db, |index| {
        anvil_diff::summarize_with(root, head, base, &index)
    });
    Ok((computed?, stats))
}

async fn summarize<S: Store>(
    input: &Value,
    view: &ModuleStore<'_, S>,
) -> Result<Output, ActionError> {
    let (head, base, pr) = (text(input, "head"), text(input, "base"), text(input, "pr"));
    if head.is_some_and(|h| !head_ok(h)) || base.is_some_and(|b| b.is_empty() || b.starts_with('-'))
    {
        return Err(refusal(
            "summarize_input_invalid",
            "head must be 40 lowercase hex characters; base a revision, not an option",
        ));
    }
    let located = match pr {
        Some(p) => Some(pr_locator(p).ok_or_else(pr_invalid)?),
        None => None,
    };
    let (root, head) = match located {
        Some((owner, repo, n)) => {
            let root = clone_of(view, owner, repo).await?;
            let head = pull_head(&root, n, head)?;
            (root, Some(head))
        }
        None => {
            let root = repo::root(&current_dir()?)?;
            comparison::guards(&root).map_err(|e| refusal(e.id(), format!("{e:?}")))?;
            (root, head.map(String::from))
        }
    };
    let computed = summarize_cached(&root, head.as_deref(), base, &super::code::cache_db())?.0;
    let written = computed.default_base && store(view, &computed.summary).await?;
    register(view, &repo::root(&root)?).await;
    let (reviews, unread) = match pr {
        Some(p) => reviews_of(view, p).await?,
        None => Default::default(),
    };
    Ok(with_written(
        computed.summary.reviewed(&reviews, &unread),
        written,
    ))
}

/// The answer plus `freshness`, and `stale_because` when stale (docs/contract/ST-118.md, ST-225).
fn with_age(v: Value, because: &[&str], known: bool) -> Value {
    let Value::Object(mut m) = v else {
        unreachable!("a summary is an object")
    };
    let word = match (because.is_empty(), known) {
        (false, _) => "stale",
        (true, true) => "current",
        (true, false) => "unknown",
    };
    m.insert("freshness".into(), Value::Str(word.into()));
    if !because.is_empty() {
        let list = because.iter().map(|b| Value::Str((*b).into())).collect();
        m.insert("stale_because".into(), Value::List(list));
    }
    Value::Object(m)
}

/// The most the age of a stored summary may take to read, in all (ST-225).
const AGE_LIMIT: Duration = Duration::from_secs(2);

/// Whether the stored base is still the merge base of the head with the local default branch;
/// `None` when the clone cannot tell, or not within `AGE_LIMIT` (its git is then killed).
async fn same_base<S: Store>(
    view: &ModuleStore<'_, S>,
    (owner, name): (&str, &str),
    s: &Summary,
) -> Option<bool> {
    let until = Instant::now() + AGE_LIMIT;
    let key = (owner.to_ascii_lowercase(), name.to_ascii_lowercase());
    let id = format!("{}/{}", key.0, key.1);
    let st = present(view.state(CLONE, &id).await.ok()?);
    let path = PathBuf::from(st?.text("path")?);
    let (head, base) = (s.head.clone(), s.base.clone());
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let read = repo::within(until, || {
            clone_is(&path, &key).then_some(())?;
            comparison::guards(&path).ok()?;
            let rev = checkout::default_base(&path)?;
            Some(repo::merge_base_at(&path, &rev, &head).ok()? == base)
        });
        let _ = tx.send(read);
    });
    rx.recv_timeout(until.saturating_duration_since(Instant::now()))
        .ok()
        .flatten()
}

async fn summary<S: Store>(
    input: &Value,
    view: &ModuleStore<'_, S>,
) -> Result<Output, ActionError> {
    let head = text(input, "head")
        .filter(|h| head_ok(h))
        .ok_or_else(pr_invalid)?;
    let (owner, repo, _) = text(input, "pr")
        .and_then(pr_locator)
        .ok_or_else(pr_invalid)?;
    let pr = text(input, "pr").unwrap_or_default();
    let (reviews, unread) = reviews_of(view, pr).await?;
    if let Some(found) = stored(view, head).await? {
        let analysis = found.analysis.as_deref().map(|a| a == indexed_version());
        let base = same_base(view, (owner, repo), &found).await;
        let because: Vec<&str> = [("base", base), ("analysis", analysis)]
            .into_iter()
            .filter_map(|(key, same)| (same == Some(false)).then_some(key))
            .collect();
        let known = base.is_some() && analysis.is_some();
        return Ok(with_age(found.reviewed(&reviews, &unread), &because, known));
    }
    let root = clone_of(view, owner, repo).await?;
    comparison::guards(&root).map_err(|e| refusal(e.id(), format!("{e:?}")))?;
    if !checkout::has_commit(&root, head) {
        return Err(refusal(
            "head_unavailable",
            "no stored summary, and the head is not in the local clone",
        ));
    }
    let computed = summarize_cached(&root, Some(head), None, &super::code::cache_db())?.0;
    Ok(with_age(
        computed.summary.reviewed(&reviews, &unread),
        &[],
        true,
    ))
}

/// The reviews of the pull request `pr`: the readable ones, and the records that do not decode.
async fn reviews_of<S: Store>(
    view: &ModuleStore<'_, S>,
    pr: &str,
) -> Result<(Vec<Review>, Vec<Unreadable>), ActionError> {
    let prefix = verdict::prefix(pr);
    let all = view.records(REVIEW).await.map_err(map_store)?;
    let (mut reviews, mut unread) = (Vec::new(), Vec::new());
    for (id, st) in all {
        let Some(decision) = id.strip_prefix(&prefix) else {
            continue;
        };
        let Some(st) = present(Some(st)) else {
            continue;
        };
        let body = match st.fields.get(&Field("body".into())).map(|f| &f.change) {
            Some(Change::Field { value, .. }) => Some(&value.0),
            _ => None,
        };
        match body.and_then(|b| Review::from_body(&id, b)) {
            Some(r) => reviews.push(r),
            None => unread.push(Unreadable {
                decision: decision.into(),
                digest: body.map_or_else(String::new, |b| {
                    anvil_codegraph::rust::items::sha256_hex(b)[..16].to_string()
                }),
            }),
        }
    }
    Ok((reviews, unread))
}

/// `diff.review`: the pilot's judgement of one decision of the stored summary of `head`.
async fn review<S: Store>(
    input: &Value,
    view: &ModuleStore<'_, S>,
    now: u64,
) -> Result<Output, ActionError> {
    let head = text(input, "head")
        .filter(|h| head_ok(h))
        .ok_or_else(pr_invalid)?;
    let pr = text(input, "pr")
        .filter(|p| pr_locator(p).is_some())
        .ok_or_else(pr_invalid)?;
    let (id, digest) = (
        text(input, "decision").unwrap_or_default(),
        text(input, "digest").unwrap_or_default(),
    );
    let state = text(input, "state")
        .and_then(verdict::State::parse)
        .ok_or_else(|| {
            refusal(
                "review_state_invalid",
                "state is accepted, rejected or to_review",
            )
        })?;
    let reason = text(input, "reason");
    let reason_ok = match reason {
        None => true,
        Some(r) => state != verdict::State::ToReview && verdict::valid_reason(r),
    };
    if !reason_ok {
        return Err(refusal(
            "review_reason_invalid",
            "a reason is one line of at most 200 characters and only goes with accepted or rejected",
        ));
    }
    let shown = stored(view, head).await?;
    let analysis = shown.as_ref().and_then(|s| s.analysis.clone());
    let judged = shown
        .and_then(|s| s.decisions)
        .and_then(|ds| ds.into_iter().find(|d| d.id == id && d.digest() == digest))
        .map(|d| d.summary);
    // A refusal that still blocks, or a record that does not read, is taken back by its own digest (ST-225).
    let words = match judged {
        Some(words) => Some(words),
        None if state == verdict::State::ToReview => {
            let (reviews, unread) = reviews_of(view, pr).await?;
            let held = reviews.into_iter().find(|r| {
                r.state == verdict::State::Rejected && r.decision == id && r.digest == digest
            });
            let unread = unread
                .iter()
                .any(|u| u.decision == id && u.digest == digest);
            held.map(|r| r.summary).or_else(|| unread.then(String::new))
        }
        None => None,
    };
    let words = words.ok_or_else(|| {
        refusal(
            "review_stale",
            "the decision is not in the stored summary of that head, or it changed",
        )
    })?;
    let rec = Review {
        decision: id.into(),
        state,
        reason: reason.map(String::from),
        head: head.into(),
        digest: digest.into(),
        summary: words,
        at: i64::try_from(now).unwrap_or(i64::MAX),
        analysis,
    };
    let change = Change::field("body", &rec.to_body());
    view.apply(&[(REVIEW.into(), verdict::key(pr, id), change)])
        .await
        .map_err(map_apply)?;
    Ok(object([
        ("decision", Value::Str(id.into())),
        ("state", Value::Str(state.as_str().into())),
    ]))
}

/// The hooks directory the pilot's own git configuration names (`core.hooksPath` honoured).
fn hooks_dir(root: &Path) -> Result<PathBuf, ActionError> {
    let out = Command::new("git")
        .current_dir(root)
        .args(["rev-parse", "--git-path", "hooks"])
        .output()
        .map_err(|e| ActionError::tool_error("hook_unwritable", format!("cannot run git ({e})")))?;
    let dir = String::from_utf8_lossy(&out.stdout);
    Ok(root.join(dir.trim()))
}

async fn install_hook<S: Store>(view: &ModuleStore<'_, S>) -> Result<Output, ActionError> {
    let cwd = current_dir()?;
    let root = repo::root(&cwd)?;
    if cwd.canonicalize().ok() != root.canonicalize().ok() {
        return Err(refusal(
            "hook_not_at_root",
            format!("run it from the repository root: {}", root.display()),
        ));
    }
    let hooks = hooks_dir(&root)?;
    let target = hook::target(&hooks);
    let temporary = || {
        let tmp = std::env::temp_dir().canonicalize();
        matches!((&target, tmp), (Ok(f), Ok(t)) if f.starts_with(&t))
    };
    // docs/decisions/store-isolation.md, "Hooks"
    if cfg!(debug_assertions) && !temporary() {
        return Err(refusal(
            "hook_development_build",
            format!(
                "a development build writes no hook at {}: use the installed `anvil`, or a repository in the temporary directory",
                target.as_ref().unwrap_or(&hooks).display()
            ),
        ));
    }
    let unwritable =
        |what: &str, e| ActionError::tool_error("hook_unwritable", format!("{what}: {e}"));
    let target = target.map_err(|e| unwritable("pre-push", e))?;
    let binary = std::env::current_exe()
        .and_then(|b| b.canonicalize())
        .map_err(|e| unwritable("binary path", e))?;
    let done = hook::install(&target, &binary).map_err(|e| match e {
        hook::HookError::Foreign(p) => refusal(
            "hook_foreign",
            format!(
                "{} exists and is not ours; add `anvil diff summarize --head \"$sha\" || true` to its loop by hand",
                p.display()
            ),
        ),
        hook::HookError::Io(e) => ActionError::tool_error("hook_unwritable", e),
    })?;
    register(view, &root).await;
    let state = match done.state {
        hook::State::Installed => "installed",
        hook::State::Unchanged => "unchanged",
    };
    Ok(object([
        ("path", Value::Str(done.path.display().to_string())),
        ("state", Value::Str(state.into())),
    ]))
}

fn descriptor(
    name: &str,
    summary: &str,
    input: Vec<anvil_core::Property>,
    output: Schema,
    mutating: bool,
) -> ActionDescriptor {
    ActionDescriptor {
        name: name.into(),
        summary: summary.into(),
        input: Schema::Object(input),
        output,
        mutating,
        logged_as: LoggedAs::None,
        requires_network: BTreeSet::new(),
        pilot_only: false,
    }
}

impl<S: Store> Module<S> for Diff {
    fn id(&self) -> &'static str {
        "diff"
    }

    fn actions(&self) -> Vec<ActionDescriptor> {
        let base = |d: &str| prop("base", d, false, string(None));
        vec![
            descriptor(
                "diff.check",
                "Checks the repository's import boundaries (.anvil/invariants.toml); with --base, also the invariants of the merge-base and which ones the change weakens.",
                vec![base(
                    "Revision to compare with: its merge-base with HEAD supplies the invariants that still apply.",
                )],
                anvil_diff::output_schema(),
                false,
            ),
            descriptor(
                "diff.summarize",
                "Computes the decision summary of a commit against the merge-base with main and stores it under the commit's sha; with --pr, of another contributor's pull request (fetches its head).",
                vec![
                    prop(
                        "head",
                        "Commit to summarize, 40 lowercase hex (default HEAD).",
                        false,
                        string(None),
                    ),
                    base(
                        "Revision to compare with (default origin/main, else main); a summary against another base is shown, never stored.",
                    ),
                    prop(
                        "pr",
                        "Pull request <owner>/<repo>#<n>: use the registered clone and fetch refs/pull/<n>/head if missing.",
                        false,
                        string(None),
                    ),
                ],
                summarize_output(),
                true,
            ),
            descriptor(
                "diff.summary",
                "Reads the decision summary of a pull request head: the stored one, else computed offline from the local clone; never fetches, never writes.",
                vec![
                    prop("pr", "Pull request <owner>/<repo>#<n>.", true, string(None)),
                    prop("head", "Head commit, 40 lowercase hex.", true, string(None)),
                ],
                summary_output(),
                false,
            ),
            ActionDescriptor {
                pilot_only: true,
                ..descriptor(
                    "diff.review",
                    "Records the pilot's judgement of one decision of a stored pull request summary; the last one wins and it applies while the decision's digest is unchanged. to_review also takes back, by its digest, a refusal or an unreadable record that still blocks.",
                    vec![
                        prop("pr", "Pull request <owner>/<repo>#<n>.", true, string(None)),
                        prop("head", "Head commit, 40 lowercase hex.", true, string(None)),
                        prop("decision", "Decision id.", true, string(None)),
                        prop(
                            "digest",
                            "Digest of the decision as read.",
                            true,
                            string(None),
                        ),
                        prop(
                            "state",
                            "accepted, rejected or to_review.",
                            true,
                            string(None),
                        ),
                        prop(
                            "reason",
                            "One line, at most 200 characters.",
                            false,
                            string(None),
                        ),
                    ],
                    Schema::Object(vec![
                        prop("decision", "Decision id.", true, string(None)),
                        prop("state", "State recorded.", true, string(None)),
                    ]),
                    true,
                )
            },
            descriptor(
                "diff.hook.install",
                "Installs the opt-in pre-push hook that stores the decision summary of each pushed branch; it never blocks the push.",
                vec![],
                Schema::Object(vec![
                    prop("path", "The hook file.", true, string(None)),
                    prop("state", "installed or unchanged.", true, string(None)),
                ]),
                true,
            ),
            diff_read::descriptor(),
            diff_read::report_descriptor(),
        ]
        .into_iter()
        .chain(diff_interpret::descriptors())
        .collect()
    }

    fn execute<'a>(
        &'a self,
        action: &'a str,
        input: Value,
        ctx: &'a Context<'a, S>,
    ) -> LocalBoxFuture<'a, Result<Output, ActionError>> {
        Box::pin(async move {
            match action {
                "diff.summarize" => summarize(&input, &ctx.store).await,
                "diff.summary" => summary(&input, &ctx.store).await,
                "diff.review" => review(&input, &ctx.store, ctx.clock.now()).await,
                "diff.hook.install" => install_hook(&ctx.store).await,
                "diff.excerpt" => diff_read::excerpt(&input),
                "diff.report" => diff_read::report(&input, &ctx.store).await,
                "diff.interpret" => diff_interpret::interpret(&input, ctx).await,
                "diff.policy.set" => diff_interpret::set_policy(&input, ctx).await,
                "diff.interpretation.purge" => diff_interpret::purge(&input, ctx).await,
                _ => anvil_diff::check_against(&current_dir()?, text(&input, "base")),
            }
        })
    }

    /// A summary record that does not decode, or whose head is not its id, is `summary_unreadable`.
    fn revalidate<'a>(
        &'a self,
        records: &'a [(String, String)],
        view: &'a ModuleStore<'a, S>,
    ) -> LocalBoxFuture<'a, Result<Vec<Problem>, StoreError>> {
        Box::pin(async move {
            let mut problems = Vec::new();
            for (category, id) in records.iter().filter(|(c, _)| c == SUMMARY) {
                let Some(st) = present(view.state(category, id).await?) else {
                    continue;
                };
                let body = st.text("body");
                if body.is_none_or(|b| Summary::from_body(id, b.as_bytes()).is_none()) {
                    problems.push(Problem {
                        record: RecordId {
                            module: view.module().into(),
                            category: category.clone(),
                            id: id.clone(),
                        },
                        id: "summary_unreadable".into(),
                        message: format!("summary {id}: not a summary of that head"),
                    });
                }
            }
            for (category, id) in records.iter().filter(|(c, _)| c == COMPARISON) {
                let first = diff_read::bodies(view, id).await?.into_iter().next();
                if first.is_none() && present(view.state(category, id).await?).is_none() {
                    continue;
                }
                let body = first.and_then(|b| String::from_utf8(b).ok());
                if diff_read::comparison_unreadable(id, body.as_deref()) {
                    problems.push(Problem {
                        record: RecordId {
                            module: view.module().into(),
                            category: category.clone(),
                            id: id.clone(),
                        },
                        id: "comparison_unreadable".into(),
                        message: format!("comparison {id}: not a comparison of that key"),
                    });
                }
            }
            for (category, id) in records.iter().filter(|(c, _)| c == diff_current::REPORT) {
                let Some(st) = present(view.state(category, id).await?) else {
                    continue;
                };
                if diff_current::unreadable(id, st.text("body").as_deref()) {
                    problems.push(Problem {
                        record: RecordId {
                            module: view.module().into(),
                            category: category.clone(),
                            id: id.clone(),
                        },
                        id: "report_unreadable".into(),
                        message: format!("report {id}: not a stored report of that id"),
                    });
                }
            }
            Ok(problems)
        })
    }
}

#[path = "diff_current.rs"]
mod diff_current;
pub(crate) use diff_current::with_forge;

#[path = "diff_interpret.rs"]
mod diff_interpret;

#[path = "diff_prepared.rs"]
mod diff_prepared;

#[path = "diff_read.rs"]
mod diff_read;

#[cfg(test)]
#[path = "diff_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "diff_review_tests.rs"]
mod review_tests;

#[cfg(test)]
#[path = "diff_prepared_tests.rs"]
mod prepared_tests;

#[cfg(test)]
#[path = "diff_store_tests.rs"]
mod store_tests;

#[cfg(test)]
#[path = "diff_interpret_tests.rs"]
// The test shares `tests/support/fake_claude.rs` with the adapter tests.
#[allow(clippy::duplicate_mod)]
mod interpret_tests;
