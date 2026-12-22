//! Generic conformance test: every toggleable module of the build, every registered surface
//! (ST-04 E-ST04-5; specs RG-ST04-4.2, 4.3, 5.1 to 5.3; plan P-15, P-16). Frozen: a new
//! module or surface joins without editing this file.

mod support;

use std::collections::BTreeSet;

use serde_json::{Value as Json, json};
use support::conformance::{
    ModuleInfo, allowed_write, last_position, minimal_input, modules, records_written_after,
    run_timed, subsets,
};
use support::network::{Mode, Observer};
use support::surfaces::cli::Cli;
use support::surfaces::{self, Called, Env, Surface};
use support::*;

const NOW: &str = "1768485900000";

/// Hosts each network kind may reach in open mode (RG-ST04-4.4): `(kind, host)`. Empty in
/// ST-04; an adapter story adds its rows.
const ALLOWED: &[(&str, &str)] = &[
    ("calendar", "oauth2.googleapis.com"),
    ("calendar", "www.googleapis.com"),
    ("ai", "api.anthropic.com"),
];

/// Fresh store, every toggleable module enabled, observer variables and pinned time applied.
fn fresh(tag: &str, observer: &Observer) -> Env {
    let mut vars = observer.env();
    vars.push(("ANVIL_TEST_NOW".into(), NOW.into()));
    vars.push(("ANVIL_SESSION".into(), "conformance".into()));
    let env = Env {
        store: tmp(tag).join("anvil.db"),
        vars,
    };
    for m in toggleable(&env) {
        switch(&env, &m.id, true);
    }
    env
}

fn toggleable(env: &Env) -> Vec<ModuleInfo> {
    modules(&env.store)
}

/// `args --json` on `env`.
fn exec(env: &Env, args: &[&str]) -> Run {
    let args = [args, &["--json"]].concat();
    run_timed(&mut on(&env.store, &env.vars, &args)).expect("no hang")
}

fn switch(env: &Env, m: &str, on: bool) {
    let verb = if on { "enable" } else { "disable" };
    let r = exec(env, &["module", verb, "--module", m]);
    assert_eq!(r.code, 0, "{verb} {m}: {}", r.stdout);
}

/// Checks 5 and 7 start from a code index prepared in `base` (`ANVIL_CONFORMANCE_INDEX=prepared`)
/// or build it at every call (`cold`, the default). `docs/decisions/conformance-index.md`.
fn start(check: &str, base: &Env) {
    let mode = std::env::var("ANVIL_CONFORMANCE_INDEX").unwrap_or_else(|_| "cold".into());
    assert!(
        ["cold", "prepared"].contains(&&*mode),
        "unknown mode {mode:?}"
    );
    let worth = match &*mode {
        "cold" => "complete",
        _ => "NOT evidence of full conformance",
    };
    println!("conformance {check}: {mode} index, {worth}");
    let index = base.store.with_file_name(INDEX);
    assert!(!index.exists(), "an index before the start");
    if mode == "prepared" {
        warm(base);
        assert!(index.exists(), "no index at {INDEX}: `copy` would miss it");
    }
}

/// The code index an action builds beside the store.
const INDEX: &str = "code-index.sqlite";

/// Builds the code index of `env` once: each later `copy` starts with its own copy of it.
fn warm(env: &Env) {
    let all = toggleable(env);
    let mut actions = all.iter().flat_map(|m| &m.actions);
    let map = actions.find(|a| a["name"] == "code.map");
    let map = map.expect("code.map");
    call(env, map);
    let again = call(env, map).doc;
    assert_eq!(again["data"]["stats"]["parsed"], 0, "not indexed: {again}");
}

/// Copy of the store file, and of the code index if there is one, into a new directory (same
/// device, same data). The copy shares nothing with `env`.
fn copy(env: &Env, tag: &str) -> Env {
    let store = tmp(tag).join("anvil.db");
    std::fs::copy(&env.store, &store).expect("copy store");
    let index = env.store.with_file_name(INDEX);
    if index.exists() {
        std::fs::copy(index, store.with_file_name(INDEX)).expect("copy index");
    }
    Env {
        store,
        vars: env.vars.clone(),
    }
}

