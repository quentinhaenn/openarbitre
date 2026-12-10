//! ST-50 T-1: the pure rules of the orchestrator (matrix rows 9, 14, 23, 29 to 32, 36, 38, 39, 41,
//! 44, 63, 68). Expected values are written out, not recomputed.

use arbitre_agents::orchestrator::*;
use arbitre_agents::session::{Refused, State};
use arbitre_agents::wake::{PushKind, push_text};
use proptest::prelude::*;

fn id<T>(r: Result<T, Refused>) -> &'static str {
    r.err().map_or("ok", |e| e.id)
}

#[test]
fn the_pseudo_work_item_is_orch_and_12_hex_and_a_valid_name() {
    assert_eq!(chantier_of("acme"), "orch-0724d383f4f6");
    assert_eq!(chantier_of("beta"), "orch-7627619b9546");
    assert!(arbitre_agents::session::valid_name(&chantier_of("acme")));
    assert!(reserved(&chantier_of("acme")));
}

#[test]
fn a_project_is_1_to_64_characters_trimmed_without_control() {
    assert_eq!(id(validate_project("")), "project_invalid");
    assert_eq!(id(validate_project("   ")), "project_invalid");
    assert_eq!(validate_project(" a ").unwrap(), "a");
    assert_eq!(
        validate_project(&"é".repeat(64)).unwrap().chars().count(),
        64
    );
    assert_eq!(id(validate_project(&"a".repeat(65))), "project_invalid");
    assert_eq!(id(validate_project("a\u{7}b")), "project_invalid");
    assert_eq!(id(validate_project("a\tb")), "project_invalid");
}

#[test]
fn only_the_prefix_orch_dash_is_reserved() {
    for (name, want) in [
        ("orch-0123456789ab", true),
        ("orch-", true),
        ("orch", false),
        ("orchestra", false),
        ("xorch-1", false),
    ] {
        assert_eq!(reserved(name), want, "{name}");
    }
}

#[test]
fn the_plain_launch_refuses_the_role_orchestrator_only() {
    assert_eq!(
        id(check_plain_role("orchestrator")),
        "use_orchestrator_start"
    );
    assert_eq!(id(check_plain_role("orchestrators")), "ok");
    assert_eq!(id(check_plain_role("developer")), "ok");
}

#[test]
fn say_needs_a_part_and_bounds_text_and_doing() {
    assert_eq!(id(validate_say(None, None)), "say_invalid");
    assert_eq!(id(validate_say(Some(""), None)), "say_invalid");
    assert_eq!(id(validate_say(Some("a"), None)), "ok");
    assert_eq!(id(validate_say(Some(&"a".repeat(4000)), None)), "ok");
    assert_eq!(
        id(validate_say(Some(&"a".repeat(4001)), None)),
        "say_invalid"
    );
    assert_eq!(id(validate_say(None, Some(""))), "say_invalid");
    assert_eq!(id(validate_say(None, Some("a"))), "ok");
    assert_eq!(id(validate_say(None, Some(&"a".repeat(140)))), "ok");
    assert_eq!(
        id(validate_say(None, Some(&"a".repeat(141)))),
        "say_invalid"
    );
    // a bad part refuses the whole call
    assert_eq!(
        id(validate_say(Some("ok"), Some(&"a".repeat(141)))),
        "say_invalid"
    );
    assert_eq!(
        id(validate_say(Some(&"a".repeat(4001)), Some("ok"))),
        "say_invalid"
    );
    // only control characters: empty after stripping
    assert_eq!(id(validate_say(Some("\u{7}"), None)), "say_invalid");
}

