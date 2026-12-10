//! Derived adjacency index behind `EdgeIndex` (`kg-traversal.md` 2): tables `key`, `node`, `adj`,
//! upkept in the write's transaction like `index.rs`; constraints checked there.
//! A write touches only the rows it changes: its triples, the node it adds or withdraws, and the
//! rows re-keyed under a new `supersedes` head. `triple` and `trace` are the facts it reads back.

use std::collections::{BTreeMap, BTreeSet};

use arbitre_core::{
    Bucket, ConstraintKind, DeviceId, Dir, NodeInfo, RecordId, RecordState, Row, StoreError,
    Violation, derive, env_of, kg, rebuild, scope_key,
};
use rusqlite::{OptionalExtension, Transaction};

use super::{clock, load, load_record, map};

/// Version in the name: a new layout is a new table, the old ones are dropped and rebuilt.
const CREATE: &str = "CREATE TABLE index_edge_key_v2 (k INTEGER PRIMARY KEY, text TEXT NOT NULL UNIQUE);
    CREATE TABLE index_edge_node_v2 (
        k INTEGER PRIMARY KEY, class INTEGER NOT NULL, scope INTEGER NOT NULL,
        head INTEGER NOT NULL, withdrawn INTEGER NOT NULL) WITHOUT ROWID;
    CREATE TABLE index_edge_adj_v2 (
        node INTEGER NOT NULL, scope_other INTEGER NOT NULL, rel INTEGER NOT NULL,
        dir INTEGER NOT NULL, class_other INTEGER NOT NULL,
        at_l INTEGER NOT NULL, at_c INTEGER NOT NULL, dev BLOB NOT NULL, other INTEGER NOT NULL,
        triple INTEGER NOT NULL,
        PRIMARY KEY (node, scope_other, rel, dir, class_other, at_l DESC, at_c DESC, dev DESC, other)
    ) WITHOUT ROWID;
    CREATE INDEX index_edge_adj_v2_triple ON index_edge_adj_v2 (triple, dir);
    CREATE TABLE index_edge_triple_v2 (
        id TEXT PRIMARY KEY, s TEXT NOT NULL, p TEXT NOT NULL, o TEXT NOT NULL,
        at_l INTEGER NOT NULL, at_c INTEGER NOT NULL, dev BLOB NOT NULL) WITHOUT ROWID;
    CREATE INDEX index_edge_triple_v2_s ON index_edge_triple_v2 (s);
    CREATE INDEX index_edge_triple_v2_o ON index_edge_triple_v2 (o);
    CREATE TABLE index_edge_trace_v2 (
        id TEXT PRIMARY KEY, node TEXT NOT NULL, withdrawn INTEGER NOT NULL,
        at_l INTEGER NOT NULL, at_c INTEGER NOT NULL, dev BLOB NOT NULL) WITHOUT ROWID;
    CREATE INDEX index_edge_trace_v2_node ON index_edge_trace_v2 (node, at_l, at_c, dev);";

const TABLES: [&str; 5] = [
    "index_edge_key_v2",
    "index_edge_node_v2",
    "index_edge_adj_v2",
    "index_edge_triple_v2",
    "index_edge_trace_v2",
];

/// Creates the tables and fills them from the log when missing; drops other versions.
pub(crate) fn ensure(conn: &mut rusqlite::Connection, device: DeviceId) -> Result<(), StoreError> {
    let present = |tx: &Transaction| -> Result<bool, StoreError> {
        let n: i64 = tx
            .query_row(
                "SELECT count(*) FROM sqlite_schema WHERE name IN
                 ('index_edge_key_v2', 'index_edge_node_v2', 'index_edge_adj_v2',
                  'index_edge_triple_v2', 'index_edge_trace_v2')",
                [],
                |r| r.get(0),
            )
            .map_err(map)?;
        Ok(n == 5)
    };
    if present(&conn.transaction().map_err(map)?)? {
        return Ok(());
    }
    let tx = Transaction::new(conn, rusqlite::TransactionBehavior::Immediate).map_err(map)?;
    if present(&tx)? {
        return Ok(());
    }
    let old: Vec<String> = tx
        .prepare("SELECT name FROM sqlite_schema WHERE type = 'table' AND name LIKE 'index\\_edge\\_%' ESCAPE '\\'")
        .map_err(map)?
        .query_map([], |r| r.get(0))
        .map_err(map)?
        .collect::<Result<_, _>>()
        .map_err(map)?;
    for name in old {
        tx.execute_batch(&format!("DROP TABLE \"{name}\""))
            .map_err(map)?;
    }
    tx.execute_batch(CREATE).map_err(map)?;
    reindex_all(&tx, device)?;
    tx.commit().map_err(map)
}

