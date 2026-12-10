//! Derived text index of the knowledge records (ST-41 archi decisions 3, 4, 6).
//!
//! An FTS5 table outside the store layout (names start `index_`), kept in the transaction of
//! every write and rebuilt from the log when missing. Hook to the foundation formats, the only
//! one: record `arbitre/knowledge/<id>` (fields `scope`, `kinds`, `withdrawn`) and the `title`
//! of `arbitre/item/<id>`; `docs/decisions/ST-41-memory.md`.

use std::collections::BTreeSet;

use arbitre_core::{
    DeviceId, Hit, RecordId, RecordState, Status, StoreError, TextQuery, Value, decode, kg, rebuild,
};
use rusqlite::types::Value as Sql;
use rusqlite::{Transaction, params_from_iter};

use super::{clock, edge, load_record, map};

/// Version in the name: a new layout is a new table, the old one is dropped and rebuilt.
const TABLE: &str = "index_knowledge_v1";

const CREATE: &str = "CREATE VIRTUAL TABLE index_knowledge_v1 USING fts5(
    text, id UNINDEXED, partition UNINDEXED, withdrawn UNINDEXED,
    tokenize = 'trigram remove_diacritics 1')";

/// Words longer than this are also searched cut to it, so "authentification" finds "authentifier".
const STEM: usize = 6;

/// Trigram terms need 3 characters.
const MIN_TERM: usize = 3;

/// Creates the table and fills it from the log when it is missing; drops other versions. Returns
/// whether it was rebuilt: the `kg-node` entries then wait for `ensure_nodes`, after the edge index.
pub(crate) fn ensure(
    conn: &mut rusqlite::Connection,
    device: DeviceId,
) -> Result<bool, StoreError> {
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
        return Ok(false);
    }
    let tx = Transaction::new(conn, rusqlite::TransactionBehavior::Immediate).map_err(map)?;
    if present(&tx)? {
        return Ok(false);
    }
    let old: Vec<String> = tx
        .prepare(
            "SELECT name FROM sqlite_schema WHERE sql LIKE 'CREATE VIRTUAL TABLE index\\_knowledge\\_v%' ESCAPE '\\'",
        )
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
    reindex_knowledge(&tx, device)?;
    tx.commit().map_err(map)?;
    Ok(true)
}

/// Fills the `kg-node` entries after a rebuild; the edge index must be ready.
pub(crate) fn ensure_nodes(
    conn: &mut rusqlite::Connection,
    device: DeviceId,
) -> Result<(), StoreError> {
    let tx = Transaction::new(conn, rusqlite::TransactionBehavior::Immediate).map_err(map)?;
    reindex_kg_nodes(&tx, device)?;
    tx.commit().map_err(map)
}

/// Brings the entries of the records `touched` by a write up to date; call after the clock moved.
pub(crate) fn upkeep<'a>(
    tx: &Transaction,
    device: DeviceId,
    touched: impl Iterator<Item = &'a RecordId>,
) -> Result<(), StoreError> {
    let (mut ids, mut nodes): (BTreeSet<String>, BTreeSet<String>) = Default::default();
    for r in touched.filter(|r| r.module == "arbitre") {
        match r.category.as_str() {
            "knowledge" | "item" => {
                ids.insert(r.id.clone());
            }
            kg::NODE => {
                nodes.insert(r.id.clone());
            }
            kg::TRACE => {
                let traced = state(tx, device, kg::TRACE, &r.id)?
                    .and_then(|t| t.text(kg::NODE_OF))
                    .and_then(|t| decode(&t));
                if let Some(Value::Str(n)) = traced {
                    nodes.insert(n);
                }
            }
            _ => {}
        }
    }
    ids.iter().try_for_each(|id| reindex(tx, device, id))?;
    nodes.iter().try_for_each(|id| reindex_node(tx, device, id))
}

/// Empties the table and refills it from the log.
pub(crate) fn reindex_all(tx: &Transaction, device: DeviceId) -> Result<(), StoreError> {
    tx.execute(&format!("DELETE FROM {TABLE}"), [])
        .map_err(map)?;
    reindex_knowledge(tx, device)?;
    reindex_kg_nodes(tx, device)
}

