//! The pure rule that makes the calendar match the wanted blocks (ST-15a, `.ctdd/stories/ST-15a/`).

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;
use alloc::vec::Vec;

use crate::agenda::{Block, OwnBlock, Patch};

const MIN: i64 = 60_000;

/// One write; `Update` and `Delete` always carry the id of an own block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Op {
    Create(Block),
    Update { id: String, patch: Patch },
    Delete { id: String },
}

/// Why the wanted list is refused; the key only, never a title.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReconcileError {
    BadSpan(String),
    DuplicateKey(String),
    OutsideWindow(String),
}

/// Span the tool last wrote differs from what is on the calendar: someone moved it.
fn touched(o: &OwnBlock) -> bool {
    o.written != Some((o.start, o.end))
}

/// Operations that make the own blocks of `window` `[from, to)` match `wanted`, ordered delete,
/// update, create, each by `(key, id)`. Nothing else is ever touched.
// ponytail: a touched block is never moved by the plan again; re-arming `written` is ST-16's.
pub fn reconcile(
    (from, to): (i64, i64),
    wanted: &[Block],
    own: &[OwnBlock],
) -> Result<Vec<Op>, ReconcileError> {
    let mut sorted: Vec<&Block> = wanted.iter().collect();
    sorted.sort_by(|a, b| a.key.cmp(&b.key));
    let bad = |f: &dyn Fn(&Block) -> bool| sorted.iter().find(|b| f(b)).map(|b| b.key.clone());
    if let Some(k) = bad(&|b| b.end <= b.start || b.start % MIN != 0 || b.end % MIN != 0) {
        return Err(ReconcileError::BadSpan(k));
    }
    if let Some(w) = sorted.windows(2).find(|w| w[0].key == w[1].key) {
        return Err(ReconcileError::DuplicateKey(w[0].key.clone()));
    }
    if let Some(k) = bad(&|b| b.start < from || b.end > to) {
        return Err(ReconcileError::OutsideWindow(k));
    }
    let mut groups: BTreeMap<&str, Vec<&OwnBlock>> = BTreeMap::new();
    for o in own.iter().filter(|o| o.start >= from && o.end <= to) {
        groups.entry(&o.key).or_default().push(o);
    }
    let keys: BTreeSet<&str> = groups
        .keys()
        .copied()
        .chain(sorted.iter().map(|b| b.key.as_str()))
        .collect();
    let (mut deletes, mut updates, mut creates) = (Vec::new(), Vec::new(), Vec::new());
    for key in keys {
        let w = sorted.iter().find(|b| b.key == key);
        let mut have = groups.remove(key).unwrap_or_default();
        // Survivor first: a touched block, then the smallest id.
        have.sort_by(|a, b| (!touched(a), &a.id).cmp(&(!touched(b), &b.id)));
        let mut have = have.into_iter();
        let Some(w) = w else {
            deletes.extend(have.map(|o| Op::Delete { id: o.id.clone() }));
            continue;
        };
        let Some(s) = have.next() else {
            creates.push(Op::Create((*w).clone()));
            continue;
        };
        deletes.extend(have.map(|o| Op::Delete { id: o.id.clone() }));
        let patch = Patch {
            title: (s.title != w.title).then(|| w.title.clone()),
            span: (!touched(s) && (s.start, s.end) != (w.start, w.end)).then_some((w.start, w.end)),
        };
        if patch != Patch::default() {
            updates.push(Op::Update {
                id: s.id.clone(),
                patch,
            });
        }
    }
    deletes.extend(updates);
    deletes.extend(creates);
    Ok(deletes)
}

#[cfg(test)]
mod tests {
    use super::*;

    const W: (i64, i64) = (0, 100 * MIN);

    fn b(key: &str, title: &str, s: i64, e: i64) -> Block {
        Block {
            key: key.into(),
            title: title.into(),
            start: s * MIN,
            end: e * MIN,
            environment: None,
        }
    }

    fn o(
        id: &str,
        key: &str,
        title: &str,
        s: i64,
        e: i64,
        written: Option<(i64, i64)>,
    ) -> OwnBlock {
        OwnBlock {
            id: id.into(),
            key: key.into(),
            title: title.into(),
            start: s * MIN,
            end: e * MIN,
            written: written.map(|(a, z)| (a * MIN, z * MIN)),
            environment: None,
        }
    }

