//! Tests of ST-86 PR 3: the read against the real `Agents` and `Plan` modules, a real store and
//! real directories; literal dates. Today is Tuesday 2026-12-08 09:00 UTC unless a test says so.

use std::path::PathBuf;

use anvil_core::{Author, Change, SimClock, SimForge, SimRepo};
use anvil_sqlite::SqliteStore;

use super::super::Env;
use super::*;
use crate::modules::Modules;
use crate::modules::agents::Agents;

const TUE_09: u64 = 1_796_720_400_000;
const TUE_1330: u64 = 1_796_736_600_000;
const FRI_PARIS_2027_03_26: u64 = 1_806_048_000_000;
const OPEN_STORY: &str = r#"{"current_phase":"1_code","phases":{"1_code":{"status":"pending"}}}"#;

struct Fx {
    dir: PathBuf,
    store: SqliteStore,
    clock: SimClock,
    modules: Modules,
    /// The repository each epic story was declared on (its size is written under its project).
    story_repo: std::cell::RefCell<std::collections::HashMap<String, String>>,
}

fn fx(tag: &str, now: u64) -> Fx {
    let dir = std::env::temp_dir().join(format!("anvil-forecast-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let store = crate::store::open(&dir.join("s.db")).expect("store");
    let agents = Agents::new(SimRepo::default(), SimForge::default()).with_data(dir.clone());
    let modules: Modules = vec![Box::new(agents), Box::new(anvil_plan::Plan::default())];
    Fx {
        dir,
        store,
        clock: SimClock::new(now),
        modules,
        story_repo: Default::default(),
    }
}

fn strs(v: &[&str]) -> Value {
    Value::List(v.iter().map(|x| s(x)).collect())
}

impl Fx {
    fn env(&self) -> Env<'_> {
        Env {
            store: &self.store,
            clock: &self.clock,
            author: Author::UiUser,
            modules: &self.modules,
            principal: anvil_core::Principal::Pilot,
        }
    }

    fn module(&self, name: &str, input: Value) -> Value {
        call(&self.env(), name, input).unwrap_or_else(|e| panic!("{name}: {e:?}"))
    }

    fn foundation(&self, name: &str, input: Value) -> Value {
        super::super::execute(name, input, &self.env()).unwrap_or_else(|e| panic!("{name}: {e:?}"))
    }

    fn repo(&self, sub: &str) -> String {
        let p = self.dir.join(sub);
        std::fs::create_dir_all(&p).unwrap();
        p.to_str().unwrap().to_string()
    }

    fn plant(&self, repo: &str, story: &str, state: &str, zones: &str) {
        let d = std::path::Path::new(repo).join(".ctdd/stories").join(story);
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("state.json"), state).unwrap();
        std::fs::write(d.join("zones.toml"), zones).unwrap();
    }

    /// A work item of `project` with one `code` phase in `state`, and the zone of its plan.
    fn item(&self, project: &str, repo: &str, story: &str, state: &str, zone: &str) {
        let name = story.to_lowercase();
        let phases = format!(
            r#"[{{"name":"code","roles":["codeur"],"pilot":true,"state":"{state}","round":1}}]"#
        );
        let key = anvil_agents::key::scoped(project, &name);
        let w: Vec<_> = [("project", project), ("repo", repo), ("phases", &phases)]
            .iter()
            .map(|(k, v)| {
                let change = Change::field(k, v.as_bytes());
                ("chantier".to_string(), key.clone(), change)
            })
            .collect();
        let view = ModuleStore::new(&self.store, "agents", Author::UiUser, &self.clock);
        block_on(view.apply(&w)).unwrap().unwrap();
        crate::modules::story_records::plan(&self.store, project, &name, &[("zone", zone)]);
    }

    fn epic(&self, name: &str, milestone: &str, repo: &str, stories: &[&str]) {
        let input = object([
            ("name", s(name)),
            ("title", s(name)),
            ("milestone", s(milestone)),
            ("repo", s(repo)),
            ("story", strs(stories)),
        ]);
        self.module("agents.epic.open", input);
        self.note_repo(repo, stories);
        self.clock.advance(1);
    }

    fn epic_after(
        &self,
        name: &str,
        milestone: &str,
        repo: &str,
        stories: &[&str],
        after: &[&str],
    ) {
        let input = object([
            ("name", s(name)),
            ("title", s(name)),
            ("milestone", s(milestone)),
            ("repo", s(repo)),
            ("story", strs(stories)),
            ("after", strs(after)),
        ]);
        self.module("agents.epic.open", input);
        self.note_repo(repo, stories);
        self.clock.advance(1);
    }

    fn note_repo(&self, repo: &str, stories: &[&str]) {
        for st in stories {
            let id = st.split('=').next().unwrap_or(st).to_lowercase();
            self.story_repo.borrow_mut().insert(id, repo.to_string());
        }
    }

    fn size(&self, story: &str, size: &str) {
        let name = story.to_lowercase();
        let repo = self
            .story_repo
            .borrow()
            .get(&name)
            .cloned()
            .unwrap_or_default();
        let projects = crate::call::projects_of("agents", &self.store).unwrap();
        let same = crate::modules::foundation::memory::same_dir;
        let owner = projects
            .iter()
            .find(|p| p.repos.iter().any(|r| same(r, &repo)))
            .map(|p| p.name.clone());
        let mut w = vec![(
            "chantier".to_string(),
            owner
                .as_deref()
                .map_or(name.clone(), |p| anvil_agents::key::scoped(p, &name)),
            Change::field("size", size.as_bytes()),
        )];
        if let Some(p) = owner {
            let key = w[0].1.clone();
            w.push((
                "chantier".to_string(),
                key,
                Change::field("project", p.as_bytes()),
            ));
        }
        let view = ModuleStore::new(&self.store, "agents", Author::UiUser, &self.clock);
        block_on(view.apply(&w)).unwrap().unwrap();
    }

    fn target(&self, milestone: &str, day: &str) {
        let input = object([("milestone", s(milestone)), ("target", s(day))]);
        self.module("agents.roadmap.dates.set", input);
    }

    fn end(&self, epic: &str, day: &str) {
        self.module(
            "agents.roadmap.dates.set",
            object([("epic", s(epic)), ("end", s(day))]),
        );
    }

    fn project(&self, name: &str, environment: &str, repos: &[&str]) {
        let input = object([
            ("name", s(name)),
            ("environment", s(environment)),
            ("repos", strs(repos)),
        ]);
        self.foundation("anvil.memory.project.set", input);
    }

    fn capacity(&self, environment: &str, minutes: i64) {
        let input = object([
            ("environment", s(environment)),
            ("minutes", Value::Int(minutes)),
        ]);
        self.module("plan.capacity.set", input);
    }

    fn block(&self, minutes: i64) {
        self.module(
            "plan.block.set",
            object([("name", s("standup")), ("minutes", Value::Int(minutes))]),
        );
    }

    fn read(&self, kv: &[(&str, &str)]) -> Value {
        let out = self.foundation(NAME, object(kv.iter().map(|(k, v)| (*k, s(v)))));
        anvil_core::conforms(&descriptors()[0].output, &out).expect("conforms to its schema");
        out
    }
}