fn reindex_knowledge(tx: &Transaction, device: DeviceId) -> Result<(), StoreError> {
    let ids: Vec<String> = tx
        .prepare("SELECT DISTINCT id FROM writes WHERE module = ?1 AND category = ?2")
        .map_err(map)?
        .query_map((&b"arbitre"[..], &b"knowledge"[..]), |r| {
            Ok(String::from_utf8_lossy(&r.get::<_, Vec<u8>>(0)?).into_owned())
        })
        .map_err(map)?
        .collect::<Result<_, _>>()
        .map_err(map)?;
    ids.iter().try_for_each(|id| reindex(tx, device, id))
}

fn reindex_kg_nodes(tx: &Transaction, device: DeviceId) -> Result<(), StoreError> {
    let nodes: Vec<String> = tx
        .prepare("SELECT DISTINCT id FROM writes WHERE module = ?1 AND category = ?2")
        .map_err(map)?
        .query_map((&b"arbitre"[..], kg::NODE.as_bytes()), |r| {
            Ok(String::from_utf8_lossy(&r.get::<_, Vec<u8>>(0)?).into_owned())
        })
        .map_err(map)?
        .collect::<Result<_, _>>()
        .map_err(map)?;
    nodes.iter().try_for_each(|id| reindex_node(tx, device, id))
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

fn strings(raw: Option<String>) -> Vec<String> {
    match raw.as_deref().and_then(decode) {
        Some(Value::List(l)) => l
            .into_iter()
            .filter_map(|v| if let Value::Str(s) = v { Some(s) } else { None })
            .collect(),
        _ => Vec::new(),
    }
}

/// Entry of `id`: dropped, then added again when it is a present knowledge with a title.
fn reindex(tx: &Transaction, device: DeviceId, id: &str) -> Result<(), StoreError> {
    tx.execute(&format!("DELETE FROM {TABLE} WHERE id = ?1"), [id])
        .map_err(map)?;
    let Some(k) = state(tx, device, "knowledge", id)?.filter(|k| k.status == Status::Present)
    else {
        return Ok(());
    };
    let Some(scope) = k.text("scope") else {
        return Ok(());
    };
    let item = state(tx, device, "item", id)?.filter(|i| i.status == Status::Present);
    let Some(Value::Str(title)) = item
        .and_then(|i| i.text("title"))
        .as_deref()
        .and_then(decode)
    else {
        return Ok(());
    };
    let withdrawn = strings(k.text("withdrawn"))
        .first()
        .is_some_and(|w| w == "withdrawn");
    let text = format!("{title} {}", strings(k.text("kinds")).join(" "));
    tx.execute(
        &format!("INSERT INTO {TABLE} (text, id, partition, withdrawn) VALUES (?1, ?2, ?3, ?4)"),
        (text, id, scope, i64::from(withdrawn)),
    )
    .map_err(map)?;
    Ok(())
}

/// Entry of a `kg-node`: its statement in its scope; withdrawn follows the node's latest trace.
fn reindex_node(tx: &Transaction, device: DeviceId, id: &str) -> Result<(), StoreError> {
    tx.execute(&format!("DELETE FROM {TABLE} WHERE id = ?1"), [id])
        .map_err(map)?;
    let Some(n) = state(tx, device, kg::NODE, id)?.filter(|n| n.status == Status::Present) else {
        return Ok(());
    };
    let (Some(scope), Some(Value::Str(statement))) = (
        n.text(kg::SCOPE),
        n.text("statement").as_deref().and_then(decode),
    ) else {
        return Ok(());
    };
    let withdrawn = edge::node_info(tx, id)?.is_some_and(|i| i.withdrawn);
    tx.execute(
        &format!("INSERT INTO {TABLE} (text, id, partition, withdrawn) VALUES (?1, ?2, ?3, ?4)"),
        (statement, id, scope, i64::from(withdrawn)),
    )
    .map_err(map)?;
    Ok(())
}

/// Words of `text`, lowercase.
fn words(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_lowercase)
        .collect()
}

