//! Epics: declared groupings of stories with a milestone, record `agents/epic/<name>` (ST-63).
//! Rules, ceilings and the CLI line: `docs/decisions/ST-63-epics.md`; specs `.ctdd/stories/ST-63/`.

use std::collections::HashMap;
use std::path::{Component, Path, PathBuf};

use anvil_agents::key;
use anvil_agents::resource::same_path;
use anvil_core::{RecordState, Status, decode};

use super::session::lock;
use super::*;

pub const OPEN: &str = "agents.epic.open";
pub const LIST: &str = "agents.epic.list";
pub const DROP: &str = "agents.epic.drop";
pub const NAMES: [&str; 3] = [OPEN, LIST, DROP];

pub(super) const CAT: &str = "epic";
const NAME_MAX: usize = 40;
const TITLE_MAX: usize = 120;
const MILESTONE_MAX: usize = 80;
const REPO_MAX: usize = 300;
const STORIES_MAX: usize = 30;
const ID_MAX: usize = 16;
const EPICS_MAX: usize = 50;
const REPOS_MAX: usize = 20; // ST-52's reader takes 20 repos at most

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Story {
    pub id: String,
    pub title: String,
}

/// An epic as stored (the name is the record id).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Epic {
    pub title: String,
    pub milestone: String,
    pub repo: String,
    pub stories: Vec<Story>,
    /// Dependencies (ST-86 PR 4): story id and the ids it waits for; empty when none declared.
    pub after: Vec<(String, Vec<String>)>,
    /// Set by `agents.roadmap.dates.set`; `open` writes it empty at creation only, so a re-declaration keeps it.
    pub end: Option<String>,
    pub created_at: u64,
    pub updated_at: u64,
}

