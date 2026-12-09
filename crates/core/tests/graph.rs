//! ST-A1 T-3: playable, unblocks, loops, parents (specs RG-STA1-2.1 to 2.5, 3.1, 3.2;
//! matrices US-2, US-3).
mod support;

use std::collections::BTreeSet;

use arbitre_core::*;
use proptest::prelude::*;
use support::items::*;

fn ids(v: &[&str]) -> BTreeSet<String> {
    v.iter().map(|s| s.to_string()).collect()
}

fn items(names: &[&str]) -> Vec<Item> {
    names.iter().map(|n| plan(n)).collect()
}

fn edges(pairs: &[(&str, &str)]) -> Vec<Edge> {
    pairs.iter().map(|(a, b)| edge(a, b)).collect()
}

#[test]
fn chain_and_diamond_counts() {
    let chain = (items(&["A", "B", "C"]), edges(&[("A", "B"), ("B", "C")]));
    assert_eq!(unblocks(&chain.0, &chain.1, "A"), 2);
    assert_eq!(unblocks_direct(&chain.0, &chain.1, "A"), 1);
    assert_eq!(unblocks(&chain.0, &chain.1, "C"), 0);
    assert_eq!(playable(&chain.0, &chain.1), ids(&["A"]));
    let d = (
        items(&["A", "B", "C", "D"]),
        edges(&[("A", "B"), ("A", "C"), ("B", "D"), ("C", "D")]),
    );
    assert_eq!(unblocks(&d.0, &d.1, "A"), 3);
    assert_eq!(unblocks_direct(&d.0, &d.1, "A"), 2);
    assert_eq!(unblocks(&d.0, &d.1, "unknown"), 0);
}

#[test]
fn done_blockers_do_not_block_and_count_nothing() {
    let its = vec![done("A"), plan("B"), plan("D")];
    let es = edges(&[("A", "B"), ("D", "B")]);
    // one done, one active blocker: B waits
    assert_eq!(playable(&its, &es), ids(&["D"]));
    assert_eq!(playable(&its, &edges(&[("A", "B")])), ids(&["B", "D"]));
    // a done item blocks nothing, and is not counted
    assert_eq!(unblocks(&its, &es, "A"), 0);
    assert_eq!(unblocks_direct(&its, &es, "A"), 0);
    assert_eq!(unblocks(&its, &es, "D"), 1);
    let chain = vec![plan("A"), done("B"), plan("C")];
    assert_eq!(unblocks(&chain, &edges(&[("A", "B"), ("B", "C")]), "A"), 0);
}

#[test]
fn only_active_work_items_are_playable() {
    let deleted = with(plan("x"), |i| i.stored = StoredStatus::Deleted);
    let knowledge = with(plan("k"), |i| i.kind = ItemType::Knowledge);
    let its = vec![done("d"), deleted, knowledge, plan("p")];
    assert_eq!(playable(&its, &[]), ids(&["p"]));
}

#[test]
fn unknown_blocker_still_blocks() {
    // US-4 row 8: a source item (stored active) blocks
    let x = it("X", Creator::Source("s".into()));
    assert_eq!(
        playable(&[x, plan("Y")], &edges(&[("X", "Y")])),
        ids(&["X"])
    );
}

#[test]
fn knowledge_dangling_and_retired_edges_are_ignored() {
    let k = with(plan("K"), |i| i.kind = ItemType::Knowledge);
    let its = vec![k, plan("A")];
    assert_eq!(playable(&its, &edges(&[("K", "A")])), ids(&["A"]));
    assert_eq!(unblocks(&its, &edges(&[("A", "K")]), "A"), 0);
    // dangling: Z absent
    let a = items(&["A"]);
    assert_eq!(playable(&a, &edges(&[("A", "Z"), ("Z", "A")])), ids(&["A"]));
    assert_eq!(
        cycles(&a, &edges(&[("A", "Z"), ("Z", "A")])),
        Vec::<Vec<String>>::new()
    );
    // retired
    let ab = items(&["A", "B"]);
    assert_eq!(playable(&ab, &[retired("A", "B")]), ids(&["A", "B"]));
    assert_eq!(unblocks(&ab, &[retired("A", "B")], "A"), 0);
    // another edge name is not a blocker
    let other = Edge {
        name: "relates".into(),
        ..edge("A", "B")
    };
    assert_eq!(playable(&ab, &[other]), ids(&["A", "B"]));
}

