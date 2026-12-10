use crate::rust::parse::{FileFacts, RawCall, RawRef, RawTyped, RawUse};
use crate::{CodeEdge, EdgeKind, FileIndex, Kind, Member, PublicItem, Span, SymbolNode, Vis};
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
                "members": s.members.iter().map(|m| json!([m.name, m.ty])).collect::<Vec<_>>(),
            })
        })
        .collect();
    let edges: Vec<Value> = ix
        .edges
        .iter()
        .map(|e| json!({ "from": e.from, "to": e.to, "kind": name(&e.kind) }))
        .collect();
    let f = &ix.facts;
    let facts = json!({
        "refs": f.refs.iter().map(|r| json!([r.at, r.module, r.segs, r.code])).collect::<Vec<_>>(),
        "calls": f.calls.iter().map(|r| json!([r.at, r.module, r.segs, r.is_macro])).collect::<Vec<_>>(),
        "uses": f.uses.iter().map(|r| json!([r.at, r.module, r.name, r.segs])).collect::<Vec<_>>(),
        "typed": f.typed.iter().map(|r| json!([r.at, r.module, r.name, r.segs])).collect::<Vec<_>>(),
        "inline": f.inline,
        "error": error_json(&f.error),
    });
    let public: Vec<Value> = ix
        .public
        .iter()
        .map(|p| json!([p.kind, p.path, p.signature, p.line]))
        .collect();
    json!({
        "symbols": symbols, "edges": edges, "error": error_json(&ix.error),
        "facts": facts, "public": public,
    })
}

fn error_json(e: &Option<(usize, String)>) -> Value {
    match e {
        Some((offset, detail)) => json!([offset, detail]),
        None => Value::Null,
    }
}

fn error_of(v: &Value) -> Option<Option<(usize, String)>> {
    match v {
        Value::Null => Some(None),
        e => Some(Some((usize_of(&e[0])?, e[1].as_str()?.to_owned()))),
    }
}

fn decode_facts(v: &Value) -> Option<FileFacts> {
    let rows = |k: &str| v[k].as_array().map(|a| a.iter());
    Some(FileFacts {
        refs: rows("refs")?
            .map(|r| {
                Some(RawRef {
                    at: usize_of(&r[0])?,
                    module: strings(&r[1])?,
                    segs: strings(&r[2])?,
                    code: r[3].as_bool()?,
                })
            })
            .collect::<Option<_>>()?,
        calls: rows("calls")?
            .map(|r| {
                Some(RawCall {
                    at: usize_of(&r[0])?,
                    module: strings(&r[1])?,
                    segs: strings(&r[2])?,
                    is_macro: r[3].as_bool()?,
                })
            })
            .collect::<Option<_>>()?,
        uses: rows("uses")?
            .map(|r| {
                Some(RawUse {
                    at: usize_of(&r[0])?,
                    module: strings(&r[1])?,
                    name: r[2].as_str()?.to_owned(),
                    segs: strings(&r[3])?,
                })
            })
            .collect::<Option<_>>()?,
        typed: rows("typed")?
            .map(|r| {
                Some(RawTyped {
                    at: usize_of(&r[0])?,
                    module: strings(&r[1])?,
                    name: r[2].as_str()?.to_owned(),
                    segs: strings(&r[3])?,
                })
            })
            .collect::<Option<_>>()?,
        inline: rows("inline")?.map(strings).collect::<Option<_>>()?,
        error: error_of(&v["error"])?,
    })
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
    let public = v["public"]
        .as_array()?
        .iter()
        .map(|p| {
            Some(PublicItem {
                kind: p[0].as_str()?.to_owned(),
                path: p[1].as_str()?.to_owned(),
                signature: p[2].as_str()?.to_owned(),
                line: u32::try_from(p[3].as_u64()?).ok()?,
            })
        })
        .collect::<Option<_>>()?;
    Some(FileIndex {
        facts: decode_facts(&v["facts"])?,
        public,
        symbols,
        edges,
        error: error_of(&v["error"])?,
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
        members: v["members"]
            .as_array()?
            .iter()
            .map(|m| {
                Some(Member {
                    name: m[0].as_str()?.to_owned(),
                    ty: m[1].as_str()?.to_owned(),
                })
            })
            .collect::<Option<_>>()?,
    })
}

fn decode_edge(v: &Value) -> Option<CodeEdge> {
    Some(CodeEdge {
        from: v["from"].as_str()?.to_owned(),
        to: v["to"].as_str()?.to_owned(),
        kind: pick(&EDGE_KINDS, v["kind"].as_str()?)?,
    })
}