fn milestone<'a>(out: &'a Value, name: &str) -> &'a Value {
    rows(out, "milestones")
        .iter()
        .find(|m| txt(m, "milestone") == name)
        .unwrap_or_else(|| panic!("no {name}: {out:?}"))
}

fn flags(m: &Value) -> Vec<&str> {
    rows(m, "flags")
        .iter()
        .map(|f| match f {
            Value::Str(x) => x.as_str(),
            _ => "",
        })
        .collect()
}

/// One employer project of one repository with 150 minutes a day, Monday to Friday.
fn employer(f: &Fx) -> String {
    let r = f.repo("emp");
    f.project("acme", "employer", &[&r]);
    f.capacity("employer", 150);
    r
}

#[test]
fn a_small_story_ends_today_ahead_of_a_target_two_days_away_and_late_for_one_behind() {
    let f = fx("ahead", TUE_09);
    let r = employer(&f);
    f.epic("e", "Cockpit", &r, &["ST-1=One"]);
    f.size("ST-1", "S");
    f.target("Cockpit", "2026-12-10");
    let m = milestone(&f.read(&[]), "Cockpit").clone();
    assert_eq!(
        (
            txt(&m, "finish"),
            txt(&m, "verdict"),
            num(&m, "slack_days"),
            txt(&m, "estimate")
        ),
        ("2026-12-08", "ahead", 2, "plan")
    );
    assert_eq!(
        txt(&m, "line"),
        "At this pace: around 8 Dec (plan sizes, weekday capacity, meetings not counted)"
    );
    assert!(field(&m, "alert").is_none(), "no alert when ahead");
    f.target("Cockpit", "2026-12-07");
    let m = milestone(&f.read(&[]), "Cockpit").clone();
    assert_eq!(
        (txt(&m, "verdict"), num(&m, "slack_days"), txt(&m, "alert")),
        ("late", -1, "milestone_late")
    );
}