/// Empties the tables and refills them from the log, record by record like `upkeep`.
pub(crate) fn reindex_all(tx: &Transaction, device: DeviceId) -> Result<(), StoreError> {
    for t in TABLES {
        tx.execute(&format!("DELETE FROM {t}"), []).map_err(map)?;
    }
    let mut ids: Vec<RecordId> = Vec::new();
    for category in [kg::NODE, kg::TRACE, kg::TRIPLE] {
        let found: Vec<String> = tx
            .prepare("SELECT DISTINCT id FROM writes WHERE module = ?1 AND category = ?2")
            .map_err(map)?
            .query_map((&b"arbitre"[..], category.as_bytes()), |r| {
                Ok(String::from_utf8_lossy(&r.get::<_, Vec<u8>>(0)?).into_owned())
            })
            .map_err(map)?
            .collect::<Result<_, _>>()
            .map_err(map)?;
        ids.extend(found.into_iter().map(|id| RecordId {
            module: "arbitre".into(),
            category: category.into(),
            id,
        }));
    }
    upkeep(tx, device, ids.iter()).map(|_| ())
}

/// Violations among present triples now (scans the `kg-*` records; for reports and tests).
pub(crate) fn violations(tx: &Transaction, device: DeviceId) -> Result<Vec<Violation>, StoreError> {
    let known: Vec<_> = load(
        tx,
        "WHERE module = ?1 AND category IN (?2, ?3, ?4)",
        (
            &b"arbitre"[..],
            kg::NODE.as_bytes(),
            kg::TRIPLE.as_bytes(),
            kg::TRACE.as_bytes(),
        ),
    )?
    .into_iter()
    .map(|(_, w)| w)
    .collect();
    let log = rebuild(device, clock(tx)?, &known).map_err(StoreError::Corrupted)?;
    Ok(derive(&log).violations)
}

// --- interning and small reads ---

/// Integer of `text`; a new text takes the next one.
fn kid(tx: &Transaction, text: &str) -> Result<i64, StoreError> {
    tx.prepare_cached("INSERT OR IGNORE INTO index_edge_key_v2 (text) VALUES (?1)")
        .map_err(map)?
        .execute([text])
        .map_err(map)?;
    key_of(tx, text)?.ok_or(StoreError::Corrupted(arbitre_core::Damage::Layout))
}

fn key_of(tx: &Transaction, text: &str) -> Result<Option<i64>, StoreError> {
    tx.prepare_cached("SELECT k FROM index_edge_key_v2 WHERE text = ?1")
        .map_err(map)?
        .query_row([text], |r| r.get(0))
        .optional()
        .map_err(map)
}

fn ints<const N: usize>(
    tx: &Transaction,
    texts: [&str; N],
) -> Result<Option<[i64; N]>, StoreError> {
    let mut out = [0; N];
    for (slot, t) in out.iter_mut().zip(texts) {
        match key_of(tx, t)? {
            Some(k) => *slot = k,
            None => return Ok(None),
        }
    }
    Ok(Some(out))
}

pub(crate) fn node_info(tx: &Transaction, id: &str) -> Result<Option<NodeInfo>, StoreError> {
    tx.prepare_cached(
        "SELECT kc.text, ks.text, kh.text, n.withdrawn FROM index_edge_node_v2 n
         JOIN index_edge_key_v2 ki ON ki.k = n.k JOIN index_edge_key_v2 kc ON kc.k = n.class
         JOIN index_edge_key_v2 ks ON ks.k = n.scope JOIN index_edge_key_v2 kh ON kh.k = n.head
         WHERE ki.text = ?1",
    )
    .map_err(map)?
    .query_row([id], |r| {
        Ok(NodeInfo {
            class: r.get(0)?,
            scope: r.get(1)?,
            head: r.get(2)?,
            withdrawn: r.get::<_, i64>(3)? != 0,
        })
    })
    .optional()
    .map_err(map)
}

