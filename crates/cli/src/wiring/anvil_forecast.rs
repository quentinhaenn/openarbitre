//! Foundation `anvil.roadmap.forecast` (ST-86 PR 3): when what is left ends, per environment pool.
//! Gathers the module reads and the projects, then hands plain numbers to `anvil_agents::forecast`.
//! Rules: `.ctdd/stories/ST-86/02_specs_pr3.md`.

use std::collections::BTreeMap;

use anvil_agents::cycle::Size;
use anvil_agents::forecast::{self as fc, Estimate, Pool, Verdict};
use anvil_core::{ActionDescriptor, ActionError, Schema, Value};
use anvil_memory::membership::Request;
use anvil_memory::ops;
use anvil_plan::block::{self, Recurring};
use jiff::civil::{Date, Weekday};

use super::item_project::{Fact, resolve};
use super::memory::same_dir;
use super::{Env, action, enabled, list, object, prop, string, text};
use crate::dispatch::DispatchError;
use crate::store::wait;
// The unit tests (`use super::*`) reach these through this module.
#[cfg(test)]
use {crate::store::block_on, anvil_core::ModuleStore};

pub const NAME: &str = "anvil.roadmap.forecast";

const ENVIRONMENTS: [&str; 2] = ["employer", "personal"];
const WEEK: [&str; 7] = ["mon", "tue", "wed", "thu", "fri", "sat", "sun"];

fn word(name: &str, description: &str, required: bool) -> anvil_core::Property {
    prop(name, description, required, string(None))
}

fn int(name: &str, description: &str, required: bool) -> anvil_core::Property {
    let schema = Schema::Integer {
        minimum: None,
        maximum: None,
    };
    prop(name, description, required, schema)
}

fn strings(name: &str, description: &str) -> anvil_core::Property {
    prop(name, description, true, list(string(None)))
}

pub fn descriptors() -> Vec<ActionDescriptor> {
    let milestone = Schema::Object(vec![
        word("milestone", "Milestone.", true),
        word("repo", "Repository of the milestone's epics.", true),
        word("target", "Target day, absent when none.", false),
        word(
            "finish",
            "Forecast end day, absent when not forecast.",
            false,
        ),
        word("verdict", "ahead, on_time, late or none (no target).", true),
        int(
            "slack_days",
            "Working days between forecast and target; negative is late.",
            false,
        ),
        word("alert", "milestone_late, absent when not late.", false),
        word(
            "blocking_story",
            "First unfinished story ahead of the milestone's last one.",
            false,
        ),
        int(
            "short_minutes",
            "Work the capacity before the target cannot do.",
            false,
        ),
        word("estimate", "plan or learned (n samples).", true),
        strings("environments", "Environments of its stories."),
        strings(
            "flags",
            "environment unset, no capacity, beyond horizon, size assumed M.",
        ),
        word(
            "line",
            "At this pace: around 22 Dec (...), absent when not forecast.",
            false,
        ),
    ]);
    let epic = Schema::Object(vec![
        word("name", "Epic.", true),
        word(
            "start",
            "Forecast first day, absent when not forecast.",
            false,
        ),
        word(
            "finish",
            "Forecast end day, absent when not forecast.",
            false,
        ),
        word("end", "End day, absent when none.", false),
        word("alert", "end_late, absent otherwise.", false),
        int(
            "slack_days",
            "Working days between forecast and end; negative is late.",
            false,
        ),
    ]);
    let story = Schema::Object(vec![
        word("id", "Story.", true),
        word("epic", "Epic.", true),
        word("size", "S, M or L (M when none was given).", true),
        int("minutes", "Minutes still to spend.", true),
        word(
            "start",
            "Forecast first day, absent when not forecast.",
            false,
        ),
        word(
            "finish",
            "Forecast end day, absent when not forecast.",
            false,
        ),
        prop(
            "critical",
            "On the critical path (longest dependency chain by minutes) of its milestone.",
            true,
            Schema::Boolean,
        ),
        prop(
            "after",
            "Stories left it waits for.",
            true,
            list(string(None)),
        ),
    ]);
    let finished = Schema::Object(vec![
        word("id", "Story.", true),
        word("epic", "Epic.", true),
        word(
            "start",
            "Day of its first started task, absent when unknown.",
            false,
        ),
        word(
            "finish",
            "Day of its last done task, absent when unknown.",
            false,
        ),
    ]);
    vec![action(
        NAME,
        "When what is left ends at this pace: per milestone and epic, one pool per environment.",
        vec![
            word("repo", "Only this repository.", false),
            word("milestone", "Only this milestone.", false),
        ],
        vec![
            prop(
                "milestones",
                "By target, undated last.",
                true,
                list(milestone),
            ),
            prop("epics", "Epics with a story left.", true, list(epic)),
            prop("stories", "Stories left, in pool order.", true, list(story)),
            prop(
                "finished",
                "Finished stories of the same epics.",
                true,
                list(finished),
            ),
            strings("assumptions", "What the dates assume."),
            word("text", "Plain-words digest, ordered by target.", true),
            word("reason", "Why there is no forecast.", false),
        ],
    )]
}