#[test]
fn a_sixty_minute_daily_block_moves_the_finish_to_the_next_day() {
    let f = fx("block", TUE_09);
    let r = employer(&f);
    f.epic("e", "M1", &r, &["ST-1=One", "ST-2=Two"]);
    f.size("ST-1", "S");
    f.size("ST-2", "S");
    assert_eq!(txt(milestone(&f.read(&[]), "M1"), "finish"), "2026-12-08");
    f.block(60);
    assert_eq!(txt(milestone(&f.read(&[]), "M1"), "finish"), "2026-12-09");
}

#[test]
fn a_personal_environment_with_no_capacity_has_no_forecast_and_says_so() {
    let f = fx("nocap", TUE_09);
    let r = f.repo("perso");
    f.project("home", "personal", &[&r]);
    f.epic("e", "Garden", &r, &["ST-1=One"]);
    let out = f.read(&[]);
    let m = milestone(&out, "Garden");
    assert!(field(m, "finish").is_none());
    assert_eq!(flags(m), ["size assumed M", "no capacity"]);
    assert!(
        txt(&out, "text").contains("no personal capacity set; set it in Settings > Environments.")
    );
    assert!(
        rows(&out, "assumptions")
            .contains(&s("assumes all your personal capacity goes to stories"))
    );
}

#[test]
fn day_zero_offers_only_what_is_left_of_the_working_day() {
    let story = &["ST-1=One", "ST-2=Two"];
    let go = |tag, now| {
        let f = fx(tag, now);
        let r = f.repo("emp");
        f.project("acme", "employer", &[&r]);
        f.capacity("employer", 300);
        f.epic("e", "M1", &r, story);
        f.size("ST-1", "S");
        txt(milestone(&f.read(&[]), "M1"), "finish").to_string()
    };
    // S 75 + M 165 = 240 minutes: they fit in a whole day of 300, not in half of it
    assert_eq!(go("morning", TUE_09), "2026-12-08");
    assert_eq!(go("afternoon", TUE_1330), "2026-12-09");
}