/// A refused field and why (becomes `epic_invalid`).
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Invalid(pub &'static str, pub String);

impl From<Invalid> for ActionError {
    fn from(Invalid(field, why): Invalid) -> Self {
        ActionError::refusal("epic_invalid", format!("{field}: {why}"))
    }
}

fn bad<T>(field: &'static str, why: &str) -> Result<T, Invalid> {
    Err(Invalid(field, why.into()))
}

pub(super) fn valid_name(name: &str) -> Result<(), Invalid> {
    let ok = (1..=NAME_MAX).contains(&name.chars().count())
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
    if ok {
        Ok(())
    } else {
        bad("name", "1 to 40 characters of [a-z0-9-]")
    }
}

/// Trimmed text of 1 to `max` characters, no control character.
fn text_of(field: &'static str, raw: &str, max: usize) -> Result<String, Invalid> {
    let t = raw.trim();
    let n = t.chars().count();
    if n == 0 || n > max || t.chars().any(char::is_control) {
        return bad(
            field,
            &format!("1 to {max} characters, no control character"),
        );
    }
    Ok(t.to_string())
}

/// `ID=Title` lines, in order; ids unique case-insensitively.
pub(super) fn parse_stories(lines: &[String]) -> Result<Vec<Story>, Invalid> {
    if lines.is_empty() || lines.len() > STORIES_MAX {
        return bad("story", "1 to 30 stories");
    }
    let mut out: Vec<Story> = Vec::new();
    for line in lines {
        let Some((id, title)) = line.split_once('=') else {
            return bad("story", "expected ID=Title");
        };
        let id = id.trim();
        let id_ok = (1..=ID_MAX).contains(&id.chars().count())
            && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-');
        if !id_ok {
            return bad("story", "id is 1 to 16 characters of [A-Za-z0-9-]");
        }
        let title = text_of("story", title, TITLE_MAX)?;
        if out.iter().any(|s| s.id.eq_ignore_ascii_case(id)) {
            return bad("story", "duplicate story id");
        }
        out.push(Story {
            id: id.into(),
            title,
        });
    }
    Ok(out)
}

/// An absolute path with no `..` component; that it is a directory is checked by `open`.
fn valid_repo(raw: &str) -> Result<String, Invalid> {
    let repo = text_of("repo", raw, REPO_MAX)?;
    let p = Path::new(&repo);
    if !p.is_absolute() || p.components().any(|c| c == Component::ParentDir) {
        return bad("repo", "an absolute path with no `..`");
    }
    Ok(repo)
}

impl Epic {
    /// The declaration as given; `now` stamps both times.
    pub(super) fn declare(
        title: &str,
        milestone: &str,
        repo: &str,
        stories: &[String],
        now: u64,
    ) -> Result<Self, Invalid> {
        Ok(Self {
            title: text_of("title", title, TITLE_MAX)?,
            milestone: text_of("milestone", milestone, MILESTONE_MAX)?,
            repo: valid_repo(repo)?,
            stories: parse_stories(stories)?,
            after: vec![],
            end: None,
            created_at: now,
            updated_at: now,
        })
    }

    pub(super) fn fields(&self) -> Vec<(&'static str, String)> {
        let pair =
            |s: &Story| Value::List(vec![Value::Str(s.id.clone()), Value::Str(s.title.clone())]);
        let stories = Value::List(self.stories.iter().map(pair).collect());
        let after = Value::List(
            self.after
                .iter()
                .map(|(id, deps)| Value::Str(format!("{id}={}", deps.join(","))))
                .collect(),
        );
        vec![
            (
                "after",
                if self.after.is_empty() {
                    String::new()
                } else {
                    encode(&after)
                },
            ),
            ("title", self.title.clone()),
            ("milestone", self.milestone.clone()),
            ("repo", self.repo.clone()),
            ("stories", encode(&stories)),
            ("created_at", self.created_at.to_string()),
            ("updated_at", self.updated_at.to_string()),
        ]
    }

    /// `Err` names the field that does not decode.
    pub(super) fn decode(get: impl Fn(&str) -> Option<String>) -> Result<Self, &'static str> {
        let t = |k: &'static str| get(k).filter(|v| !v.is_empty()).ok_or(k);
        let at = |k: &'static str| t(k)?.parse::<u64>().map_err(|_| k);
        let Some(Value::List(raw)) = decode(&t("stories")?) else {
            return Err("stories");
        };
        let story = |v: &Value| match v {
            Value::List(p) => match p.as_slice() {
                [Value::Str(id), Value::Str(title)] => Some(Story {
                    id: id.clone(),
                    title: title.clone(),
                }),
                _ => None,
            },
            _ => None,
        };
        let stories = raw
            .iter()
            .map(story)
            .collect::<Option<Vec<_>>>()
            .ok_or("stories")?;
        Ok(Self {
            title: t("title")?,
            milestone: t("milestone")?,
            repo: t("repo")?,
            stories,
            after: decode_after(get("after")),
            end: get("end").and_then(|v| super::dates::parse_date(&v)),
            created_at: at("created_at")?,
            updated_at: at("updated_at")?,
        })
    }
}

/// `ID=DEP1,DEP2` lines; `ID` must be a declared story, every id a plain id. Empty deps clear.
fn parse_after(
    lines: &[String],
    stories: &[Story],
) -> Result<Vec<(String, Vec<String>)>, ActionError> {
    let unknown = |why: String| ActionError::refusal("deps_unknown", why);
    let mut out: Vec<(String, Vec<String>)> = vec![];
    for line in lines {
        let Some((id, deps)) = line.split_once('=') else {
            return Err(unknown(format!(
                "after: expected ID=DEP1,DEP2, got {line:?}"
            )));
        };
        let id = id.trim();
        let Some(own) = stories.iter().find(|s| s.id.eq_ignore_ascii_case(id)) else {
            return Err(unknown(format!("after: {id} is not a story of this epic")));
        };
        let mut list: Vec<String> = vec![];
        for d in deps.split(',').map(str::trim).filter(|d| !d.is_empty()) {
            let ok = d.chars().count() <= ID_MAX
                && d.chars().all(|c| c.is_ascii_alphanumeric() || c == '-');
            if !ok {
                return Err(unknown(format!("after: {d:?} is not a story id")));
            }
            if !list.iter().any(|x| x.eq_ignore_ascii_case(d)) {
                list.push(d.into());
            }
        }
        if out.iter().any(|(o, _)| o.eq_ignore_ascii_case(&own.id)) {
            return Err(unknown(format!("after: {id} listed twice")));
        }
        out.push((own.id.clone(), list));
    }
    Ok(out.into_iter().filter(|(_, d)| !d.is_empty()).collect())
}

