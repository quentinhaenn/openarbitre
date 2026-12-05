//! ST-06 rank keys and stack order (RG-ST06-1.1, INV-ST06-1, matrix US-1 11 and 14).

use arbitre_plan::stack::*;

fn r(id: &str, rank: &str) -> Ranked {
    Ranked {
        id: id.into(),
        rank: rank.into(),
    }
}

#[test]
fn between_open_ends_and_literal_keys() {
    assert_eq!(between(None, None), "n");
    assert_eq!(between(Some("n"), None), "t");
    assert_eq!(between(None, Some("n")), "g");
    assert_eq!(between(Some("n"), Some("p")), "o");
    assert_eq!(between(Some("n"), Some("o")), "nn");
    assert_eq!(between(None, Some("b")), "an");
    assert_eq!(between(Some("z"), None), "zn");
}

#[test]
fn between_is_strict_and_never_ends_with_the_minimal_digit() {
    let keys = ["b", "bn", "n", "nb", "o", "z", "znz", "zz"];
    for (i, lo) in keys.iter().enumerate() {
        for hi in &keys[i + 1..] {
            let k = between(Some(lo), Some(hi));
            assert!(*lo < k.as_str() && k.as_str() < *hi, "{lo} {k} {hi}");
            assert!(!k.ends_with('a'));
        }
    }
}

#[test]
fn two_hundred_insertions_at_one_end_and_at_one_point_stay_ordered() {
    let mut ks: Vec<String> = vec!["n".into()];
    for _ in 0..200 {
        let k = between(None, Some(&ks[0]));
        assert!(k < ks[0]);
        ks.insert(0, k);
    }
    let mut ks: Vec<String> = vec!["b".into(), "z".into()];
    for _ in 0..200 {
        let k = between(Some(&ks[0]), Some(&ks[1]));
        assert!(ks[0] < k && k < ks[1]);
        ks[1] = k;
    }
    let mut ks: Vec<String> = vec!["n".into()];
    for _ in 0..200 {
        let k = between(ks.last().map(String::as_str), None);
        assert!(k > *ks.last().unwrap());
        ks.push(k);
    }
}

#[test]
fn spread_is_increasing_fixed_width_and_valid() {
    assert_eq!(spread(0), Vec::<String>::new());
    assert_eq!(spread(3), ["b", "c", "d"]);
    let s = spread(26);
    assert_eq!(
        (s[0].as_str(), s[24].as_str(), s[25].as_str()),
        ("bb", "bz", "cb")
    );
    let s = spread(1000);
    assert!(s.windows(2).all(|w| w[0] < w[1]));
    assert!(s.iter().all(|k| k.len() == 3 && !k.ends_with('a')));
}

#[test]
fn equal_ranks_are_ordered_by_id() {
    let v = stack_order(vec![r("b", "n"), r("c", "m"), r("a", "n")]);
    let ids: Vec<&str> = v.iter().map(|x| x.id.as_str()).collect();
    assert_eq!(ids, ["c", "a", "b"]);
}

// Insertion, move, apply (matrices US-1 and US-3).

use std::collections::{BTreeMap, BTreeSet};

fn stack_of(n: usize) -> Vec<Ranked> {
    spread(n)
        .into_iter()
        .enumerate()
        .map(|(i, rank)| Ranked {
            id: format!("e{}", i + 1),
            rank,
        })
        .collect()
}

fn apply(stack: &[Ranked], w: &[(String, String)]) -> Vec<Ranked> {
    let mut v = stack.to_vec();
    for (id, rank) in w {
        match v.iter_mut().find(|r| &r.id == id) {
            Some(r) => r.rank = rank.clone(),
            None => v.push(Ranked {
                id: id.clone(),
                rank: rank.clone(),
            }),
        }
    }
    stack_order(v)
}

fn ids(v: &[Ranked]) -> Vec<&str> {
    v.iter().map(|r| r.id.as_str()).collect()
}

#[test]
fn insertion_index_matrix_us3() {
    // stack scores 90, 40, 80; no current constraint
    let s = [90, 40, 80];
    assert_eq!(insertion_index(&s, None, 70, false), 1, "row 1: position 2");
    assert_eq!(insertion_index(&s, None, 10, false), 3, "row 2: last");
    assert_eq!(
        insertion_index(&s, None, 40, false),
        3,
        "row 3: no strictly lower score, so last"
    );
    assert_eq!(insertion_index(&[], None, 5, false), 0, "row 4");
    assert_eq!(
        insertion_index(&s, Some(0), 99, false),
        1,
        "row 5: never above the current"
    );
    assert_eq!(
        insertion_index(&s, Some(0), 5, true),
        0,
        "row 6: urgent takes the place"
    );
    assert_eq!(
        insertion_index(&[90, 80, 70, 60, 5], Some(3), 85, true),
        1,
        "row 7: urgent by score"
    );
    assert_eq!(
        insertion_index(&[90, 80, 70, 60], Some(3), 5, false),
        4,
        "after the current"
    );
}