#[test]
fn a_repository_of_another_project_is_its_own_pool_and_never_slows_the_employer() {
    let f = fx("unset", TUE_09);
    let r = employer(&f);
    let loose = f.repo("loose");
    let none = object([
        ("name", s("x")),
        ("title", s("x")),
        ("milestone", s("m")),
        ("repo", s(&loose)),
        ("story", strs(&["ST-0=Zero"])),
    ]);
    let e = call(&f.env(), "agents.epic.open", none).unwrap_err();
    assert_eq!(e.id(), "project_required");
    f.project("loose-proj", "personal", &[&loose]);
    f.epic("a", "Loose", &loose, &["ST-9=Big"]);
    f.size("ST-9", "L");
    f.epic("b", "Cockpit", &r, &["ST-1=One"]);
    f.size("ST-1", "S");
    f.target("Loose", "2026-12-01");
    let out = f.read(&[]);
    let loose = milestone(&out, "Loose");
    assert!(field(loose, "finish").is_none());
    assert_eq!(flags(loose), ["no capacity"]);
    assert_eq!(
        txt(milestone(&out, "Cockpit"), "finish"),
        "2026-12-08",
        "not behind the loose repository"
    );
}

#[test]
fn a_size_the_pilot_gave_is_read_as_given_and_none_means_m() {
    let f = fx("size", TUE_09);
    let r = f.repo("emp");
    f.project("acme", "employer", &[&r]);
    f.capacity("employer", 100);
    f.epic("e", "M1", &r, &["ST-1=Small", "ST-2=Plain"]);
    f.size("ST-1", "S");
    let out = f.read(&[]);
    let st = rows(&out, "stories");
    assert_eq!(
        (
            txt(&st[0], "size"),
            num(&st[0], "minutes"),
            txt(&st[0], "finish")
        ),
        ("S", 75, "2026-12-08")
    );
    assert_eq!(
        (
            txt(&st[1], "size"),
            num(&st[1], "minutes"),
            txt(&st[1], "finish")
        ),
        ("M", 165, "2026-12-10")
    );
    assert_eq!(flags(milestone(&out, "M1")), ["size assumed M"]);
}

#[test]
fn environments_are_separate_pools_and_the_blocking_story_is_the_one_ahead() {
    let f = fx("pools", TUE_09);
    let (ra, rb, rp) = (f.repo("a"), f.repo("b"), f.repo("p"));
    f.project("a-proj", "employer", &[&ra]);
    f.project("b-proj", "employer", &[&rb]);
    f.project("home", "personal", &[&rp]);
    f.capacity("employer", 100);
    f.capacity("personal", 100);
    for (e, m, repo, st) in [
        ("x", "mx", &ra, "ST-1=X"),
        ("y", "my", &rb, "ST-2=Y"),
        ("z", "mz", &rp, "ST-3=Z"),
    ] {
        f.epic(e, m, repo, &[st]);
        f.target(m, "2026-12-08");
    }
    for st in ["ST-1", "ST-2", "ST-3"] {
        f.size(st, "S");
    }
    let out = f.read(&[]);
    let v = |m: &str| {
        (
            txt(milestone(&out, m), "verdict"),
            txt(milestone(&out, m), "finish"),
        )
    };
    assert_eq!(v("mx"), ("on_time", "2026-12-08"));
    assert_eq!(v("my"), ("late", "2026-12-09"));
    assert_eq!(
        v("mz"),
        ("on_time", "2026-12-08"),
        "personal does not wait for employer"
    );
    let my = milestone(&out, "my");
    assert_eq!(
        (num(my, "slack_days"), txt(my, "blocking_story")),
        (-1, "ST-1")
    );
    assert_eq!(num(my, "short_minutes"), 50);
    assert!(field(milestone(&out, "mx"), "blocking_story").is_none());
    assert!(txt(&out, "text").contains("my is likely late by 1 day; ST-1 blocks it; needs 0.8 h more than your capacity before 2026-12-08."));
}

