//! `agents.progress.list`: stories with their steps and tasks, from the work item store and from
//! `state.json` files (ST-52). Specs: `.ctdd/stories/ST-52/02_specs.md`.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use anvil_agents::chantier::{Actor, Chantier, Phase, State};
use anvil_agents::work::TaskStatus;
use anvil_core::{ProjectRef, RecordState};
use serde_json::Value as Json;

use super::chantier::CAT;
use super::*;

pub const LIST: &str = "agents.progress.list";

/// A worktree file this close to its `.git` date was only checked out (ST-233 R-3).
const CHECKOUT_SLACK: Duration = Duration::from_secs(300);
const MAX_BYTES: u64 = 1 << 20;
const NOTE_MAX: usize = 200;

pub struct Task {
    id: String,
    status: &'static str,
    note: String,
    at: String,
    started: String,
    pr: i64,
}

/// One story of the list; `key` is its lowercase name (sort and merge key).
pub(super) struct Row {
    pub(super) key: String,
    pub(super) value: Value,
}

/// One phase as served (ST-233 R-7); `reason` and `by` are empty when not recorded.
pub struct Step {
    pub(super) name: String,
    pub(super) state: &'static str,
    reason: String,
    by: String,
}

#[derive(Default)]
pub struct Parsed {
    pub(super) steps: Vec<Step>,
    tasks: Vec<Task>,
    /// Plan `effort`, `delivery`, `watch`, empty when absent.
    plan: [String; 3],
    /// Zone of the story's plan record or `zones.toml`: full, std, gen or empty.
    kind: &'static str,
    /// `feature` of the file, empty when absent.
    title: String,
    /// Repository path of the story.
    repo: String,
}

const ZONES: [(&str, &str); 3] = [("Full", "full"), ("Std", "std"), ("Gen", "gen")];

pub fn descriptors() -> Vec<ActionDescriptor> {
    let step = vec![
        word("name", "Step name.", true),
        word(
            "state",
            "closed, in_progress, to_validate, validated, done, skipped, admin_closed, deferred, abandoned or unknown.",
            true,
        ),
        word(
            "reason",
            "The recorded reason, after the raw value for an unknown status; else empty.",
            true,
        ),
        word(
            "by",
            "Who validated or closed the step, empty when not recorded. Declared in a file: never a proof.",
            true,
        ),
    ];
    let task = vec![
        word("id", "Task id.", true),
        word(
            "status",
            "todo, in_progress, done, blocked or abandoned.",
            true,
        ),
        word("note", "One-line note, cut at 200 characters.", true),
        word("at", "Time the status was set.", true),
        word(
            "started",
            "Time the task first went in_progress, empty when not said.",
            true,
        ),
        prop(
            "pr",
            "Pull request the task lands in, 0 when not said.",
            true,
            Schema::Integer {
                minimum: Some(0),
                maximum: None,
            },
        ),
    ];
    let plan = vec![
        word("effort", "Planned effort, free text.", true),
        word("delivery", "How the plan is delivered, free text.", true),
        word("watch", "What to watch, free text.", true),
    ];
    let row = vec![
        word("story", "Story name.", true),
        word("kind", "Kind of code: full, std, gen or empty.", true),
        word(
            "title",
            "`feature` of a hand-run story; first heading of the latest sheet of a store one.",
            true,
        ),
        word("repo", "Repository path of the story.", true),
        prop("plan", "Plan summary.", true, Schema::Object(plan)),
        word("source", "store or repo.", true),
        word(
            "current",
            "First step not started, in progress, to validate or unknown.",
            true,
        ),
        word("waiting", "plan when the plan waits for review.", true),
        word("end", "Empty, ended, outside_cycle or abandoned.", true),
        prop("steps", "Steps in order.", true, list(Schema::Object(step))),
        prop("tasks", "Tasks in order.", true, list(Schema::Object(task))),
        word("decision", "Open decision item, if any.", true),
        prop(
            "unreadable",
            "The record cannot be read.",
            true,
            Schema::Boolean,
        ),
    ];
    vec![action(
        LIST,
        "Lists stories with their steps and tasks.",
        vec![],
        vec![
            prop("stories", "Stories.", true, list(Schema::Object(row))),
            prop(
                "unread",
                "Repositories of the registry that could not be read: stories may be missing.",
                true,
                list(Schema::Object(vec![
                    word("repo", "Repository path.", true),
                    word("reason", "Why it was not read.", true),
                ])),
            ),
        ],
    )]
}