fn decode_after(raw: Option<String>) -> Vec<(String, Vec<String>)> {
    let Some(Value::List(l)) = raw.filter(|v| !v.is_empty()).and_then(|v| decode(&v)) else {
        return vec![];
    };
    let one = |v: &Value| match v {
        Value::Str(t) => t.split_once('=').map(|(id, d)| {
            (
                id.to_string(),
                d.split(',')
                    .filter(|x| !x.is_empty())
                    .map(String::from)
                    .collect(),
            )
        }),
        _ => None,
    };
    l.iter().filter_map(one).collect()
}

/// Refuses an `after` id that names no story, or more than one, among this epic and the others
/// (`deps_unknown`), and a cycle over all of them (`deps_cycle`, naming the ids).
fn check_deps(
    name: &str,
    epic: &Epic,
    others: &[(String, Epic)],
    fresh: bool,
) -> Result<(), ActionError> {
    let mut ids: Vec<String> = vec![];
    let mut deps: Vec<Vec<usize>> = vec![];
    let mut raw: Vec<Vec<String>> = vec![];
    let all = std::iter::once(epic).chain(others.iter().filter(|(n, _)| n != name).map(|(_, e)| e));
    for e in all {
        for st in &e.stories {
            ids.push(st.id.to_lowercase());
            raw.push(
                e.after
                    .iter()
                    .filter(|(i, _)| i.eq_ignore_ascii_case(&st.id))
                    .flat_map(|(_, d)| d.iter().map(|x| x.to_lowercase()))
                    .collect(),
            );
        }
    }
    let at = |id: &str| ids.iter().filter(|x| *x == id).count();
    for (id, list) in epic.after.iter().filter(|_| fresh) {
        for d in list {
            match at(&d.to_lowercase()) {
                1 => {}
                0 => {
                    return Err(ActionError::refusal(
                        "deps_unknown",
                        format!("{id} waits for {d}: no such story"),
                    ));
                }
                _ => {
                    return Err(ActionError::refusal(
                        "deps_unknown",
                        format!("{id} waits for {d}: the id is declared in several epics"),
                    ));
                }
            }
        }
    }
    for r in &raw {
        deps.push(
            r.iter()
                .filter_map(|d| ids.iter().position(|x| x == d).filter(|_| at(d) == 1))
                .collect(),
        );
    }
    if let Some(c) = anvil_agents::forecast::find_cycle(&deps) {
        let names: Vec<&str> = c.iter().map(|&i| ids[i].as_str()).collect();
        return Err(ActionError::refusal(
            "deps_cycle",
            format!("stories wait for each other: {}", names.join(" -> ")),
        ));
    }
    Ok(())
}

/// The row schema of `agents.progress.list`, so a verbatim row always conforms.
fn progress_row() -> Schema {
    let Schema::Object(out) = super::progress::descriptors().remove(0).output else {
        unreachable!("an object")
    };
    match out.into_iter().next().map(|p| p.schema) {
        Some(Schema::List(row)) => *row,
        _ => unreachable!("a list of rows"),
    }
}

