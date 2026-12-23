//! ST-224 T-1: the table of RG-224-2, the texts, the places, the order.

use anvil_agents::result::*;

fn ask(what: &str) -> Event {
    Event::Await {
        what: what.into(),
        chantier: String::new(),
    }
}

fn give(result: &str) -> Event {
    Event::Deliver(Content {
        result: result.into(),
        place: "review:acme/app#7".into(),
        decision: String::new(),
    })
}

fn at(result: &str, place: &str, decision: &str) -> Event {
    Event::Deliver(Content {
        result: result.into(),
        place: place.into(),
        decision: decision.into(),
    })
}

fn go(row: Option<&Row>, e: &Event, by: &str, now: u64) -> Row {
    step(row, e, by, now).unwrap().expect("a change")
}

fn awaited() -> Row {
    go(None, &ask("the bench"), "session:s-2", 10)
}

fn ready() -> Row {
    go(Some(&awaited()), &give("12 s"), "session:s-1", 20)
}

fn closed() -> Row {
    go(Some(&ready()), &Event::Close { rev: 1 }, "pilot", 30)
}

fn no(row: Option<&Row>, e: &Event) -> (&'static str, String) {
    let r = step(row, e, "session:s-2", 99).unwrap_err();
    (r.id, r.field)
}

#[test]
fn a_request_then_its_result() {
    let a = awaited();
    assert_eq!(
        a,
        Row {
            what: "the bench".into(),
            chantier: String::new(),
            asked_by: "session:s-2".into(),
            asked_at: 10,
            state: State::Awaited,
            rev: 0,
            content: Content::default(),
            ready_by: String::new(),
            ready_at: 0,
            closed_at: 0,
        }
    );
    let r = ready();
    assert_eq!((r.state, r.rev, r.ready_at), (State::Ready, 1, 20));
    assert_eq!(r.ready_by, "session:s-1");
    assert_eq!(r.content.result, "12 s");
    assert_eq!((r.asked_by.as_str(), r.asked_at), ("session:s-2", 10));
    let c = closed();
    assert_eq!((c.state, c.rev, c.closed_at), (State::Closed, 1, 30));
    assert_eq!(c.content, r.content);
}

#[test]
fn the_same_event_twice_changes_nothing() {
    assert_eq!(
        step(Some(&awaited()), &ask("the bench"), "pilot", 99),
        Ok(None)
    );
    assert_eq!(step(Some(&ready()), &give("12 s"), "pilot", 99), Ok(None));
    assert_eq!(step(Some(&closed()), &give("12 s"), "pilot", 99), Ok(None));
    assert_eq!(
        step(Some(&closed()), &Event::Close { rev: 1 }, "pilot", 99),
        Ok(None)
    );
    assert_eq!(
        step(Some(&ready()), &ask("other words"), "pilot", 99),
        Ok(None)
    );
}

#[test]
fn a_request_said_again_in_other_words_is_replaced() {
    let r = go(Some(&awaited()), &ask("the bench, warm"), "pilot", 15);
    assert_eq!(
        (r.what.as_str(), r.state, r.rev),
        ("the bench, warm", State::Awaited, 0)
    );
    assert_eq!((r.asked_by.as_str(), r.asked_at), ("pilot", 10));
}

#[test]
fn a_correction_is_announced_again_even_after_the_close() {
    for from in [ready(), closed()] {
        let r = go(Some(&from), &give("14 s"), "session:s-2", 40);
        assert_eq!(
            (r.state, r.rev, r.ready_at, r.closed_at),
            (State::Ready, 2, 40, 0)
        );
        assert_eq!(
            (r.content.result.as_str(), r.ready_by.as_str()),
            ("14 s", "session:s-2")
        );
    }
    // the place and the decision are content too
    let moved = go(
        Some(&ready()),
        &at("12 s", "file:/tmp/a", ""),
        "session:s-2",
        40,
    );
    assert_eq!(moved.rev, 2);
    let asks = go(
        Some(&ready()),
        &at("12 s", "review:acme/app#7", "keep it?"),
        "session:s-2",
        40,
    );
    assert_eq!((asks.rev, asks.content.decision.as_str()), (2, "keep it?"));
}

#[test]
fn what_nobody_asked_for_is_refused_and_says_how_to_repair() {
    let r = step(None, &give("12 s"), "session:s-2", 9).unwrap_err();
    assert_eq!((r.id, r.field.as_str()), ("result_not_awaited", "key"));
    assert!(r.reason.contains("agents.result.await"), "{}", r.reason);
    let dropped = go(Some(&awaited()), &Event::Close { rev: 0 }, "pilot", 12);
    assert_eq!((dropped.state, dropped.rev), (State::Closed, 0));
    assert_eq!(no(Some(&dropped), &give("12 s")).0, "result_not_awaited");
    assert_eq!(
        no(None, &Event::Close { rev: 0 }),
        ("result_unknown", "key".into())
    );
    assert_eq!(
        no(Some(&closed()), &ask("the bench")),
        ("result_closed", "key".into())
    );
}