/// RG-ST52-1, RG-ST52-3: steps and tasks of a `state.json`; `None` when it is not one.
pub fn read_state(text: &str) -> Option<Parsed> {
    let doc: Json = serde_json::from_str(text).ok()?;
    let phases = doc.get("phases")?.as_object()?;
    let current = match doc.get("current_phase") {
        Some(Json::String(s)) => s.clone(),
        Some(other) => other.to_string(),
        None => String::new(),
    };
    // `5_plan`, `5b_skeleton` right after it; a key with no number keeps its name, at the end
    let place = |key: &str| {
        let (n, name) = key.split_once('_')?;
        let n = n.trim_end_matches(|c: char| c.is_ascii_lowercase());
        Some((n.parse::<u64>().ok()?, name.to_string()))
    };
    if !phases.is_empty() && phases.keys().all(|key| place(key).is_none()) {
        return None;
    }
    let mut keyed: Vec<_> = phases
        .iter()
        .map(|(key, v)| {
            let (n, name) = place(key).unwrap_or((u64::MAX, key.clone()));
            (n, key, name, v)
        })
        .collect();
    keyed.sort_by_key(|(n, key, ..)| (*n, *key));
    let steps = keyed
        .into_iter()
        .map(|(_, key, name, v)| step_of(&name, *key == current, v))
        .collect();
    let mut tasks: Vec<Task> = doc
        .get("tasks")
        .and_then(Json::as_object)
        .map(|o| o.iter().map(|(id, t)| task_of(id, t)).collect())
        .unwrap_or_default();
    tasks.sort_by_key(|t| {
        let n = t.id.strip_prefix("T-").and_then(|n| n.parse::<u64>().ok());
        (n.is_none(), n, t.id.clone())
    });
    let plan = ["effort", "delivery", "watch"].map(|k| {
        let v = doc.pointer(&format!("/plan/{k}"));
        let text = v.and_then(Json::as_str).unwrap_or_default();
        text.chars().take(NOTE_MAX).collect()
    });
    Some(Parsed {
        steps,
        tasks,
        plan,
        kind: "",
        repo: String::new(),
        title: doc
            .get("feature")
            .and_then(Json::as_str)
            .unwrap_or_default()
            .chars()
            .take(NOTE_MAX)
            .collect(),
    })
}

/// The phase states: `.ctdd/stories/ST-233/01_story.md`, R-7. `by` is declared in a file: never a
/// proof for a transition or a merge (`docs/contract/ST-233.md`).
fn step_of(name: &str, current: bool, v: &Json) -> Step {
    let text = |k: &str| v.get(k).and_then(Json::as_str);
    let cut = |t: &str| t.chars().take(NOTE_MAX).collect::<String>();
    let raw = match v.get("status").or(v.as_str().map(|_| v)) {
        None | Some(Json::Null) => "pending".to_string(),
        Some(Json::String(s)) => s.clone(),
        Some(other) => other.to_string(),
    };
    let by = text("by").unwrap_or_default();
    let state = match raw.as_str() {
        "pending" | "todo" if current => "in_progress",
        "pending" | "todo" => "closed",
        "validated" if by == "pilot" => "validated",
        "done" | "validated" => "done",
        "to_validate" => "to_validate",
        "in_progress" => "in_progress",
        "admin_closed" => "admin_closed",
        "deferred" => "deferred",
        "abandoned" => "abandoned",
        s if s.starts_with("skipped") => "skipped",
        _ => "unknown",
    };
    let reason = text("reason").unwrap_or_default();
    let reason = match state {
        "unknown" if reason.is_empty() => raw.clone(),
        "unknown" => format!("{raw}: {reason}"),
        "skipped" if reason.is_empty() => raw["skipped".len()..]
            .trim_matches(|c: char| c.is_whitespace() || "():-".contains(c))
            .to_string(),
        _ => reason.to_string(),
    };
    Step {
        name: name.to_string(),
        state,
        reason: cut(&reason),
        by: cut(by),
    }
}

