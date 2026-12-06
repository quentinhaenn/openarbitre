//! Derived table behind `RecordIndex`: one row per record, facet and key; rebuildable from the log
//! (ST-62, same rules as `index.rs`).

use std::collections::BTreeSet;

use arbitre_core::{
    DeviceId, FACETS, Facet, RecordId, RecordState, StoreError, facet_keys, rebuild,
};
use rusqlite::Transaction;

use super::{clock, load_record, map};

/// Version in the name: a new layout is a new table, the old one is dropped and rebuilt.
const TABLE: &str = "index_facet_v1";

const CREATE: &str = "CREATE TABLE index_facet_v1 (
    category TEXT NOT NULL, field TEXT NOT NULL, normal INTEGER NOT NULL,
    key TEXT NOT NULL, id TEXT NOT NULL,
    PRIMARY KEY (category, field, normal, key, id)) WITHOUT ROWID;
    CREATE INDEX index_facet_v1_id ON index_facet_v1 (category, id);";

fn categories() -> BTreeSet<&'static str> {
    FACETS.iter().map(|f| f.category).collect()
}

/// Creates the table and fills it from the log when it is missing; drops other versions.
pub(crate) fn ensure(conn: &mut rusqlite::Connection, device: DeviceId) -> Result<(), StoreError> {
    let present = |tx: &Transaction| -> Result<bool, StoreError> {
        let n: i64 = tx
            .query_row(
                "SELECT count(*) FROM sqlite_schema WHERE name = ?1",
                [TABLE],
                |r| r.get(0),
            )
            .map_err(map)?;
        Ok(n > 0)
    };
    if present(&conn.transaction().map_err(map)?)? {
        return Ok(());
    }
    let tx = Transaction::new(conn, rusqlite::TransactionBehavior::Immediate).map_err(map)?;
    if present(&tx)? {
        return Ok(());
    }
    let old: Vec<String> = tx
        .prepare("SELECT name FROM sqlite_schema WHERE name LIKE 'index\\_facet\\_v%' ESCAPE '\\'")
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

/// Brings the rows of the records `touched` by a write up to date; call after the clock moved.
pub(crate) fn upkeep<'a>(
    tx: &Transaction,
    device: DeviceId,
    touched: impl Iterator<Item = &'a RecordId>,
) -> Result<(), StoreError> {
    let cats = categories();
    let ids: BTreeSet<(&str, &str)> = touched
        .filter(|r| r.module == "arbitre" && cats.contains(r.category.as_str()))
        .map(|r| (r.category.as_str(), r.id.as_str()))
        .collect();
    ids.into_iter()
        .try_for_each(|(category, id)| reindex(tx, device, category, id))
}

/// Empties the table and refills it from the log.
pub(crate) fn reindex_all(tx: &Transaction, device: DeviceId) -> Result<(), StoreError> {
    tx.execute(&format!("DELETE FROM {TABLE}"), [])
        .map_err(map)?;
    for category in categories() {
        let ids: Vec<String> = tx
            .prepare("SELECT DISTINCT id FROM writes WHERE module = ?1 AND category = ?2")
            .map_err(map)?
            .query_map((&b"arbitre"[..], category.as_bytes()), |r| {
                Ok(String::from_utf8_lossy(&r.get::<_, Vec<u8>>(0)?).into_owned())
            })
            .map_err(map)?
            .collect::<Result<_, _>>()
            .map_err(map)?;
        ids.iter()
            .try_for_each(|id| reindex(tx, device, category, id))?;
    }
    Ok(())
}

fn state(
    tx: &Transaction,
    device: DeviceId,
    category: &str,
    id: &str,
) -> Result<Option<RecordState>, StoreError> {
    let record = RecordId {
        module: "arbitre".into(),
        category: category.into(),
        id: id.into(),
    };
    let writes = load_record(tx, &record)?;
    Ok(rebuild(device, clock(tx)?, &writes)
        .map_err(StoreError::Corrupted)?
        .projection()
        .remove(&record))
}

fn reindex(tx: &Transaction, device: DeviceId, category: &str, id: &str) -> Result<(), StoreError> {
    tx.execute(
        &format!("DELETE FROM {TABLE} WHERE category = ?1 AND id = ?2"),
        (category, id),
    )
    .map_err(map)?;
    let Some(st) = state(tx, device, category, id)? else {
        return Ok(());
    };
    for f in FACETS.iter().filter(|f| f.category == category) {
        for key in facet_keys(f, &st) {
            tx.execute(
                &format!("INSERT OR IGNORE INTO {TABLE} (category, field, normal, key, id) VALUES (?1, ?2, ?3, ?4, ?5)"),
                (category, f.field, i64::from(f.normal), key, id),
            )
            .map_err(map)?;
        }
    }
    Ok(())
}

/// Present records under `facet` with `key`.
pub(crate) fn lookup(
    tx: &Transaction,
    device: DeviceId,
    facet: &Facet,
    key: &str,
) -> Result<Vec<(RecordId, RecordState)>, StoreError> {
    let ids: Vec<String> = tx
        .prepare_cached(&format!(
            "SELECT id FROM {TABLE} WHERE category = ?1 AND field = ?2 AND normal = ?3 AND key = ?4 ORDER BY id"
        ))
        .map_err(map)?
        .query_map(
            (facet.category, facet.field, i64::from(facet.normal), key),
            |r| r.get(0),
        )
        .map_err(map)?
        .collect::<Result<_, _>>()
        .map_err(map)?;
    let mut out = Vec::new();
    for id in ids {
        if let Some(st) = state(tx, device, facet.category, &id)? {
            out.push((
                RecordId {
                    module: "arbitre".into(),
                    category: facet.category.into(),
                    id,
                },
                st,
            ));
        }
    }
    Ok(out)
}

/// Rows of the table, `(category, field, normal, key, id)` sorted (tests: rebuild equals upkeep).
pub(crate) fn rows(
    tx: &Transaction,
) -> Result<Vec<(String, String, bool, String, String)>, StoreError> {
    tx.prepare(&format!(
        "SELECT category, field, normal, key, id FROM {TABLE} ORDER BY category, field, normal, key, id"
    ))
    .map_err(map)?
    .query_map([], |r| {
        Ok((
            r.get(0)?,
            r.get(1)?,
            r.get::<_, i64>(2)? != 0,
            r.get(3)?,
            r.get(4)?,
        ))
    })
    .map_err(map)?
    .collect::<Result<_, _>>()
    .map_err(map)
}