/// `text` with each generated item id (`hash-device-l-c-index`, ST-106) replaced by `<id>`:
/// the HLC counter in it depends on how many writes the store saw, which differs between copies.
fn mask_ids(text: &str) -> String {
    let id = |t: &str| {
        let p: Vec<&str> = t.split('-').collect();
        p.len() == 5
            && p[0].len() == 8
            && p[1].len() == 32
            && p[..2]
                .iter()
                .all(|x| x.chars().all(|c| c.is_ascii_hexdigit()))
            && p[2..]
                .iter()
                .all(|x| !x.is_empty() && x.chars().all(|c| c.is_ascii_digit()))
    };
    let mut out = String::new();
    let mut tok = String::new();
    for c in text.chars().chain(std::iter::once(' ')) {
        if c.is_ascii_hexdigit() || c == '-' {
            tok.push(c);
            continue;
        }
        out.push_str(if id(&tok) { "<id>" } else { &tok });
        tok.clear();
        out.push(c);
    }
    out.pop();
    out
}

/// Action `a` with its minimal input, through the CLI surface (checks 1 to 6, P-15).
fn call(env: &Env, a: &Json) -> Called {
    Cli.call(env, a["name"].as_str().expect("name"), &input_of(a))
}

/// `law.verify` runs the tagged cargo tests (minutes, over the 10 s call bound); it is covered by
/// `wiring/law_tests.rs`.
fn runs_tests(a: &Json) -> bool {
    a["name"] == "law.verify"
}

/// `agents.reconcile` is refused to an agent session by design (RG-216-8: the pilot or the system),
/// and the MCP surface is an agent session: its result differs by surface; covered by wiring tests.
fn authority_by_surface(a: &Json) -> bool {
    a["name"] == "agents.reconcile"
}

fn names(m: &ModuleInfo) -> BTreeSet<String> {
    m.actions
        .iter()
        .map(|a| a["name"].as_str().expect("name").to_string())
        .collect()
}

fn input_of(a: &Json) -> Json {
    let schema: Json = serde_json::from_str(a["input"].as_str().expect("input schema text"))
        .expect("input schema is JSON");
    let mut input = minimal_input(&schema);
    if a["name"] == "law.compile" {
        input["check"] = json!(true); // runs in the checkout: never write laws/ there
    }
    input
}

fn surface_names(env: &Env) -> Vec<(String, BTreeSet<String>)> {
    surfaces::all()
        .iter()
        .map(|s| (s.name().to_string(), s.actions(env)))
        .collect()
}

/// Writes of namespace `m` and the shared item and edge records (RG-STA1-7.3), with their positions.
fn namespace(env: &Env, m: &str) -> Vec<(anvil_core::Position, anvil_core::Write)> {
    snapshot(&env.store)
        .0
        .into_iter()
        .filter(|(_, w)| allowed_write(m, &(w.record.module.clone(), w.record.category.clone())))
        .collect()
}

#[test]
fn checks_1_2_visible_when_enabled_hidden_and_refused_when_disabled() {
    let o = Observer::start(Mode::Cut);
    let c = fresh("conf-12", &o);
    for m in toggleable(&c) {
        let own = names(&m);
        for (s, seen) in surface_names(&c) {
            assert!(own.is_subset(&seen), "{s}: {} visible", m.id);
        }
        switch(&c, &m.id, false);
        for (s, seen) in surface_names(&c) {
            assert!(own.is_disjoint(&seen), "{s}: {} hidden", m.id);
        }
        let before = snapshot(&c.store);
        for a in &m.actions {
            assert_eq!(call(&c, a).code, 4, "{}", a["name"]);
        }
        assert_eq!(snapshot(&c.store), before, "{}: nothing written", m.id);
        switch(&c, &m.id, true);
    }
}

#[test]
fn checks_3_4_data_kept_and_namespace_isolated() {
    let o = Observer::start(Mode::Cut);
    let c = fresh("conf-34", &o);
    for m in toggleable(&c) {
        let after_setup = last_position(&c.store);
        for a in m.actions.iter().filter(|a| !runs_tests(a)) {
            call(&c, a);
        }
        for w in records_written_after(&c.store, after_setup) {
            assert!(allowed_write(&m.id, &w), "{} wrote {w:?}", m.id);
        }
        let before = namespace(&c, &m.id);
        switch(&c, &m.id, false);
        switch(&c, &m.id, true);
        assert_eq!(namespace(&c, &m.id), before, "{}: data kept", m.id);
    }
}