pub fn descriptors() -> Vec<ActionDescriptor> {
    let story = vec![
        word("id", "Story id.", true),
        word("title", "Story title.", true),
        prop(
            "after",
            "Ids of the stories it waits for, absent when none (ST-86).",
            false,
            list(string(None)),
        ),
        word(
            "size",
            "S, M or L from the pilot's decision on the work item, absent when none (ST-86).",
            false,
        ),
        prop(
            "finished",
            "At least one step, all validated or skipped.",
            true,
            Schema::Boolean,
        ),
        prop(
            "progress",
            "The progress row of the story (agents.progress.list), absent when it has none.",
            false,
            progress_row(),
        ),
    ];
    let epic = vec![
        word("name", "Epic name.", true),
        word("title", "Epic title.", true),
        word("milestone", "Milestone.", true),
        word("repo", "Repository path.", true),
        word("end", "End day, absent when none (ST-102).", false),
        word(
            "project",
            "Project of the epic, empty for a legacy record.",
            false,
        ),
        prop("created_at", "Time, ms.", true, int()),
        prop("updated_at", "Time, ms.", true, int()),
        prop("stories_finished", "Stories finished.", true, int()),
        prop("stories_total", "Stories declared.", true, int()),
        prop(
            "finished",
            "Every story is finished.",
            true,
            Schema::Boolean,
        ),
        prop(
            "stories",
            "Stories, in order.",
            true,
            list(Schema::Object(story)),
        ),
    ];
    let unreadable = vec![
        word("record", "Epic name.", true),
        word("reason", "Why.", true),
    ];
    vec![
        mutating(action(
            OPEN,
            "Declares an epic, or re-declares it (last declaration wins).",
            vec![
                named("name", "Epic name, [a-z0-9-]+, 40 characters at most."),
                named("title", "Epic title."),
                named("milestone", "Milestone."),
                named("repo", "Absolute path of the repository checkout."),
                lines("story", "ID=Title, in order (repeatable, 1 to 30)."),
                lines(
                    "after",
                    "ID=DEP1,DEP2: stories it waits for, of any epic (repeatable); absent keeps the stored ones, `ID=` clears.",
                ),
            ],
            vec![
                word("name", "Epic.", true),
                prop(
                    "created",
                    "False on a re-declaration.",
                    true,
                    Schema::Boolean,
                ),
                prop("stories", "Stories declared.", true, int()),
                word("repo", "Repository.", true),
                word("next", "Where a story's progress is read.", true),
            ],
        )),
        action(
            LIST,
            "Lists the declared epics.",
            vec![
                word("epic", "Only this epic.", false),
                super::scope::project_input(),
            ],
            vec![
                word(
                    "reason",
                    "Why some progress is missing, else absent.",
                    false,
                ),
                prop("epics", "Epics.", true, list(Schema::Object(epic))),
                prop(
                    "unreadable",
                    "Epics that do not decode.",
                    true,
                    list(Schema::Object(unreadable)),
                ),
            ],
        ),
        ActionDescriptor {
            pilot_only: true,
            ..mutating(action(
                DROP,
                "Drops an epic; work items and story files stay.",
                vec![named("epic", "Epic name."), super::scope::project_input()],
                vec![
                    word("epic", "Epic.", true),
                    prop("dropped", "Always true.", true, Schema::Boolean),
                ],
            ))
        },
    ]
}

fn present(st: Option<RecordState>) -> Option<RecordState> {
    st.filter(|s| s.status == Status::Present)
}

/// Finished: at least one step (an unreadable record has none), every step validated or skipped.
fn finished(row: &Value) -> bool {
    let Value::Object(o) = row else { return false };
    let Some(Value::List(steps)) = o.get("steps") else {
        return false;
    };
    let done = |s: &Value| match s {
        Value::Object(s) => {
            matches!(s.get("state"), Some(Value::Str(x)) if x == "validated" || x == "skipped")
        }
        _ => false,
    };
    !steps.is_empty() && steps.iter().all(done)
}

/// Rows of the progress reader by lowercase story name.
type Progress = HashMap<String, Value>;

