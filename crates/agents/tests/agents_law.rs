//! ST-209 T-4: the six rules of `laws/agents.law` read their cases (RG-209-33).
//! Each test reports `rt::when(id, case(input), the rule's own condition)` and asserts the production answer.

use anvil_agents::card::*;
use anvil_agents::refusal::{PERMISSIONS_NOT_ACCEPTED, ROLE_FORBIDDEN, ROLE_HAS_NO_CARD};
use anvil_ctdd::rt::{case, when};

fn every_action() -> Vec<&'static str> {
    let mut v: Vec<&str> = CARDS
        .iter()
        .flat_map(|c| c.actions.iter().copied())
        .collect();
    v.sort();
    v.dedup();
    v
}

// INV-01: its guard is the `\ensure` (always true); the 12 cards carry both modes.
// CTDD: INV-01, RG-209-33
#[test]
fn every_card_runs_in_auto_or_dont_ask() {
    for (i, c) in CARDS.iter().enumerate() {
        let want = if i < 10 { Mode::Auto } else { Mode::DontAsk };
        assert_eq!(c.mode, want, "{}", c.role);
        assert!(when(
            "INV-01",
            case(&(c.role, c.mode)),
            matches!(c.mode, Mode::Auto | Mode::DontAsk)
        ));
    }
}

// INV-02: listed implies allowed; guard sides: not listed (true), listed and allowed (true).
// CTDD: INV-02, RG-209-33
#[test]
fn a_listed_action_is_an_allowed_one() {
    let (mut listed, mut unlisted) = (0, 0);
    for c in &CARDS {
        for a in every_action() {
            let inside = c.actions.contains(&a);
            assert_eq!(listed_for(c, a), inside, "{} {a}", c.role);
            assert!(when(
                "INV-02",
                case(&(c.role, a)),
                !listed_for(c, a) || card_allows(c, a)
            ));
            if inside { listed += 1 } else { unlisted += 1 }
        }
    }
    assert!(listed >= 10 && unlisted >= 10);
}

// INV-03: output and question are among the actions.
// CTDD: INV-03, RG-209-33
#[test]
fn every_card_lists_its_output_and_question() {
    for c in &CARDS {
        assert!(when(
            "INV-03",
            case(&(c.role, c.output, c.question)),
            c.actions.contains(&c.output) && c.actions.contains(&c.question)
        ));
    }
    assert!(!card_allows(&CARDS[0], "agents.setup.submit"));
}

// REF-01: roles without a card are refused `role_has_no_card`; a role with a card is not.
// CTDD: REF-01, RG-209-33
#[test]
fn a_role_without_a_card_is_refused_and_a_role_with_one_is_not() {
    let none = [
        "",
        "ghost",
        "my-agent",
        "Planner",
        "planner ",
        "cycle",
        "root",
        "admin",
        "orchestrate",
        "setup2",
        "inbox_triager",
    ];
    for role in none {
        let gate = CardGate { role, project: "p" };
        assert!(when("REF-01", case(&gate), !has_card(role)), "{role}");
        assert_eq!(
            gate.check("", None).unwrap_err().id,
            ROLE_HAS_NO_CARD,
            "{role}"
        );
    }
    for c in &CARDS[..9] {
        let gate = CardGate {
            role: c.role,
            project: "p",
        };
        assert!(
            !when("REF-01", case(&gate), !has_card(c.role)),
            "{}",
            c.role
        );
        assert_ne!(gate.check("", None).unwrap_err().id, ROLE_HAS_NO_CARD);
    }
}

// REF-02: no accepted current digest for the project: refused `permissions_not_accepted`; the current digest passes.
// CTDD: REF-02, RG-209-33
#[test]
fn a_card_without_its_current_digest_is_refused_for_the_project() {
    for c in CARDS.iter().filter(|c| c.role != "my-agent") {
        let gate = CardGate {
            role: c.role,
            project: "proj",
        };
        for stored in [None, Some("0000000000000000")] {
            assert!(
                when("REF-02", case(&(gate, stored)), !card_accepted(c, stored)),
                "{} {stored:?}",
                c.role
            );
            let err = gate.check("", stored).unwrap_err();
            assert_eq!(err.id, PERMISSIONS_NOT_ACCEPTED, "{}", c.role);
        }
        let current = digest(c);
        let gate_ok = gate.check("", Some(current.as_str()));
        assert_eq!(gate_ok.unwrap().role, c.role);
        assert!(!when(
            "REF-02",
            case(&(gate, current.as_str())),
            !card_accepted(c, Some(current.as_str()))
        ));
    }
}

// REF-03: an action outside the card is refused with the card's id.
// CTDD: REF-03, RG-209-33
#[test]
fn an_action_outside_the_card_is_refused_with_its_id() {
    for c in &CARDS {
        for a in every_action() {
            let outside = !card_allows(c, a);
            assert_eq!(check_action(c, a).is_err(), outside, "{} {a}", c.role);
            if when("REF-03", case(&(c.role, a)), outside) {
                assert_eq!(
                    check_action(c, a).unwrap_err().id,
                    c.refusal,
                    "{} {a}",
                    c.role
                );
            }
        }
    }
    let planner = &CARDS[0];
    assert_eq!(
        check_action(planner, "agents.setup.submit").unwrap_err().id,
        ROLE_FORBIDDEN
    );
    assert_eq!(
        check_action(&CARDS[10], "agents.chantier.submit")
            .unwrap_err()
            .id,
        "setup_forbidden"
    );
}
