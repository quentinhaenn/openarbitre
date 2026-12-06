//! `contradictions`: a pure function over the active knowledge and edges of one scope (RG-ST42-2.1).

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;

use crate::tbox::{Sort, Tbox, normal_form};

/// An active knowledge as the rule sees it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Node {
    pub id: String,
    /// Text of the key of a keyed individual.
    pub key: Option<String>,
    pub statement: String,
}

/// An active edge.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Edge {
    pub id: String,
    pub name: String,
    pub from: String,
    /// A knowledge id, or a class name for `kind_of`.
    pub to: String,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Motif {
    /// Two knowledge linked by `contradicts`.
    Explicit,
    /// Two edges of a single-valued relation with different values.
    SingleValued(String),
    /// Two `kind_of` edges of one individual with disjoint classes.
    Disjoint,
}

/// An unordered pair (`a <= b`) with its motif; ids are knowledge ids (explicit) or edge ids.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Pair {
    pub motif: Motif,
    pub a: String,
    pub b: String,
}

impl Pair {
    pub fn new(motif: Motif, x: &str, y: &str) -> Self {
        let (a, b) = if x <= y { (x, y) } else { (y, x) };
        Self {
            motif,
            a: a.into(),
            b: b.into(),
        }
    }
}

/// Value of the target of a single-valued edge: the key of a keyed individual, else the statement
/// in normal form.
fn value(n: &Node) -> String {
    n.key.clone().unwrap_or_else(|| normal_form(&n.statement))
}

/// The pairs in contradiction, minus those declared `compatible` for their motif. Same set
/// whatever the order of the inputs; an edge with a missing endpoint is skipped.
pub fn contradictions(
    nodes: &[Node],
    edges: &[Edge],
    tbox: &Tbox,
    compatible: &BTreeSet<Pair>,
) -> BTreeSet<Pair> {
    let by_id: BTreeMap<&str, &Node> = nodes.iter().map(|n| (n.id.as_str(), n)).collect();
    let mut out = BTreeSet::new();
    for e in edges.iter().filter(|e| e.name == "contradicts") {
        if by_id.contains_key(e.from.as_str())
            && by_id.contains_key(e.to.as_str())
            && e.from != e.to
        {
            out.insert(Pair::new(Motif::Explicit, &e.from, &e.to));
        }
    }
    for r in tbox
        .entries()
        .filter(|r| r.sort == Sort::Relation && r.single_valued)
    {
        let live: alloc::vec::Vec<(&Edge, String)> = edges
            .iter()
            .filter(|e| normal_form(&e.name) == r.name && by_id.contains_key(e.from.as_str()))
            .filter_map(|e| by_id.get(e.to.as_str()).map(|t| (e, value(t))))
            .collect();
        for (i, (e1, v1)) in live.iter().enumerate() {
            for (e2, v2) in &live[i + 1..] {
                if e1.from == e2.from && v1 != v2 {
                    out.insert(Pair::new(
                        Motif::SingleValued(r.name.clone()),
                        &e1.id,
                        &e2.id,
                    ));
                }
            }
        }
    }
    let kind_of: alloc::vec::Vec<&Edge> = edges
        .iter()
        .filter(|e| e.name == "kind_of" && by_id.contains_key(e.from.as_str()))
        .collect();
    for (i, e1) in kind_of.iter().enumerate() {
        for e2 in &kind_of[i + 1..] {
            let (c1, c2) = (normal_form(&e1.to), normal_form(&e2.to));
            let disjoint = |x: &str, y: &str| {
                tbox.entry(x)
                    .is_some_and(|e| e.disjoint_with.iter().any(|d| d == y))
            };
            if e1.from == e2.from && (disjoint(&c1, &c2) || disjoint(&c2, &c1)) {
                out.insert(Pair::new(Motif::Disjoint, &e1.id, &e2.id));
            }
        }
    }
    out.retain(|p| !compatible.contains(p));
    out
}

#[cfg(test)]
mod tests {
    use alloc::vec;
    use alloc::vec::Vec;

    use proptest::prelude::*;

    use super::*;
    use crate::tbox::{Change, Entry};

    fn node(id: &str, key: Option<&str>, st: &str) -> Node {
        Node {
            id: id.into(),
            key: key.map(Into::into),
            statement: st.into(),
        }
    }

    fn edge(id: &str, name: &str, from: &str, to: &str) -> Edge {
        Edge {
            id: id.into(),
            name: name.into(),
            from: from.into(),
            to: to.into(),
        }
    }

    fn with_version_min() -> Tbox {
        let e = Entry::relation("version_min", &[], &[], true);
        Tbox::base().apply(2, &Change::Add(e)).unwrap()
    }

    fn none() -> BTreeSet<Pair> {
        BTreeSet::new()
    }