/// Referenced ids that start with `prefix` and still have rows, sorted.
pub(crate) fn refs_with_prefix(tx: &Transaction, prefix: &str) -> Result<Vec<String>, StoreError> {
    let found: Vec<String> = tx
        .prepare_cached(
            "SELECT k.text FROM index_edge_key_v2 k
             WHERE k.text >= ?1 AND substr(k.text, 1, length(?1)) = ?1
               AND EXISTS (SELECT 1 FROM index_edge_adj_v2 a WHERE a.node = k.k)
             ORDER BY k.text",
        )
        .map_err(map)?
        .query_map([prefix], |r| r.get(0))
        .map_err(map)?
        .collect::<Result<_, _>>()
        .map_err(map)?;
    Ok(found
        .into_iter()
        .filter(|id| arbitre_core::ref_class(id).is_some())
        .collect())
}

// --- upkeep ---

#[derive(Clone, PartialEq)]
struct Tr {
    id: String,
    s: String,
    p: String,
    o: String,
    at: (i64, i64),
    dev: Vec<u8>,
}

/// Rows written and deleted so far, and the triples whose rows moved.
#[derive(Default)]
struct Work {
    rows: usize,
    triples: BTreeSet<String>,
}

fn json_str(text: Option<String>) -> Option<String> {
    match arbitre_core::decode(&text?)? {
        arbitre_core::Value::Str(x) => Some(x),
        _ => None,
    }
}

fn record_of(
    tx: &Transaction,
    device: DeviceId,
    category: &str,
    id: &str,
) -> Result<(Option<RecordState>, Option<arbitre_core::Stamp>), StoreError> {
    let record = RecordId {
        module: "arbitre".into(),
        category: category.into(),
        id: id.into(),
    };
    let writes = load_record(tx, &record)?;
    let first = writes.iter().map(|w| w.stamp).min();
    let st = rebuild(device, clock(tx)?, &writes)
        .map_err(StoreError::Corrupted)?
        .projection()
        .remove(&record)
        .filter(|s| s.status == arbitre_core::Status::Present);
    Ok((st, first))
}

/// Brings the index up to date with the `touched` records of a write; returns the rows changed and
/// the violations involving a triple whose rows moved.
pub(crate) fn upkeep<'a>(
    tx: &Transaction,
    device: DeviceId,
    touched: impl Iterator<Item = &'a RecordId>,
) -> Result<(usize, Vec<Violation>), StoreError> {
    let ids: BTreeSet<(&str, &str)> = touched
        .filter(|r| arbitre_core::touches_edges(r))
        .map(|r| (r.category.as_str(), r.id.as_str()))
        .collect();
    let mut w = Work::default();
    for (category, id) in ids {
        let (st, first) = record_of(tx, device, category, id)?;
        match category {
            kg::NODE => node_record(tx, &mut w, id, st.as_ref())?,
            kg::TRACE => trace_record(tx, &mut w, id, st.as_ref())?,
            _ => triple_record(tx, &mut w, id, st.as_ref(), first)?,
        }
    }
    let v = check(tx, &w.triples)?;
    Ok((w.rows, v))
}

fn triple_by_id(tx: &Transaction, id: &str) -> Result<Option<Tr>, StoreError> {
    triples_where(tx, "id = ?1", id).map(|mut v| v.pop())
}

fn triples_where(tx: &Transaction, cond: &str, arg: &str) -> Result<Vec<Tr>, StoreError> {
    tx.prepare_cached(&format!(
        "SELECT id, s, p, o, at_l, at_c, dev FROM index_edge_triple_v2 WHERE {cond} ORDER BY id"
    ))
    .map_err(map)?
    .query_map([arg], |r| {
        Ok(Tr {
            id: r.get(0)?,
            s: r.get(1)?,
            p: r.get(2)?,
            o: r.get(3)?,
            at: (r.get(4)?, r.get(5)?),
            dev: r.get(6)?,
        })
    })
    .map_err(map)?
    .collect::<Result<_, _>>()
    .map_err(map)
}

fn triples_of(tx: &Transaction, node: &str) -> Result<Vec<Tr>, StoreError> {
    triples_where(tx, "s = ?1 OR o = ?1", node)
}