fn field<'a>(v: &'a Value, k: &str) -> Option<&'a Value> {
    match v {
        Value::Object(o) => o.get(k),
        _ => None,
    }
}

fn txt<'a>(v: &'a Value, k: &str) -> &'a str {
    match field(v, k) {
        Some(Value::Str(s)) => s,
        _ => "",
    }
}

fn rows<'a>(v: &'a Value, k: &str) -> &'a [Value] {
    match field(v, k) {
        Some(Value::List(l)) => l,
        _ => &[],
    }
}

fn num(v: &Value, k: &str) -> i64 {
    match field(v, k) {
        Some(Value::Int(n)) => *n,
        _ => 0,
    }
}

fn s(x: &str) -> Value {
    Value::Str(x.into())
}

fn strs(x: impl IntoIterator<Item = String>) -> Value {
    Value::List(x.into_iter().map(Value::Str).collect())
}

/// Runs a module action as the caller does (`call.rs`).
fn call(env: &Env<'_>, name: &str, input: Value) -> Result<Value, ActionError> {
    env.dispatcher()
        .call(&env.principal, name, input)
        .map_err(DispatchError::into_action_error)
}

fn day_of(today: Date, d: i64) -> Date {
    today
        .checked_add(jiff::Span::new().days(d))
        .unwrap_or(Date::MAX)
}

/// Day index of `date` from today; negative in the past.
fn index_of(today: Date, date: &str) -> Option<i64> {
    let d: Date = date.parse().ok()?;
    Some(i64::from(today.until(d).ok()?.get_days()))
}

fn minutes_between(from: &str, to: &str) -> Option<f64> {
    let t = |x: &str| {
        x.parse::<jiff::Timestamp>()
            .ok()
            .map(|t| t.as_millisecond())
    };
    Some((t(to)? - t(from)?) as f64 / 60_000.0)
}

/// The size word of a story row and whether it was the pilot's.
fn size_of(story: &Value) -> (Size, &'static str, bool) {
    match txt(story, "size") {
        "S" => (Size::S, "S", true),
        "L" => (Size::L, "L", true),
        "M" => (Size::M, "M", true),
        _ => (Size::M, "M", false),
    }
}

/// A story still to do, with what the schedule says of it.
struct Open {
    epic: usize,
    id: String,
    size: &'static str,
    assumed: bool,
    milestone: String,
    repo: String,
    env: String,
    project: usize,
    estimate: Estimate,
    minutes: f64,
    /// Position in its pool, and the day it ends; `None` when not placed or not ended in time.
    pos: Option<usize>,
    start: Option<usize>,
    finish: Option<usize>,
    /// Ids it waits for as declared, then the stories left in its own environment (indexes).
    wants: Vec<String>,
    deps: Vec<usize>,
    cross: bool,
    critical: bool,
}

/// A milestone is told by its repository and its name.
type Key = (String, String);

impl Open {
    fn key(&self) -> Key {
        (self.repo.clone(), self.milestone.clone())
    }
}