    fn upd(id: &str, title: Option<&str>, span: Option<(i64, i64)>) -> Op {
        Op::Update {
            id: id.into(),
            patch: Patch {
                title: title.map(Into::into),
                span: span.map(|(a, z)| (a * MIN, z * MIN)),
            },
        }
    }

    fn del(id: &str) -> Op {
        Op::Delete { id: id.into() }
    }

    #[test]
    fn create_when_absent_nothing_when_as_wanted() {
        let w = b("k1", "t", 10, 20);
        assert_eq!(
            reconcile(W, core::slice::from_ref(&w), &[]),
            Ok(vec![Op::Create(w.clone())])
        );
        let same = o("a", "k1", "t", 10, 20, Some((10, 20)));
        assert_eq!(reconcile(W, &[w], &[same]), Ok(vec![]));
    }

    #[test]
    fn done_item_is_deleted_touched_or_not() {
        let t = o("a", "k1", "t", 30, 40, Some((10, 20)));
        assert_eq!(reconcile(W, &[], &[t]), Ok(vec![del("a")]));
        let u = o("a", "k1", "t", 10, 20, Some((10, 20)));
        assert_eq!(reconcile(W, &[], &[u]), Ok(vec![del("a")]));
    }

    #[test]
    fn untouched_follows_the_wanted_span() {
        let have = o("a", "k1", "t", 10, 50, Some((10, 50)));
        let got = reconcile(W, &[b("k1", "t", 10, 40)], &[have]);
        assert_eq!(got, Ok(vec![upd("a", None, Some((10, 40)))]));
    }

    #[test]
    fn touched_keeps_its_place_whatever_the_move() {
        let w = [b("k1", "t", 10, 20)];
        for (s, e) in [(30, 40), (30, 50), (10, 15)] {
            let moved = o("a", "k1", "t", s, e, Some((10, 20)));
            assert_eq!(reconcile(W, &w, &[moved]), Ok(vec![]), "{s}-{e}");
        }
    }

    #[test]
    fn marker_without_written_is_touched() {
        let have = o("a", "k1", "t", 30, 40, None);
        assert_eq!(reconcile(W, &[b("k1", "t", 10, 20)], &[have]), Ok(vec![]));
    }

    #[test]
    fn title_is_patched_touched_or_not_and_alone_when_touched() {
        let w = [b("k1", "Focus", 10, 20)];
        let untouched = o("a", "k1", "Meeting", 10, 20, Some((10, 20)));
        assert_eq!(
            reconcile(W, &w, &[untouched]),
            Ok(vec![upd("a", Some("Focus"), None)])
        );
        let touched = o("a", "k1", "Meeting", 30, 40, Some((10, 20)));
        assert_eq!(
            reconcile(W, &w, &[touched]),
            Ok(vec![upd("a", Some("Focus"), None)])
        );
        let resized = o("a", "k1", "Meeting", 10, 15, Some((10, 20)));
        assert_eq!(
            reconcile(W, &w, &[resized]),
            Ok(vec![upd("a", Some("Focus"), None)])
        );
    }

    #[test]
    fn title_and_span_are_one_update() {
        let have = o("a", "k1", "x", 10, 50, Some((10, 50)));
        let got = reconcile(W, &[b("k1", "y", 12, 30)], &[have]);
        assert_eq!(got, Ok(vec![upd("a", Some("y"), Some((12, 30)))]));
    }

    #[test]
    fn extra_copies_keep_the_smallest_id_or_the_touched_one() {
        let w = [b("k1", "t", 10, 20)];
        let a = o("a", "k1", "t", 10, 20, Some((10, 20)));
        let c = o("b", "k1", "t", 10, 20, Some((10, 20)));
        assert_eq!(
            reconcile(W, &w, &[c.clone(), a.clone()]),
            Ok(vec![del("b")])
        );
        let t = o("b", "k1", "t", 30, 40, Some((10, 20)));
        assert_eq!(reconcile(W, &w, &[a, t]), Ok(vec![del("a")]));
        let (x, y) = (
            o("b", "k1", "t", 30, 40, Some((10, 20))),
            o("c", "k1", "t", 50, 60, Some((10, 20))),
        );
        assert_eq!(reconcile(W, &w, &[y, x]), Ok(vec![del("c")]));
    }