fn triple_record(
    tx: &Transaction,
    w: &mut Work,
    id: &str,
    st: Option<&RecordState>,
    first: Option<arbitre_core::Stamp>,
) -> Result<(), StoreError> {
    let new = st.zip(first).and_then(|(st, f)| {
        Some(Tr {
            id: id.into(),
            s: json_str(st.text(kg::S))?,
            p: json_str(st.text(kg::P))?,
            o: json_str(st.text(kg::O))?,
            at: (i64::try_from(f.l).ok()?, i64::from(f.c)),
            dev: f.a.0.to_vec(),
        })
    });
    let old = triple_by_id(tx, id)?;
    if old == new {
        return Ok(());
    }
    if let Some(o) = &old {
        w.rows += drop_rows(tx, id, None)?;
        w.triples.insert(id.into());
        tx.execute("DELETE FROM index_edge_triple_v2 WHERE id = ?1", [id])
            .map_err(map)?;
        if o.p == kg::SUPERSEDES {
            rechain(tx, w, &[&o.s, &o.o])?;
        }
    }
    if let Some(t) = &new {
        tx.execute(
            "INSERT INTO index_edge_triple_v2 (id, s, p, o, at_l, at_c, dev) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            (&t.id, &t.s, &t.p, &t.o, t.at.0, t.at.1, &t.dev),
        )
        .map_err(map)?;
        refresh(tx, w, t, None)?;
        if t.p == kg::SUPERSEDES {
            rechain(tx, w, &[&t.s, &t.o])?;
        }
    }
    Ok(())
}

fn node_record(
    tx: &Transaction,
    w: &mut Work,
    id: &str,
    st: Option<&RecordState>,
) -> Result<(), StoreError> {
    let new = st.and_then(|st| Some((json_str(st.text(kg::CLASS))?, st.text(kg::SCOPE)?)));
    let old = node_info(tx, id)?;
    let kid_ = kid(tx, id)?;
    match new {
        None => {
            if old.is_none() {
                return Ok(());
            }
            tx.execute("DELETE FROM index_edge_node_v2 WHERE k = ?1", [kid_])
                .map_err(map)?;
        }
        Some((class, scope)) => {
            let info = NodeInfo {
                class,
                scope,
                head: head_of(tx, id)?,
                withdrawn: withdrawn_now(tx, id)?,
            };
            if old.as_ref() == Some(&info) {
                return Ok(());
            }
            tx.execute(
                "INSERT OR REPLACE INTO index_edge_node_v2 (k, class, scope, head, withdrawn)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                (
                    kid_,
                    kid(tx, &info.class)?,
                    kid(tx, &info.scope)?,
                    kid(tx, &info.head)?,
                    i64::from(info.withdrawn),
                ),
            )
            .map_err(map)?;
        }
    }
    for t in triples_of(tx, id)? {
        refresh(tx, w, &t, None)?;
    }
    Ok(())
}

fn trace_record(
    tx: &Transaction,
    w: &mut Work,
    id: &str,
    st: Option<&RecordState>,
) -> Result<(), StoreError> {
    let old: Option<String> = tx
        .query_row(
            "SELECT node FROM index_edge_trace_v2 WHERE id = ?1",
            [id],
            |r| r.get(0),
        )
        .optional()
        .map_err(map)?;
    let new = st.and_then(|st| {
        let stamp = st.fields.values().map(|w| w.stamp).max()?;
        let withdrawn = matches!(
            st.text(kg::WITHDRAWN)
                .and_then(|t| arbitre_core::decode(&t)),
            Some(arbitre_core::Value::Bool(true))
        );
        Some((json_str(st.text(kg::NODE_OF))?, withdrawn, stamp))
    });
    match &new {
        Some((node, withdrawn, s)) => {
            tx.execute(
                "INSERT OR REPLACE INTO index_edge_trace_v2 (id, node, withdrawn, at_l, at_c, dev)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                (
                    id,
                    node,
                    i64::from(*withdrawn),
                    i64::try_from(s.l).unwrap_or(i64::MAX),
                    i64::from(s.c),
                    &s.a.0[..],
                ),
            )
            .map_err(map)?;
        }
        None => {
            tx.execute("DELETE FROM index_edge_trace_v2 WHERE id = ?1", [id])
                .map_err(map)?;
        }
    }
    let nodes: BTreeSet<String> = old.into_iter().chain(new.map(|n| n.0)).collect();
    for n in nodes {
        let Some(mut info) = node_info(tx, &n)? else {
            continue;
        };
        let now = withdrawn_now(tx, &n)?;
        if now == info.withdrawn {
            continue;
        }
        info.withdrawn = now;
        tx.execute(
            "UPDATE index_edge_node_v2 SET withdrawn = ?2 WHERE k = ?1",
            (kid(tx, &n)?, i64::from(now)),
        )
        .map_err(map)?;
        for t in triples_of(tx, &n)? {
            refresh(tx, w, &t, None)?;
        }
    }
    Ok(())
}