/// Whether a step is still to be acted on (ST-233 R-8).
pub(crate) fn open_step(state: &str) -> bool {
    matches!(state, "closed" | "in_progress" | "to_validate" | "unknown")
}

/// Strongest zone with at least one path in a `zones.toml` (`Full` > `Std` > `Gen`); empty if none.
/// ponytail: line scan, not TOML; files left unlisted are Full by omission (CONTRIBUTING.md) but
/// read as the strongest listed zone. Parse the file if that matters.
pub fn zone_kind(text: &str) -> &'static str {
    let mut seen = [false; 3];
    let mut open = None;
    for line in text.lines() {
        let line = line.split('#').next().unwrap_or_default().trim();
        let key = ZONES.iter().position(|(z, _)| {
            line.strip_prefix(z)
                .is_some_and(|r| r.trim_start().starts_with('='))
        });
        open = key.or(open);
        if let Some(i) = open {
            seen[i] |= line.contains('"');
            if line.contains(']') {
                open = None;
            }
        }
    }
    ZONES
        .iter()
        .zip(seen)
        .find(|(_, s)| *s)
        .map_or("", |((_, k), _)| k)
}

fn kind_in(dir: &Path) -> &'static str {
    let file = dir.join("zones.toml");
    regular(&file)
        .and_then(|_| std::fs::read_to_string(file).ok())
        .map_or("", |t| zone_kind(&t))
}

fn task_of(id: &str, t: &Json) -> Task {
    let text = |k: &str| t.get(k).and_then(Json::as_str).unwrap_or_default();
    let status = text("status");
    Task {
        id: id.to_string(),
        // `abandoned` exists in a file only, never in the store
        status: match status {
            "abandoned" => "abandoned",
            s => TaskStatus::parse(s).unwrap_or(TaskStatus::Todo).word(),
        },
        note: text("note").chars().take(NOTE_MAX).collect(),
        at: text("at").to_string(),
        started: text("started").to_string(),
        pr: t
            .get("pr")
            .and_then(Json::as_u64)
            .and_then(|n| i64::try_from(n).ok())
            .unwrap_or(0),
    }
}

/// `end_decision` is the record's `end` then its open decision item.
fn row(story: &str, source: &str, p: &Parsed, end_decision: [&str; 2], unreadable: bool) -> Value {
    let [end, decision] = end_decision;
    let text = |v: &str| Value::Str(v.into());
    let current = p.steps.iter().find(|s| open_step(s.state));
    // RG-197-8: the step the pilot reviews, per source
    let gate = if source == "store" { "sheet" } else { "plan" };
    let plan = p
        .steps
        .iter()
        .any(|s| s.name == gate && s.state == "to_validate");
    let steps = p.steps.iter().map(|s| {
        object([
            ("name", text(&s.name)),
            ("state", text(s.state)),
            ("reason", text(&s.reason)),
            ("by", text(&s.by)),
        ])
    });
    let tasks = p.tasks.iter().map(|t| {
        object([
            ("id", text(&t.id)),
            ("status", text(t.status)),
            ("note", text(&t.note)),
            ("at", text(&t.at)),
            ("started", text(&t.started)),
            ("pr", Value::Int(t.pr)),
        ])
    });
    object([
        ("story", text(story)),
        ("kind", text(p.kind)),
        ("title", text(&p.title)),
        ("repo", text(&p.repo)),
        (
            "plan",
            object([
                ("effort", text(&p.plan[0])),
                ("delivery", text(&p.plan[1])),
                ("watch", text(&p.plan[2])),
            ]),
        ),
        ("source", text(source)),
        ("current", text(current.map_or("", |s| &s.name))),
        ("waiting", text(if plan { "plan" } else { "" })),
        ("end", text(end)),
        ("steps", Value::List(steps.collect())),
        ("tasks", Value::List(tasks.collect())),
        ("decision", text(decision)),
        ("unreadable", Value::Bool(unreadable)),
    ])
}