/// Open steps and all steps of a progress row; a deferred step is in neither, and a story with
/// only deferred steps has nothing left (ST-233).
fn steps(story: &Value) -> (usize, usize) {
    let all = field(story, "progress").map_or(&[][..], |p| rows(p, "steps"));
    let states = || all.iter().map(|st| txt(st, "state"));
    let open = states()
        .filter(|s| crate::modules::agents::open_step(s))
        .count();
    let kept = states().filter(|s| *s != "deferred").count();
    (open, if kept == 0 { all.len() } else { kept })
}

fn zone(story: &Value) -> &str {
    field(story, "progress").map_or("", |p| txt(p, "kind"))
}

fn is_finished(story: &Value) -> bool {
    matches!(field(story, "finished"), Some(Value::Bool(true)))
}

/// Measured minutes of a finished story: its last `done` time minus its first `started`.
fn span(story: &Value) -> Option<f64> {
    let tasks = rows(field(story, "progress")?, "tasks");
    let started = tasks
        .iter()
        .map(|t| txt(t, "started"))
        .filter(|t| !t.is_empty());
    let done = tasks
        .iter()
        .filter(|t| txt(t, "status") == "done")
        .map(|t| txt(t, "at"));
    minutes_between(started.min()?, done.max()?)
}

/// Measured minutes of the finished stories the pilot sized, by zone and size.
type Spans = BTreeMap<(String, &'static str), Vec<f64>>;

fn samples(epics: &[Value]) -> Spans {
    let mut spans = Spans::new();
    for st in epics.iter().flat_map(|e| rows(e, "stories")) {
        let (_, word, given) = size_of(st);
        if given && is_finished(st) {
            spans
                .entry((zone(st).into(), word))
                .or_default()
                .extend(span(st));
        }
    }
    spans
}

type Projects = [anvil_memory::record::Project];

/// Environment (`unassigned` when unknown) and project position of a repository (ST-101 rule).
fn owner(repo: &str, projects: &Projects) -> (String, usize) {
    let fact = Fact {
        id: repo.into(),
        stored: None,
        gesture: Some(Request {
            id: repo.into(),
            verified: false,
            session_repo: None,
            declared_repo: repo.into(),
        }),
    };
    let row = resolve(&[fact], projects, &same_dir).remove(0);
    let place = projects.iter().position(|p| p.name == row.project);
    let env = if ENVIRONMENTS.contains(&row.environment.as_str()) {
        row.environment
    } else {
        "unassigned".into()
    };
    (env, place.unwrap_or(usize::MAX))
}

fn open_stories(epics: &[Value], projects: &Projects, spans: &Spans) -> Vec<Open> {
    let mut out = vec![];
    for (epic, e) in epics.iter().enumerate() {
        let (env, project) = owner(txt(e, "repo"), projects);
        for st in rows(e, "stories").iter().filter(|st| !is_finished(st)) {
            let (size, word, given) = size_of(st);
            let known = spans.get(&(zone(st).to_string(), word));
            let (minutes, estimate) = fc::estimate(size, known.map_or(&[][..], |v| v));
            let (open, all) = steps(st);
            out.push(Open {
                epic,
                id: txt(st, "id").into(),
                size: word,
                assumed: !given,
                milestone: txt(e, "milestone").into(),
                repo: txt(e, "repo").into(),
                env: env.clone(),
                project,
                estimate,
                minutes: fc::remaining(minutes, open, all),
                pos: None,
                start: None,
                finish: None,
                wants: rows(st, "after")
                    .iter()
                    .filter_map(|v| match v {
                        Value::Str(x) => Some(x.to_lowercase()),
                        _ => None,
                    })
                    .collect(),
                deps: vec![],
                cross: false,
                critical: false,
            });
        }
    }
    out
}

/// Resolves each story's declared ids to stories left of its own environment (a finished, unknown
/// or ambiguous id is dropped; another environment is flagged). A cycle drops every dependency
/// and is named in the return.
fn link(open: &mut [Open]) -> Option<String> {
    let found = |id: &str, open: &[Open]| -> Vec<usize> {
        (0..open.len())
            .filter(|&j| open[j].id.to_lowercase() == id)
            .collect()
    };
    for i in 0..open.len() {
        for w in open[i].wants.clone() {
            if let [j] = found(&w, open)[..] {
                if open[j].env == open[i].env {
                    open[i].deps.push(j);
                } else {
                    open[i].cross = true;
                }
            }
        }
    }
    let deps: Vec<Vec<usize>> = open.iter().map(|o| o.deps.clone()).collect();
    let cycle = fc::find_cycle(&deps)?;
    let ids: Vec<&str> = cycle.iter().map(|&i| open[i].id.as_str()).collect();
    let note = format!(
        "dependencies ignored, they form a cycle: {}",
        ids.join(" -> ")
    );
    open.iter_mut().for_each(|o| o.deps.clear());
    Some(note)
}

/// Marks the critical path (longest dependency chain by minutes) of each milestone.
fn mark_critical(open: &mut [Open]) {
    let minutes: Vec<f64> = open.iter().map(|o| o.minutes).collect();
    let deps: Vec<Vec<usize>> = open.iter().map(|o| o.deps.clone()).collect();
    let mut seen: Vec<Key> = vec![];
    for i in 0..open.len() {
        if seen.contains(&open[i].key()) {
            continue;
        }
        seen.push(open[i].key());
        let members: Vec<usize> = (0..open.len())
            .filter(|&j| open[j].key() == open[i].key())
            .collect();
        for j in fc::critical_chain(&minutes, &deps, &members) {
            open[j].critical = true;
        }
    }
}

/// Net weekday minutes of one environment: its capacity less the recurring blocks (`dayplan.rs`).
fn week_of(
    env: &Env<'_>,
    environment: &str,
    blocks: &[Recurring],
) -> Result<[f64; 7], ActionError> {
    let shown = call(
        env,
        "plan.capacity.show",
        object([("environment", s(environment))]),
    )?;
    let own: Vec<Recurring> = (blocks.iter())
        .filter(|b| b.environment == environment)
        .cloned()
        .collect();
    let mut week = [0.0; 7];
    for (i, (w, slot)) in WEEK.iter().zip(&mut week).enumerate() {
        let cap = u32::try_from(num(&shown, w)).unwrap_or(0);
        let day = Weekday::from_monday_zero_offset(i as i8).unwrap_or(Weekday::Monday);
        *slot = f64::from(cap - block::taken(&own, day, cap));
    }
    Ok(week)
}

fn blocks_of(env: &Env<'_>) -> Result<Vec<Recurring>, ActionError> {
    let listed = call(env, "plan.block.list", object([]))?;
    let one = |b: &Value| {
        Some(Recurring {
            title: String::new(),
            minutes: u32::try_from(num(b, "minutes")).ok()?,
            days: block::parse_days(txt(b, "days"))?,
            environment: txt(b, "environment").into(),
        })
    };
    Ok(rows(&listed, "blocks").iter().filter_map(one).collect())
}

fn empty(reason: &str) -> Value {
    object([
        ("milestones", Value::List(vec![])),
        ("epics", Value::List(vec![])),
        ("stories", Value::List(vec![])),
        ("finished", Value::List(vec![])),
        ("assumptions", Value::List(vec![])),
        ("text", s("")),
        ("reason", s(reason)),
    ])
}

/// Minute of the local day now.
fn minute_of_day(env: &Env<'_>) -> u32 {
    let now = i64::try_from(env.clock.now()).unwrap_or(0);
    let z = jiff::Timestamp::from_millisecond(now)
        .unwrap_or(jiff::Timestamp::UNIX_EPOCH)
        .to_zoned(env.clock.timezone());
    (i32::from(z.hour()) * 60 + i32::from(z.minute())) as u32
}

/// One pool per environment with a story: what it offers and its stories, in order.
type Pools = BTreeMap<&'static str, (Pool, Vec<usize>)>;

fn no_capacity(pool: &Pool) -> bool {
    pool.week.iter().sum::<f64>() == 0.0
}

type Targets = BTreeMap<Key, String>;

/// Sets `pos` and `finish` of every story of employer and personal; `unassigned` stays unplaced.
fn schedule(
    env: &Env<'_>,
    open: &mut [Open],
    targets: &Targets,
    weekday0: usize,
) -> Result<Pools, ActionError> {
    let (blocks, share) = (blocks_of(env)?, fc::day0_share(minute_of_day(env)));
    let mut order: Vec<usize> = (0..open.len()).collect();
    order.sort_by_key(|&i| {
        let t = targets.get(&open[i].key());
        (t.is_none(), t.cloned(), open[i].project, open[i].epic, i)
    });
    let mut pools = Pools::new();
    for environment in ENVIRONMENTS {
        let members: Vec<usize> = order
            .iter()
            .copied()
            .filter(|&i| open[i].env == environment)
            .collect();
        if members.is_empty() {
            continue;
        }
        let week = week_of(env, environment, &blocks)?;
        let pool = Pool {
            week,
            weekday0,
            day0_share: share,
        };
        let deps: Vec<Vec<usize>> = open.iter().map(|o| o.deps.clone()).collect();
        let members = fc::place(&members, &deps);
        let minutes: Vec<f64> = members.iter().map(|&i| open[i].minutes).collect();
        for (pos, (&i, f)) in members
            .iter()
            .zip(fc::spans(&minutes, &pool, fc::HORIZON))
            .enumerate()
        {
            open[i].pos = Some(pos);
            (open[i].start, open[i].finish) = (f.map(|x| x.0), f.map(|x| x.1));
        }
        pools.insert(environment, (pool, members));
    }
    Ok(pools)
}

fn flag(flags: &mut Vec<String>, f: &str) {
    if !flags.iter().any(|x| x == f) {
        flags.push(f.into());
    }
}

/// One milestone's running totals.
#[derive(Default)]
struct Mile {
    finish: Option<usize>,
    environments: Vec<String>,
    flags: Vec<String>,
    learned: Option<usize>,
    plan: bool,
    /// Per environment: the position in its pool of the milestone's last story.
    last: BTreeMap<String, usize>,
}

impl Mile {
    fn add(&mut self, o: &Open, pools: &Pools) {
        if !self.environments.contains(&o.env) {
            self.environments.push(o.env.clone());
        }
        if o.assumed {
            flag(&mut self.flags, "size assumed M");
        }
        if o.cross {
            flag(&mut self.flags, "cross-environment dependency ignored");
        }
        match o.estimate {
            Estimate::Plan => self.plan = true,
            Estimate::Learned(n) => self.learned = Some(self.learned.map_or(n, |k| k.min(n))),
        }
        let Some(pos) = o.pos else {
            return flag(&mut self.flags, "environment unset");
        };
        let last = self.last.entry(o.env.clone()).or_insert(pos);
        *last = (*last).max(pos);
        match o.finish {
            Some(d) => self.finish = Some(self.finish.map_or(d, |x| x.max(d))),
            None if no_capacity(&pools[o.env.as_str()].0) => flag(&mut self.flags, "no capacity"),
            None => flag(&mut self.flags, "beyond horizon"),
        }
    }

    fn stuck(&self) -> bool {
        self.flags
            .iter()
            .any(|x| x == "no capacity" || x == "beyond horizon")
    }

    /// Learned only when every story is: with the smallest n.
    fn learned(&self) -> Option<usize> {
        self.learned.filter(|_| !self.plan)
    }
}

/// Date arithmetic and facts shared by the shaping functions.
struct Calc<'a> {
    today: Date,
    weekday0: usize,
    open: &'a [Open],
    pools: &'a Pools,
    note: Option<String>,
}