#[test]
fn check_5_every_subset_works_alone() {
    let o = Observer::start(Mode::Cut);
    let base = fresh("conf-5", &o);
    start("check 5", &base);
    let all = toggleable(&base);
    // Same data = same `(record, change)` pairs: stamps differ (`part` has extra writes).
    let data = |e: &Env, m: &str| -> Vec<_> {
        namespace(e, m)
            .into_iter()
            .map(|(_, w)| (w.record, w.change))
            .collect()
    };
    for subset in subsets(all.len()) {
        for m in subset.iter().map(|&i| &all[i]) {
            for a in m.actions.iter().filter(|a| !runs_tests(a)) {
                let full = copy(&base, "conf-5-full");
                let part = copy(&base, "conf-5-part");
                for (i, other) in all.iter().enumerate() {
                    if !subset.contains(&i) {
                        switch(&part, &other.id, false);
                    }
                }
                let (x, y) = (call(&full, a), call(&part, a));
                let doc = |c: &Called| mask_ids(&c.doc.to_string());
                assert_eq!((x.code, doc(&x)), (y.code, doc(&y)), "{}", a["name"]);
                let d = |e: &Env| mask_ids(&format!("{:?}", data(e, &m.id)));
                assert_eq!(d(&full), d(&part), "{}", a["name"]);
            }
        }
    }
}

#[test]
fn check_6_network_cut() {
    let o = Observer::start(Mode::Cut);
    let c = fresh("conf-6", &o);
    // Matrix US-4 row 6: the foundation actions, cut.
    assert_eq!(exec(&c, &["module", "list"]).code, 0);
    for m in toggleable(&c) {
        switch(&c, &m.id, false);
        switch(&c, &m.id, true);
    }
    assert!(o.take().is_empty(), "foundation actions tried the network");
    for m in toggleable(&c) {
        for a in m.actions.iter().filter(|a| !runs_tests(a)) {
            let r = call(&c, a);
            let seen = o.take();
            let declared = !a["requires_network"].as_array().expect("list").is_empty();
            if declared {
                assert!([0, 1, 3].contains(&r.code), "{}: {}", a["name"], r.doc);
                if r.code != 0 {
                    let (_, _, id) = failure(&r.doc);
                    assert!(!id.is_empty());
                }
            } else {
                assert!([0, 1].contains(&r.code), "{}: {}", a["name"], r.doc);
                assert!(seen.is_empty(), "{} tried the network", a["name"]);
            }
        }
    }
}

#[test]
fn check_6_network_open() {
    // RG-ST04-4.4, AC-4.3: every attempt targets a host allowed for a declared kind.
    let o = Observer::start(Mode::Open);
    let c = fresh("conf-6-open", &o);
    assert!(o.take().is_empty(), "foundation actions tried the network");
    for m in toggleable(&c) {
        for a in m.actions.iter().filter(|a| !runs_tests(a)) {
            let kinds: Vec<_> = a["requires_network"]
                .as_array()
                .expect("list")
                .iter()
                .map(|k| k.as_str().expect("kind"))
                .collect();
            call(&c, a);
            for at in o.take() {
                let allowed = ALLOWED
                    .iter()
                    .any(|(k, h)| kinds.contains(k) && *h == at.host);
                assert!(allowed, "{}: {}:{}", a["name"], at.host, at.port);
            }
        }
    }
}

/// Pilot-only action names of the catalogue (P-5), from the test action.
fn pilot_names(env: &Env) -> BTreeSet<String> {
    let r = exec(env, &["test", "pilot-actions"]);
    success(&doc(&r))["names"]
        .as_array()
        .expect("names")
        .iter()
        .map(|n| n.as_str().expect("name").to_string())
        .collect()
}

