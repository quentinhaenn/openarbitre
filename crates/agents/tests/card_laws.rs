//! Law `agents` (INV-01..03, REF-01..03) on generated launches and calls; each distinct input is recorded once for `law verify`.

use anvil_agents::adapters::claude_code::launch_args;
use anvil_agents::card::*;
use anvil_agents::launcher::LaunchSpec;
use anvil_ctdd::rt;
use proptest::prelude::*;
use proptest::test_runner::{Config, RngAlgorithm, TestRng, TestRunner};
use std::cell::RefCell;
use std::collections::BTreeSet;
use std::fmt::Debug;

const ROLES: [&str; 13] = [
    "planner",
    "specificateur",
    "architecte",
    "story-writer",
    "devil-advocate",
    "skeleton",
    "codeur",
    "reviewer",
    "orchestrator",
    "my-agent",
    "setup",
    "inbox-triager",
    "developer",
];

/// One law under test: records `rt::when` once per distinct input, so a repeated case adds no hit.
struct Law {
    id: &'static str,
    seen: RefCell<BTreeSet<String>>,
}

impl Law {
    fn new(id: &'static str) -> Self {
        Law {
            id,
            seen: RefCell::default(),
        }
    }

    fn when(&self, input: impl Debug, guard: bool) -> bool {
        if self.seen.borrow_mut().insert(format!("{input:?}")) {
            rt::when(self.id, guard);
        }
        guard
    }
}

/// Seeded runner: the same cases on every run, so `law verify` counts are stable.
fn run<S: Strategy>(strategy: S, test: impl Fn(S::Value) -> Result<(), TestCaseError>)
where
    S::Value: Debug,
{
    let mut runner = TestRunner::new_with_rng(
        Config::with_cases(256),
        TestRng::deterministic_rng(RngAlgorithm::ChaCha),
    );
    runner.run(&strategy, test).unwrap();
}

/// A role word: a table one, a near miss or noise.
fn role() -> impl Strategy<Value = String> {
    prop_oneof![
        prop::sample::select(&ROLES[..]).prop_map(String::from),
        prop::sample::select(&ROLES[..]).prop_map(|r| r.to_uppercase()),
        "[a-z-]{0,12}",
    ]
}

/// The `orchestrates` field of the session record.
fn orchestrates() -> impl Strategy<Value = String> {
    prop_oneof![Just(String::new()), Just("my:agent".into()), "[a-z:]{0,8}"]
}

/// An action: one of any card, a near miss of one, or noise (the empty name included).
fn action() -> impl Strategy<Value = String> {
    let every: Vec<&'static str> = CARDS
        .iter()
        .flat_map(|c| c.actions.iter().copied())
        .collect();
    prop_oneof![
        prop::sample::select(every.clone()).prop_map(String::from),
        prop::sample::select(every).prop_map(|a| format!("{a} ")),
        Just(String::new()),
        "[a-z]{1,8}\\.[a-z.-]{1,12}",
    ]
}

fn a_card() -> impl Strategy<Value = &'static RoleCard> {
    prop::sample::select(CARDS.iter().collect::<Vec<_>>())
}

// CTDD: INV-01
#[test]
fn every_card_a_launch_reaches_starts_in_auto_or_dont_ask() {
    let law = Law::new("INV-01");
    run((role(), orchestrates()), |(r, o)| {
        let card = card_of(&r, &o);
        if law.when(card.map(|c| c.role), card.is_some()) {
            let c = card.unwrap();
            let spec = LaunchSpec {
                prompt: Some("go".into()),
                mode: c.mode,
                tools: c.tools.map(String::from),
                ..LaunchSpec::default()
            };
            let args = launch_args(&spec);
            let at = args.iter().position(|a| a == "--permission-mode");
            let word = at.and_then(|i| args.get(i + 1)).map(String::as_str);
            prop_assert!(
                matches!(word, Some("auto" | "dontAsk")),
                "{}: {args:?}",
                c.role
            );
        }
        Ok(())
    });
}