/// `"word" OR "stem"` for every word long enough; `None` when there is none.
fn match_expr(words: &[String]) -> Option<String> {
    let mut terms = BTreeSet::new();
    for w in words.iter().filter(|w| w.chars().count() >= MIN_TERM) {
        terms.insert(w.clone());
        if w.chars().count() > STEM {
            terms.insert(w.chars().take(STEM).collect());
        }
    }
    (!terms.is_empty()).then(|| {
        terms
            .iter()
            .map(|t| format!("\"{}\"", t.replace('"', "\"\"")))
            .collect::<Vec<_>>()
            .join(" OR ")
    })
}

/// Hits of `q` in `(score, id)` order. Words under 3 characters match by a scan of the
/// partition, but only when the query has no longer word.
pub(crate) fn search(tx: &Transaction, q: &TextQuery<'_>) -> Result<Vec<Hit>, StoreError> {
    let words = words(q.text);
    let Some(expr) = match_expr(&words) else {
        return scan(tx, q, &words);
    };
    let (after_score, after_id) = q.after.map_or((Sql::Null, Sql::Null), |h| {
        (Sql::Real(h.score), Sql::Text(h.id.clone()))
    });
    let params = vec![
        Sql::Text(q.partition.into()),
        Sql::Integer(i64::from(q.include_withdrawn)),
        after_score,
        after_id,
        Sql::Integer(i64::try_from(q.limit).unwrap_or(i64::MAX)),
        Sql::Text(expr),
    ];
    let sql = format!(
        "SELECT id, score FROM (
             SELECT id, bm25({TABLE}) AS score FROM {TABLE}
             WHERE {TABLE} MATCH ?6 AND partition = ?1 AND (?2 = 1 OR withdrawn = 0))
         WHERE ?3 IS NULL OR score > ?3 OR (score = ?3 AND id > ?4)
         ORDER BY score, id LIMIT ?5"
    );
    let mut st = tx.prepare(&sql).map_err(map)?;
    st.query_map(params_from_iter(params), |r| {
        Ok(Hit {
            id: r.get(0)?,
            score: r.get(1)?,
        })
    })
    .map_err(map)?
    .collect::<Result<_, _>>()
    .map_err(map)
}

/// Rows of the partition by id whose text contains any of `words` (all rows when none).
// ponytail: full partition scan; upgrade: an indexed lowercase column.
fn scan(tx: &Transaction, q: &TextQuery<'_>, words: &[String]) -> Result<Vec<Hit>, StoreError> {
    let mut st = tx
        .prepare(&format!(
            "SELECT id, text FROM {TABLE}
             WHERE partition = ?1 AND (?2 = 1 OR withdrawn = 0) ORDER BY id"
        ))
        .map_err(map)?;
    let rows = st
        .query_map((q.partition, i64::from(q.include_withdrawn)), |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
        })
        .map_err(map)?;
    let mut hits = Vec::new();
    for row in rows {
        if hits.len() >= q.limit {
            break;
        }
        let (id, text) = row.map_err(map)?;
        if q.after.is_some_and(|h| id <= h.id) {
            continue;
        }
        let lower = text.to_lowercase();
        if words.is_empty() || words.iter().any(|w| lower.contains(w.as_str())) {
            hits.push(Hit { id, score: 0.0 });
        }
    }
    Ok(hits)
}

/// Rows of the table, `(id, partition, withdrawn, text)` by id (tests: rebuild equals upkeep).
pub(crate) fn rows(tx: &Transaction) -> Result<Vec<(String, String, bool, String)>, StoreError> {
    tx.prepare(&format!(
        "SELECT id, partition, withdrawn, text FROM {TABLE} ORDER BY id"
    ))
    .map_err(map)?
    .query_map([], |r| {
        Ok((r.get(0)?, r.get(1)?, r.get::<_, i64>(2)? != 0, r.get(3)?))
    })
    .map_err(map)?
    .collect::<Result<_, _>>()
    .map_err(map)
}
