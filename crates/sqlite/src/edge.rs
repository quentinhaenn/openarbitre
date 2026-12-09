//! Derived adjacency index behind `EdgeIndex` (`kg-traversal.md` 2): tables `key`, `node`, `adj`,
//! upkept in the write's transaction like `index.rs` and `facet.rs`; constraints checked there.

use std::collections::BTreeSet;

use arbitre_core::{
    Bucket, DeviceId, Dir, NodeInfo, Row, StoreError, Violation, derive, kg, rebuild,
};
use rusqlite::{OptionalExtension, Transaction};

use super::{clock, load, map};

/// Version in the name: a new layout is a new table, the old ones are dropped and rebuilt.
const CREATE: &str =
    "CREATE TABLE index_edge_key_v1 (k INTEGER PRIMARY KEY, text TEXT NOT NULL UNIQUE);
    CREATE TABLE index_edge_node_v1 (
        k INTEGER PRIMARY KEY, class INTEGER NOT NULL, scope INTEGER NOT NULL,
        head INTEGER NOT NULL, withdrawn INTEGER NOT NULL) WITHOUT ROWID;
    CREATE TABLE index_edge_adj_v1 (
        node INTEGER NOT NULL, scope_other INTEGER NOT NULL, rel INTEGER NOT NULL,
        dir INTEGER NOT NULL, class_other INTEGER NOT NULL,
        at_l INTEGER NOT NULL, at_c INTEGER NOT NULL, other INTEGER NOT NULL,
        PRIMARY KEY (node, scope_other, rel, dir, class_other, at_l DESC, at_c DESC, other)
    ) WITHOUT ROWID;";

const CURRENT: [&str; 3] = [
    "index_edge_key_v1",
    "index_edge_node_v1",
    "index_edge_adj_v1",
];

/// Creates the tables and fills them from the log when missing; drops other versions.
pub(crate) fn ensure(conn: &mut rusqlite::Connection, device: DeviceId) -> Result<(), StoreError> {
    let present = |tx: &Transaction| -> Result<bool, StoreError> {
        let n: i64 = tx
            .query_row(
                "SELECT count(*) FROM sqlite_schema WHERE name IN ('index_edge_key_v1', 'index_edge_node_v1', 'index_edge_adj_v1')",
                [],
                |r| r.get(0),
            )
            .map_err(map)?;
        Ok(n == 3)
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
    upkeep(&tx, device, true)?;
    tx.commit().map_err(map)
}

fn current(tx: &Transaction, device: DeviceId) -> Result<arbitre_core::Derived, StoreError> {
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
    Ok(derive(&log))
}

/// Violations among present triples now.
pub(crate) fn violations(tx: &Transaction, device: DeviceId) -> Result<Vec<Violation>, StoreError> {
    Ok(current(tx, device)?.violations)
}

/// Refills the index when `touched` (a write hit a `kg-*` record); returns the current violations.
/// ponytail: rebuilds the whole index per kg write, O(graph); upgrade: re-key only the touched chain.
pub(crate) fn upkeep(
    tx: &Transaction,
    device: DeviceId,
    touched: bool,
) -> Result<Vec<Violation>, StoreError> {
    if !touched {
        return Ok(Vec::new());
    }
    let d = current(tx, device)?;
    for t in CURRENT {
        tx.execute(&format!("DELETE FROM {t}"), []).map_err(map)?;
    }
    // Interned in text order: integer order is text order, so `other` sorts as its text.
    let mut texts: BTreeSet<&str> = BTreeSet::new();
    for (id, n) in &d.nodes {
        texts.extend([id.as_str(), &n.class, &n.scope, &n.head]);
    }
    for r in &d.adj {
        texts.extend([r.node.as_str(), &r.scope, &r.rel, &r.class, &r.other]);
    }
    for t in texts {
        tx.execute("INSERT INTO index_edge_key_v1 (text) VALUES (?1)", [t])
            .map_err(map)?;
    }
    let k = |text: &str| -> Result<i64, StoreError> {
        tx.query_row(
            "SELECT k FROM index_edge_key_v1 WHERE text = ?1",
            [text],
            |r| r.get(0),
        )
        .map_err(map)
    };
    for (id, n) in &d.nodes {
        tx.execute(
            "INSERT INTO index_edge_node_v1 (k, class, scope, head, withdrawn) VALUES (?1, ?2, ?3, ?4, ?5)",
            (k(id)?, k(&n.class)?, k(&n.scope)?, k(&n.head)?, i64::from(n.withdrawn)),
        )
        .map_err(map)?;
    }
    for r in &d.adj {
        tx.execute(
            "INSERT OR IGNORE INTO index_edge_adj_v1 (node, scope_other, rel, dir, class_other, at_l, at_c, other)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            (
                k(&r.node)?,
                k(&r.scope)?,
                k(&r.rel)?,
                i64::from(r.dir == Dir::In),
                k(&r.class)?,
                i64::try_from(r.at.0).map_err(|_| StoreError::Corrupted(arbitre_core::Damage::ClockState))?,
                i64::from(r.at.1),
                k(&r.other)?,
            ),
        )
        .map_err(map)?;
    }
    Ok(d.violations)
}