// CTDD: INV-02
#[test]
fn a_listed_action_is_one_the_card_allows() {
    let law = Law::new("INV-02");
    run((a_card(), action()), |(c, a)| {
        if law.when((c.role, &a), listed_for(c, &a)) {
            prop_assert!(card_allows(c, &a), "{} lists {a:?}", c.role);
            prop_assert_eq!(check_action(c, &a), Ok(()));
        }
        Ok(())
    });
}

// CTDD: INV-03
#[test]
fn every_card_lets_through_its_output_and_question() {
    let law = Law::new("INV-03");
    run((role(), orchestrates()), |(r, o)| {
        let card = card_of(&r, &o);
        if law.when(card.map(|c| c.role), card.is_some()) {
            let c = card.unwrap();
            prop_assert!(c.actions.contains(&c.output), "{} output", c.role);
            prop_assert!(c.actions.contains(&c.question), "{} question", c.role);
            prop_assert_eq!(check_action(c, c.output), Ok(()));
            prop_assert_eq!(check_action(c, c.question), Ok(()));
        }
        Ok(())
    });
}

// CTDD: REF-01
#[test]
fn a_launch_of_a_role_without_a_card_is_refused_whatever_its_digest() {
    let law = Law::new("REF-01");
    let planner = digest(&CARDS[0]);
    let stored = prop_oneof![
        Just(None),
        Just(Some(planner)),
        "[0-9a-f]{16}".prop_map(Some)
    ];
    run((role(), stored), |(r, s)| {
        let gate = CardGate {
            role: &r,
            project: "p",
        };
        let got = gate.check("", s.as_deref());
        if law.when(&r, !has_card(&r)) {
            prop_assert_eq!(got, Err(role_has_no_card(&r)));
        } else {
            prop_assert_ne!(got.err().map(|e| e.id), Some("role_has_no_card"));
        }
        Ok(())
    });
}

// CTDD: REF-02
#[test]
fn a_launch_without_the_current_digest_accepted_is_refused() {
    let law = Law::new("REF-02");
    let pick = prop_oneof![
        Just(None),
        Just(Some(0usize)),
        (1usize..CARDS.len()).prop_map(Some)
    ];
    let case = (
        a_card(),
        "[a-z]{1,6}",
        pick,
        prop::option::of("[0-9a-f]{16}"),
    );
    run(case, |(c, project, pick, noise)| {
        let (role, orch) = match c.role {
            "my-agent" => ("orchestrator", "my:agent"),
            r => (r, ""),
        };
        // `Some(0)` stores the card's own digest, `Some(i)` the digest of another card.
        let stored = match pick {
            Some(0) => Some(digest(c)),
            Some(i) => Some(digest(
                &CARDS[(CARDS.iter().position(|x| x == c).unwrap() + i) % CARDS.len()],
            )),
            None => noise,
        };
        let gate = CardGate {
            role,
            project: &project,
        };
        let got = gate.check(orch, stored.as_deref());
        let current = stored.as_deref() == Some(digest(c).as_str());
        prop_assert_eq!(card_accepted(c, stored.as_deref()), current);
        if law.when(
            (c.role, &project, &stored),
            !card_accepted(c, stored.as_deref()),
        ) {
            prop_assert_eq!(got, Err(permissions_not_accepted(c.role, &project)));
        } else {
            prop_assert_eq!(got.map(|x| x.role), Ok(c.role));
        }
        Ok(())
    });
}

// CTDD: REF-03
#[test]
fn a_call_outside_the_card_is_refused_with_the_cards_id() {
    let law = Law::new("REF-03");
    run((a_card(), action()), |(c, a)| {
        let got = check_action(c, &a);
        if law.when((c.role, &a), !card_allows(c, &a)) {
            let e = got.expect_err(&a);
            prop_assert_eq!(e.id, c.refusal);
            prop_assert!(e.message.ends_with(&format!("call {a}")), "{}", e.message);
            prop_assert!(!listed_for(c, &a), "{} lists {a:?}", c.role);
        } else {
            prop_assert_eq!(got, Ok(()));
        }
        Ok(())
    });
}