/// The latest trace of `node` (highest stamp) is a withdrawal.
fn withdrawn_now(tx: &Transaction, node: &str) -> Result<bool, StoreError> {
    let v: Option<i64> = tx
        .prepare_cached(
            "SELECT withdrawn FROM index_edge_trace_v2 WHERE node = ?1
             ORDER BY at_l DESC, at_c DESC, dev DESC LIMIT 1",
        )
        .map_err(map)?
        .query_row([node], |r| r.get(0))
        .optional()
        .map_err(map)?;
    Ok(v == Some(1))
}

/// Active head of the `supersedes` chain of `id`: follows the newer version up.
fn head_of(tx: &Transaction, id: &str) -> Result<String, StoreError> {
    let (mut cur, mut seen) = (id.to_string(), BTreeSet::from([id.to_string()]));
    loop {
        let next: Option<String> = tx
            .prepare_cached(
                "SELECT min(s) FROM index_edge_triple_v2 WHERE p = 'supersedes' AND o = ?1",
            )
            .map_err(map)?
            .query_row([&cur], |r| r.get(0))
            .map_err(map)?;
        match next {
            Some(n) if seen.insert(n.clone()) => cur = n,
            _ => return Ok(cur),
        }
    }
}

/// Every node of the `supersedes` chains the `seeds` belong to.
fn chain_members(tx: &Transaction, seeds: &[&str]) -> Result<BTreeSet<String>, StoreError> {
    let mut members: BTreeSet<String> = seeds.iter().map(|s| (*s).to_string()).collect();
    let mut stack: Vec<String> = members.iter().cloned().collect();
    while let Some(x) = stack.pop() {
        let mut near = triples_where(tx, "p = 'supersedes' AND s = ?1", &x)?;
        near.extend(triples_where(tx, "p = 'supersedes' AND o = ?1", &x)?);
        for t in near {
            for y in [t.s, t.o] {
                if members.insert(y.clone()) {
                    stack.push(y);
                }
            }
        }
    }
    Ok(members)
}

/// Re-keys the rows of every node whose chain the `seeds` belong to, under its (new) head.
fn rechain(tx: &Transaction, w: &mut Work, seeds: &[&str]) -> Result<(), StoreError> {
    let members = chain_members(tx, seeds)?;
    for m in members {
        let Some(info) = node_info(tx, &m)? else {
            continue;
        };
        let head = head_of(tx, &m)?;
        if head == info.head {
            continue;
        }
        tx.execute(
            "UPDATE index_edge_node_v2 SET head = ?2 WHERE k = ?1",
            (kid(tx, &m)?, kid(tx, &head)?),
        )
        .map_err(map)?;
        for t in triples_of(tx, &m)?
            .into_iter()
            .filter(|t| t.p != kg::SUPERSEDES)
        {
            if t.s == m {
                refresh(tx, w, &t, Some(Dir::Out))?;
            }
            if t.o == m {
                refresh(tx, w, &t, Some(Dir::In))?;
            }
        }
    }
    Ok(())
}

fn dir_int(d: Dir) -> i64 {
    i64::from(d == Dir::In)
}

fn drop_rows(tx: &Transaction, triple: &str, dir: Option<Dir>) -> Result<usize, StoreError> {
    let Some(k) = key_of(tx, triple)? else {
        return Ok(0);
    };
    let sql = match dir {
        Some(_) => "DELETE FROM index_edge_adj_v2 WHERE triple = ?1 AND dir = ?2",
        None => "DELETE FROM index_edge_adj_v2 WHERE triple = ?1 AND ?2 IS NOT NULL",
    };
    tx.prepare_cached(sql)
        .map_err(map)?
        .execute((k, dir.map_or(-1, dir_int)))
        .map_err(map)
}