    #[test]
    fn own_block_outside_the_window_is_left_alone() {
        let past = o("a", "k9", "t", 90, 110, Some((90, 110)));
        assert_eq!(reconcile(W, &[], &[past]), Ok(vec![]));
        let edge = o("e", "k8", "t", 90, 100, Some((90, 100)));
        assert_eq!(reconcile(W, &[], &[edge]), Ok(vec![del("e")]));
    }

    #[test]
    fn bad_input_is_an_error_naming_the_key() {
        let e = |w: &[Block]| reconcile(W, w, &[]);
        assert_eq!(
            e(&[b("k1", "t", 20, 20)]),
            Err(ReconcileError::BadSpan("k1".into()))
        );
        assert_eq!(
            e(&[b("k1", "t", 20, 10)]),
            Err(ReconcileError::BadSpan("k1".into()))
        );
        let mut odd = b("k2", "t", 10, 20);
        odd.start += 1;
        assert_eq!(e(&[odd]), Err(ReconcileError::BadSpan("k2".into())));
        let mut odd = b("k3", "t", 10, 20);
        odd.end += 1;
        assert_eq!(e(&[odd]), Err(ReconcileError::BadSpan("k3".into())));
        let dup = [b("k1", "t", 10, 20), b("k1", "u", 30, 40)];
        assert_eq!(e(&dup), Err(ReconcileError::DuplicateKey("k1".into())));
        assert_eq!(
            e(&[b("k1", "t", 90, 101)]),
            Err(ReconcileError::OutsideWindow("k1".into()))
        );
        assert_eq!(
            e(&[b("k1", "t", 0, 100)]),
            Ok(vec![Op::Create(b("k1", "t", 0, 100))])
        );
    }

    #[test]
    fn checks_run_in_the_specified_order_on_sorted_keys() {
        // BadSpan before DuplicateKey before OutsideWindow, whatever the list order.
        let w = [
            b("a", "t", 90, 101),
            b("b", "t", 10, 20),
            b("b", "t", 10, 20),
            b("c", "t", 5, 5),
        ];
        assert_eq!(
            reconcile(W, &w, &[]),
            Err(ReconcileError::BadSpan("c".into()))
        );
        assert_eq!(
            reconcile(W, &w[..3], &[]),
            Err(ReconcileError::DuplicateKey("b".into()))
        );
        let w = [b("z", "t", 90, 101), b("a", "t", 95, 120)];
        assert_eq!(
            reconcile(W, &w, &[]),
            Err(ReconcileError::OutsideWindow("a".into()))
        );
    }

    #[test]
    fn result_is_ordered_delete_update_create_and_ignores_input_order() {
        let wanted = [
            b("k1", "t", 10, 20),
            b("k2", "new", 20, 30),
            b("k3", "t", 30, 40),
        ];
        let own = [
            o("z", "k0", "t", 1, 2, Some((1, 2))),
            o("a", "k2", "old", 20, 30, Some((20, 30))),
            o("b", "k4", "t", 5, 6, Some((5, 6))),
        ];
        let want = vec![
            del("z"),
            del("b"),
            upd("a", Some("new"), None),
            Op::Create(wanted[0].clone()),
            Op::Create(wanted[2].clone()),
        ];
        let perms = [
            [0, 1, 2],
            [0, 2, 1],
            [1, 0, 2],
            [1, 2, 0],
            [2, 0, 1],
            [2, 1, 0],
        ];
        for p in perms {
            for q in perms {
                let w: Vec<Block> = p.iter().map(|&i| wanted[i].clone()).collect();
                let h: Vec<OwnBlock> = q.iter().map(|&i| own[i].clone()).collect();
                assert_eq!(reconcile(W, &w, &h), Ok(want.clone()), "{p:?} {q:?}");
            }
        }
    }

    #[test]
    fn ops_only_name_own_ids_and_one_per_block() {
        let own = [
            o("a", "k1", "t", 1, 2, Some((1, 2))),
            o("b", "k1", "u", 1, 2, Some((1, 2))),
        ];
        let ops = reconcile(W, &[b("k1", "x", 5, 6)], &own).unwrap();
        assert_eq!(ops, vec![del("b"), upd("a", Some("x"), Some((5, 6)))]);
    }
}