type Fields = Vec<(&'static str, Value)>;

impl Calc<'_> {
    fn date(&self, d: usize) -> Date {
        day_of(self.today, d as i64)
    }

    /// The first story of the pool that ends the milestone last, when it is not that very story.
    fn blocking(&self, m: &Mile) -> Option<String> {
        let ends = |e: &String, p: usize| self.open[self.pools[e.as_str()].1[p]].finish;
        let (env, pos) = m.last.iter().max_by_key(|(e, p)| {
            let f = ends(e, **p);
            (f.is_none(), f)
        })?;
        (*pos > 0).then(|| self.open[self.pools[env.as_str()].1[0]].id.clone())
    }

    /// Minutes of work ahead of the milestone's last stories that the pools cannot do before `target`.
    fn short(&self, m: &Mile, target: i64) -> f64 {
        let one = |(e, p): (&String, &usize)| {
            let (pool, members) = &self.pools[e.as_str()];
            let work: f64 = members[..=*p].iter().map(|&i| self.open[i].minutes).sum();
            fc::short_minutes(work, pool, target)
        };
        m.last.iter().map(one).sum()
    }

    /// Fields and digest lines of a milestone.
    fn milestone(&self, (repo, name): &Key, target: &str, m: &Mile) -> (Value, Vec<String>) {
        let learned = m.learned();
        let estimate = learned.map_or("plan".to_string(), |n| format!("learned ({n} samples)"));
        let mut f: Fields = vec![
            ("milestone", s(name)),
            ("repo", s(repo)),
            ("environments", strs(m.environments.clone())),
            ("flags", strs(m.flags.clone())),
            ("estimate", s(&estimate)),
        ];
        let tidx = index_of(self.today, target);
        let stuck = m.stuck();
        let slack = m
            .finish
            .zip(tidx)
            .filter(|_| !stuck)
            .map(|(d, t)| fc::working_slack(d as i64, t, self.weekday0));
        let late =
            (stuck && tidx.is_some()) || slack.is_some_and(|k| fc::verdict(k) == Verdict::Late);
        let verdict = if late {
            Some(Verdict::Late)
        } else {
            slack.map(fc::verdict)
        };
        f.push(("verdict", s(verdict.map_or("none", Verdict::as_str))));
        f.extend((!target.is_empty()).then(|| ("target", s(target))));
        f.extend(slack.map(|k| ("slack_days", Value::Int(k))));
        let mut lines = vec![];
        if let (Some(d), false) = (m.finish, stuck) {
            let date = self.date(d);
            let pace = fc::pace_line(date.month() as u8, date.day() as u8, learned.is_some());
            f.push(("finish", s(&date.to_string())));
            f.push(("line", s(&pace)));
            lines.push(format!("{name}: {pace}"));
        }
        if late {
            lines.push(self.late(name, target, m, slack, tidx, &mut f));
        } else if let Some(k) = slack.filter(|k| *k >= 2) {
            lines.push(format!("{name}: ahead by {k} days."));
        }
        (object(f), lines)
    }

    /// The alert fields of a late milestone, and its digest line.
    fn late(
        &self,
        name: &str,
        target: &str,
        m: &Mile,
        slack: Option<i64>,
        tidx: Option<i64>,
        f: &mut Fields,
    ) -> String {
        f.push(("alert", s("milestone_late")));
        let blocking = self.blocking(m);
        f.extend(blocking.as_ref().map(|b| ("blocking_story", s(b))));
        let short = self.short(m, tidx.unwrap_or(-1));
        if short > 0.0 {
            f.push(("short_minutes", Value::Int(short.round() as i64)));
        }
        match slack {
            Some(k) => fc::late_digest(name, k, blocking.as_deref(), short, target),
            None => format!("{name} cannot end within the horizon at this capacity."),
        }
    }

    /// Fields of an epic with a story left, and its digest line when it ends after its `end`.
    fn epic(&self, e: &Value, mine: &[&Open]) -> (Value, Option<String>) {
        let ends: Option<Vec<usize>> = mine.iter().map(|o| o.finish).collect();
        let last = ends
            .and_then(|v| v.into_iter().max())
            .filter(|_| mine.iter().all(|o| o.pos.is_some()));
        let mut f: Fields = vec![("name", s(txt(e, "name")))];
        let first = mine.iter().filter_map(|o| o.start).min();
        f.extend(first.map(|d| ("start", s(&self.date(d).to_string()))));
        f.extend(last.map(|d| ("finish", s(&self.date(d).to_string()))));
        let end = txt(e, "end");
        if end.is_empty() {
            return (object(f), None);
        }
        f.push(("end", s(end)));
        let (Some(d), Some(t)) = (last, index_of(self.today, end)) else {
            return (object(f), None);
        };
        if t >= d as i64 {
            return (object(f), None);
        }
        f.push(("alert", s("end_late")));
        f.push((
            "slack_days",
            Value::Int(fc::working_slack(d as i64, t, self.weekday0)),
        ));
        let line = format!(
            "Epic {}: forecast {}, after its end {end}.",
            txt(e, "title"),
            self.date(d)
        );
        (object(f), Some(line))
    }

    fn story(&self, o: &Open, epics: &[Value]) -> Value {
        let mut f: Fields = vec![
            ("id", s(&o.id)),
            ("epic", s(txt(&epics[o.epic], "name"))),
            ("size", s(o.size)),
            ("minutes", Value::Int(o.minutes.round() as i64)),
        ];
        f.extend(o.start.map(|d| ("start", s(&self.date(d).to_string()))));
        f.extend(o.finish.map(|d| ("finish", s(&self.date(d).to_string()))));
        f.push(("critical", Value::Bool(o.critical)));
        let after = o.deps.iter().map(|&j| self.open[j].id.clone());
        f.push(("after", strs(after)));
        object(f)
    }
}