#[test]
fn a_close_that_did_not_read_the_last_result_is_refused() {
    assert_eq!(
        no(Some(&ready()), &Event::Close { rev: 0 }),
        ("rev_stale", "rev".into())
    );
    assert_eq!(
        no(Some(&ready()), &Event::Close { rev: 2 }),
        ("rev_stale", "rev".into())
    );
    assert_eq!(
        no(Some(&awaited()), &Event::Close { rev: 1 }),
        ("rev_stale", "rev".into())
    );
}

#[test]
fn texts_out_of_their_form_are_refused_with_their_field() {
    let bad = |e: &Event, field: &str| {
        for row in [None, Some(&ready())] {
            assert_eq!(no(row, e), ("result_invalid", field.into()), "{e:?}");
        }
    };
    bad(&ask(""), "what");
    bad(&ask("  "), "what");
    bad(&ask("a\nb"), "what");
    bad(&ask(&"é".repeat(201)), "what");
    let ch = |c: &str| Event::Await {
        what: "w".into(),
        chantier: c.into(),
    };
    bad(&ch("St 1"), "chantier");
    bad(&give(""), "result");
    bad(&give("1\n2\n3\n4"), "result");
    bad(&give(&"é".repeat(601)), "result");
    bad(&give("a\u{1b}[31mb"), "result");
    bad(&give("a\u{202e}b"), "result");
    bad(&give("a\tb"), "result");
    bad(&at("ok", "review:acme/app#7", "a\nb"), "decision");
    bad(&at("ok", "review:acme/app#7", &"é".repeat(201)), "decision");
    // at the bound
    assert!(step(None, &ask(&"é".repeat(200)), "session:s-2", 1).is_ok());
    assert!(step(None, &ch("st-1"), "session:s-2", 1).is_ok());
    let full = format!("{}\n2\n3", "é".repeat(596));
    assert!(step(Some(&awaited()), &give(&full), "session:s-2", 1).is_ok());
    assert!(
        step(
            Some(&awaited()),
            &at("ok", "chantier:st-1", &"é".repeat(200)),
            "session:s-2",
            1
        )
        .is_ok()
    );
}

#[test]
fn a_place_is_one_of_three_kinds() {
    for ok in [
        "review:acme/app#7",
        "review:a.b/c_d-e#1",
        "chantier:st-224",
        "file:/a/b.md",
    ] {
        assert!(
            step(Some(&awaited()), &at("ok", ok, ""), "session:s-2", 1).is_ok(),
            "{ok}"
        );
    }
    let long = format!("file:/{}", "a".repeat(495));
    for bad in [
        "",
        "acme/app#7",
        "review:acme/app",
        "review:acme/app#0",
        "review:acme/app#x",
        "review:/app#7",
        "review:a/b/c#7",
        "review:acme/app#007",
        "review:../app#7",
        "review:acme/.#7",
        "chantier:",
        "chantier:St 1",
        "file:a/b",
        "file:/a/../b",
        "file:/a\u{202e}b",
        "https://example.org",
        "javascript:alert(1)",
        "session:s-1",
        long.as_str(),
    ] {
        assert_eq!(
            no(Some(&awaited()), &at("ok", bad, "")),
            ("result_invalid", "where".into()),
            "{bad}"
        );
    }
    let edge = format!("file:/{}", "a".repeat(494));
    assert!(step(Some(&awaited()), &at("ok", &edge, ""), "session:s-2", 1).is_ok());
}

#[test]
fn a_key_is_a_short_plain_word() {
    assert_eq!(check_key("bench-2"), Ok(()));
    assert_eq!(check_key(&"a".repeat(64)), Ok(()));
    for bad in ["", "Bench", "a b", "a/b", "é", &"a".repeat(65)] {
        let r = check_key(bad).unwrap_err();
        assert_eq!((r.id, r.field.as_str()), ("result_invalid", "key"), "{bad}");
    }
}

#[test]
fn the_newest_ready_first_then_the_oldest_awaited() {
    let set = |r: Row, asked_at: u64, ready_at: u64| Row {
        asked_at,
        ready_at,
        ..r
    };
    let rows = vec![
        ("w-new", set(awaited(), 9, 0)),
        ("gone", closed()),
        ("r-old", set(ready(), 1, 5)),
        ("w-old", set(awaited(), 2, 0)),
        ("r-new-b", set(ready(), 1, 8)),
        ("r-new-a", set(ready(), 1, 8)),
    ];
    let keys: Vec<_> = listed(rows).into_iter().map(|(k, _)| k).collect();
    assert_eq!(keys, ["r-new-a", "r-new-b", "r-old", "w-old", "w-new"]);
}

#[test]
fn a_state_reads_back_what_it_writes() {
    for (s, w) in [
        (State::Awaited, "awaited"),
        (State::Ready, "ready"),
        (State::Closed, "closed"),
    ] {
        assert_eq!((s.as_str(), State::parse(w)), (w, Some(s)));
    }
    assert_eq!(State::parse("seen"), None);
}