#[test]
fn slack_counts_working_days_across_a_weekend_and_a_dst_change() {
    let f = fx("dst", FRI_PARIS_2027_03_26);
    f.clock
        .set_timezone(jiff::tz::TimeZone::get("Europe/Paris").unwrap());
    let r = employer(&f);
    f.epic("e", "M1", &r, &["ST-1=One"]);
    f.target("M1", "2027-03-29");
    // M 165 minutes: 150 on Friday, 15 on Monday after the clocks went forward on Sunday
    let m = milestone(&f.read(&[]), "M1").clone();
    assert_eq!(txt(&m, "finish"), "2027-03-29");
    assert_eq!((txt(&m, "verdict"), num(&m, "slack_days")), ("on_time", 0));
    // S 75 minutes end on Friday: the weekend is not slack, so Monday is one working day
    f.size("ST-1", "S");
    let m = milestone(&f.read(&[]), "M1").clone();
    assert_eq!(txt(&m, "finish"), "2027-03-26");
    assert_eq!((txt(&m, "verdict"), num(&m, "slack_days")), ("on_time", 1));
}

#[test]
fn an_epic_ending_after_its_end_is_flagged() {
    let f = fx("end", TUE_09);
    let r = employer(&f);
    f.epic("e", "M1", &r, &["ST-1=One"]);
    f.end("e", "2026-12-08");
    let out = f.read(&[]);
    let e = &rows(&out, "epics")[0];
    assert_eq!(
        (txt(e, "finish"), txt(e, "alert"), num(e, "slack_days")),
        ("2026-12-09", "end_late", -1)
    );
    assert!(txt(&out, "text").contains("Epic e: forecast 2026-12-09, after its end 2026-12-08."));
}

#[test]
fn durations_are_learned_from_three_finished_stories_of_the_same_zone_and_size() {
    let go = |tag: &str, spans: &[(&str, &str)]| {
        let f = fx(tag, TUE_09);
        let r = f.repo("emp");
        f.project("acme", "employer", &[&r]);
        f.capacity("employer", 100);
        let ids: Vec<String> = (1..=spans.len()).map(|i| format!("ST-{i}")).collect();
        let mut lines: Vec<String> = ids.iter().map(|i| format!("{i}=Done")).collect();
        lines.push("ST-99=Open".into());
        for (id, (started, at)) in ids.iter().zip(spans) {
            let state = format!(
                r#"{{"phases":{{"1_code":{{"status":"done"}}}},"tasks":{{"T-1":{{"status":"done","at":"{at}","started":"{started}"}}}}}}"#
            );
            f.plant(&r, id, &state, "Std = [\"a\"]\n");
            f.size(id, "S");
        }
        f.plant(&r, "ST-99", OPEN_STORY, "Std = [\"a\"]\n");
        f.size("ST-99", "S");
        let names: Vec<&str> = lines.iter().map(String::as_str).collect();
        f.epic("e", "M1", &r, &names);
        let out = f.read(&[]);
        let m = milestone(&out, "M1");
        (
            txt(m, "estimate").to_string(),
            txt(m, "finish").to_string(),
            num(&rows(&out, "stories")[0], "minutes"),
        )
    };
    let d = |h: u32, m: u32| format!("2026-12-07T{h:02}:{m:02}:00Z");
    // spans of 120, 60 and 180 minutes: the median 120 replaces the 75 of the plan
    let three = [
        (d(10, 0), d(12, 0)),
        (d(10, 0), d(11, 0)),
        (d(10, 0), d(13, 0)),
    ];
    let t: Vec<(&str, &str)> = three
        .iter()
        .map(|(a, b)| (a.as_str(), b.as_str()))
        .collect();
    assert_eq!(
        go("learned3", &t),
        ("learned (3 samples)".into(), "2026-12-09".into(), 120)
    );
    assert_eq!(
        go("learned2", &t[..2]),
        ("plan".into(), "2026-12-08".into(), 75)
    );
}