#[test]
fn say_collapses_doing_keeps_text_lines_and_removes_control_and_invisible_characters() {
    let s = validate_say(Some("a\u{7}b\nc"), Some("a\n  b")).unwrap();
    assert_eq!(s.text.as_deref(), Some("ab\nc"));
    assert_eq!(s.doing.as_deref(), Some("a b"));
    let s = validate_say(Some("x\u{202e}y\u{1b}[31mz"), Some("p\tq\u{200b}r")).unwrap();
    assert_eq!(s.text.as_deref(), Some("xyz"));
    assert_eq!(s.doing.as_deref(), Some("p qr"));
    assert_eq!(validate_say(None, Some("d")).unwrap().text, None);
    assert_eq!(validate_say(Some("t"), None).unwrap().doing, None);
}

#[test]
fn the_pilot_text_comes_out_of_the_line_a_push_stores() {
    let key = "push-0123456789abcdef";
    let real = push_text(
        &PushKind::Pilot {
            text: "where are we?",
        },
        key,
    );
    assert_eq!(
        real,
        "OpenArbitre: message from the pilot: where are we? [push-0123456789abcdef]"
    );
    assert_eq!(pilot_text(&real, key), "where are we?");
    // the literal shape ST-50 relies on
    assert_eq!(
        pilot_text("OpenArbitre: message from the pilot: hi [k1]", "k1"),
        "hi"
    );
    // odd lines come back whole
    assert_eq!(pilot_text("hello [k1]", "k1"), "hello [k1]");
    assert_eq!(
        pilot_text("OpenArbitre: message from the pilot: hi [k2]", "k1"),
        "OpenArbitre: message from the pilot: hi [k2]"
    );
    assert_eq!(
        pilot_text("OpenArbitre: message from the pilot: hi", "k1"),
        "OpenArbitre: message from the pilot: hi"
    );
    // an empty text
    let empty = push_text(&PushKind::Pilot { text: "" }, "k1");
    assert_eq!(pilot_text(&empty, "k1"), "");
}

#[test]
fn the_activity_shows_only_while_the_session_lives() {
    for (state, live) in [
        (State::Active, true),
        (State::WaitingPermission, true),
        (State::Inactive, true),
        (State::Unknown, true),
        (State::Stopped, false),
        (State::NotFound, false),
    ] {
        let want = if live { "reviewing" } else { "" };
        assert_eq!(doing_shown(state, "reviewing"), want, "{state:?}");
        assert_eq!(doing_shown(state, ""), "", "{state:?}");
    }
}

#[test]
fn the_first_instruction_is_literal_short_and_never_a_flag() {
    let p = prompt("acme");
    assert_eq!(
        p,
        "You are the orchestrator of the project acme. The pilot's messages reach you as \
         `OpenArbitre: message from the pilot: ...`. Answer, and say what you are doing now, \
         with the action agents.orchestrator.say (text for the pilot, doing for one line of \
         activity). Ask the pilot for anything that needs a decision through gestures; never \
         merge and never authorize."
    );
    assert!(p.chars().count() <= 1000);
    assert!(!p.starts_with('-'));
    assert!(prompt("a\u{7}b").starts_with("You are the orchestrator of the project ab."));
    assert!(prompt(&"p".repeat(64)).chars().count() <= 1000);
}

#[test]
fn one_orchestrator_per_project_whatever_its_state() {
    assert_eq!(id(check_unique(&[])), "ok");
    for state in [State::Active, State::Stopped] {
        let e = check_unique(&[("s-1".into(), state)]).unwrap_err();
        assert_eq!(e.id, "orchestrator_exists");
        assert_eq!(
            e.message,
            format!("s-1 already orchestrates this project ({})", state.as_str())
        );
    }
}

fn msg(at: u64, side: Side, id: &str) -> Msg {
    Msg {
        at,
        side,
        id: id.into(),
        session: String::new(),
        text: String::new(),
        state: String::new(),
        attempts: 0,
        error: String::new(),
        waiting_on: String::new(),
    }
}

fn ids(m: &[Msg]) -> Vec<&str> {
    m.iter().map(|m| m.id.as_str()).collect()
}