#[test]
fn received_loops_are_reported_and_not_playable() {
    let its = items(&["A", "B", "C", "D"]);
    let es = edges(&[("A", "B"), ("B", "A"), ("B", "C")]);
    assert_eq!(cycles(&its, &es), vec![vec!["A".to_string(), "B".into()]]);
    assert_eq!(playable(&its, &es), ids(&["D"]));
    let selfie = edges(&[("D", "D")]);
    assert_eq!(cycles(&its, &selfie), vec![vec!["D".to_string()]]);
    assert_eq!(playable(&its, &selfie), ids(&["A", "B", "C"]));
    // two loops, sorted
    let two = edges(&[("D", "C"), ("C", "D"), ("B", "A"), ("A", "B")]);
    assert_eq!(
        cycles(&its, &two),
        vec![
            vec!["A".to_string(), "B".into()],
            vec!["C".into(), "D".into()]
        ]
    );
    assert_eq!(
        cycles(&its, &edges(&[("A", "B")])),
        Vec::<Vec<String>>::new()
    );
}

#[test]
fn retiring_one_edge_breaks_the_loop() {
    let its = items(&["A", "B"]);
    let es = vec![edge("A", "B"), retired("B", "A")];
    assert_eq!(cycles(&its, &es), Vec::<Vec<String>>::new());
    assert_eq!(playable(&its, &es), ids(&["A"]));
}

#[test]
fn would_loop_cases() {
    let its = items(&["A", "B", "C"]);
    let es = edges(&[("A", "B"), ("B", "C")]);
    assert!(would_loop(&its, &es, "B", "A")); // row 5
    assert!(would_loop(&its, &es, "C", "A"));
    assert!(would_loop(&its, &es, "A", "A")); // row 6
    assert!(!would_loop(&its, &es, "A", "C"));
    assert!(would_loop(&its, &es, "C", "B"));
    // a retired edge does not carry the path (row 12 after retire)
    assert!(!would_loop(&its, &[retired("A", "B")], "B", "A"));
}

#[test]
fn parents_to_confirm_cases() {
    let child = |id: &str, p: &str, st: StoredStatus| {
        with(plan(id), |i| {
            i.parent = Some(p.into());
            i.stored = st;
        })
    };
    use StoredStatus::*;
    // 3: last child done
    let its = vec![
        plan("P"),
        child("C1", "P", Done),
        plan("Q"),
        child("C2", "Q", Active),
    ];
    assert_eq!(parents_to_confirm(&its), vec!["P".to_string()]);
    // 4: deleted child ignored
    let its = vec![plan("P"), child("C1", "P", Done), child("C2", "P", Deleted)];
    assert_eq!(parents_to_confirm(&its), vec!["P".to_string()]);
    // a parent already done is not asked; no child, not asked; sorted
    let its = vec![
        done("P"),
        child("C", "P", Done),
        plan("L"),
        plan("B"),
        child("c", "B", Done),
    ];
    assert_eq!(parents_to_confirm(&its), vec!["B".to_string()]);
    let its = vec![
        plan("Z"),
        child("z", "Z", Done),
        plan("A"),
        child("a", "A", Done),
    ];
    assert_eq!(parents_to_confirm(&its), vec!["A".to_string(), "Z".into()]);
}

// Oracle: transitive closure by Floyd-Warshall on an adjacency matrix.
fn closure(n: usize, es: &[(usize, usize)]) -> Vec<Vec<bool>> {
    let mut r = vec![vec![false; n]; n];
    for &(a, b) in es {
        r[a][b] = true;
    }
    for k in 0..n {
        for i in 0..n {
            for j in 0..n {
                if r[i][k] && r[k][j] {
                    r[i][j] = true;
                }
            }
        }
    }
    r
}

fn name(i: usize) -> String {
    format!("n{i}")
}

fn model(n: usize, states: &[u8], pairs: &[(usize, usize)]) -> (Vec<Item>, Vec<Edge>) {
    let its = (0..n)
        .map(|i| {
            with(plan(&name(i)), |it| {
                it.stored = [
                    StoredStatus::Active,
                    StoredStatus::Active,
                    StoredStatus::Done,
                ][states[i] as usize % 3];
            })
        })
        .collect();
    let es = pairs
        .iter()
        .map(|&(a, b)| edge(&name(a), &name(b)))
        .collect();
    (its, es)
}