/// Size the pilot gave each work item named after a story, by lowercase story name.
type Sizes = HashMap<String, String>;

fn epic_row(name: &str, project: &str, e: &Epic, progress: &Progress, sizes: &Sizes) -> Value {
    let t = |v: &str| Value::Str(v.into());
    let story = |s: &Story| {
        let deps: Vec<Value> = e
            .after
            .iter()
            .filter(|(i, _)| i.eq_ignore_ascii_case(&s.id))
            .flat_map(|(_, d)| d.iter().map(|x| t(x)))
            .collect();
        let row = progress.get(&s.id.to_lowercase());
        let done = row.is_some_and(finished);
        let mut fields = vec![
            ("id", t(&s.id)),
            ("title", t(&s.title)),
            ("finished", Value::Bool(done)),
        ];
        if !deps.is_empty() {
            fields.push(("after", Value::List(deps)));
        }
        fields.extend(sizes.get(&s.id.to_lowercase()).map(|z| ("size", t(z))));
        fields.extend(row.map(|r| ("progress", r.clone())));
        (object(fields), done)
    };
    let stories: Vec<(Value, bool)> = e.stories.iter().map(story).collect();
    let n = stories.iter().filter(|(_, d)| *d).count();
    let mut f = vec![
        ("name", t(name)),
        ("project", t(project)),
        ("title", t(&e.title)),
        ("milestone", t(&e.milestone)),
        ("repo", t(&e.repo)),
        ("created_at", Value::Int(e.created_at as i64)),
        ("updated_at", Value::Int(e.updated_at as i64)),
        ("stories_finished", Value::Int(n as i64)),
        ("stories_total", Value::Int(e.stories.len() as i64)),
        ("finished", Value::Bool(n == stories.len())),
        (
            "stories",
            Value::List(stories.into_iter().map(|(s, _)| s).collect()),
        ),
    ];
    f.extend(e.end.as_ref().map(|d| ("end", t(d))));
    object(f)
}

impl<R: anvil_core::Repo> Agents<R> {
    pub(super) async fn epic_action<S: Store>(
        &self,
        name: &str,
        input: &Value,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        match name {
            OPEN => self.epic_open(input, ctx).await,
            LIST => epic_list(&s(input, "epic"), &s(input, "project"), ctx, &self.data()?).await,
            _ => epic_drop(&s(input, "epic"), &s(input, "project"), ctx).await,
        }
    }