type End = (String, Option<String>, String, bool);

/// `(class, stored scope, head, withdrawn)` of an end: a stored node, or a referenced id.
fn end(tx: &Transaction, id: &str) -> Result<Option<End>, StoreError> {
    Ok(match node_info(tx, id)? {
        Some(n) => Some((n.class, Some(n.scope), n.head, n.withdrawn)),
        None => arbitre_core::ref_class(id).map(|c| (c.into(), None, id.into(), false)),
    })
}

/// Rewrites the rows of `t` in `dir` (both when `None`) from the current nodes.
fn refresh(tx: &Transaction, w: &mut Work, t: &Tr, dir: Option<Dir>) -> Result<(), StoreError> {
    let dirs = dir.map_or(vec![Dir::Out, Dir::In], |d| vec![d]);
    for d in &dirs {
        w.rows += drop_rows(tx, &t.id, Some(*d))?;
    }
    w.triples.insert(t.id.clone());
    let (Some((cs, ss, hs, ws)), Some((co, so, ho, wo))) = (end(tx, &t.s)?, end(tx, &t.o)?) else {
        return Ok(());
    };
    let Some(stored) = ss.as_ref().or(so.as_ref()) else {
        return Ok(());
    };
    if ws || wo {
        return Ok(());
    }
    let refscope = scope_key(&env_of(stored), None);
    let (scope_s, scope_o) = (
        ss.clone().unwrap_or_else(|| refscope.clone()),
        so.clone().unwrap_or(refscope),
    );
    let sup = t.p == kg::SUPERSEDES;
    let (ks, ko) = if sup { (&t.s, &t.o) } else { (&hs, &ho) };
    for d in dirs {
        let (node, scope, class, other) = match d {
            Dir::Out => (ks, &scope_o, &co, &t.o),
            Dir::In => (ko, &scope_s, &cs, &t.s),
        };
        w.rows += tx
            .prepare_cached(
                "INSERT OR IGNORE INTO index_edge_adj_v2
                 (node, scope_other, rel, dir, class_other, at_l, at_c, dev, other, triple)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            )
            .map_err(map)?
            .execute((
                kid(tx, node)?,
                kid(tx, scope)?,
                kid(tx, &t.p)?,
                dir_int(d),
                kid(tx, class)?,
                t.at.0,
                t.at.1,
                &t.dev,
                kid(tx, other)?,
                kid(tx, &t.id)?,
            ))
            .map_err(map)?;
    }
    Ok(())
}

// --- constraints, from the triples a write moved ---

/// `(other, triple id)` of the rows of `(node, rel, dir)`, any scope and class.
fn bucket_rows(
    tx: &Transaction,
    node: &str,
    rel: &str,
    dir: Dir,
) -> Result<Vec<(String, String)>, StoreError> {
    let Some([n, r]) = ints(tx, [node, rel])? else {
        return Ok(Vec::new());
    };
    tx.prepare_cached(
        "SELECT ko.text, kt.text FROM index_edge_adj_v2 a
         JOIN index_edge_key_v2 ko ON ko.k = a.other JOIN index_edge_key_v2 kt ON kt.k = a.triple
         WHERE a.node = ?1 AND a.rel = ?2 AND a.dir = ?3",
    )
    .map_err(map)?
    .query_map((n, r, dir_int(dir)), |x| Ok((x.get(0)?, x.get(1)?)))
    .map_err(map)?
    .collect::<Result<_, _>>()
    .map_err(map)
}

/// Key a row of `rel` stands under for the end `id`.
fn keyed(tx: &Transaction, rel: &str, id: &str) -> Result<String, StoreError> {
    if rel == kg::SUPERSEDES {
        return Ok(id.into());
    }
    Ok(node_info(tx, id)?.map_or_else(|| id.into(), |n| n.head))
}

/// Nodes reached from `start` along the rows of `rel` in `dir`.
fn reach(
    tx: &Transaction,
    rel: &str,
    dir: Dir,
    start: &str,
) -> Result<BTreeSet<String>, StoreError> {
    let (mut seen, mut stack) = (BTreeSet::from([start.to_string()]), vec![start.to_string()]);
    while let Some(x) = stack.pop() {
        for (other, _) in bucket_rows(tx, &x, rel, dir)? {
            let y = keyed(tx, rel, &other)?;
            if seen.insert(y.clone()) {
                stack.push(y);
            }
        }
    }
    Ok(seen)
}