fn unreadable(story: &str, source: &str, repo: &str) -> Value {
    let p = Parsed {
        repo: repo.into(),
        ..Parsed::default()
    };
    row(story, source, &p, ["", ""], true)
}

/// A regular file of at most 1 MiB, never through a symlink (RG-ST52-1).
fn regular(path: &Path) -> Option<std::fs::Metadata> {
    let m = std::fs::symlink_metadata(path).ok()?;
    (m.is_file() && m.len() <= MAX_BYTES).then_some(m)
}

fn plain_dir(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok_and(|m| m.is_dir())
}

fn names(dir: &Path) -> Vec<String> {
    let entries = std::fs::read_dir(dir).into_iter().flatten().flatten();
    let mut out: Vec<String> = entries
        .filter_map(|e| e.file_name().into_string().ok())
        .collect();
    out.sort();
    out
}

/// `<repo>/.ctdd/stories`, when no symlink is on the way.
fn stories_of(repo: &Path) -> Option<PathBuf> {
    let ctdd = repo.join(".ctdd");
    let stories = ctdd.join("stories");
    (plain_dir(&ctdd) && plain_dir(&stories)).then_some(stories)
}

/// The checkout and its `.claude/worktrees/*` (no symlink on the way), checkout first.
fn roots_of(repo: &Path) -> Vec<PathBuf> {
    let mut roots = vec![repo.to_path_buf()];
    let wt = repo.join(".claude/worktrees");
    if plain_dir(&repo.join(".claude")) && plain_dir(&wt) {
        let more = names(&wt).into_iter().map(|n| wt.join(n));
        roots.extend(more.filter(|r| plain_dir(r)));
    }
    roots
}

/// When git made this worktree; `None` for a checkout, whose `.git` is a folder.
fn made(root: &Path) -> Option<SystemTime> {
    let git = std::fs::symlink_metadata(root.join(".git")).ok()?;
    git.is_file().then(|| git.modified().ok()).flatten()
}

/// Whether a copy dated `at` changed since its worktree was made (ST-233 R-3).
/// ponytail: by date; a merge that brings newer words than the checkout's still counts as an edit.
/// Compare with the worktree's HEAD if it matters.
fn edited(made: Option<SystemTime>, at: SystemTime) -> bool {
    made.is_none_or(|made| at > made + CHECKOUT_SLACK)
}

/// One copy of a story: its folder, and whether its `state.json` can be tried.
struct Candidate {
    /// In the checkout, not in a worktree.
    main: bool,
    edited: bool,
    at: SystemTime,
    name: String,
    dir: PathBuf,
    readable: bool,
}

/// The copies of every story of the checkout and its worktrees, the one to show
/// first: `.ctdd/stories/ST-233/01_story.md`, R-2 to R-5.
fn copies(repo: &Path) -> BTreeMap<String, Vec<Candidate>> {
    let mut stories: BTreeMap<String, Vec<Candidate>> = BTreeMap::new();
    for (i, root) in roots_of(repo).into_iter().enumerate() {
        let Some(dir) = stories_of(&root) else {
            continue;
        };
        let made = made(&root);
        for name in names(&dir) {
            let dir = dir.join(&name);
            let Some((at, readable)) = candidate(&dir) else {
                continue;
            };
            let edited = edited(made, at);
            stories
                .entry(name.to_lowercase())
                .or_default()
                .push(Candidate {
                    main: i == 0,
                    edited,
                    at,
                    name,
                    dir,
                    readable,
                });
        }
    }
    for copies in stories.values_mut() {
        // stable: on a tie the checkout, listed first, stays first
        copies.sort_by_key(|c| std::cmp::Reverse((c.edited, c.at)));
        // one that says what the checkout says was only dated again, by a merge
        if let Some(main) = copies.iter().position(|c| c.main) {
            let said = copies[main].dir.clone();
            let mut i = 0..;
            copies.retain(|c| i.next() >= Some(main) || !same(&said, &c.dir));
        }
    }
    stories
}