fn key_of(tx: &Transaction, text: &str) -> Result<Option<i64>, StoreError> {
    tx.query_row(
        "SELECT k FROM index_edge_key_v1 WHERE text = ?1",
        [text],
        |r| r.get(0),
    )
    .optional()
    .map_err(map)
}

/// The row of `bucket` after `after`, in bucket order.
pub(crate) fn next(
    tx: &Transaction,
    bucket: &Bucket<'_>,
    after: Option<&Row>,
) -> Result<Option<Row>, StoreError> {
    let mut ks = [0_i64; 4];
    for (slot, text) in ks
        .iter_mut()
        .zip([bucket.node, bucket.scope, bucket.rel, bucket.class])
    {
        match key_of(tx, text)? {
            Some(k) => *slot = k,
            None => return Ok(None),
        }
    }
    let (l, c, o) = match after {
        Some(a) => {
            let o: i64 = tx
                .query_row(
                    "SELECT count(*) FROM index_edge_key_v1 WHERE text <= ?1",
                    [&a.other],
                    |r| r.get(0),
                )
                .map_err(map)?;
            (
                i64::try_from(a.at.0).unwrap_or(i64::MAX),
                i64::from(a.at.1),
                o,
            )
        }
        None => (i64::MAX, i64::MAX, 0),
    };
    // `after = None` starts above every stamp; the first row has at < (MAX, MAX) or equal at, other > 0.
    let row: Option<(i64, i64, String)> = tx
        .prepare_cached(
            "SELECT a.at_l, a.at_c, k.text FROM index_edge_adj_v1 a JOIN index_edge_key_v1 k ON k.k = a.other
             WHERE a.node = ?1 AND a.scope_other = ?2 AND a.rel = ?3 AND a.dir = ?4 AND a.class_other = ?5
               AND (a.at_l < ?6 OR (a.at_l = ?6 AND (a.at_c < ?7 OR (a.at_c = ?7 AND a.other > ?8))))
             ORDER BY a.at_l DESC, a.at_c DESC, a.other LIMIT 1",
        )
        .map_err(map)?
        .query_row(
            (ks[0], ks[1], ks[2], i64::from(bucket.dir == Dir::In), ks[3], l, c, o),
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .optional()
        .map_err(map)?;
    Ok(row.map(|(l, c, other)| Row {
        other,
        at: (l as u64, c as u32),
    }))
}

pub(crate) fn node_info(tx: &Transaction, id: &str) -> Result<Option<NodeInfo>, StoreError> {
    tx.query_row(
        "SELECT kc.text, ks.text, kh.text, n.withdrawn FROM index_edge_node_v1 n
         JOIN index_edge_key_v1 ki ON ki.k = n.k JOIN index_edge_key_v1 kc ON kc.k = n.class
         JOIN index_edge_key_v1 ks ON ks.k = n.scope JOIN index_edge_key_v1 kh ON kh.k = n.head
         WHERE ki.text = ?1",
        [id],
        |r| {
            Ok(NodeInfo {
                class: r.get(0)?,
                scope: r.get(1)?,
                head: r.get(2)?,
                withdrawn: r.get::<_, i64>(3)? != 0,
            })
        },
    )
    .optional()
    .map_err(map)
}

/// Rows as text, `(node, scope, rel, dir, class, other)` sorted.
pub(crate) fn rows(tx: &Transaction) -> Result<Vec<super::EdgeRow>, StoreError> {
    tx.prepare(
        "SELECT kn.text, ks.text, kr.text, a.dir, kc.text, ko.text FROM index_edge_adj_v1 a
         JOIN index_edge_key_v1 kn ON kn.k = a.node JOIN index_edge_key_v1 ks ON ks.k = a.scope_other
         JOIN index_edge_key_v1 kr ON kr.k = a.rel JOIN index_edge_key_v1 kc ON kc.k = a.class_other
         JOIN index_edge_key_v1 ko ON ko.k = a.other
         ORDER BY kn.text, ks.text, kr.text, a.dir, kc.text, ko.text",
    )
    .map_err(map)?
    .query_map([], |r| {
        let dir = if r.get::<_, i64>(3)? == 0 {
            "out"
        } else {
            "in"
        };
        Ok((
            r.get(0)?,
            r.get(1)?,
            r.get(2)?,
            dir.to_string(),
            r.get(4)?,
            r.get(5)?,
        ))
    })
    .map_err(map)?
    .collect::<Result<_, _>>()
    .map_err(map)
}