fn check(tx: &Transaction, moved: &BTreeSet<String>) -> Result<Vec<Violation>, StoreError> {
    let mut found: BTreeMap<(String, ConstraintKind), BTreeSet<String>> = BTreeMap::new();
    for id in moved {
        let Some(t) = triple_by_id(tx, id)? else {
            continue;
        };
        let Some(k) = key_of(tx, id)? else { continue };
        let indexed: i64 = tx
            .query_row(
                "SELECT count(*) FROM index_edge_adj_v2 WHERE triple = ?1",
                [k],
                |r| r.get(0),
            )
            .map_err(map)?;
        if indexed == 0 {
            continue;
        }
        let (ks, ko) = (keyed(tx, &t.p, &t.s)?, keyed(tx, &t.p, &t.o)?);
        for c in arbitre_core::CONSTRAINTS.iter().filter(|c| c.rel == t.p) {
            let mut add = |ids: BTreeSet<String>| {
                if !ids.is_empty() {
                    found.entry((c.rel.into(), c.kind)).or_default().extend(ids);
                }
            };
            match c.kind {
                ConstraintKind::Acyclic => {
                    let fwd = reach(tx, c.rel, Dir::Out, &ko)?;
                    if fwd.contains(&ks) {
                        let ring: BTreeSet<String> = fwd
                            .intersection(&reach(tx, c.rel, Dir::In, &ks)?)
                            .cloned()
                            .collect();
                        let mut ids = BTreeSet::from([t.id.clone()]);
                        for x in &ring {
                            for (other, tid) in bucket_rows(tx, x, c.rel, Dir::Out)? {
                                if ring.contains(&keyed(tx, c.rel, &other)?) {
                                    ids.insert(tid);
                                }
                            }
                        }
                        add(ids);
                    }
                }
                ConstraintKind::Functional
                | ConstraintKind::InverseFunctional
                | ConstraintKind::OneActiveIn => {
                    let (node, dir) = if c.kind == ConstraintKind::Functional {
                        (&ks, Dir::Out)
                    } else {
                        (&ko, Dir::In)
                    };
                    let rows = bucket_rows(tx, node, c.rel, dir)?;
                    if rows.len() > 1 {
                        add(rows.into_iter().map(|(_, tid)| tid).collect());
                    }
                }
            }
        }
    }
    let mut out: Vec<Violation> = found
        .into_iter()
        .map(|((rel, kind), ids)| Violation {
            rel,
            kind,
            triples: ids.into_iter().collect(),
        })
        .collect();
    out.sort();
    Ok(out)
}

// --- reads ---

/// The row of `bucket` after `after`, in bucket order (stamp `(l, c, dev)` descending).
pub(crate) fn next(
    tx: &Transaction,
    bucket: &Bucket<'_>,
    after: Option<&Row>,
) -> Result<Option<Row>, StoreError> {
    let Some(ks) = ints(tx, [bucket.node, bucket.scope, bucket.rel, bucket.class])? else {
        return Ok(None);
    };
    let d = i64::from(bucket.dir == Dir::In);
    let (l, c, dev, o) = match after {
        Some(a) => (
            i64::try_from(a.at.l).unwrap_or(i64::MAX),
            i64::from(a.at.c),
            a.at.a.0.to_vec(),
            key_of(tx, &a.other)?.unwrap_or(0),
        ),
        None => (i64::MAX, i64::MAX, vec![0xff; 17], 0),
    };
    let row: Option<(i64, i64, Vec<u8>, String, String)> = tx
        .prepare_cached(
            "SELECT a.at_l, a.at_c, a.dev, k.text, kt.text FROM index_edge_adj_v2 a JOIN index_edge_key_v2 k ON k.k = a.other
             JOIN index_edge_key_v2 kt ON kt.k = a.triple
             WHERE a.node = ?1 AND a.scope_other = ?2 AND a.rel = ?3 AND a.dir = ?4 AND a.class_other = ?5
               AND (a.at_l < ?6 OR (a.at_l = ?6 AND (a.at_c < ?7
                    OR (a.at_c = ?7 AND (a.dev < ?8 OR (a.dev = ?8 AND a.other > ?9))))))
             ORDER BY a.at_l DESC, a.at_c DESC, a.dev DESC, a.other LIMIT 1",
        )
        .map_err(map)?
        .query_row((ks[0], ks[1], ks[2], d, ks[3], l, c, dev, o), |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))
        })
        .optional()
        .map_err(map)?;
    Ok(row.and_then(|(l, c, dev, other, record)| {
        Some(Row {
            other,
            record,
            at: arbitre_core::Stamp {
                l: l as u64,
                c: c as u32,
                a: DeviceId(dev.try_into().ok()?),
            },
        })
    }))
}

