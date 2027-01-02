//! ST-202 T-3: the store snapshot (AT-10/11/12 in the profiles s1, s2, s4) planted by
//! `support/mvp_store_snapshot.rs`, read back through the real binary and the store.
mod support;

use std::time::Duration;

use anvil_agents::chantier::{Chantier, builtin_full};
use anvil_agents::key::scoped;
use anvil_agents::launcher::{Launcher, SimLauncher};
use anvil_agents::session::{self, State};
use anvil_sqlite::{Options, SqliteStore};
use serde_json::Value as Json;
use support::agents::*;

#[path = "support/mvp_store_snapshot.rs"]
mod snapshot;

const EXPECTED: &str = include_str!("../../../fixtures/mvp/store/expected.json");
const SNAPSHOT: &str = include_str!("../../../fixtures/mvp/store/snapshot.json");
const PROFILES: [&str; 3] = ["s1", "s2", "s4"];

fn expected() -> Json {
    serde_json::from_str(EXPECTED).unwrap()
}

fn rows(profile: &str) -> Vec<Json> {
    let all: Json = serde_json::from_str(SNAPSHOT).unwrap();
    all[profile].as_array().unwrap().clone()
}

fn planted(profile: &str) -> (Ctx, snapshot::Planted) {
    let c = ctx_bare(&format!("snap-{profile}"));
    let p = {
        let s = SqliteStore::open(&c.store, &Options::default()).unwrap();
        snapshot::plant(&s, "p", profile)
    };
    (c, p)
}

fn show(c: &Ctx, item: &str) -> Json {
    let args = [
        "agents",
        "chantier",
        "show",
        "--chantier",
        item,
        "--project",
        "p",
    ];
    let (code, d) = c.go(&args);
    assert_eq!(code, 0, "{item}: {d}");
    d
}

fn phases_of(d: &Json) -> Vec<(String, String, u64)> {
    let list = d["phases"].as_array().unwrap();
    let one = |p: &Json| {
        let s = |k: &str| p[k].as_str().unwrap().to_string();
        (s("name"), s("state"), p["round"].as_u64().unwrap())
    };
    list.iter().map(one).collect()
}

fn kinds_of(d: &Json) -> Vec<String> {
    let h = d["history"].as_array().unwrap();
    h.iter()
        .map(|e| e["kind"].as_str().unwrap().to_string())
        .collect()
}

fn text(v: &Json) -> Option<String> {
    v.as_str().map(String::from)
}

fn record(c: &Ctx, cat: &str, id: &str, k: &str) -> Option<String> {
    field_of(&c.store, cat, &scoped("p", id), k)
}

/// Every item of the profile reads back as `expected.json` says, session records included.
fn check_profile(profile: &str) {
    let want = expected();
    let (c, p) = planted(profile);
    assert!(p.ok);
    let w = &want["profiles"][profile];
    for (item, e) in w["items"].as_object().unwrap() {
        let d = show(&c, item);
        assert_eq!(d["chantier"], *item);
        assert_eq!(d["project"], "p");
        assert_eq!(d["current"], e["current"]);
        let phases: Vec<(String, String, u64)> = e["phases"]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| {
                (
                    p[0].as_str().unwrap().into(),
                    p[1].as_str().unwrap().into(),
                    p[2].as_u64().unwrap(),
                )
            })
            .collect();
        assert_eq!(phases_of(&d), phases, "{item} phases");
        let kinds: Vec<String> = e["history_kinds"]
            .as_array()
            .unwrap()
            .iter()
            .map(|k| k.as_str().unwrap().into())
            .collect();
        assert_eq!(kinds_of(&d), kinds, "{item} history");
        assert_eq!(kinds.len() as u64, e["history_len"].as_u64().unwrap());
        let s = &e["session"];
        let id = s["id"].as_str().unwrap();
        assert_eq!(record(&c, "session", id, "chantier"), Some(item.clone()));
        assert_eq!(record(&c, "session", id, "repo"), text(&want["repo"]));
        assert_eq!(record(&c, "session", id, "role"), text(&s["role"]));
        assert_eq!(record(&c, "session", id, "state"), text(&s["state"]));
        assert_eq!(record(&c, "session", id, "tool_ref"), text(&s["tool_ref"]));
        let attempt = s["attempt"].as_u64().map(|n| n.to_string());
        assert_eq!(
            record(&c, "session", id, "attempt"),
            attempt,
            "{item} attempt"
        );
        assert_eq!(record(&c, "session", id, "copy"), text(&s["copy"]));
    }
}

