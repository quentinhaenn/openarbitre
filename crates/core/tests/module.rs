//! ST-04 core: module store view, pre-scan, enabled state, reserved ids, `Ai` errors
//! (E-ST04-9; specs RG-ST04-1.5, 1.6, 2.2, 3.3 to 3.5; plan T-2).
mod support;

use std::collections::BTreeSet;

use arbitre_core::*;

const D: u128 = 7;

fn view<'a>(s: &'a SimStore, m: &'static str, c: &'a SimClock) -> ModuleStore<'a, SimStore> {
    ModuleStore::new(s, m, Author::CliUser, c)
}

fn put(id: &str, v: &str) -> (String, String, Change) {
    (
        "entry".into(),
        id.into(),
        Change::field("value", v.as_bytes()),
    )
}

fn action(name: &str) -> ActionDescriptor {
    ActionDescriptor {
        name: name.into(),
        summary: "s".into(),
        input: Schema::Object(vec![]),
        output: Schema::Object(vec![]),
        mutating: false,
        logged_as: LoggedAs::None,
        requires_network: BTreeSet::new(),
        pilot_only: false,
    }
}

#[test]
fn view_writes_land_in_its_namespace_only() {
    // E-ST04-9, matrix US-3 rows 1-2.
    let s = SimStore::new(DeviceId::from_u128(D));
    let c = SimClock::new(5_000);
    let (a, b) = (view(&s, "fake-a", &c), view(&s, "fake-b", &c));
    ready(a.apply(&[put("k", "1")])).expect("apply a");
    ready(b.apply(&[put("k", "2")])).expect("apply b");
    let all = ready(s.writes_since(Position::START)).expect("writes");
    let modules: Vec<_> = all.iter().map(|(_, w)| w.record.module.as_str()).collect();
    assert_eq!(modules, ["fake-a", "fake-b"]);
    let ra = ready(a.records("entry")).expect("records a");
    assert_eq!(ra.len(), 1);
    assert_eq!(ra[0].0, "k");
    assert!(ready(a.records("other")).expect("records").is_empty());
    let wa = ready(a.writes_of("entry", "k")).expect("writes a");
    assert_eq!(wa.len(), 1);
    assert_eq!(wa[0].change, put("k", "1").2);
    assert!(ready(a.state("entry", "k")).expect("state").is_some());
    assert!(ready(a.state("entry", "nope")).expect("state").is_none());
}

#[test]
fn view_stamps_with_its_clock_and_author() {
    let s = SimStore::new(DeviceId::from_u128(D));
    let c = SimClock::new(9_000);
    let v = ModuleStore::new(&s, "fake-a", Author::Assistant, &c);
    let w = ready(v.apply(&[put("k", "1")])).expect("apply");
    assert_eq!(w[0].author, Author::Assistant);
    assert!(w[0].stamp.l >= 9_000);
    assert_eq!(ready(v.device()).expect("device"), DeviceId::from_u128(D));
    assert_eq!(v.module(), "fake-a");
}