fn repo_rows(repo: &Path) -> Vec<Row> {
    let stories = copies(repo);
    let repo = repo.to_string_lossy();
    let rows = stories.into_iter().filter_map(|(key, copies)| {
        let read = copies.iter().filter(|c| c.readable);
        let value = read.filter_map(|c| story_row(c, &repo)).next();
        let value = value.or_else(|| {
            let p = Parsed {
                repo: repo.to_string(),
                ..Parsed::default()
            };
            let first = copies.first()?;
            Some(row(&first.name, "repo", &p, ["", ""], true))
        })?;
        Some(Row { key, value })
    });
    rows.collect()
}

/// Whether two copies of a story hold the same `state.json`.
fn same(a: &Path, b: &Path) -> bool {
    let (a, b) = (a.join("state.json"), b.join("state.json"));
    let size = |p: &Path| regular(p).map(|m| m.len());
    size(&a).is_some()
        && size(&a) == size(&b)
        && matches!((std::fs::read(&a), std::fs::read(&b)), (Ok(a), Ok(b)) if a == b)
}

/// The date of a story folder's copy and whether it can be read, from metadata only (a symlink
/// is never followed and dates from the epoch); `None` when there is nothing to show.
fn candidate(dir: &Path) -> Option<(SystemTime, bool)> {
    let link = Some((SystemTime::UNIX_EPOCH, false));
    let meta = std::fs::symlink_metadata(dir).ok()?;
    if meta.is_symlink() {
        return link;
    }
    if !meta.is_dir() {
        return None;
    }
    let file = dir.join("state.json");
    let meta = match std::fs::symlink_metadata(&file) {
        Ok(meta) => meta,
        // a story sheet without a state is a story whose record is missing
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return regular(&dir.join("01_story.md")).and(link);
        }
        Err(_) => return link,
    };
    if meta.is_symlink() {
        return link;
    }
    let at = meta.modified().unwrap_or(SystemTime::UNIX_EPOCH);
    Some((at, regular(&file).is_some()))
}

/// The row of a copy; `None` when its file is not a state.
fn story_row(copy: &Candidate, repo: &str) -> Option<Value> {
    let p = read_state(&std::fs::read_to_string(copy.dir.join("state.json")).ok()?)?;
    let p = Parsed {
        kind: kind_in(&copy.dir),
        repo: repo.to_string(),
        ..p
    };
    Some(row(&copy.name, "repo", &p, ["", ""], false))
}

/// Epoch ms as ISO text, 0 as empty; `None` when out of range.
pub(super) fn iso(ms: u64) -> Option<String> {
    if ms == 0 {
        return Some(String::new());
    }
    let at = jiff::Timestamp::from_millisecond(i64::try_from(ms).ok()?).ok()?;
    Some(at.to_string())
}

fn stored_task(st: &RecordState) -> Option<Task> {
    let (_, t) = super::work::decode(st)?;
    Some(Task {
        id: t.id,
        status: t.status.word(),
        note: t.note.chars().take(NOTE_MAX).collect(),
        at: iso(t.at)?,
        started: iso(t.started)?,
        pr: t.pr.map_or(0, i64::from),
    })
}

/// The `story_task` and `story_plan` records by (project, story); `None`: a task does not decode.
type Work = HashMap<(String, String), Option<Parsed>>;