#[test]
fn s1_shows_at_12_with_its_sheet_to_validate() {
    check_profile("s1");
    let (c, _) = planted("s1");
    let d = show(&c, "at-12");
    assert_eq!(d["current"], "sheet");
    assert_eq!(
        phases_of(&d)[0],
        ("sheet".to_string(), "to_validate".to_string(), 1)
    );
    assert_eq!(d["history"].as_array().unwrap().len(), 2);
}

#[test]
fn s2_shows_at_10_with_its_code_in_progress_and_earlier_phases_validated() {
    check_profile("s2");
    let (c, _) = planted("s2");
    let d = show(&c, "at-10");
    assert_eq!(d["current"], "code");
    let phases = phases_of(&d);
    assert_eq!(
        phases[3],
        ("code".to_string(), "in_progress".to_string(), 0)
    );
    assert_eq!(phases[..3].iter().filter(|p| p.1 == "validated").count(), 3);
    assert_eq!(d["history"].as_array().unwrap().len(), 7);
}

#[test]
fn s4_shows_its_three_rows() {
    check_profile("s4");
    let (c, _) = planted("s4");
    let cur = |i: &str| show(&c, i)["current"].as_str().unwrap().to_string();
    assert_eq!(
        (cur("at-10"), cur("at-11"), cur("at-12")),
        ("code".into(), "code".into(), "sheet".into())
    );
    let len = |i: &str| show(&c, i)["history"].as_array().unwrap().len();
    assert_eq!((len("at-10"), len("at-11"), len("at-12")), (7, 7, 1));
    assert_eq!(phases_of(&show(&c, "at-12"))[0].1, "in_progress");
}

#[test]
fn records_are_project_scoped_and_carry_the_repo() {
    let (c, _) = planted("s2");
    assert_eq!(
        record(&c, "chantier", "at-10", "project"),
        Some("p".to_string())
    );
    assert_eq!(
        record(&c, "chantier", "at-10", "repo"),
        Some("/anvil-fixture/app".to_string())
    );
    assert_eq!(
        field_of(&c.store, "chantier", "at-10", "phases"),
        None,
        "no bare legacy key"
    );
    assert_eq!(
        field_of(&c.store, "session", "s-7", "role"),
        None,
        "no bare legacy key"
    );
    assert_eq!(
        record(&c, "session", "s-7", "role"),
        Some("codeur".to_string())
    );
    assert_eq!(
        record(&c, "session", "s-7", "tool_ref"),
        Some("sim-1".to_string())
    );
}

#[test]
fn plant_reports_the_fields_the_model_cannot_hold_in_row_order() {
    let want = expected();
    for profile in PROFILES {
        let (_, p) = planted(profile);
        let list = want["profiles"][profile]["unmapped"].as_array().unwrap();
        let pairs: Vec<(String, String)> = list
            .iter()
            .map(|u| (u[0].as_str().unwrap().into(), u[1].as_str().unwrap().into()))
            .collect();
        assert_eq!(p.unmapped, pairs, "{profile}");
    }
}

#[test]
fn plant_sim_lists_exactly_the_live_sessions_of_the_profile() {
    let want = expected();
    for profile in PROFILES {
        let sim = SimLauncher::new();
        snapshot::plant_sim(&sim, profile);
        let seen = sim.read(Duration::from_secs(1)).unwrap();
        let live = want["profiles"][profile]["live"].as_array().unwrap();
        let pairs: Vec<(String, String)> = live
            .iter()
            .map(|l| {
                (
                    l["name"].as_str().unwrap().into(),
                    l["tool_ref"].as_str().unwrap().into(),
                )
            })
            .collect();
        let got: Vec<(String, String)> = seen
            .iter()
            .map(|o| (o.name.clone(), o.tool_ref.clone()))
            .collect();
        assert_eq!(got, pairs, "{profile}");
        for o in &seen {
            let state = session::map_observation(
                o.status.as_deref(),
                o.state.as_deref(),
                o.waiting_for.as_deref(),
                None,
            );
            assert_eq!(
                state,
                (State::Active, false),
                "{} reads active, not not_found",
                o.name
            );
        }
    }
}

#[test]
fn plant_and_plant_sim_agree_on_names_and_references() {
    let want = expected();
    for profile in PROFILES {
        let (c, p) = planted(profile);
        let live = want["profiles"][profile]["live"].as_array().unwrap();
        assert_eq!(p.launches.len(), live.len(), "{profile}");
        for (got, l) in p.launches.iter().zip(live) {
            assert_eq!(got.session, l["session"].as_str().unwrap());
            assert_eq!(got.name, l["name"].as_str().unwrap());
            assert_eq!(got.tool_ref, l["tool_ref"].as_str().unwrap());
            assert_eq!(got.chantier, l["chantier"].as_str().unwrap());
            assert_eq!(got.copy, l["copy"].as_str().unwrap());
            assert_eq!(
                record(&c, "session", &got.session, "tool_ref"),
                Some(got.tool_ref.clone())
            );
        }
    }
}