    #[test]
    fn explicit_contradicts_gives_one_unordered_pair() {
        let n = [node("k1", None, "a"), node("k2", None, "b")];
        let got = contradictions(
            &n,
            &[edge("e", "contradicts", "k2", "k1")],
            &Tbox::base(),
            &none(),
        );
        assert_eq!(
            got,
            BTreeSet::from([Pair::new(Motif::Explicit, "k1", "k2")])
        );
        let skipped = contradictions(
            &n,
            &[edge("e", "contradicts", "k2", "gone")],
            &Tbox::base(),
            &none(),
        );
        assert!(skipped.is_empty(), "missing endpoint is skipped");
    }

    #[test]
    fn single_valued_relation_with_two_values_contradicts_equal_values_agree() {
        let t = with_version_min();
        let n = [
            node("s", None, "subject"),
            node("a", None, "1.2"),
            node("b", None, "1.4"),
            node("c", None, " 1.4 "),
        ];
        let e = |x: &str, to: &str| edge(x, "version_min", "s", to);
        let got = contradictions(&n, &[e("e1", "a"), e("e2", "b")], &t, &none());
        assert_eq!(got.len(), 1);
        assert_eq!(
            got.iter().next().unwrap().motif,
            Motif::SingleValued("version_min".into())
        );
        assert!(contradictions(&n, &[e("e1", "b"), e("e2", "c")], &t, &none()).is_empty());
        assert!(
            contradictions(&n, &[e("e1", "a"), e("e2", "b")], &Tbox::base(), &none()).is_empty()
        );
    }

    #[test]
    fn keyed_individuals_compare_by_key() {
        let t = with_version_min();
        let n = [
            node("s", None, "subject"),
            node("x", Some("r:src/a.rs"), "a"),
            node("y", Some("r:src/b.rs"), "a"),
        ];
        let e = [
            edge("e1", "version_min", "s", "x"),
            edge("e2", "version_min", "s", "y"),
        ];
        assert_eq!(contradictions(&n, &e, &t, &none()).len(), 1);
    }

    #[test]
    fn disjoint_classes_on_one_individual_contradict() {
        let mut dep = Entry::class("deprecated");
        let t = Tbox::base()
            .apply(2, &Change::Add(Entry::class("maintained")))
            .unwrap();
        dep.disjoint_with = vec!["maintained".into()];
        let t = t.apply(3, &Change::Add(dep)).unwrap();
        let n = [
            node("i", Some("r:src/db"), "db"),
            node("j", Some("r:src/x"), "x"),
        ];
        let e = [
            edge("e1", "kind_of", "i", "Deprecated"),
            edge("e2", "kind_of", "i", "maintained"),
            edge("e3", "kind_of", "j", "maintained"),
        ];
        let got = contradictions(&n, &e, &t, &none());
        assert_eq!(
            got,
            BTreeSet::from([Pair::new(Motif::Disjoint, "e1", "e2")])
        );
        assert!(contradictions(&n, &e, &Tbox::base(), &none()).is_empty());
    }

    #[test]
    fn the_starting_vocabulary_has_no_exclusive_pair() {
        let n = [node("i", Some("r:src/migrations"), "m")];
        let e = [
            edge("e1", "kind_of", "i", "trap"),
            edge("e2", "kind_of", "i", "convention"),
        ];
        assert!(contradictions(&n, &e, &Tbox::base(), &none()).is_empty());
    }

    #[test]
    fn a_compatible_pair_is_excluded_for_its_motif_only() {
        let t = with_version_min();
        let n = [
            node("s", None, "s"),
            node("a", None, "1"),
            node("b", None, "2"),
        ];
        let e = [
            edge("e1", "version_min", "s", "a"),
            edge("e2", "version_min", "s", "b"),
            edge("c", "contradicts", "e1", "e2"),
        ];
        let motif = Motif::SingleValued("version_min".into());
        let ok = BTreeSet::from([Pair::new(motif, "e2", "e1")]);
        assert!(contradictions(&n, &e[..2], &t, &ok).is_empty());
        let other = BTreeSet::from([Pair::new(Motif::Explicit, "e1", "e2")]);
        assert_eq!(contradictions(&n, &e[..2], &t, &other).len(), 1);
    }

    proptest! {
        #[test]
        fn the_set_does_not_depend_on_the_order_of_the_inputs(
            seed in 0usize..1000,
        ) {
            let t = with_version_min();
            let mut n = vec![node("s", None, "s"), node("a", None, "1"), node("b", None, "2"),
                node("c", None, "3"), node("k1", None, "x"), node("k2", None, "y")];
            let mut e = vec![edge("e1", "version_min", "s", "a"), edge("e2", "version_min", "s", "b"),
                edge("e3", "version_min", "s", "c"), edge("e4", "contradicts", "k1", "k2")];
            let want = contradictions(&n, &e, &t, &none());
            prop_assert_eq!(want.len(), 4);
            let k = seed % n.len();
            n.rotate_left(k);
            let k = seed % e.len();
            e.rotate_left(k);
            if seed % 2 == 0 { n.reverse(); e.reverse(); }
            let got: Vec<_> = contradictions(&n, &e, &t, &none()).into_iter().collect();
            prop_assert_eq!(got, want.into_iter().collect::<Vec<_>>());
        }
    }
}
