use crate::{CodeEdge, EdgeKind, FileIndex, Kind, Span, SymbolNode, Vis};
use rusqlite::{Connection, params};
use serde_json::{Value, json};
use std::path::Path;
use std::time::Duration;

/// Derived cache of `FileIndex` keyed by (blob sha, lang, extractor version).
pub struct Cache {
    conn: Connection,
    extractor: u32,
}

impl Cache {
    /// Opens or creates the db at `path`, creating the `entries` table if needed.
    pub fn open(path: &Path, extractor_version: u32) -> Result<Cache, String> {
        let conn = Connection::open(path).map_err(|e| e.to_string())?;
        conn.busy_timeout(Duration::from_millis(100))
            .map_err(|e| e.to_string())?;
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS entries(
                blob_sha TEXT NOT NULL, lang TEXT NOT NULL, extractor INTEGER NOT NULL,
                body BLOB NOT NULL, PRIMARY KEY(blob_sha, lang, extractor));",
        )
        .map_err(|e| e.to_string())?;
        Ok(Cache {
            conn,
            extractor: extractor_version,
        })
    }

    /// `None` on a miss, an undecodable row or any db error.
    pub fn get(&self, blob_sha: &str, lang: &str) -> Option<FileIndex> {
        let body: Vec<u8> = self
            .conn
            .query_row(
                "SELECT body FROM entries WHERE blob_sha = ?1 AND lang = ?2 AND extractor = ?3",
                params![blob_sha, lang, self.extractor],
                |row| row.get(0),
            )
            .ok()?;
        decode(&body)
    }

    /// Best effort: a db error (including `SQLITE_BUSY`) is swallowed.
    pub fn put(&self, blob_sha: &str, lang: &str, index: &FileIndex) {
        let Ok(body) = serde_json::to_vec(&encode(index)) else {
            return;
        };
        let _ = self.conn.execute(
            "INSERT OR REPLACE INTO entries(blob_sha, lang, extractor, body) VALUES (?1, ?2, ?3, ?4)",
            params![blob_sha, lang, self.extractor, body],
        );
    }
}

// Enum names go through `Debug`; the lists must hold every variant.
const KINDS: [Kind; 11] = [
    Kind::Module,
    Kind::Struct,
    Kind::Enum,
    Kind::Trait,
    Kind::Impl,
    Kind::Fn,
    Kind::Const,
    Kind::Type,
    Kind::Macro,
    Kind::Interface,
    Kind::Component,
];
const VISS: [Vis; 3] = [Vis::Pub, Vis::PubCrate, Vis::Priv];
const EDGE_KINDS: [EdgeKind; 5] = [
    EdgeKind::Imports,
    EdgeKind::Calls,
    EdgeKind::UsesType,
    EdgeKind::Implements,
    EdgeKind::TestedBy,
];

fn name<T: std::fmt::Debug>(v: &T) -> String {
    format!("{v:?}")
}

fn pick<T: Copy + std::fmt::Debug>(all: &[T], s: &str) -> Option<T> {
    all.iter().copied().find(|v| name(v) == s)
}

fn encode(ix: &FileIndex) -> Value {
    let symbols: Vec<Value> = ix
        .symbols
        .iter()
        .map(|s| {
            json!({
                "id": s.symbol_id,
                "path": s.path,
                "kind": name(&s.kind),
                "vis": name(&s.vis),
                "span": [s.span.start_byte, s.span.end_byte, s.span.start_line, s.span.end_line],
                "sig": s.signature_skeleton,
                "body_hash": s.body_hash,
                "test": s.is_test,
                "tags": s.tags,
            })
        })
        .collect();
    let edges: Vec<Value> = ix
        .edges
        .iter()
        .map(|e| json!({ "from": e.from, "to": e.to, "kind": name(&e.kind) }))
        .collect();
    let error = match &ix.error {
        Some((offset, detail)) => json!([offset, detail]),
        None => Value::Null,
    };
    json!({ "symbols": symbols, "edges": edges, "error": error })
}

fn decode(body: &[u8]) -> Option<FileIndex> {
    let v: Value = serde_json::from_slice(body).ok()?;
    let symbols = v["symbols"]
        .as_array()?
        .iter()
        .map(decode_symbol)
        .collect::<Option<_>>()?;
    let edges = v["edges"]
        .as_array()?
        .iter()
        .map(decode_edge)
        .collect::<Option<_>>()?;
    let error = match &v["error"] {
        Value::Null => None,
        e => Some((usize_of(&e[0])?, e[1].as_str()?.to_owned())),
    };
    Some(FileIndex {
        symbols,
        edges,
        error,
        // ST-119 skeleton: the coder encodes and decodes `facts` and `public`.
        ..FileIndex::default()
    })
}

fn usize_of(v: &Value) -> Option<usize> {
    usize::try_from(v.as_u64()?).ok()
}

fn strings(v: &Value) -> Option<Vec<String>> {
    v.as_array()?
        .iter()
        .map(|s| s.as_str().map(str::to_owned))
        .collect()
}

fn decode_symbol(v: &Value) -> Option<SymbolNode> {
    let &[start_byte, end_byte, start_line, end_line] = v["span"]
        .as_array()?
        .iter()
        .map(usize_of)
        .collect::<Option<Vec<_>>>()?
        .as_slice()
    else {
        return None;
    };
    Some(SymbolNode {
        symbol_id: v["id"].as_str()?.to_owned(),
        path: strings(&v["path"])?,
        kind: pick(&KINDS, v["kind"].as_str()?)?,
        vis: pick(&VISS, v["vis"].as_str()?)?,
        span: Span {
            start_byte,
            end_byte,
            start_line,
            end_line,
        },
        signature_skeleton: v["sig"].as_str()?.to_owned(),
        body_hash: v["body_hash"].as_str()?.to_owned(),
        is_test: v["test"].as_bool()?,
        tags: strings(&v["tags"])?,
    })
}

fn decode_edge(v: &Value) -> Option<CodeEdge> {
    Some(CodeEdge {
        from: v["from"].as_str()?.to_owned(),
        to: v["to"].as_str()?.to_owned(),
        kind: pick(&EDGE_KINDS, v["kind"].as_str()?)?,
    })
}