    /// RG-ST63-1: validate, then under the launch lock read, check the repository, write once.
    async fn epic_open<S: Store>(
        &self,
        input: &Value,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        let name = s(input, "name");
        valid_name(&name)?;
        let mut epic = Epic::declare(
            &s(input, "title"),
            &s(input, "milestone"),
            &s(input, "repo"),
            &strings(input, "story"),
            ctx.clock.now(),
        )?;
        if !Path::new(&epic.repo).is_dir() {
            return Err(Invalid("repo", "not an existing directory".into()).into());
        }
        let _lock = lock(&self.data()?)?;
        let project = scope::project_of_repo(&scope::Registry(ctx.projects), &epic.repo)?;
        scope::adopt_now(ctx).await?;
        let key = key::scoped(&project, &name);
        let mine = key::unscope(&key).0.map(str::to_string);
        let stored = present(ctx.store.state(CAT, &key).await.map_err(map_store)?);
        let created = stored.is_none();
        if created {
            let n = ctx.store.records(CAT).await.map_err(map_store)?;
            let live = n
                .iter()
                .filter(|(k, st)| {
                    st.status == Status::Present && key::unscope(k).0.map(str::to_string) == mine
                })
                .count();
            if live >= EPICS_MAX {
                return Err(Invalid("name", "at most 50 epics; drop one first".into()).into());
            }
        }
        if let Some(st) = &stored {
            let was = st.text("repo").unwrap_or_default();
            if !same_path(&was, &epic.repo) {
                let why = format!(
                    "epic {name:?} is declared for {was}; only the pilot's drop frees the name"
                );
                return Err(ActionError::refusal("epic_repo_mismatch", why));
            }
            let kept = st.text("created_at").and_then(|v| v.parse().ok());
            epic.created_at = kept.unwrap_or(epic.created_at);
            epic.after = decode_after(st.text("after"));
        }
        let given = strings(input, "after");
        if !given.is_empty() {
            epic.after = parse_after(&given, &epic.stories)?;
        }
        // a kept dependency on a story the new declaration dropped goes with it
        epic.after
            .retain(|(id, _)| epic.stories.iter().any(|s| s.id.eq_ignore_ascii_case(id)));
        let (mut own, mut foreign) = (vec![], vec![]);
        for (n, st) in ctx.store.records(CAT).await.map_err(map_store)? {
            let (prefix, bare) = key::unscope(&n);
            let decoded = Epic::decode(|k| st.text(k)).ok();
            if st.status != Status::Present || n == key {
                continue;
            }
            let into = if prefix.map(str::to_string) == mine {
                &mut own
            } else {
                &mut foreign
            };
            into.extend(decoded.map(|e| (bare.to_string(), e)));
        }
        // a story of the project first; one it does not declare may wait on another project's
        if check_deps(&name, &epic, &own, !given.is_empty()).is_err() {
            own.append(&mut foreign);
            check_deps(&name, &epic, &own, !given.is_empty())?;
        }
        let mut fields = epic.fields();
        if created {
            fields.push(("end", String::new())); // a dropped name keeps its old fields in the store
        }
        fields.push(("project", project));
        let w = record(CAT, &key, fields);
        ctx.store.apply(&w).await.map_err(map_apply)?;
        let next = format!(
            "progress of a story is read from the work item named lower(id) and from {}/.ctdd/stories/<id>/",
            epic.repo
        );
        Ok(object([
            ("name", Value::Str(name)),
            ("created", Value::Bool(created)),
            ("stories", Value::Int(epic.stories.len() as i64)),
            ("repo", Value::Str(epic.repo)),
            ("next", Value::Str(next)),
        ]))
    }
}

/// RG-ST63-2: read only; an undecodable record is listed in `unreadable`. The pilot reads every
/// project (`project` narrows), a session its own (RG-134-3).
pub(super) async fn epic_list<S: Store>(
    only: &str,
    project: &str,
    ctx: &Context<'_, S>,
    data: &Path,
) -> Result<Output, ActionError> {
    let who = scope::caller_project(ctx).await?;
    epics_in(scope::Scope::of(&who), only, project, ctx, data).await
}

