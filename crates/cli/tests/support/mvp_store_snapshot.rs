//! ST-202 T-3: loader of `snapshot.json` into a store and a `SimLauncher` (stub; logic in phase 7).
#![allow(dead_code)]

use anvil_agents::chantier::{Chantier, builtin_full};
use anvil_agents::key::scoped;
use anvil_agents::launcher::{LaunchSpec, Launcher, SimLauncher};
use anvil_core::{Author, Change, LocalChange, RecordId, Store, ready};
use serde_json::Value as Json;

const SNAPSHOT: &str = include_str!("../../../../fixtures/mvp/store/snapshot.json");
const NOW: u64 = 1_768_485_900_000;
/// Snapshot keys the loader maps; the rest is `unmapped`, in this order first.
const MAPPED: [&str; 5] = ["item", "phase", "state", "session", "attempt"];
const UNMAPPED_ORDER: [&str; 2] = ["pr", "note"];

/// Repository path written on every planted record (pinned in `expected.json`).
pub const REPO: &str = "/anvil-fixture/app";

/// A live (`active`) session of the profile, as `plant_sim` registers it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Live {
    pub session: String,
    pub name: String,
    pub tool_ref: String,
    pub chantier: String,
    pub copy: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Planted {
    pub ok: bool,
    /// `("<profile>/<item>/<key>", value)`: snapshot fields the model cannot hold, in row order.
    pub unmapped: Vec<(String, String)>,
    pub launches: Vec<Live>,
}

fn rows(profile: &str) -> Vec<Json> {
    let all: Json = serde_json::from_str(SNAPSHOT).unwrap();
    all[profile].as_array().expect("profile").clone()
}

fn text<'a>(v: &'a Json, k: &str) -> &'a str {
    v[k].as_str().unwrap_or_else(|| panic!("snapshot key {k}"))
}

/// The item at `phase`/`state`, reached through the public transitions only.
fn chantier_of(row: &Json) -> Chantier {
    let cycle = builtin_full();
    let mut c = Chantier::create(&cycle, "pilot", 1);
    let (phase, state) = (text(row, "phase"), text(row, "state"));
    let target = cycle.iter().position(|s| s.name == phase).expect("phase");
    for _ in 0..target {
        let role = c.phases[c.current().unwrap()].roles[0].clone();
        let sub = c.submit(&role, "s", 1).unwrap().next;
        c = sub.decide("validate", 1).unwrap().next;
    }
    if state == "to_validate" {
        let role = c.phases[target].roles[0].clone();
        c = c.submit(&role, "s", 1).unwrap().next;
    }
    c
}

/// RG-208-3 read from the history, independent of `Chantier::attempt`: the 1-based position of
/// the last entry that starts an attempt while a phase is current (the snapshot's `aN` label is
/// narrative; ST-202 T-21 adds the history entry that makes `s4` read `a2`).
fn attempt_of(c: &Chantier) -> u32 {
    const STARTS: [&str; 5] = ["created", "validated", "resumed", "reopened", "amended"];
    if c.current().is_none() {
        return 0;
    }
    let at = c
        .history
        .iter()
        .rposition(|e| STARTS.contains(&e.kind.as_str()));
    at.map_or(0, |i| i as u32 + 1)
}

fn write<S: Store>(store: &S, category: &str, id: String, fields: Vec<(&str, String)>) {
    let record = RecordId {
        module: "agents".into(),
        category: category.into(),
        id,
    };
    let lcs: Vec<LocalChange> = fields
        .iter()
        .map(|(k, v)| LocalChange {
            record: record.clone(),
            change: Change::field(k, v.as_bytes()),
            author: Author::System,
        })
        .collect();
    ready(store.apply_local(NOW, &lcs)).expect("plant");
}

/// Live rows get `sim-N` in profile order and a copy per item and session.
fn live_of(row: &Json, n: usize) -> Option<Live> {
    let s = &row["session"];
    (text(s, "state") == "active").then(|| {
        let (item, id) = (text(row, "item"), text(s, "id"));
        Live {
            session: id.into(),
            name: format!("an-{id}"),
            tool_ref: format!("sim-{n}"),
            chantier: item.into(),
            copy: format!("/anvil-fixture/copies/{item}/{id}"),
        }
    })
}

fn lives(profile: &str) -> Vec<Live> {
    let mut out = Vec::new();
    for row in rows(profile) {
        out.extend(live_of(&row, out.len() + 1));
    }
    out
}

/// Writes the profile under `key::scoped(project, name)`.
pub fn plant<S: Store>(store: &S, project: &str, profile: &str) -> Planted {
    let launches = lives(profile);
    let mut unmapped = Vec::new();
    for row in rows(profile) {
        let item = text(&row, "item");
        let mut f: Vec<(&str, String)> = chantier_of(&row).fields();
        f.push(("project", project.into()));
        f.push(("repo", REPO.into()));
        let attempt = attempt_of(&chantier_of(&row));
        write(store, "chantier", scoped(project, item), f);
        let s = &row["session"];
        let live = launches.iter().find(|l| l.chantier == item);
        let mut f = vec![
            ("chantier", item.to_string()),
            ("repo", REPO.to_string()),
            ("role", text(s, "role").to_string()),
            ("state", text(s, "state").to_string()),
            ("attempt", attempt.to_string()),
        ];
        if let Some(l) = live {
            f.push(("tool_ref", l.tool_ref.clone()));
            f.push(("copy", l.copy.clone()));
        }
        write(store, "session", scoped(project, text(s, "id")), f);
        let keys = row.as_object().unwrap().keys().map(String::as_str);
        let mut extra: Vec<&str> = keys.filter(|k| !MAPPED.contains(k)).collect();
        extra.sort_by_key(|k| {
            UNMAPPED_ORDER
                .iter()
                .position(|o| o == k)
                .unwrap_or(usize::MAX)
        });
        for k in extra {
            unmapped.push((format!("{profile}/{item}/{k}"), text(&row, k).to_string()));
        }
    }
    Planted {
        ok: true,
        unmapped,
        launches,
    }
}

/// Items only (A-3, ST-216 T-18): the chantier records of `profile` at the repository `repo`, no
/// session record, copy or tool reference; a real launch makes those.
pub fn plant_items_at<S: Store>(store: &S, project: &str, profile: &str, repo: &str) {
    for row in rows(profile) {
        let mut f: Vec<(&str, String)> = chantier_of(&row).fields();
        f.push(("project", project.into()));
        f.push(("repo", repo.into()));
        write(store, "chantier", scoped(project, text(&row, "item")), f);
    }
}

/// Registers the live sessions on a fresh `sim`, same names and references as the records.
pub fn plant_sim(sim: &SimLauncher, profile: &str) {
    for l in lives(profile) {
        let spec = LaunchSpec {
            name: l.name.clone(),
            copy: l.copy.clone(),
            ..LaunchSpec::default()
        };
        assert_eq!(
            sim.launch(&spec),
            Ok(l.tool_ref),
            "plant_sim needs a fresh sim"
        );
        sim.script(&l.name, 0, "busy", "working", "");
    }
}
