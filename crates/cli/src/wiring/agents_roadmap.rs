//! `agents.roadmap.left` (ST-86 PR 1, RG-86-1 to 3): what is left, by repository, milestone, epic
//! and story. A pure view of the `agents.epic.list` answer; nothing is stored, no prose is parsed.
//! Grouping is by repository: a module cannot read the foundation's projects (the interface maps
//! repositories to projects, as `roadmap.ts` does).

use std::collections::BTreeMap;

use super::dates::Dates;
use super::epic::epic_list;
use super::*;

pub const LEFT: &str = "agents.roadmap.left";

fn with_counts(mut own: Vec<Property>) -> Schema {
    own.extend(
        ["stories_left", "tasks_left", "gestures_waiting"].map(|k| prop(k, "Count.", true, int())),
    );
    Schema::Object(own)
}

pub fn descriptors() -> Vec<ActionDescriptor> {
    let story = Schema::Object(vec![
        word("id", "Story id.", true),
        word("title", "Story title.", true),
        word("state", "left, no_progress or unreadable.", true),
        prop(
            "steps",
            "Steps not over: in progress, to validate, not started, unknown or deferred.",
            true,
            list(Schema::Object(vec![
                word("name", "Step.", true),
                word(
                    "state",
                    "in_progress, not_started, to_validate, unknown or deferred.",
                    true,
                ),
            ])),
        ),
        prop(
            "tasks",
            "Tasks neither done nor abandoned.",
            true,
            list(Schema::Object(vec![
                word("id", "Task.", true),
                word("status", "todo, in_progress or blocked.", true),
                word("note", "Note.", true),
            ])),
        ),
        prop(
            "gestures",
            "What waits for the pilot.",
            true,
            list(Schema::Object(vec![word("label", "Plain words.", true)])),
        ),
    ]);
    let epic = with_counts(vec![
        word("name", "Epic name.", true),
        word("title", "Epic title.", true),
        word("end", "End day, absent when none.", false),
        prop(
            "after_target",
            "End after the milestone target; present with an end and a target.",
            false,
            Schema::Boolean,
        ),
        prop(
            "overdue",
            "End before today (local day); present with an end.",
            false,
            Schema::Boolean,
        ),
        prop("stories", "Stories left.", true, list(story)),
    ]);
    let milestone = with_counts(vec![
        word("milestone", "Milestone.", true),
        prop("done", "No story left.", true, Schema::Boolean),
        word("target", "Target day, absent when none.", false),
        prop("epics", "Epics with a story left.", true, list(epic)),
    ]);
    let block = with_counts(vec![
        word("repo", "Repository of the epics.", true),
        prop("milestones", "Milestones.", true, list(milestone)),
    ]);
    vec![action(
        LEFT,
        "What is left: per repository, milestone, epic, story; steps, tasks, gestures waiting.",
        vec![
            word("repo", "Only this repository.", false),
            word("milestone", "Only this milestone.", false),
        ],
        vec![
            prop("blocks", "By repository, in epic order.", true, list(block)),
            prop("totals", "Sum of the blocks.", true, with_counts(vec![])),
            word("text", "Plain-words digest.", true),
            word("reason", "Why some progress is missing.", false),
        ],
    )]
}

type Obj<'a> = &'a BTreeMap<String, Value>;

fn obj(v: &Value) -> Obj<'_> {
    static EMPTY: BTreeMap<String, Value> = BTreeMap::new();
    match v {
        Value::Object(o) => o,
        _ => &EMPTY,
    }
}

fn txt(o: Obj, k: &str) -> String {
    match o.get(k) {
        Some(Value::Str(s)) => s.clone(),
        _ => String::new(),
    }
}

fn items<'a>(o: Obj<'a>, k: &str) -> &'a [Value] {
    match o.get(k) {
        Some(Value::List(l)) => l,
        _ => &[],
    }
}

fn t(s: &str) -> Value {
    Value::Str(s.into())
}

#[derive(Default, Clone, Copy)]
struct Count {
    stories: usize,
    tasks: usize,
    gestures: usize,
}

impl Count {
    fn add(&mut self, o: Count) {
        self.stories += o.stories;
        self.tasks += o.tasks;
        self.gestures += o.gestures;
    }