#[test]
fn check_7_parity_across_surfaces() {
    // RG-STA1-10.1: GUI \ pilot_only ⊆ CLI ⊆ MCP, same result on the intersection.
    let o = Observer::start(Mode::Cut);
    let base = fresh("conf-7", &o);
    let cold = copy(&base, "conf-7-cold");
    start("check 7", &base);
    let pilot = pilot_names(&base);
    let catalogue: BTreeSet<String> = toggleable(&base).iter().flat_map(names).collect();
    let all = surfaces::all();
    let seen: Vec<(&dyn Surface, BTreeSet<String>)> =
        all.iter().map(|s| (s.as_ref(), s.actions(&base))).collect();
    for (s, actions) in &seen {
        let modules_seen: BTreeSet<_> = actions
            .iter()
            .filter(|n| !n.starts_with("anvil.") && !pilot.contains(*n))
            .cloned()
            .collect();
        assert_eq!(modules_seen, catalogue, "{}", s.name());
        // New check: no pilot-only action on a surface that is not the GUI.
        assert!(
            s.pilot() || actions.is_disjoint(&pilot),
            "{} offers a pilot-only action",
            s.name()
        );
    }
    let of = |name: &str| seen.iter().find(|(s, _)| s.name() == name).map(|(_, a)| a);
    let gui = seen.iter().filter(|(s, _)| s.pilot());
    for (s, actions) in gui {
        if let Some(cli) = of("cli") {
            assert!(
                actions.difference(&pilot).all(|n| cli.contains(n)),
                "{}: not within the CLI",
                s.name()
            );
        }
    }
    if let (Some(cli), Some(mcp)) = (of("cli"), of("mcp")) {
        assert!(cli.is_subset(mcp), "CLI within MCP");
    }
    for m in toggleable(&base) {
        for a in m
            .actions
            .iter()
            .filter(|a| !runs_tests(a) && !authority_by_surface(a))
        {
            let name = a["name"].as_str().expect("name");
            // one index action is compared with no index, as every surface first meets it
            let from = if name == "code.map" { &cold } else { &base };
            let calls: Vec<_> = seen
                .iter()
                .filter(|(_, actions)| actions.contains(name))
                .map(|(s, _)| s.call(&copy(from, "conf-7-call"), name, &input_of(a)))
                .collect();
            for w in calls.windows(2) {
                assert_eq!((w[0].code, &w[0].doc), (w[1].code, &w[1].doc), "{name}");
            }
        }
    }
}

#[test]
fn fake_crud_scenario_offline() {
    // RG-ST04-4.2: the full scenario succeeds with the network cut.
    let o = Observer::start(Mode::Cut);
    let c = fresh("conf-crud", &o);
    o.take();
    for args in [
        &["fake-a", "put", "--key", "k", "--value", "1"][..],
        &["fake-a", "get", "--key", "k"],
        &["fake-a", "list"],
        &["fake-a", "update", "--key", "k", "--value", "2"],
        &["fake-a", "delete", "--key", "k"],
    ] {
        let r = exec(&c, args);
        assert_eq!(r.code, 0, "{args:?}: {}", r.stdout);
    }
    let r = exec(&c, &["fake-a", "get", "--key", "k"]);
    assert_eq!(r.code, 1, "deleted ⇒ refusal not_found");
    assert!(o.take().is_empty());
}

#[test]
fn subsets_are_each_module_alone() {
    assert_eq!(subsets(3), vec![vec![0], vec![1], vec![2]]);
    assert_eq!(subsets(0), Vec::<Vec<usize>>::new());
    assert_eq!(subsets(40).len(), 40);
}

#[test]
fn minimal_input_of_each_subset_type() {
    // RG-ST04-5.3, INV-ST04-7.
    let schema = json!({
        "type": "object",
        "additionalProperties": false,
        "required": ["s", "i", "e", "d", "b", "l"],
        "properties": {
            "s": {"type": "string", "minLength": 3},
            "i": {"type": "integer", "minimum": 5},
            "j": {"type": "integer"},
            "e": {"type": "string", "enum": ["low", "high"]},
            "d": {"type": "string", "format": "date"},
            "b": {"type": "boolean"},
            "l": {"type": "array", "items": {"type": "string"}},
            "o": {"type": "string"}
        }
    });
    assert_eq!(
        minimal_input(&schema),
        json!({"s": "aaa", "i": 5, "e": "low", "d": "2000-01-01", "b": false, "l": []})
    );
    let empty = json!({"type": "object", "properties": {}, "additionalProperties": false});
    assert_eq!(minimal_input(&empty), json!({}));
}

#[test]
fn law_compile_is_called_with_check_so_the_checkout_is_never_written() {
    let a = json!({
        "name": "law.compile",
        "input": r#"{"type":"object","properties":{"check":{"type":"boolean"}}}"#
    });
    assert_eq!(input_of(&a), json!({"check": true}));
    let other = json!({"name": "x.y", "input": r#"{"type":"object","properties":{}}"#});
    assert_eq!(input_of(&other), json!({}));
}