// CTDD: RG-197-23
#[test]
fn store_stories_are_calibrated_by_the_zone_of_their_plan_and_their_task_records() {
    let go = |tag: &str, open_zone: &str| {
        let f = fx(tag, TUE_09);
        let r = f.repo("emp");
        f.project("acme", "employer", &[&r]);
        f.capacity("employer", 100);
        // 2026-12-07T10:00:00Z, spans of 120, 60 and 180 minutes
        let ends = ["1796644800000", "1796641200000", "1796648400000"];
        for (i, at) in ends.iter().enumerate() {
            let id = format!("ST-{}", i + 1);
            f.item("acme", &r, &id, "validated", "full");
            let done = [
                ("status", "done"),
                ("at", *at),
                ("started", "1796637600000"),
            ];
            let name = id.to_lowercase();
            crate::modules::story_records::task(&f.store, "acme", &name, "T-1", 0, &done);
        }
        f.item("acme", &r, "ST-99", "in_progress", open_zone);
        let lines = ["ST-1=Done", "ST-2=Done", "ST-3=Done", "ST-99=Open"];
        f.epic("e", "M1", &r, &lines);
        for id in ["ST-1", "ST-2", "ST-3", "ST-99"] {
            f.size(id, "S");
        }
        let out = f.read(&[]);
        let m = milestone(&out, "M1");
        (
            txt(m, "estimate").to_string(),
            txt(m, "finish").to_string(),
            num(&rows(&out, "stories")[0], "minutes"),
        )
    };
    assert_eq!(
        go("zone-full", "full"),
        ("learned (3 samples)".into(), "2026-12-09".into(), 120)
    );
    // another zone has no sample: the plan's 75 minutes stand
    assert_eq!(
        go("zone-std", "std"),
        ("plan".into(), "2026-12-08".into(), 75)
    );
}

#[test]
fn a_module_that_is_off_gives_an_empty_answer_with_the_reason() {
    let f = fx("off", TUE_09);
    f.foundation("anvil.module.disable", object([("module", s("agents"))]));
    let out = f.foundation(NAME, object([]));
    assert_eq!(txt(&out, "reason"), "the agents module is off: no forecast");
    assert!(rows(&out, "milestones").is_empty());
}

#[test]
fn the_filters_narrow_the_output_and_unknown_ones_are_refused() {
    let f = fx("filter", TUE_09);
    let r = employer(&f);
    f.epic("a", "M1", &r, &["ST-1=One"]);
    f.epic("b", "M2", &r, &["ST-2=Two"]);
    let out = f.read(&[("milestone", "M2")]);
    assert_eq!(rows(&out, "milestones").len(), 1);
    assert_eq!(rows(&out, "stories").len(), 1);
    // M2 waits behind M1 in the pool: its day is the same with or without the filter
    let all = f.read(&[]);
    assert_eq!(
        txt(milestone(&all, "M2"), "finish"),
        txt(milestone(&out, "M2"), "finish")
    );
    let bad =
        super::super::execute(NAME, object([("milestone", s("nope"))]), &f.env()).unwrap_err();
    assert_eq!(bad.id(), "milestone_unknown");
}

fn story<'a>(out: &'a Value, id: &str) -> &'a Value {
    rows(out, "stories")
        .iter()
        .find(|m| txt(m, "id") == id)
        .unwrap_or_else(|| panic!("no {id}: {out:?}"))
}

fn crit(out: &Value, id: &str) -> bool {
    matches!(field(story(out, id), "critical"), Some(Value::Bool(true)))
}