fn forecast(input: &Value, env: &Env<'_>) -> Result<Value, ActionError> {
    let on = enabled(env.store, env.modules)?;
    if let Some(off) = ["agents", "plan"].into_iter().find(|m| !on.contains(m)) {
        return Ok(empty(&format!("the {off} module is off: no forecast")));
    }
    let (repo, only) = (
        text(input, "repo").unwrap_or_default(),
        text(input, "milestone").unwrap_or_default(),
    );
    let filters = [("repo", repo), ("milestone", only)]
        .into_iter()
        .filter(|(_, v)| !v.is_empty());
    let left = call(
        env,
        "agents.roadmap.left",
        object(filters.map(|(k, v)| (k, s(v)))),
    )?;
    let targets: Targets = rows(&left, "blocks")
        .iter()
        .flat_map(|b| {
            rows(b, "milestones")
                .iter()
                .map(move |m| (txt(b, "repo"), m))
        })
        .filter(|(_, m)| !txt(m, "target").is_empty())
        .map(|(r, m)| {
            let key = (r.to_string(), txt(m, "milestone").to_string());
            (key, txt(m, "target").to_string())
        })
        .collect();
    let listed = call(env, "agents.epic.list", object([]))?;
    let epics = rows(&listed, "epics");
    let projects = wait(ops::projects(env.store))?;
    let mut open = open_stories(epics, &projects, &samples(epics));
    let note = link(&mut open);
    let today: Date = anvil_plan::today(env.clock)
        .parse()
        .map_err(|_| ActionError::tool_error("internal_error", "today is not a date"))?;
    let weekday0 = today.weekday().to_monday_zero_offset() as usize;
    let pools = schedule(env, &mut open, &targets, weekday0)?;
    mark_critical(&mut open);
    let calc = Calc {
        today,
        weekday0,
        open: &open,
        pools: &pools,
        note,
    };
    Ok(answer(&calc, epics, &targets, (repo, only)))
}