/// RG-197-8, RG-197-23: one read per category.
async fn store_work<S: Store>(
    view: &ModuleStore<'_, S>,
    projects: &impl scope::ProjectOf,
    who: scope::Scope<'_>,
) -> Result<Work, ActionError> {
    let mut work = Work::new();
    let mut tasks = scope::rows(view, projects, who, "story_task").await?;
    tasks.sort_by_key(|r| r.state.text("order").and_then(|n| n.parse::<u32>().ok()));
    for rec in tasks {
        let story = rec.state.text("story").unwrap_or_default();
        let slot = work
            .entry((rec.project, story))
            .or_insert_with(|| Some(Parsed::default()));
        match (slot.as_mut(), stored_task(&rec.state)) {
            (Some(p), Some(t)) => p.tasks.push(t),
            _ => *slot = None,
        }
    }
    for rec in scope::rows(view, projects, who, "story_plan").await? {
        let text = |k| rec.state.text(k).unwrap_or_default();
        let slot = work
            .entry((rec.project.clone(), rec.name.clone()))
            .or_insert_with(|| Some(Parsed::default()));
        if let Some(p) = slot {
            p.plan =
                ["effort", "delivery", "watch"].map(|k| text(k).chars().take(NOTE_MAX).collect());
            let zone = text("zone");
            p.kind = ZONES
                .iter()
                .find(|(_, k)| *k == zone)
                .map_or("", |(_, k)| k);
        }
    }
    // RG-197-8: the title is the first heading of the latest `sheet` revision
    let mut sheets = HashMap::new();
    for rec in scope::rows(view, projects, who, super::docs::DOC_CAT).await? {
        let text = |k| rec.state.text(k).unwrap_or_default();
        if text("kind") != "sheet" {
            continue;
        }
        let n = text("n").parse::<u32>().unwrap_or(0);
        let latest = sheets
            .entry((rec.project.clone(), text("story")))
            .or_insert((n, String::new()));
        if n >= latest.0 {
            *latest = (n, heading(&text("text")));
        }
    }
    for (key, (_, title)) in sheets {
        if let Some(p) = work.entry(key).or_insert_with(|| Some(Parsed::default())) {
            p.title = title;
        }
    }
    Ok(work)
}

/// The text of the first `# ` heading outside a fenced code block, else empty.
fn heading(text: &str) -> String {
    let mut fence = false;
    for line in text.lines() {
        if line.starts_with("```") || line.starts_with("~~~") {
            fence = !fence;
        } else if let (false, Some(h)) = (fence, line.strip_prefix("# ")) {
            return h.trim().chars().take(NOTE_MAX).collect();
        }
    }
    String::new()
}

/// A store phase is `validated` only when its history says the pilot did it (ST-233 R-7).
pub(super) fn store_step(c: &Chantier, p: &Phase) -> Step {
    let mut by = String::new();
    let mut state = p.state.as_str();
    if p.state == State::Validated {
        let mut log = c.history.iter().rev();
        match log.find(|e| e.kind == "validated" && e.phase == p.name) {
            Some(e) if e.actor == Actor::Pilot => by = "pilot".to_string(),
            entry => {
                state = "done";
                by = entry.map_or_else(String::new, |e| e.by.clone());
            }
        }
    }
    Step {
        name: p.name.clone(),
        state,
        reason: String::new(),
        by,
    }
}

/// The work item rows `who` may read, of `only` project when given (a legacy record
/// counts for it while it is the one project).
async fn store_rows<S: Store>(
    view: &ModuleStore<'_, S>,
    projects: &impl scope::ProjectOf,
    who: scope::Scope<'_>,
    only: Option<&str>,
) -> Result<Vec<Row>, ActionError> {
    let mut work = store_work(view, projects, who).await?;
    let mut out = Vec::new();
    for rec in scope::rows(view, projects, who, CAT).await? {
        let skip = only.is_some_and(|p| {
            rec.project != p && !(rec.project.is_empty() && projects.count() == 1)
        });
        if skip {
            continue;
        }
        let (name, st) = (rec.name, rec.state);
        let repo = st.text("repo").unwrap_or_default();
        let value = match Chantier::decode(|k| st.text(k)) {
            Ok(Some(c)) => {
                let steps = c.phases.iter().map(|p| store_step(&c, p)).collect();
                let decision = st.text("decision").unwrap_or_default();
                let found = work.remove(&(rec.project, name.clone()));
                match found.unwrap_or_else(|| Some(Parsed::default())) {
                    Some(p) => {
                        let p = Parsed { steps, repo, ..p };
                        row(&name, "store", &p, [c.end.as_str(), &decision], false)
                    }
                    None => unreadable(&name, "store", &repo),
                }
            }
            Ok(None) => continue,
            Err(_) => unreadable(&name, "store", &repo),
        };
        out.push(Row {
            key: name.to_lowercase(),
            value,
        });
    }
    Ok(out)
}