    fn fields(self) -> [(&'static str, Value); 3] {
        let n = |v: usize| Value::Int(v as i64);
        [
            ("stories_left", n(self.stories)),
            ("tasks_left", n(self.tasks)),
            ("gestures_waiting", n(self.gestures)),
        ]
    }
}

/// One story left: its value, its count and the words of its steps for the digest.
struct Left {
    value: Value,
    count: Count,
    id: String,
    steps: String,
}

/// Progress step state, its id in the answer, its words.
const STEP_STATES: [(&str, &str, &str); 5] = [
    ("in_progress", "in_progress", "in progress"),
    ("to_validate", "to_validate", "to validate"),
    ("closed", "not_started", "not started"),
    ("unknown", "unknown", "status unknown"),
    ("deferred", "deferred", "deferred"),
];

/// `None` when the story is finished and no task is open. `row` is a declared story of `agents.epic.list`.
fn story_left(row: Obj) -> Option<Left> {
    let finished = matches!(row.get("finished"), Some(Value::Bool(true)));
    let p = row.get("progress").map(obj);
    let state = match p {
        None => "no_progress",
        Some(p) if matches!(p.get("unreadable"), Some(Value::Bool(true))) => "unreadable",
        Some(_) => "left",
    };
    let (mut steps, mut tasks, mut gestures, mut words) = (vec![], vec![], vec![], vec![]);
    for s in p.iter().flat_map(|p| items(p, "steps")).map(obj) {
        let (name, st) = (txt(s, "name"), txt(s, "state"));
        let Some((_, id, word)) = STEP_STATES.iter().find(|(raw, ..)| *raw == st) else {
            continue;
        };
        if st == "to_validate" {
            gestures.push(object([(
                "label",
                Value::Str(format!("validate the {name}")),
            )]));
        }
        words.push(format!("{name} {word}"));
        steps.push(object([("name", t(&name)), ("state", t(id))]));
    }
    for k in p.iter().flat_map(|p| items(p, "tasks")).map(obj) {
        if !matches!(txt(k, "status").as_str(), "done" | "abandoned") {
            let (i, st, note) = (txt(k, "id"), txt(k, "status"), txt(k, "note"));
            tasks.push(object([
                ("id", t(&i)),
                ("status", t(&st)),
                ("note", t(&note)),
            ]));
        }
    }
    if finished && tasks.is_empty() {
        return None;
    }
    if p.is_some_and(|p| !txt(p, "decision").is_empty()) {
        gestures.push(object([("label", t("answer the open decision"))]));
    }
    let steps_text = match state {
        "no_progress" => "not started, no progress yet".to_string(),
        "unreadable" => "progress cannot be read".to_string(),
        _ if finished => "every step is over but tasks are open".to_string(),
        _ => words.join(", "),
    };
    let count = Count {
        stories: 1,
        tasks: tasks.len(),
        gestures: gestures.len(),
    };
    let id = txt(row, "id");
    let value = object([
        ("id", t(&id)),
        ("title", t(&txt(row, "title"))),
        ("state", t(state)),
        ("steps", Value::List(steps)),
        ("tasks", Value::List(tasks)),
        ("gestures", Value::List(gestures)),
    ]);
    Some(Left {
        value,
        count,
        id,
        steps: steps_text,
    })
}

fn plural(k: usize, one: &str, many: &str) -> String {
    format!("{k} {}", if k == 1 { one } else { many })
}

/// `Cockpit: 1 story left (ST-52): code in progress; 2 tasks left; 0 gestures waiting for you.`
fn digest(name: &str, c: Count, left: &[Left]) -> String {
    if left.is_empty() {
        return format!("{name}: done.");
    }
    let ids: Vec<&str> = left.iter().map(|l| l.id.as_str()).collect();
    let steps = match left {
        [one] => one.steps.clone(),
        _ => left
            .iter()
            .map(|l| format!("{} {}", l.id, l.steps))
            .collect::<Vec<_>>()
            .join(" / "),
    };
    format!(
        "{name}: {} left ({}): {steps}; {} left; {} waiting for you.",
        plural(c.stories, "story", "stories"),
        ids.join(", "),
        plural(c.tasks, "task", "tasks"),
        plural(c.gestures, "gesture", "gestures"),
    )
}

struct Milestone {
    name: String,
    target: Option<String>,
    count: Count,
    left: Vec<Left>,
    epics: Vec<Value>,
    ends: Vec<EpicEnd>,
}

/// An epic end, for the digest.
struct EpicEnd {
    end: String,
    late: bool,
    over: bool,
    target: Option<String>,
}

struct Block {
    repo: String,
    milestones: Vec<Milestone>,
}

/// RG-86-1, RG-86-2, RG-102-2: what is not finished, from the `agents.epic.list` answer, in epic
/// order; `today` is the local day `YYYY-MM-DD`.
/// `Err` is a refusal id and the unknown filter value (a repo or milestone no epic carries).
pub(super) fn remaining(
    list: &Value,
    repo: &str,
    milestone: &str,
    dates: &Dates,
    today: &str,
) -> Result<Value, (&'static str, String)> {
    let mut blocks: Vec<Block> = Vec::new();
    for e in items(obj(list), "epics").iter().map(obj) {
        let (r, m) = (txt(e, "repo"), txt(e, "milestone"));
        let p = txt(e, "project");
        let dated = if p.is_empty() {
            m.clone()
        } else {
            anvil_agents::key::scoped(&p, &m)
        };
        if (!repo.is_empty() && r != repo) || (!milestone.is_empty() && m != milestone) {
            continue;
        }
        let bi = blocks.iter().position(|b| b.repo == r).unwrap_or_else(|| {
            blocks.push(Block {
                repo: r,
                milestones: vec![],
            });
            blocks.len() - 1
        });
        let ms = &mut blocks[bi].milestones;
        let mi = ms.iter().position(|x| x.name == m).unwrap_or_else(|| {
            ms.push(Milestone {
                target: dates.targets.get(&dated).cloned(),
                name: m,
                count: Count::default(),
                left: vec![],
                epics: vec![],
                ends: vec![],
            });
            ms.len() - 1
        });
        let (mut count, mut stories) = (Count::default(), vec![]);
        for l in items(e, "stories")
            .iter()
            .filter_map(|s| story_left(obj(s)))
        {
            count.add(l.count);
            stories.push(l);
        }
        if stories.is_empty() {
            continue;
        }
        let mut f = vec![
            ("name", t(&txt(e, "name"))),
            ("title", t(&txt(e, "title"))),
            (
                "stories",
                Value::List(stories.iter().map(|l| l.value.clone()).collect()),
            ),
        ];
        f.extend(count.fields());
        let end = Some(txt(e, "end")).filter(|d| !d.is_empty());
        if let Some(d) = &end {
            f.push(("end", t(d)));
            let late = ms[mi].target.as_ref().is_some_and(|g| d > g);
            let over = d.as_str() < today;
            f.push(("overdue", Value::Bool(over)));
            if ms[mi].target.is_some() {
                f.push(("after_target", Value::Bool(late)));
            }
            let target = ms[mi].target.clone();
            ms[mi].ends.push(EpicEnd {
                end: d.clone(),
                late,
                over,
                target,
            });
        }
        ms[mi].epics.push(object(f));
        ms[mi].count.add(count);
        ms[mi].left.extend(stories);
    }
    if blocks.is_empty() {
        if !repo.is_empty()
            && !items(obj(list), "epics")
                .iter()
                .any(|e| txt(obj(e), "repo") == repo)
        {
            return Err(("repo_unknown", repo.to_string()));
        }
        if !milestone.is_empty() {
            return Err(("milestone_unknown", milestone.to_string()));
        }
    }
    let (mut totals, mut lines, mut out) = (Count::default(), vec![], vec![]);
    for mut b in blocks {
        let (mut c, mut rows) = (Count::default(), vec![]);
        // dated first, by day; stable, so declaration order breaks ties
        b.milestones
            .sort_by(|x, y| (x.target.is_none(), &x.target).cmp(&(y.target.is_none(), &y.target)));
        for m in b.milestones {
            c.add(m.count);
            let mut line = digest(&m.name, m.count, &m.left);
            let mut f = vec![
                ("milestone", t(&m.name)),
                ("done", Value::Bool(m.left.is_empty())),
                ("epics", Value::List(m.epics)),
            ];
            if let Some(d) = &m.target {
                line += &format!(" Target {d}.");
                f.push(("target", t(d)));
            }
            for e in &m.ends {
                line += &format!(" Ends {}.", e.end);
                if let (true, Some(g)) = (e.late, &e.target) {
                    line += &format!(" After the milestone target {g}.");
                }
                if e.over {
                    line += " Overdue.";
                }
            }
            lines.push(line);
            f.extend(m.count.fields());
            rows.push(object(f));
        }
        totals.add(c);
        let mut f = vec![("repo", t(&b.repo)), ("milestones", Value::List(rows))];
        f.extend(c.fields());
        out.push(object(f));
    }
    if lines.is_empty() {
        lines.push("No epic declared.".into());
    }
    Ok(object([
        ("blocks", Value::List(out)),
        ("totals", object(totals.fields())),
        ("text", Value::Str(lines.join("\n"))),
    ]))
}

impl<R: anvil_core::Repo> Agents<R> {
    pub(super) async fn roadmap_left<S: Store>(
        &self,
        input: &Value,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        let listed = epic_list("", "", ctx, &self.data()?).await?;
        let (repo, milestone) = (s(input, "repo"), s(input, "milestone"));
        let dates = super::dates::read(&ctx.store).await?;
        let Value::Object(mut out) = remaining(
            &listed,
            &repo,
            &milestone,
            &dates,
            &anvil_plan::today(ctx.clock),
        )
        .map_err(|(id, v)| ActionError::refusal(id, format!("no epic matches {v:?}")))?
        else {
            unreachable!("an object")
        };
        let unread =
            (dates.unread > 0).then(|| format!("dates not read for {} records", dates.unread));
        let reasons: Vec<String> = Some(txt(obj(&listed), "reason"))
            .filter(|r| !r.is_empty())
            .into_iter()
            .chain(unread)
            .collect();
        if !reasons.is_empty() {
            out.insert("reason".into(), Value::Str(reasons.join("; ")));
        }
        Ok(Value::Object(out))
    }
}

#[cfg(test)]
#[path = "agents_roadmap_tests.rs"]
mod tests;