#[test]
fn the_critical_path_is_the_longest_dependency_chain_and_stories_carry_start_and_finish() {
    let f = fx("critical", TUE_09);
    let r = employer(&f);
    // A 240, B 75, C 75; C waits for A and B; 150 minutes a day from Tue 8 Dec
    f.epic_after("e", "M1", &r, &["A=a", "B=b", "C=c"], &["C=A,B"]);
    f.size("A", "L");
    f.size("B", "S");
    f.size("C", "S");
    let out = f.read(&[]);
    assert_eq!(
        (crit(&out, "A"), crit(&out, "B"), crit(&out, "C")),
        (true, false, true)
    );
    let span = |id| {
        (
            txt(story(&out, id), "start").to_string(),
            txt(story(&out, id), "finish").to_string(),
        )
    };
    assert_eq!(span("A"), ("2026-12-08".into(), "2026-12-09".into()));
    assert_eq!(span("B"), ("2026-12-09".into(), "2026-12-10".into()));
    assert_eq!(span("C"), ("2026-12-10".into(), "2026-12-10".into()));
    assert_eq!(rows(story(&out, "C"), "after"), [s("A"), s("B")]);
    let e = &rows(&out, "epics")[0];
    assert_eq!(txt(e, "start"), "2026-12-08");
    assert!(rows(&out, "assumptions").contains(&s(
        "the critical path is the longest chain of declared dependencies by forecast minutes"
    )));
}

#[test]
fn a_story_is_placed_after_the_story_it_waits_for_whatever_the_declared_order() {
    let f = fx("place", TUE_09);
    let r = employer(&f);
    f.epic_after("e", "M1", &r, &["X=x", "Y=y"], &["X=Y"]);
    f.size("X", "S");
    f.size("Y", "S");
    let out = f.read(&[]);
    let ids: Vec<&str> = rows(&out, "stories").iter().map(|x| txt(x, "id")).collect();
    assert_eq!(ids, ["Y", "X"]);
}

#[test]
fn without_dependencies_the_longest_story_is_critical_and_the_read_says_so() {
    let f = fx("nodeps", TUE_09);
    let r = employer(&f);
    f.epic("e", "M1", &r, &["A=a", "B=b"]);
    f.size("A", "S");
    f.size("B", "L");
    let out = f.read(&[]);
    assert_eq!((crit(&out, "A"), crit(&out, "B")), (false, true));
    assert!(rows(&out, "assumptions").contains(&s(
        "no dependencies declared: each milestone's critical path is its longest story"
    )));
}

#[test]
fn a_dependency_on_another_environment_is_ignored_and_flagged() {
    let f = fx("cross", TUE_09);
    let r = employer(&f);
    let home = f.repo("perso");
    f.project("home", "personal", &[&home]);
    f.capacity("personal", 150);
    f.epic("a", "Work", &r, &["W=w"]);
    f.epic_after("b", "Home", &home, &["H=h"], &["H=W"]);
    let out = f.read(&[]);
    assert!(rows(story(&out, "H"), "after").is_empty());
    assert!(flags(milestone(&out, "Home")).contains(&"cross-environment dependency ignored"));
}

#[test]
fn finished_stories_come_with_their_days_when_measurable() {
    let f = fx("finished", TUE_09);
    let r = employer(&f);
    let done = r#"{"phases":{"1_code":{"status":"done"}},"tasks":{"T-1":{"status":"done","at":"2026-12-05T12:00:00Z","started":"2026-12-03T10:00:00Z"}}}"#;
    let bare = r#"{"phases":{"1_code":{"status":"done"}}}"#;
    f.plant(&r, "D-1", done, "Std = [\"a\"]\n");
    f.plant(&r, "D-2", bare, "Std = [\"a\"]\n");
    f.plant(&r, "L-1", OPEN_STORY, "Std = [\"a\"]\n");
    f.epic("e", "M1", &r, &["D-1=d", "D-2=d", "L-1=l"]);
    let out = f.read(&[]);
    let fin = rows(&out, "finished");
    assert_eq!(fin.len(), 2);
    let one = |id: &str| fin.iter().find(|x| txt(x, "id") == id).unwrap();
    assert_eq!(
        (txt(one("D-1"), "start"), txt(one("D-1"), "finish")),
        ("2026-12-03", "2026-12-05")
    );
    assert!(field(one("D-2"), "start").is_none());
}

