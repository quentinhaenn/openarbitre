//! `agents.progress.list`: stories with their steps and tasks, from the work item store and from
//! `state.json` files (ST-52). Specs: `.ctdd/stories/ST-52/02_specs.md`.

use std::collections::{HashMap, HashSet};
use std::path::{Component, Path, PathBuf};
use std::time::SystemTime;

use anvil_agents::chantier::Chantier;
use anvil_agents::work::TaskStatus;
use anvil_core::{ProjectRef, RecordState};
use serde_json::Value as Json;

use super::chantier::CAT;
use super::*;

pub const LIST: &str = "agents.progress.list";

const MAX_REPOS: usize = 20;
const MAX_DIRS: usize = 200;
const MAX_BYTES: u64 = 1 << 20;
const NOTE_MAX: usize = 200;
const TASK_STATUS: [&str; 4] = ["todo", "in_progress", "done", "blocked"];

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

#[derive(Default)]
pub struct Parsed {
    /// `(name, state, reason)`; the reason is empty unless the step is skipped.
    pub(super) steps: Vec<(String, &'static str, String)>,
    tasks: Vec<Task>,
    /// Plan `effort`, `delivery`, `watch`, empty when absent.
    plan: [String; 3],
    /// Zone of the story's plan record or `zones.toml`: full, std, gen or empty.
    kind: &'static str,
    /// `feature` of the file, empty when absent.
    title: String,
    /// The repository path of the work item or of the hand-run story.
    repo: String,
}

const ZONES: [(&str, &str); 3] = [("Full", "full"), ("Std", "std"), ("Gen", "gen")];

pub fn descriptors() -> Vec<ActionDescriptor> {
    let step = vec![
        word("name", "Step name.", true),
        word(
            "state",
            "closed, in_progress, to_validate, validated or skipped.",
            true,
        ),
        word("reason", "Why the step was skipped, else empty.", true),
    ];
    let task = vec![
        word("id", "Task id.", true),
        word("status", "todo, in_progress, done or blocked.", true),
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
        word("title", "`feature` of a hand-run story, else empty.", true),
        word("repo", "Repository path of the story.", true),
        prop("plan", "Plan summary.", true, Schema::Object(plan)),
        word("source", "store or repo.", true),
        word("current", "First step not validated.", true),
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
        vec![prop("stories", "Stories.", true, list(Schema::Object(row)))],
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
    let mut keyed: Vec<_> = phases
        .iter()
        .filter_map(|(key, v)| {
            let (n, name) = key.split_once('_')?;
            Some((n.parse::<u64>().ok()?, key, name, v))
        })
        .collect();
    keyed.sort_by_key(|(n, key, ..)| (*n, *key));
    let steps = keyed
        .into_iter()
        .map(|(_, key, name, v)| {
            let status = v.get("status").and_then(Json::as_str).unwrap_or("pending");
            let state = match status {
                "pending" if *key == current => "in_progress",
                "pending" => "closed",
                "to_validate" => "to_validate",
                "in_progress" => "in_progress",
                s if s.starts_with("skipped") => "skipped",
                _ => "validated",
            };
            let reason = match status.strip_prefix("skipped") {
                Some(r) => r.trim_matches(|c: char| c.is_whitespace() || "():-".contains(c)),
                None => "",
            };
            let reason = reason.chars().take(NOTE_MAX).collect();
            (name.to_string(), state, reason)
        })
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
        status: TASK_STATUS
            .into_iter()
            .find(|s| *s == status)
            .unwrap_or("todo"),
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
    let open = |s: &str| s != "validated" && s != "skipped";
    let current = p.steps.iter().find(|(_, s, _)| open(s));
    // RG-197-8: the step the pilot reviews, per source
    let gate = if source == "store" { "sheet" } else { "plan" };
    let plan = p
        .steps
        .iter()
        .any(|(n, s, _)| n == gate && *s == "to_validate");
    let steps = p
        .steps
        .iter()
        .map(|(n, s, r)| object([("name", text(n)), ("state", text(s)), ("reason", text(r))]));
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
        ("current", text(current.map_or("", |(n, ..)| n))),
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
pub(super) fn regular(path: &Path) -> Option<std::fs::Metadata> {
    let m = std::fs::symlink_metadata(path).ok()?;
    (m.is_file() && m.len() <= MAX_BYTES).then_some(m)
}

pub(super) fn plain_dir(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok_and(|m| m.is_dir())
}

pub(super) fn names(dir: &Path) -> Vec<String> {
    let entries = std::fs::read_dir(dir).into_iter().flatten().flatten();
    let mut out: Vec<String> = entries
        .filter_map(|e| e.file_name().into_string().ok())
        .collect();
    out.sort();
    out
}

/// `<repo>/.ctdd/stories`, when no symlink is on the way.
pub(super) fn stories_of(repo: &Path) -> Option<PathBuf> {
    let ctdd = repo.join(".ctdd");
    let stories = ctdd.join("stories");
    (plain_dir(&ctdd) && plain_dir(&stories)).then_some(stories)
}

/// The checkout and its `.claude/worktrees/*` (no symlink on the way), checkout first.
pub(super) fn roots_of(repo: &Path) -> Vec<PathBuf> {
    let mut roots = vec![repo.to_path_buf()];
    let wt = repo.join(".claude/worktrees");
    if plain_dir(&repo.join(".claude")) && plain_dir(&wt) {
        let more = names(&wt).into_iter().take(MAX_DIRS).map(|n| wt.join(n));
        roots.extend(more.filter(|r| plain_dir(r)));
    }
    roots
}

/// RG-ST52-1: the checkout and `<repo>/.claude/worktrees/*` are read alike; per story the file
/// with the latest mtime wins (an unreadable one loses). One cap of 200 story directories per
/// repo, checkout first.
fn repo_rows(repo: &Path) -> Vec<Row> {
    let roots = roots_of(repo);
    let repo_path = repo.display().to_string();
    let mut budget = MAX_DIRS;
    let mut best: std::collections::BTreeMap<String, (SystemTime, Row)> = Default::default();
    for root in roots {
        let Some(stories) = stories_of(&root) else {
            continue;
        };
        let dirs: Vec<String> = names(&stories).into_iter().take(budget).collect();
        budget -= dirs.len();
        for dir in dirs {
            let Some((at, value)) = story_row(&stories, &dir, &repo_path) else {
                continue;
            };
            let key = dir.to_lowercase();
            if best.get(&key).is_none_or(|(old, _)| at > *old) {
                best.insert(key.clone(), (at, Row { key, value }));
            }
        }
    }
    best.into_values().map(|(_, r)| r).collect()
}

/// The row of `<stories>/<dir>` and the mtime of its file; `None` when there is nothing to show.
fn story_row(stories: &Path, dir: &str, repo: &str) -> Option<(SystemTime, Value)> {
    let path = stories.join(dir);
    let meta = std::fs::symlink_metadata(&path).ok()?;
    let bad = || Some((SystemTime::UNIX_EPOCH, unreadable(dir, "repo", repo)));
    if meta.is_symlink() {
        return bad();
    }
    if !meta.is_dir() {
        return None;
    }
    let file = path.join("state.json");
    std::fs::symlink_metadata(&file).ok()?;
    let Some(m) = regular(&file) else {
        return bad();
    };
    let parsed = std::fs::read_to_string(&file)
        .ok()
        .and_then(|t| read_state(&t));
    let Some(p) = parsed else {
        return bad();
    };
    let at = m.modified().unwrap_or(SystemTime::UNIX_EPOCH);
    let p = Parsed {
        kind: kind_in(&path),
        repo: repo.into(),
        ..p
    };
    Some((at, row(dir, "repo", &p, ["", ""], false)))
}

/// Epoch ms as ISO text, 0 as empty; `None` when not a number.
fn iso(ms: Option<String>) -> Option<String> {
    let ms: i64 = ms?.parse().ok()?;
    if ms == 0 {
        return Some(String::new());
    }
    let at = jiff::Timestamp::from_millisecond(ms).ok()?;
    Some(at.to_string())
}

fn stored_task(st: &RecordState) -> Option<Task> {
    let text = |k| st.text(k).unwrap_or_default();
    Some(Task {
        id: text("task"),
        status: TaskStatus::parse(&text("status"))?.word(),
        note: text("note").chars().take(NOTE_MAX).collect(),
        at: iso(st.text("at"))?,
        started: iso(st.text("started"))?,
        pr: text("pr").parse::<u32>().map_or(0, i64::from),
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
    Ok(work)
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
                let steps = c
                    .phases
                    .iter()
                    .map(|p| (p.name.clone(), p.state.as_str(), String::new()))
                    .collect();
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

/// RG-ST52-1: absolute paths without `..`, at most 20; else `input_invalid`.
pub(super) fn check(repos: &[String]) -> Result<(), ActionError> {
    let bad = |p: &String| {
        let path = Path::new(p);
        !path.is_absolute() || path.components().any(|c| c == Component::ParentDir)
    };
    if repos.len() > MAX_REPOS || repos.iter().any(bad) {
        let why = "repo: at most 20 absolute paths without `..`";
        return Err(ActionError::refusal("input_invalid", why));
    }
    Ok(())
}

/// RG-197-30: the registry repositories whose hand-run stories `who` may read.
// ponytail: the first 20 of the registry, the others are not read; page if a registry outgrows it.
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
        .take(MAX_REPOS)
        .map(PathBuf::from)
        .collect()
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
        Ok(object([("stories", Value::List(stories))]))
    }
}

#[cfg(test)]
#[path = "agents_progress_tests.rs"]
mod tests;
