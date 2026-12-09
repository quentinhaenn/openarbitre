//! ST-A1 T-5: foundation item actions, caller, items written by modules through the real binary
//! (specs RG-STA1-1.3, 1.6, 1.8, 3.3, 5.1, 5.2, 7.3, 8.1; matrices US-1 row 7, 10; US-3 row 5; US-5; US-8).
mod support;

use std::path::PathBuf;

use arbitre_core::{Author, Change, LocalChange, RecordId, ready};
use arbitre_sqlite::{Options, SqliteStore};
use serde_json::Value as Json;
use support::*;

const NOW: u64 = 1_768_485_900_000;

struct Ctx {
    store: PathBuf,
    /// Pinned time, one more ms per call: two creations never share an id.
    tick: std::cell::Cell<u64>,
}

fn ctx(tag: &str) -> Ctx {
    let c = Ctx {
        store: tmp(tag).join("arbitre.db"),
        tick: 0.into(),
    };
    for m in ["fake-a", "fake-b"] {
        assert_eq!(c.go(&["module", "enable", "--module", m]).0, 0);
    }
    c
}

impl Ctx {
    /// `(exit code, data or error document)` of `args --json`.
    fn go(&self, args: &[&str]) -> (i32, Json) {
        let args = [args, &["--json"]].concat();
        let mut c = on(&self.store, &[], &args);
        self.tick.set(self.tick.get() + 1);
        c.env("ARBITRE_TEST_NOW", (NOW + self.tick.get()).to_string());
        let r = run(&mut c);
        let d = doc(&r);
        let body = if r.code == 0 { success(&d) } else { d };
        (r.code, body)
    }

    fn ok(&self, args: &[&str]) -> Json {
        let (code, d) = self.go(args);
        assert_eq!(code, 0, "{args:?}: {d}");
        d
    }

    fn refused(&self, args: &[&str]) -> String {
        let (code, d) = self.go(args);
        assert_eq!(code, 1, "{args:?}: {d}");
        failure(&d).2
    }

    fn add(&self, module: &str, title: &str) -> String {
        let id = self.ok(&[module, "item-add", "--title", title]);
        id["id"].as_str().expect("id").to_string()
    }

    fn items(&self) -> Json {
        self.ok(&["item", "list"])
    }

    fn row(&self, id: &str) -> Json {
        let list = self.items();
        let rows = list["items"].as_array().expect("items");
        rows.iter().find(|r| r["id"] == id).expect("listed").clone()
    }
}

#[test]
fn caller_comes_from_the_session_variable() {
    // US-8 rows 1 to 3
    let c = ctx("caller");
    let go = |set: Option<&str>| {
        let mut cmd = on(&c.store, &[], &["test", "caller", "--json"]);
        cmd.env_remove("ARBITRE_SESSION");
        if let Some(v) = set {
            cmd.env("ARBITRE_SESSION", v);
        }
        success(&doc(&run(&mut cmd)))
    };
    assert_eq!(go(Some("s1"))["caller"], "s1");
    assert!(go(None).get("caller").is_none());
    assert!(go(Some("")).get("caller").is_none());
}

#[test]
fn a_module_creates_an_item_listed_with_its_creator_and_derived_fields() {
    // US-1 rows 1 and 7; INV-STA1-3
    let c = ctx("list");
    let a = c.add("fake-a", "Hello");
    let (hash, rest) = a.split_once('-').expect("hash-device-time-index");
    assert_eq!(hash.len(), 8);
    let (device, rest) = rest.split_once('-').expect("device-time-index");
    assert_eq!(device.len(), 32);
    // ST-106: the seed is the reserved HLC stamp, `l-c`, then the index.
    let parts: Vec<&str> = rest.split('-').collect();
    assert_eq!(parts.len(), 3, "l-c-index: {a}");
    assert!(
        parts[0].parse::<u64>().unwrap() > NOW && parts[2] == "0",
        "{a}"
    );
    let list = c.items();
    assert_eq!(list["bad_records"], serde_json::json!([]));
    let row = c.row(&a);
    for (k, v) in [
        ("title", "Hello"),
        ("type", "gesture"),
        ("stored_status", "active"),
        ("status", "active"),
        ("creator", "fake-a"),
        ("recipient", "pilot"),
    ] {
        assert_eq!(row[k], v, "{k}");
    }
    assert_eq!(
        (&row["playable"], &row["unblocks"], &row["unblocks_direct"]),
        (&true.into(), &0.into(), &0.into())
    );
    // the module's own record was written in the same apply
    let shown = c.ok(&["item", "show", "--id", &a]);
    assert_eq!(shown["creator"], "fake-a");
    assert_eq!(shown["edges"], serde_json::json!([]));
}