/// `epic_list` as `who` reads it.
pub(super) async fn epics_in<S: Store>(
    who: scope::Scope<'_>,
    only: &str,
    project: &str,
    ctx: &Context<'_, S>,
    data: &Path,
) -> Result<Output, ActionError> {
    let view = &ctx.store;
    let reg = scope::Registry(ctx.projects);
    let mut epics = Vec::new();
    let mut unreadable = Vec::new();
    let held = scope::rows(view, &reg, who, CAT).await?;
    for r in held {
        let off =
            (!only.is_empty() && r.name != only) || (!project.is_empty() && r.project != project);
        if off {
            continue;
        }
        let st = r.state;
        match Epic::decode(|k| st.text(k)) {
            Ok(e) => epics.push((e.created_at, r.name, r.project, e)),
            Err(field) => {
                let reason = Value::Str(format!("{field} does not decode"));
                unreadable.push(object([("record", Value::Str(r.name)), ("reason", reason)]));
            }
        }
    }
    epics.sort_by(|a, b| (a.0, &a.1, &a.2).cmp(&(b.0, &b.1, &b.2)));
    let mut by_project: std::collections::BTreeMap<String, (Progress, Option<String>)> =
        Default::default();
    let mut sizes = std::collections::BTreeMap::new();
    for p in epics
        .iter()
        .map(|(.., p, _)| p.clone())
        .collect::<std::collections::BTreeSet<_>>()
    {
        let repos = epics
            .iter()
            .filter(|(.., q, _)| *q == p)
            .map(|(.., e)| &e.repo);
        let scoped = (!p.is_empty()).then_some(p.as_str());
        by_project.insert(
            p.clone(),
            read_progress(repos, view, data, &reg, scoped).await,
        );
        let mut z = Sizes::new();
        for s in epics
            .iter()
            .filter(|(.., q, _)| *q == p)
            .flat_map(|(.., e)| &e.stories)
        {
            let name = s.id.to_lowercase();
            let key = if p.is_empty() {
                name.clone()
            } else {
                key::scoped(&p, &name)
            };
            let cat = super::chantier::CAT;
            let mut st = present(view.state(cat, &key).await.map_err(map_store)?);
            if st.is_none() && scope::ProjectOf::count(&reg) == 1 {
                // the one project holds a legacy record until its first write adopts it
                st = present(view.state(cat, &name).await.map_err(map_store)?);
            }
            if let Some(v) = st.and_then(|st| st.text("size")) {
                z.insert(name, v);
            }
        }
        sizes.insert(p, z);
    }
    let rows = epics
        .iter()
        .map(|(_, n, p, e)| epic_row(n, p, e, &by_project[p].0, &sizes[p]))
        .collect();
    let mut out = vec![
        ("epics", Value::List(rows)),
        ("unreadable", Value::List(unreadable)),
    ];
    let reason = by_project.values().find_map(|(_, r)| r.clone());
    out.extend(reason.map(|r| ("reason", Value::Str(r))));
    Ok(object(out))
}

/// RG-ST63-3.1, 3.4: one reader call over the distinct repos, the first 20 in epic order; the
/// rows by lowercase story name and why some are missing (reader failed, repos beyond 20).
async fn read_progress<'a, S: Store>(
    epic_repos: impl Iterator<Item = &'a String>,
    view: &ModuleStore<'_, S>,
    data: &Path,
    reg: &scope::Registry<'_>,
    project: Option<&str>,
) -> (Progress, Option<String>) {
    let mut repos: Vec<PathBuf> = Vec::new();
    for r in epic_repos {
        let p = PathBuf::from(r);
        if !repos.contains(&p) {
            repos.push(p);
        }
    }
    if repos.is_empty() {
        return (Progress::new(), None);
    }
    let cut = repos.len().saturating_sub(REPOS_MAX);
    repos.truncate(REPOS_MAX);
    let pilot = scope::Scope::Pilot;
    match super::progress::rows(view, data, &repos, reg, pilot, project).await {
        Ok(rows) => {
            let note = (cut > 0)
                .then(|| format!("progress not read for {cut} repositories beyond the first 20"));
            (rows.into_iter().map(|r| (r.key, r.value)).collect(), note)
        }
        Err(e) => (
            Progress::new(),
            Some(format!("progress not read: {}", e.message())),
        ),
    }
}

/// RG-ST63-4: deletes the record only.
async fn epic_drop<S: Store>(
    name: &str,
    project: &str,
    ctx: &Context<'_, S>,
) -> Result<Output, ActionError> {
    let Some((key, _)) = scope::write_target(ctx, CAT, name, project).await? else {
        return Err(ActionError::refusal(
            "epic_unknown",
            format!("no epic {name:?}"),
        ));
    };
    let gone = vec![(CAT.to_string(), key, Change::Delete)];
    ctx.store.apply(&gone).await.map_err(map_apply)?;
    Ok(object([
        ("epic", Value::Str(name.into())),
        ("dropped", Value::Bool(true)),
    ]))
}

#[cfg(test)]
#[path = "agents_epic_tests.rs"]
mod tests;