// ST-147 RG-147-5: a recurring block counts for its own environment only (absent is employer).
#[test]
fn forecast_week_of_personal_ignores_employer_blocks() {
    let f = fx("weekblock", TUE_09);
    f.capacity("employer", 150);
    f.capacity("personal", 120);
    f.block(60);
    let blocks = blocks_of(&f.env()).unwrap();
    let monday = |environment| week_of(&f.env(), environment, &blocks).unwrap()[0];
    assert_eq!((monday("personal"), monday("employer")), (120.0, 90.0));
}

// ST-147 RG-147-6: milestones are keyed `(repo, milestone)`; rows carry `repo`.
/// Two employer projects, each with a milestone `v1`: `r1` targets 2026-02-01, `r2` 2026-03-01.
fn same_milestone_name(f: &Fx) -> (String, String) {
    let (r1, r2) = (f.repo("r1"), f.repo("r2"));
    f.project("p1", "employer", &[&r1]);
    f.project("p2", "employer", &[&r2]);
    f.capacity("employer", 150);
    f.epic("e1", "v1", &r1, &["ST-1=One"]);
    f.epic("e2", "v1", &r2, &["ST-2=Two"]);
    for (project, day) in [("p1", "2026-02-01"), ("p2", "2026-03-01")] {
        let input = object([
            ("milestone", s("v1")),
            ("project", s(project)),
            ("target", s(day)),
        ]);
        f.module("agents.roadmap.dates.set", input);
    }
    (r1, r2)
}

/// `(milestone, repo, target)` of each milestone row.
fn mile_rows(out: &Value) -> Vec<(String, String, String)> {
    let own = |m: &Value, k| txt(m, k).to_string();
    let all = rows(out, "milestones");
    all.iter()
        .map(|m| (own(m, "milestone"), own(m, "repo"), own(m, "target")))
        .collect()
}

#[test]
fn two_projects_same_milestone_name_stay_apart() {
    let f = fx("twov1", TUE_09);
    let (r1, r2) = same_milestone_name(&f);
    let want = |r: &String, day: &str| ("v1".to_string(), r.clone(), day.to_string());
    let got = mile_rows(&f.read(&[]));
    assert_eq!(got, [want(&r1, "2026-02-01"), want(&r2, "2026-03-01")]);
}

#[test]
fn repo_filter_keeps_only_that_repos_milestones() {
    let f = fx("repofilter", TUE_09);
    let (r1, _) = same_milestone_name(&f);
    let got = mile_rows(&f.read(&[("repo", &r1)]));
    assert_eq!(got, [("v1".to_string(), r1, "2026-02-01".to_string())]);
}

#[test]
fn milestone_filter_with_two_repos_returns_both_rows() {
    let f = fx("milefilter", TUE_09);
    same_milestone_name(&f);
    assert_eq!(mile_rows(&f.read(&[("milestone", "v1")])).len(), 2);
}

#[test]
fn a_deferred_step_is_neither_work_left_nor_part_of_the_whole_st233() {
    let f = fx("deferred", TUE_09);
    let r = employer(&f);
    let some = r#"{"current_phase":"3_review","phases":{"1_story":{"status":"done"},"2_code":{"status":"done"},"3_review":{"status":"pending"},"4_da":{"status":"deferred"}}}"#;
    let only = r#"{"phases":{"1_code":{"status":"deferred"}}}"#;
    f.plant(&r, "ST-1", some, "Std = [\"a\"]\n");
    f.plant(&r, "ST-2", only, "Std = [\"a\"]\n");
    f.epic("e", "M1", &r, &["ST-1=Some", "ST-2=Only"]);
    f.size("ST-1", "S");
    f.size("ST-2", "S");
    let out = f.read(&[]);
    let minutes = |id| num(story(&out, id), "minutes");
    // one of the three steps kept is open: a third of the 75 minutes of a small story
    assert_eq!((minutes("ST-1"), minutes("ST-2")), (25, 0));
}