#[test]
fn blocking_retiring_restoring_and_closing() {
    // US-5, US-2
    let c = ctx("block");
    let (a, b) = (c.add("fake-a", "A"), c.add("fake-a", "B"));
    c.ok(&["fake-a", "item-block", "--from", &a, "--to", &b]);
    assert_eq!(c.row(&b)["playable"], false);
    assert_eq!(
        (
            c.row(&a)["unblocks"].clone(),
            c.row(&a)["unblocks_direct"].clone()
        ),
        (1.into(), 1.into())
    );
    // a local loop is refused
    assert_eq!(
        c.refused(&["fake-a", "item-block", "--from", &b, "--to", &a]),
        "edge_loop"
    );
    // the edge is visible from both ends
    let edge_id = c.ok(&["item", "show", "--id", &a])["edges"][0]["id"]
        .as_str()
        .unwrap()
        .to_string();
    let seen_from_b = c.ok(&["item", "show", "--id", &b]);
    assert_eq!(seen_from_b["edges"][0]["from"], a.as_str());
    assert_eq!(seen_from_b["edges"][0]["to"], b.as_str());
    assert_eq!(seen_from_b["edges"][0]["retired"], false);
    // retire, twice
    let r = c.ok(&["item", "edge", "retire", "--id", &edge_id]);
    assert_eq!((&r["retired"], &r["changed"]), (&true.into(), &true.into()));
    assert_eq!(
        c.ok(&["item", "edge", "retire", "--id", &edge_id])["changed"],
        false
    );
    assert_eq!(c.row(&b)["playable"], true);
    // a module re-adding the edge un-retires it (non-source actor)
    c.ok(&["fake-a", "item-block", "--from", &a, "--to", &b]);
    assert_eq!(c.row(&b)["playable"], false);
    c.ok(&["item", "edge", "retire", "--id", &edge_id]);
    let r = c.ok(&["item", "edge", "restore", "--id", &edge_id]);
    assert_eq!(
        (&r["retired"], &r["changed"]),
        (&false.into(), &true.into())
    );
    assert_eq!(c.row(&b)["playable"], false);
    // closing: only the creator (or the pilot) closes a module's item
    assert_eq!(
        c.refused(&["fake-b", "item-close", "--id", &a]),
        "actor_forbidden"
    );
    c.ok(&["fake-a", "item-close", "--id", &a]);
    let done = c.row(&a);
    assert_eq!(
        (&done["stored_status"], &done["status"]),
        (&"done".into(), &"done".into())
    );
    assert_eq!(c.row(&b)["playable"], true);
}

#[test]
fn a_disabled_creator_keeps_blocking_and_keeps_its_items() {
    // US-3 row 5; INV-STA1-11
    let c = ctx("disabled");
    let (a, b) = (c.add("fake-a", "A"), c.add("fake-a", "B"));
    c.ok(&["fake-a", "item-block", "--from", &a, "--to", &b]);
    c.ok(&["module", "disable", "--module", "fake-a"]);
    assert_eq!(c.row(&b)["playable"], false);
    assert_eq!(c.row(&a)["creator"], "fake-a");
}

#[test]
fn unknown_ids_are_refused_with_their_own_id() {
    let c = ctx("unknown");
    let a = c.add("fake-a", "A");
    assert_eq!(
        c.refused(&["item", "show", "--id", "nope"]),
        "item_not_found"
    );
    assert_eq!(
        c.refused(&["item", "edge", "retire", "--id", "nope"]),
        "edge_not_found"
    );
    assert_eq!(
        c.refused(&["item", "edge", "restore", "--id", "nope"]),
        "edge_not_found"
    );
    assert_eq!(
        c.refused(&["fake-a", "item-block", "--from", &a, "--to", "nope"]),
        "item_not_found"
    );
    assert_eq!(
        c.refused(&["fake-a", "item-close", "--id", "nope"]),
        "item_not_found"
    );
}