/// The milestones by target (undated last) with their digest lines.
fn milestones(
    calc: &Calc<'_>,
    targets: &Targets,
    (repo, only): (&str, &str),
) -> (Vec<Value>, Vec<String>) {
    let mut names: Vec<Key> = vec![];
    let mut mile: BTreeMap<Key, Mile> = BTreeMap::new();
    for o in calc.open {
        if !names.contains(&o.key()) {
            names.push(o.key());
        }
        mile.entry(o.key()).or_default().add(o, calc.pools);
    }
    names.sort_by_key(|n| (targets.get(n).is_none(), targets.get(n)));
    let (mut values, mut lines) = (vec![], vec![]);
    for key in names
        .iter()
        .filter(|(r, n)| (repo.is_empty() || r == repo) && (only.is_empty() || n == only))
    {
        let target = targets.get(key).map_or("", String::as_str);
        let (v, l) = calc.milestone(key, target, &mile[key]);
        values.push(v);
        lines.extend(l);
    }
    (values, lines)
}

/// A finished story with the days of its first started and last done task, when both are known.
fn done_row(epic: &Value, st: &Value) -> Value {
    let tasks = field(st, "progress").map_or(&[][..], |p| rows(p, "tasks"));
    let day = |t: &str| t.get(..10).map(str::to_string);
    let start = tasks
        .iter()
        .map(|t| txt(t, "started"))
        .filter(|t| !t.is_empty())
        .min();
    let done = tasks
        .iter()
        .filter(|t| txt(t, "status") == "done")
        .map(|t| txt(t, "at"))
        .max();
    let mut f: Fields = vec![("id", s(txt(st, "id"))), ("epic", s(txt(epic, "name")))];
    if let (Some(a), Some(b)) = (start.and_then(day), done.and_then(day)) {
        f.push(("start", s(&a)));
        f.push(("finish", s(&b)));
    }
    object(f)
}