#[test]
fn the_thread_orders_by_time_then_the_pilot_first_then_id() {
    let t = thread(
        vec![msg(3, Side::Pilot, "push-z"), msg(1, Side::Pilot, "push-a")],
        vec![msg(2, Side::Orchestrator, "m-1")],
    );
    assert_eq!(ids(&t), ["push-a", "m-1", "push-z"]);
    // equal time: the pilot's push before the message, then by id
    let t = thread(
        vec![msg(5, Side::Pilot, "push-b")],
        vec![
            msg(5, Side::Orchestrator, "m-a"),
            msg(6, Side::Orchestrator, "m-2"),
            msg(6, Side::Orchestrator, "m-1"),
        ],
    );
    assert_eq!(ids(&t), ["push-b", "m-a", "m-1", "m-2"]);
    assert!(thread(vec![], vec![]).is_empty());
}

#[test]
fn the_thread_keeps_the_last_200_of_201() {
    let chat = |n: u64| -> Vec<Msg> {
        (0..n)
            .map(|i| msg(i, Side::Orchestrator, &format!("m-{i:03}")))
            .collect()
    };
    let t = thread(vec![], chat(201));
    assert_eq!(t.len(), 200);
    assert_eq!(t[0].id, "m-001");
    assert_eq!(t[199].id, "m-200");
    assert_eq!(thread(vec![], chat(200))[0].id, "m-000");
}

fn key(m: &Msg) -> (u64, Side, &String) {
    (m.at, m.side, &m.id)
}

proptest! {
    #[test]
    fn any_two_lists_give_a_sorted_thread_of_at_most_200_holding_the_last_200(
        a in proptest::collection::vec((0u64..50, 0usize..2), 0..250),
        b in proptest::collection::vec((0u64..50, 0usize..2), 0..250),
    ) {
        let build = |v: &[(u64, usize)], from: &str| -> Vec<Msg> {
            v.iter().enumerate().map(|(i, (at, s))| {
                let side = if *s == 0 { Side::Pilot } else { Side::Orchestrator };
                msg(*at, side, &format!("{from}-{i:03}"))
            }).collect()
        };
        let (pa, pb) = (build(&a, "a"), build(&b, "b"));
        let mut union: Vec<Msg> = pa.iter().chain(pb.iter()).cloned().collect();
        let t = thread(pa, pb);
        prop_assert!(t.len() <= 200);
        prop_assert!(t.windows(2).all(|w| key(&w[0]) <= key(&w[1])));
        union.sort_by(|x, y| key(x).cmp(&key(y)));
        let want = union.split_off(union.len().saturating_sub(200));
        prop_assert_eq!(t, want);
    }
}
fn s(v: &[&str]) -> Vec<String> {
    v.iter().map(|x| x.to_string()).collect()
}

#[test]
fn my_agent_has_its_own_first_instruction_and_projects_keep_theirs() {
    assert_eq!(MY_AGENT, "my:agent");
    let p = prompt(MY_AGENT);
    assert!(p.starts_with("You are the pilot's agent: you belong to no project"));
    assert!(p.chars().count() <= 1000);
    assert!(p.ends_with("never merge and never authorize."));
    assert!(!p.starts_with('-'));
    assert!(p.contains("global:employer or global:personal"));
    assert!(p.contains("arbitre.kg.search or arbitre.kg.read"));
    assert!(prompt("acme").starts_with("You are the orchestrator of the project acme."));
    assert!(prompt("acme").ends_with("never merge and never authorize."));
}