#[test]
fn a_bad_stored_record_is_listed_and_does_not_fail_the_call() {
    // US-1 row 10; RG-STA1-1.6
    let c = ctx("bad");
    let a = c.add("fake-a", "A");
    {
        let s = SqliteStore::open(&c.store, &Options::default()).expect("open");
        let bad = LocalChange {
            record: RecordId {
                module: "arbitre".into(),
                category: "item".into(),
                id: "bad".into(),
            },
            change: Change::field("title", b"\"\""),
            author: Author::System,
        };
        ready(arbitre_core::Store::apply_local(&s, 1, &[bad])).expect("write");
    }
    let list = c.items();
    assert_eq!(list["items"].as_array().unwrap().len(), 1);
    assert_eq!(list["items"][0]["id"], a.as_str());
    let bad = list["bad_records"].as_array().unwrap();
    assert_eq!(bad.len(), 1);
    assert_eq!(bad[0]["record"], "bad");
    assert!(!bad[0]["reason"].as_str().unwrap().is_empty());
    // human output too
    let r = run(&mut on(&c.store, &[], &["item", "list"]));
    assert_eq!(r.code, 0);
    assert!(r.stdout.contains("bad_records.record: bad"), "{}", r.stdout);
}

#[test]
fn item_list_filters() {
    let c = ctx("filters");
    let (a, b) = (c.add("fake-a", "A"), c.add("fake-a", "B"));
    c.ok(&["fake-a", "item-close", "--id", &a]);
    let ids = |args: &[&str]| -> Vec<String> {
        c.ok(args)["items"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| r["id"].as_str().unwrap().to_string())
            .collect()
    };
    assert_eq!(ids(&["item", "list", "--status", "done"]), vec![a.clone()]);
    assert_eq!(
        ids(&["item", "list", "--status", "active"]),
        vec![b.clone()]
    );
    assert_eq!(
        ids(&["item", "list", "--type", "knowledge"]),
        Vec::<String>::new()
    );
    assert_eq!(ids(&["item", "list", "--recipient", "pilot"]).len(), 2);
    assert_eq!(
        ids(&["item", "list", "--recipient", "agent"]),
        Vec::<String>::new()
    );
    assert_eq!(
        c.refused(&["item", "list", "--type", "thing"]),
        "item_invalid"
    );
    // creation order
    assert_eq!(ids(&["item", "list"]), [a, b]);
}

#[test]
fn where_lists_what_is_unfinished_the_same_on_every_surface_rows_68_to_71() {
    // RG-ST38b-5.1: no done item, creation order, the same document on the CLI and the tool server
    let c = ctx("where");
    let (a, b, d) = (
        c.add("fake-a", "A"),
        c.add("fake-a", "B"),
        c.add("fake-a", "C"),
    );
    c.ok(&["fake-a", "item-close", "--id", &b]);
    let out = c.ok(&["item", "where"]);
    let ids: Vec<&str> = out["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["id"].as_str().unwrap())
        .collect();
    assert_eq!(ids, [a.as_str(), d.as_str()]);
    assert!(
        out["items"]
            .as_array()
            .unwrap()
            .iter()
            .all(|r| r["waiting_pilot"] == true)
    );
    assert_eq!(
        out["counts"],
        serde_json::json!({"waiting_pilot": 2, "active": 2, "unknown": 0})
    );
    // the same after a restart (every call is a new process) and on the tool server
    assert_eq!(c.ok(&["item", "where"]), out);
    let mut client = support::surfaces::mcp::Client::spawn(&mut on(&c.store, &[], &["mcp"]));
    client.handshake();
    let r = client.call("arbitre_item_where", serde_json::json!({}));
    assert_eq!(r["structuredContent"]["data"], out);
    // nothing alive: an empty list and zero counts
    c.ok(&["fake-a", "item-close", "--id", &a]);
    c.ok(&["fake-a", "item-close", "--id", &d]);
    let none = c.ok(&["item", "where"]);
    assert_eq!(none["items"], serde_json::json!([]));
    assert_eq!(
        none["counts"],
        serde_json::json!({"waiting_pilot": 0, "active": 0, "unknown": 0})
    );
}