#[test]
fn pre_scan_reads_store_and_first_word() {
    // RG-ST04-2.2, 2.3; DA F-6.
    let p = |a: &[&'static str]| pre_scan(a);
    let cases: [(&[&str], Option<&str>, Option<&str>); 10] = [
        (&[], None, None),
        (&["--json"], None, None),
        (&["fake-a", "put"], None, Some("fake-a")),
        (
            &["--json", "--store", "p", "fake-a"],
            Some("p"),
            Some("fake-a"),
        ),
        (
            &["fake-a", "list", "--store", "p"],
            Some("p"),
            Some("fake-a"),
        ),
        (&["--store=p", "fake-a"], Some("p"), Some("fake-a")),
        (&["--store", "a", "x", "--store", "b"], Some("b"), Some("x")),
        (&["--store=", "x"], Some(""), Some("x")),
        (&["--", "fake-a"], None, None),
        (&["x", "--", "--store", "p"], None, Some("x")),
    ];
    for (args, store, word) in cases {
        let got = p(args);
        assert_eq!((got.store, got.first_word), (store, word), "{args:?}");
    }
}

#[test]
fn pre_scan_reads_json_before_the_terminator() {
    // RG-ST03-2.1 (was `main.rs` `json_mode`).
    assert!(pre_scan(&["x", "--json"]).json);
    assert!(!pre_scan(&["x", "--", "--json"]).json);
    assert!(!pre_scan(&[]).json);
    assert!(!pre_scan(&["x"]).json);
}

#[test]
fn state_record_is_per_device() {
    // RG-ST04-1.5, plan P-6.
    let r = state_record(DeviceId::from_u128(0xab));
    assert_eq!(
        (r.module.as_str(), r.category.as_str()),
        ("arbitre", "module-state")
    );
    assert_eq!(r.id, format!("{:032x}", 0xab));
}

#[test]
fn enabled_from_reads_only_ones_of_the_build() {
    // RG-ST04-1.6; DA F-15.
    let build = ["fake-a", "fake-b"];
    assert!(enabled_from(None, &build).is_empty());
    assert_eq!(
        enabled_from(None, &["fake-a", "plan"]),
        BTreeSet::from(["plan"])
    );
    let s = SimStore::new(DeviceId::from_u128(D));
    let c = SimClock::new(1);
    let rec = state_record(DeviceId::from_u128(D));
    let raw = |m: &str, v: &[u8]| LocalChange {
        record: rec.clone(),
        change: Change::field(m, v),
        author: Author::CliUser,
    };
    let on = LocalChange {
        change: state_change("fake-a", true),
        ..raw("fake-a", b"")
    };
    ready(s.apply_local(c.now(), &[on, raw("fake-b", b"x"), raw("gone", b"1")])).expect("apply");
    let st = ready(s.state(&rec)).expect("state").expect("present");
    assert_eq!(enabled_from(Some(&st), &build), BTreeSet::from(["fake-a"]));
    let off = LocalChange {
        change: state_change("fake-a", false),
        ..raw("fake-a", b"")
    };
    ready(s.apply_local(c.now() + 1, &[off])).expect("apply");
    let st = ready(s.state(&rec)).expect("state").expect("present");
    assert!(enabled_from(Some(&st), &build).is_empty());
}

#[test]
fn another_devices_state_record_leaves_this_device_unchanged() {
    // Matrix US-1 row 10, PROP-ST04-7.
    let (a, b) = (DeviceId::from_u128(D), DeviceId::from_u128(D + 1));
    let (sa, sb) = (SimStore::new(a), SimStore::new(b));
    let on = LocalChange {
        record: state_record(b),
        change: state_change("fake-a", true),
        author: Author::CliUser,
    };
    ready(sb.apply_local(1, &[on])).expect("apply on b");
    let batch: Vec<_> = ready(sb.writes_since(Position::START))
        .expect("writes")
        .into_iter()
        .map(|(_, w)| w)
        .collect();
    ready(sa.apply(&batch)).expect("merge on a");
    let mine = ready(sa.state(&state_record(a))).expect("state");
    assert!(enabled_from(mine.as_ref(), &["fake-a"]).is_empty());
    let theirs = ready(sa.state(&state_record(b))).expect("state");
    assert_eq!(
        enabled_from(theirs.as_ref(), &["fake-a"]),
        BTreeSet::from(["fake-a"])
    );
}

#[test]
fn state_change_values() {
    let f = |on| match state_change("fake-a", on) {
        Change::Field { name, value } => (name.0, value.0),
        Change::Delete => panic!("delete"),
    };
    assert_eq!(f(true), ("fake-a".to_string(), b"1".to_vec()));
    assert_eq!(f(false), ("fake-a".to_string(), b"0".to_vec()));
}

#[test]
fn catalogue_refuses_reserved_and_ill_formed_module_ids() {
    // RG-ST04-3.4; DA F-8.
    let foundation = [action("arbitre.module.list"), action("arbitre.test.echo")];
    let refused = |id: &str, needle: &str| {
        let e = Catalog::build(&foundation, &[(id, vec![])]).expect_err(id);
        assert!(e.message.contains(needle), "{id}: {}", e.message);
    };
    refused("arbitre", "foundation");
    refused("module", "reserved");
    refused("test", "reserved");
    refused("Fake", "ill-formed");
    refused("fake_a", "ill-formed");
    let c = Catalog::build(&foundation, &[("fake-a", vec![action("fake-a.put")])]).expect("valid");
    let names: Vec<_> = c.actions().iter().map(|a| a.name.as_str()).collect();
    assert_eq!(
        names,
        ["arbitre.module.list", "arbitre.test.echo", "fake-a.put"]
    );
}

#[test]
fn ai_errors_are_tool_errors_with_stable_ids() {
    // RG-ST04-3.5.
    for (e, id) in [
        (AiError::NotConfigured, "ai_not_configured"),
        (AiError::Unreachable, "ai_unreachable"),
        (AiError::KeyRefused, "ai_key_refused"),
        (AiError::Timeout, "ai_timeout"),
    ] {
        let a = ActionError::from(e);
        assert_eq!((a.category(), a.id()), (Category::ToolError, id));
    }
}

#[test]
fn check_pilot_lets_only_the_interface_user_run_a_pilot_only_action() {
    // RG-STA1-9.4, matrix US-9 row 4.
    let pilot = ActionDescriptor {
        mutating: true,
        pilot_only: true,
        ..action("x.approve")
    };
    for (author, ok) in [
        (Author::UiUser, true),
        (Author::CliUser, false),
        (Author::Assistant, false),
        (Author::System, false),
    ] {
        let got = check_pilot(&pilot, author);
        match (ok, got) {
            (true, Ok(())) => {}
            (false, Err(e)) => assert_eq!(
                (e.category(), e.id()),
                (Category::Refusal, "pilot_only"),
                "{author:?}"
            ),
            (_, got) => panic!("{author:?}: {got:?}"),
        }
    }
}

#[test]
fn check_pilot_ignores_the_author_of_an_ordinary_action() {
    for author in [
        Author::CliUser,
        Author::UiUser,
        Author::Assistant,
        Author::System,
    ] {
        assert_eq!(check_pilot(&action("x.go"), author), Ok(()), "{author:?}");
    }
}
fn mutating(name: &str) -> ActionDescriptor {
    ActionDescriptor {
        mutating: true,
        ..action(name)
    }
}

fn agent(session: Option<&str>) -> Principal {
    Principal::Agent {
        session: session.map(Into::into),
    }
}

#[test]
fn principal_author_mapping() {
    for (p, want) in [
        (Principal::Pilot, Author::UiUser),
        (Principal::LocalCli, Author::CliUser),
        (agent(None), Author::Assistant),
        (agent(Some("s1")), Author::Assistant),
        (Principal::UntrustedClient, Author::Assistant),
    ] {
        assert_eq!(p.author(), want, "{p:?}");
    }
}

#[test]
fn principal_session_only_for_agent_with_one() {
    assert_eq!(Principal::Pilot.session(), None);
    assert_eq!(Principal::LocalCli.session(), None);
    assert_eq!(agent(None).session(), None);
    assert_eq!(agent(Some("s1")).session(), Some("s1"));
    assert_eq!(Principal::UntrustedClient.session(), None);
}

#[test]
fn principal_is_pilot_for_pilot_only() {
    assert!(Principal::Pilot.is_pilot());
    for p in [
        Principal::LocalCli,
        agent(None),
        agent(Some("s1")),
        Principal::UntrustedClient,
    ] {
        assert!(!p.is_pilot(), "{p:?}");
    }
}

#[test]
fn check_pilot_admits_pilot_only() {
    let gated = ActionDescriptor {
        pilot_only: true,
        ..mutating("x.approve")
    };
    assert_eq!(check_principal(&gated, &Principal::Pilot), Ok(()));
    for p in [
        Principal::LocalCli,
        agent(None),
        agent(Some("s1")),
        Principal::UntrustedClient,
    ] {
        let e = check_principal(&gated, &p).unwrap_err();
        assert_eq!(
            (e.category(), e.id()),
            (Category::Refusal, "pilot_only"),
            "{p:?}"
        );
    }
    let open = mutating("x.go");
    for p in [
        Principal::Pilot,
        Principal::LocalCli,
        agent(None),
        agent(Some("s1")),
    ] {
        assert_eq!(check_principal(&open, &p), Ok(()), "{p:?}");
    }
}

#[test]
fn untrusted_client_refused_every_write() {
    let e = check_principal(&mutating("x.go"), &Principal::UntrustedClient).unwrap_err();
    assert_eq!(
        (e.category(), e.id()),
        (Category::Refusal, "principal_forbidden")
    );
    assert_eq!(
        check_principal(&mutating("x.go"), &agent(Some("s1"))),
        Ok(())
    );
    assert_eq!(
        check_principal(&action("x.read"), &Principal::UntrustedClient),
        Ok(())
    );
}