/// The output: milestones by target (undated last), epics, stories, assumptions, digest.
fn answer(
    calc: &Calc<'_>,
    epics: &[Value],
    targets: &Targets,
    (repo, only): (&str, &str),
) -> Value {
    let (out_m, mut lines) = milestones(calc, targets, (repo, only));
    lines.insert(0, "Forecast, ordered by target.".into());
    let wanted = |e: &Value| {
        (repo.is_empty() || txt(e, "repo") == repo)
            && (only.is_empty() || txt(e, "milestone") == only)
    };
    let mut out_e = vec![];
    for (ei, e) in epics.iter().enumerate().filter(|(_, e)| wanted(e)) {
        let mine: Vec<&Open> = calc.open.iter().filter(|o| o.epic == ei).collect();
        if mine.is_empty() {
            continue;
        }
        let (v, l) = calc.epic(e, &mine);
        out_e.push(v);
        lines.extend(l);
    }
    let mut order: Vec<usize> = calc.pools.values().flat_map(|(_, m)| m.clone()).collect();
    order.extend((0..calc.open.len()).filter(|&i| calc.open[i].pos.is_none()));
    let out_s: Vec<Value> = order
        .iter()
        .filter(|&&i| wanted(&epics[calc.open[i].epic]))
        .map(|&i| calc.story(&calc.open[i], epics))
        .collect();
    let out_f: Vec<Value> = epics
        .iter()
        .filter(|e| wanted(e))
        .flat_map(|e| {
            rows(e, "stories")
                .iter()
                .filter(|st| is_finished(st))
                .map(move |st| done_row(e, st))
        })
        .collect();
    if calc
        .pools
        .get("personal")
        .is_some_and(|(p, _)| no_capacity(p))
    {
        lines.push("no personal capacity set; set it in Settings > Environments.".into());
    }
    if calc.open.is_empty() {
        lines = vec!["Nothing left to forecast.".into()];
    }
    let mut assumptions: Vec<String> = calc
        .pools
        .keys()
        .map(|e| format!("assumes all your {e} capacity goes to stories"))
        .collect();
    assumptions.push("meetings and holidays are not counted".into());
    assumptions.push(if calc.open.iter().any(|o| !o.deps.is_empty()) {
        "the critical path is the longest chain of declared dependencies by forecast minutes".into()
    } else {
        "no dependencies declared: each milestone's critical path is its longest story".into()
    });
    assumptions.extend(calc.note.clone());
    object([
        ("milestones", Value::List(out_m)),
        ("epics", Value::List(out_e)),
        ("stories", Value::List(out_s)),
        ("finished", Value::List(out_f)),
        ("assumptions", strs(assumptions)),
        ("text", s(&lines.join("\n"))),
    ])
}

pub fn execute(_name: &str, input: Value, env: &Env<'_>) -> Result<Value, ActionError> {
    forecast(&input, env)
}

#[cfg(test)]
#[path = "anvil_forecast_tests.rs"]
mod tests;
