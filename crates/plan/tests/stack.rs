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