#[test]
fn planted_roles_belong_to_their_phase_and_states_are_the_models() {
    let cycle = builtin_full();
    for profile in PROFILES {
        for r in rows(profile) {
            let phase = r["phase"].as_str().unwrap();
            let spec = cycle
                .iter()
                .find(|s| s.name == phase)
                .unwrap_or_else(|| panic!("phase {phase}"));
            let role = r["session"]["role"].as_str().unwrap();
            assert!(
                spec.roles.iter().any(|x| x == role),
                "{profile}: {role} not a role of {phase}"
            );
            let state = r["session"]["state"].as_str().unwrap();
            assert!(
                State::parse(state).is_some(),
                "{profile}: {state} is not a session state"
            );
        }
    }
}

#[test]
fn every_snapshot_key_is_planted_or_listed_as_unmapped() {
    let want = expected();
    let strs = |k: &str| -> Vec<String> {
        want[k]
            .as_array()
            .unwrap()
            .iter()
            .map(|x| x.as_str().unwrap().into())
            .collect()
    };
    let (mapped, unmapped) = (strs("mapped_keys"), strs("unmapped_keys"));
    for profile in PROFILES {
        let (_, p) = planted(profile);
        let mut count = 0;
        for r in rows(profile) {
            for (k, v) in r.as_object().unwrap() {
                let (m, u) = (mapped.contains(k), unmapped.contains(k));
                assert!(
                    m != u,
                    "{profile}: key {k} must be mapped or unmapped, exactly one"
                );
                if u {
                    let item = r["item"].as_str().unwrap();
                    let at = (
                        format!("{profile}/{item}/{k}"),
                        v.as_str().unwrap().to_string(),
                    );
                    assert!(
                        p.unmapped.contains(&at),
                        "{profile}: {k} missing from unmapped"
                    );
                    count += 1;
                }
            }
        }
        assert_eq!(
            p.unmapped.len(),
            count,
            "{profile}: nothing unmapped that the snapshot lacks"
        );
    }
}

#[test]
fn the_model_gaining_a_key_the_loader_does_not_map_fails_here() {
    let want = expected();
    let model: Vec<String> = Chantier::create(&builtin_full(), "x", 0)
        .fields()
        .iter()
        .map(|(k, _)| k.to_string())
        .collect();
    let known: Vec<String> = want["model_keys"]
        .as_array()
        .unwrap()
        .iter()
        .map(|k| k.as_str().unwrap().into())
        .collect();
    assert_eq!(
        model, known,
        "the model's keys changed: map it and update expected.json"
    );
    for k in want["unmapped_keys"].as_array().unwrap() {
        let k = k.as_str().unwrap();
        assert!(
            !model.iter().any(|m| m == k),
            "the model now holds {k}: map it and update expected.json"
        );
    }
}

/// ST-208 T-6: the loader maps `attempt` (the session record's text), so `expected.json` no
/// longer lists it as unmapped.
#[test]
fn expected_json_attempt_is_mapped() {
    let want = expected();
    let keys = |k: &str| -> Vec<String> {
        let list = want[k].as_array().unwrap();
        list.iter().map(|x| x.as_str().unwrap().into()).collect()
    };
    assert!(keys("mapped_keys").contains(&"attempt".to_string()));
    assert_eq!(keys("unmapped_keys"), ["pr", "note"]);
    for profile in PROFILES {
        let (_, p) = planted(profile);
        assert!(
            p.unmapped.iter().all(|(k, _)| !k.ends_with("/attempt")),
            "{profile}"
        );
    }
    let (c, _) = planted("s4");
    assert_eq!(record(&c, "session", "s-7", "attempt"), Some("7".into()));
}

#[test]
fn items_only_plant_at_a_path_writes_no_fake_copies_or_refs() {
    let c = ctx_bare("snap-items-only");
    let s = SqliteStore::open(&c.store, &Options::default()).unwrap();
    snapshot::plant_items_at(&s, "p", "s2", "/scratch/live-repo");
    let (all, _) = support::snapshot(&c.store);
    assert!(!all.is_empty());
    assert!(all.iter().all(|(_, w)| w.record.category == "chantier"));
    let repos: Vec<String> = all
        .iter()
        .filter_map(|(_, w)| match &w.change {
            anvil_core::Change::Field { name, value } if name.0 == "repo" => {
                Some(String::from_utf8_lossy(&value.0).into_owned())
            }
            _ => None,
        })
        .collect();
    assert_eq!(repos, ["/scratch/live-repo"; 1].repeat(rows("s2").len()));
}