/// RG-197-30: the registry repositories whose hand-run stories `who` may read, all of them.
pub(super) fn hand_run_repos(projects: &[ProjectRef], who: scope::Scope<'_>) -> Vec<PathBuf> {
    let mut seen = HashSet::new();
    projects
        .iter()
        .filter(|p| match who {
            scope::Scope::Pilot => true,
            scope::Scope::Session(mine) => p.name == mine,
        })
        .flat_map(|p| &p.repos)
        .filter(|r| Path::new(r).is_absolute() && seen.insert(r.as_str()))
        .map(PathBuf::from)
        .collect()
}

/// Why the stories of the checkout `repo` cannot be read; `None` when they are, or it has none.
fn why_unread(repo: &Path) -> Option<String> {
    use std::io::ErrorKind::{NotADirectory, NotFound};
    if let Err(e) = std::fs::read_dir(repo) {
        return Some(match e.kind() {
            NotFound => "the folder does not exist".into(),
            NotADirectory => "it is not a folder".into(),
            kind => format!("the folder cannot be listed: {kind}"),
        });
    }
    for name in [".ctdd", ".ctdd/stories"] {
        let path = repo.join(name);
        let listed = match std::fs::symlink_metadata(&path) {
            Ok(m) if m.is_symlink() => return Some(format!("{name} is a link, never followed")),
            Ok(m) if !m.is_dir() => return Some(format!("{name} is not a folder")),
            Ok(_) => std::fs::read_dir(&path).map(drop),
            Err(e) => Err(e),
        };
        match listed {
            Err(e) if e.kind() == NotFound => return None,
            Err(e) => return Some(format!("{name} cannot be listed: {}", e.kind())),
            Ok(()) => {}
        }
    }
    None
}

/// The `unread` output: those of `repos` that cannot be read, with the reason.
fn unread(repos: &[PathBuf]) -> Value {
    let named = repos.iter().filter_map(|repo| {
        let repo_text = Value::Str(repo.display().to_string());
        let reason = Value::Str(why_unread(repo)?);
        Some(object([("repo", repo_text), ("reason", reason)]))
    });
    Value::List(named.collect())
}

/// The rows of the list: store stories, then the `state.json` stories of `repos` the store does
/// not know (store wins), sorted by lowercase name. Core of `agents.progress.list`; ST-63 calls it.
pub(super) async fn rows<S: Store>(
    view: &ModuleStore<'_, S>,
    repos: &[PathBuf],
    projects: &impl scope::ProjectOf,
    who: scope::Scope<'_>,
    only: Option<&str>,
) -> Result<Vec<Row>, ActionError> {
    let mut all = store_rows(view, projects, who, only).await?;
    // ponytail: rows match by story name only, not by repo; key by (repo, name) if two repos clash.
    let known: HashSet<String> = all.iter().map(|r| r.key.clone()).collect();
    for repo in repos {
        let more = repo_rows(repo).into_iter();
        all.extend(more.filter(|r| !known.contains(&r.key)));
    }
    all.sort_by(|a, b| a.key.cmp(&b.key));
    Ok(all)
}

impl<R> Agents<R> {
    pub(super) async fn progress_list<S: Store>(
        &self,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        let who = scope::caller_project(ctx).await?;
        let who = scope::Scope::of(&who);
        let repos = hand_run_repos(ctx.projects, who);
        let reg = scope::Registry(ctx.projects);
        let all = rows(&ctx.store, &repos, &reg, who, None).await?;
        let stories = all.into_iter().map(|r| r.value).collect();
        Ok(object([
            ("stories", Value::List(stories)),
            ("unread", unread(&repos)),
        ]))
    }
}

#[cfg(test)]
#[path = "agents_progress_tests.rs"]
mod tests;