/// Rows as text, `(node, scope, rel, dir, class, other)` sorted.
pub(crate) fn rows(tx: &Transaction) -> Result<Vec<super::EdgeRow>, StoreError> {
    let mut out: Vec<super::EdgeRow> = tx
        .prepare(
            "SELECT kn.text, ks.text, kr.text, a.dir, kc.text, ko.text FROM index_edge_adj_v2 a
             JOIN index_edge_key_v2 kn ON kn.k = a.node JOIN index_edge_key_v2 ks ON ks.k = a.scope_other
             JOIN index_edge_key_v2 kr ON kr.k = a.rel JOIN index_edge_key_v2 kc ON kc.k = a.class_other
             JOIN index_edge_key_v2 ko ON ko.k = a.other",
        )
        .map_err(map)?
        .query_map([], |r| {
            let dir = if r.get::<_, i64>(3)? == 0 { "out" } else { "in" };
            Ok((r.get(0)?, r.get(1)?, r.get(2)?, dir.to_string(), r.get(4)?, r.get(5)?))
        })
        .map_err(map)?
        .collect::<Result<_, _>>()
        .map_err(map)?;
    out.sort();
    Ok(out)
}

/// Violations that already involve the triples a local write may move: the triples it writes and
/// those of the nodes it writes or withdraws. Taken before the write; the write is refused only
/// for violations absent from this set.
pub(crate) fn before(
    tx: &Transaction,
    changes: &[arbitre_core::LocalChange],
) -> Result<Vec<Violation>, StoreError> {
    let mut ids: BTreeSet<String> = BTreeSet::new();
    for c in changes
        .iter()
        .filter(|c| arbitre_core::touches_edges(&c.record))
    {
        match c.record.category.as_str() {
            kg::TRIPLE => {
                ids.insert(c.record.id.clone());
            }
            kg::NODE => ids.extend(triples_of(tx, &c.record.id)?.into_iter().map(|t| t.id)),
            _ => {
                let named = match &c.change {
                    arbitre_core::Change::Field { name, value } if name.0 == kg::NODE_OF => {
                        std::str::from_utf8(&value.0).ok().map(str::to_string)
                    }
                    _ => None,
                };
                let old = tx
                    .query_row(
                        "SELECT node FROM index_edge_trace_v2 WHERE id = ?1",
                        [&c.record.id],
                        |r| r.get::<_, String>(0),
                    )
                    .optional()
                    .map_err(map)?;
                for n in named.and_then(|t| json_str(Some(t))).into_iter().chain(old) {
                    ids.extend(triples_of(tx, &n)?.into_iter().map(|t| t.id));
                }
            }
        }
    }
    // A new `supersedes` re-keys the chains of both its ends: their triples may move too.
    let field = |id: &str, f: &str| {
        changes.iter().find_map(|c| match &c.change {
            arbitre_core::Change::Field { name, value } if c.record.id == id && name.0 == f => {
                std::str::from_utf8(&value.0)
                    .ok()
                    .and_then(|t| json_str(Some(t.to_string())))
            }
            _ => None,
        })
    };
    for c in changes.iter().filter(|c| c.record.category == kg::TRIPLE) {
        let id = c.record.id.as_str();
        if field(id, kg::P).as_deref() != Some(kg::SUPERSEDES) {
            continue;
        }
        let ends: Vec<String> = [kg::S, kg::O].iter().filter_map(|f| field(id, f)).collect();
        let seeds: Vec<&str> = ends.iter().map(String::as_str).collect();
        for n in chain_members(tx, &seeds)? {
            ids.extend(triples_of(tx, &n)?.into_iter().map(|t| t.id));
        }
    }
    check(tx, &ids)
}