#[test]
fn cites_are_bounded_split_at_the_first_at_and_deduplicated() {
    let ok = |v: &[&str], t| validate_cites(&s(v), t);
    assert_eq!(ok(&[], false).unwrap(), Vec::<String>::new());
    assert_eq!(
        ok(&["k1@global:employer", "k2@acme"], true).unwrap(),
        s(&["k1@global:employer", "k2@acme"])
    );
    assert_eq!(id(ok(&["k1@acme"], false)), "say_invalid");
    let five = ["a@p", "b@p", "c@p", "d@p", "e@p"];
    assert_eq!(ok(&five, true).unwrap().len(), 5);
    assert_eq!(
        id(ok(&["a@p", "b@p", "c@p", "d@p", "e@p", "f@p"], true)),
        "say_invalid"
    );
    let big = |n: usize, m: usize| format!("{}@{}", "i".repeat(n), "s".repeat(m));
    assert_eq!(id(ok(&[&big(128, 64)], true)), "ok");
    assert_eq!(id(ok(&[&big(129, 1)], true)), "say_invalid");
    assert_eq!(id(ok(&[&big(1, 65)], true)), "say_invalid");
    for bad in [
        "nobody",
        "@acme",
        "k1@",
        "k\u{7}@a",
        "k1@a\nb",
        "k1@a\u{200b}",
    ] {
        assert_eq!(id(ok(&[bad], true)), "say_invalid", "{bad:?}");
    }
    assert_eq!(
        ok(&["k1@a", "k2@a", "k1@a"], true).unwrap(),
        s(&["k1@a", "k2@a"])
    );
    assert_eq!(ok(&["k1@global:a@b"], true).unwrap(), s(&["k1@global:a@b"]));
}

#[test]
fn a_cite_splits_at_its_first_at() {
    assert_eq!(
        split_cite("k1@global:employer"),
        Some(("k1", "global:employer"))
    );
    assert_eq!(split_cite("k1@a@b"), Some(("k1", "a@b")));
    assert_eq!(split_cite("k1"), None);
    assert_eq!(split_cite("@a"), None);
    assert_eq!(split_cite("k1@"), None);
}

#[test]
fn a_relay_is_both_parts_one_line_text_and_only_my_agent() {
    let r = validate_relay;
    assert_eq!(r(None, None, true, false).unwrap(), None);
    assert_eq!(r(None, None, false, true).unwrap(), None);
    assert_eq!(
        r(Some(" acme "), Some("3  points\nis fine"), true, true).unwrap(),
        Some(Relay {
            project: "acme".into(),
            text: "3 points is fine".into()
        })
    );
    assert_eq!(id(r(Some("acme"), None, true, true)), "say_invalid");
    assert_eq!(id(r(None, Some("x"), true, true)), "say_invalid");
    assert_eq!(id(r(Some("acme"), Some("x"), false, true)), "say_invalid");
    assert_eq!(id(r(Some("acme"), Some("x"), true, false)), "say_invalid");
    assert_eq!(
        id(r(Some("my:agent"), Some("x"), true, true)),
        "say_invalid"
    );
    assert_eq!(
        id(r(Some(" my:agent"), Some("x"), true, true)),
        "say_invalid"
    );
    assert_eq!(id(r(Some("acme"), Some("  "), true, true)), "say_invalid");
    let text = |n: usize| "a".repeat(n);
    for (n, want) in [(899, "ok"), (900, "ok"), (901, "say_invalid")] {
        assert_eq!(id(r(Some("acme"), Some(&text(n)), true, true)), want, "{n}");
    }
    assert_eq!(id(r(Some(&text(64)), Some("x"), true, true)), "ok");
    assert_eq!(id(r(Some(&text(65)), Some("x"), true, true)), "say_invalid");
}

#[test]
fn a_relay_body_is_prefixed_and_survives_the_push_line() {
    assert_eq!(relay_body("x"), "via my agent: x");
    let key = "k1";
    let body = relay_body("3 points is fine");
    let line = push_text(&PushKind::Pilot { text: &body }, key);
    assert_eq!(
        line,
        "OpenArbitre: message from the pilot: via my agent: 3 points is fine [k1]"
    );
    assert_eq!(pilot_text(&line, key), "via my agent: 3 points is fine");
}