#[test]
fn move_puts_the_item_there_and_keeps_the_others_in_order() {
    let st = stack_of(20);
    let w = move_to(&st, "e14", 1);
    let after = apply(&st, &w);
    assert_eq!(after[0].id, "e14");
    let rest: Vec<&str> = ids(&after)[1..].to_vec();
    let expect: Vec<String> = (1..=20)
        .filter(|&i| i != 14)
        .map(|i| format!("e{i}"))
        .collect();
    assert_eq!(rest, expect);
    assert_eq!(w.len(), 1, "one key is enough");
    let after = apply(&st, &move_to(&st, "e3", 20));
    assert_eq!(after[19].id, "e3");
    let after = apply(&st, &move_to(&st, "e1", 5));
    assert_eq!(&ids(&after)[3..6], ["e5", "e1", "e6"]);
}

#[test]
fn move_to_the_same_position_writes_nothing() {
    assert_eq!(move_to(&stack_of(20), "e3", 3), vec![]);
}

#[test]
fn equal_ranks_after_a_merge_are_separated_by_a_move_next_to_them() {
    let st = vec![
        Ranked {
            id: "a".into(),
            rank: "n".into(),
        },
        Ranked {
            id: "b".into(),
            rank: "n".into(),
        },
        Ranked {
            id: "c".into(),
            rank: "t".into(),
        },
    ];
    let after = apply(&st, &move_to(&st, "c", 2));
    assert_eq!(ids(&after), ["a", "c", "b"]);
    let ranks: BTreeSet<&str> = after.iter().map(|r| r.rank.as_str()).collect();
    assert_eq!(ranks.len(), 3, "total strict order");
}

#[test]
fn a_key_past_64_characters_triggers_a_respread_with_positions_unchanged() {
    let mut st = stack_of(3);
    st[0].rank = "b".repeat(63) + "b";
    st[1].rank = "b".repeat(63) + "c";
    assert_eq!(st[0].rank.len(), 64);
    let w = place(&st, 1, "x");
    assert_eq!(ids(&w), ["e1", "x", "e2", "e3"]);
    assert!(w.iter().all(|r| r.rank.len() <= 64));
    assert!(w.windows(2).all(|p| p[0].rank < p[1].rank));
    assert_eq!(w.iter().map(|r| r.rank.len()).max(), Some(1));
}

fn scored(ids: &[(&str, u32)]) -> BTreeMap<String, u32> {
    ids.iter().map(|(i, s)| (i.to_string(), *s)).collect()
}

#[test]
fn first_sight_inserts_one_by_one_each_seeing_the_previous() {
    let st = vec![
        Ranked {
            id: "a".into(),
            rank: "d".into(),
        },
        Ranked {
            id: "b".into(),
            rank: "n".into(),
        },
    ];
    let scores = scored(&[("a", 90), ("b", 40), ("x", 70), ("y", 70), ("z", 10)]);
    let un = [
        ("x".into(), false),
        ("y".into(), false),
        ("z".into(), false),
    ];
    let w = first_sight(&st, &un, &scores, &BTreeSet::new());
    let after = apply(&st, &w);
    // y (equal score to x) goes below x: strictly lower required, x is not lower
    assert_eq!(ids(&after), ["a", "x", "y", "b", "z"]);
    assert_eq!(first_sight(&after, &[], &scores, &BTreeSet::new()), vec![]);
}

#[test]
fn first_sight_never_puts_a_new_item_above_the_current_unless_urgent() {
    let st = stack_of(2);
    let scores = scored(&[("e1", 10), ("e2", 5), ("n", 99), ("u", 1)]);
    let eligible: BTreeSet<String> = ["e1".to_string(), "e2".to_string()].into();
    let after = apply(
        &st,
        &first_sight(&st, &[("n".into(), false)], &scores, &eligible),
    );
    assert_eq!(ids(&after), ["e1", "n", "e2"]);
    let after = apply(
        &st,
        &first_sight(&st, &[("u".into(), true)], &scores, &eligible),
    );
    assert_eq!(ids(&after), ["u", "e1", "e2"]);
}

#[test]
fn apply_order_leaves_the_proposed_order_and_counts_moves() {
    let st = stack_of(4);
    let proposed: Vec<String> = ["e3", "e1", "e2", "e4"].map(String::from).to_vec();
    let (w, moved) = apply_order(&st, &proposed);
    assert_eq!(moved, 3);
    assert_eq!(ids(&apply(&st, &w)), ["e3", "e1", "e2", "e4"]);
    let again = apply(&st, &w);
    assert_eq!(apply_order(&again, &proposed), (vec![], 0));
}