proptest! {
    #![proptest_config(support::config())]

    #[test]
    fn graph_functions_match_the_closure_oracle(
        states in proptest::collection::vec(0u8..3, 6),
        pairs in proptest::collection::vec((0usize..6, 0usize..6), 0..14),
    ) {
        let (its, es) = model(6, &states, &pairs);
        let active: Vec<bool> = states.iter().map(|s| s % 3 != 2).collect();
        // edges among active items only, for counts
        let live: Vec<_> = pairs.iter().copied().filter(|&(a, b)| active[a] && active[b]).collect();
        let reach = closure(6, &live);
        let all = closure(6, &pairs);
        let mut expect_playable = BTreeSet::new();
        for i in 0..6 {
            let want = (0..6).filter(|&j| j != i && active[j] && reach[i][j]).count();
            prop_assert_eq!(unblocks(&its, &es, &name(i)), if active[i] { want } else { 0 });
            let direct = live.iter().filter(|&&(a, b)| a == i && b != i).map(|&(_, b)| b).collect::<BTreeSet<_>>().len();
            prop_assert_eq!(unblocks_direct(&its, &es, &name(i)), if active[i] { direct } else { 0 });
            let blocked = pairs.iter().any(|&(a, b)| b == i && active[a]);
            if active[i] && !blocked && !all[i][i] {
                expect_playable.insert(name(i));
            }
        }
        prop_assert_eq!(playable(&its, &es), expect_playable);
        // loops: members are exactly the nodes on a cycle
        let in_loop: BTreeSet<_> = cycles(&its, &es).into_iter().flatten().collect();
        let want: BTreeSet<_> = (0..6).filter(|&i| all[i][i]).map(name).collect();
        prop_assert_eq!(in_loop, want);
    }

    #[test]
    fn order_of_the_input_does_not_matter(
        states in proptest::collection::vec(0u8..3, 6),
        pairs in proptest::collection::vec((0usize..6, 0usize..6), 0..14),
        seed in any::<u64>(),
    ) {
        let (its, es) = model(6, &states, &pairs);
        let (mut its2, mut es2) = (its.clone(), es.clone());
        let rot = (seed % 6) as usize;
        its2.reverse();
        let n = its2.len();
        its2.rotate_left(rot % n);
        es2.reverse();
        if !es2.is_empty() { let k = rot % es2.len(); es2.rotate_left(k); }
        prop_assert_eq!(playable(&its, &es), playable(&its2, &es2));
        prop_assert_eq!(cycles(&its, &es), cycles(&its2, &es2));
        for i in 0..6 {
            prop_assert_eq!(unblocks(&its, &es, &name(i)), unblocks(&its2, &es2, &name(i)));
            prop_assert_eq!(unblocks_direct(&its, &es, &name(i)), unblocks_direct(&its2, &es2, &name(i)));
        }
    }

    #[test]
    fn would_loop_means_a_loop_after_adding(
        pairs in proptest::collection::vec((0usize..5, 0usize..5), 0..8),
        from in 0usize..5, to in 0usize..5,
    ) {
        // loop-free by construction: edges go up
        let pairs: Vec<_> = pairs.into_iter().filter(|(a, b)| a < b).collect();
        let (its, es) = model(5, &[0; 5], &pairs);
        let mut with_new = es.clone();
        with_new.push(edge(&name(from), &name(to)));
        let closes = !cycles(&its, &with_new).is_empty();
        prop_assert_eq!(would_loop(&its, &es, &name(from), &name(to)), closes);
    }
}
fn confirm_with(kids: &[StoredStatus]) -> Vec<String> {
    let mut its = vec![plan("P")];
    for (n, st) in kids.iter().enumerate() {
        its.push(with(plan(&format!("c{n}")), |i| {
            i.parent = Some("P".into());
            i.stored = *st;
        }));
    }
    parents_to_confirm(&its)
}

#[test]
fn parents_to_confirm_only_deleted_child() {
    assert_eq!(confirm_with(&[StoredStatus::Deleted]), Vec::<String>::new());
}

#[test]
fn parents_to_confirm_deleted_and_done() {
    let kids = [StoredStatus::Deleted, StoredStatus::Done];
    assert_eq!(confirm_with(&kids), vec!["P".to_string()]);
}

#[test]
fn parents_to_confirm_deleted_and_active() {
    let kids = [StoredStatus::Deleted, StoredStatus::Active];
    assert_eq!(confirm_with(&kids), Vec::<String>::new());
}

#[test]
fn parents_to_confirm_no_child() {
    assert_eq!(confirm_with(&[]), Vec::<String>::new());
}
