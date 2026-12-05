//! JSON-RPC 2.0 over stdio, one message per line, answered in order (ST-07 T-5; RG-ST07-2.4,
//! 5.1; Q-ST07-2 b: no SDK, no async runtime).

use std::io::{BufRead, Write};

use arbitre_core::document;
use serde_json::{Map, Value as Json, json};

use super::call::{self, to_json};
use crate::modules::Modules;

const VERSIONS: [&str; 3] = ["2025-06-18", "2025-03-26", "2024-11-05"];

/// JSON-RPC error: code, message, optional data.
type Rpc = (i64, String, Option<Json>);

fn rpc(code: i64, message: &str) -> Rpc {
    (code, message.into(), None)
}

fn reply(id: Json, r: Result<Json, Rpc>) -> Json {
    match r {
        Ok(result) => json!({"jsonrpc": "2.0", "id": id, "result": result}),
        Err((code, message, data)) => {
            let mut e = json!({"code": code, "message": message});
            if let Some(d) = data {
                e["data"] = d;
            }
            json!({"jsonrpc": "2.0", "id": id, "error": e})
        }
    }
}

pub struct Server<'a> {
    pub modules: &'a Modules,
    pub store_flag: Option<&'a str>,
}

impl Server<'_> {
    /// The response to one input line; `None` for a notification or a response.
    pub fn handle(&self, line: &str) -> Option<Json> {
        let Ok(msg) = serde_json::from_str::<Json>(line) else {
            return Some(reply(Json::Null, Err(rpc(-32700, "parse error"))));
        };
        let Some(obj) = msg.as_object() else {
            return Some(reply(Json::Null, Err(rpc(-32600, "invalid request"))));
        };
        let id = obj.get("id").cloned();
        let Some(method) = obj.get("method").and_then(Json::as_str) else {
            let answer = obj.contains_key("result") || obj.contains_key("error");
            let bad = Err(rpc(-32600, "invalid request"));
            return (!answer).then(|| reply(id.unwrap_or(Json::Null), bad));
        };
        let result = self.method(method, obj.get("params"));
        id.map(|id| reply(id, result))
    }

    fn method(&self, method: &str, params: Option<&Json>) -> Result<Json, Rpc> {
        match method {
            "initialize" => {
                let asked = params.and_then(|p| p["protocolVersion"].as_str());
                let version = VERSIONS
                    .iter()
                    .find(|v| Some(**v) == asked)
                    .unwrap_or(&VERSIONS[0]);
                Ok(json!({
                    "protocolVersion": version,
                    "capabilities": {"tools": {}},
                    "serverInfo": {"name": "arbitre", "version": env!("CARGO_PKG_VERSION")},
                }))
            }
            "ping" => Ok(json!({})),
            "tools/list" => call::list(self.modules, self.store_flag)
                .map(|tools| json!({"tools": tools}))
                .map_err(|e| (-32603, e.message().into(), Some(json!({"id": e.id()})))),
            "tools/call" => self.tool_call(params),
            _ => Err(rpc(-32601, "method not found")),
        }
    }

    fn tool_call(&self, params: Option<&Json>) -> Result<Json, Rpc> {
        let empty = Map::new();
        let p = params.and_then(Json::as_object).unwrap_or(&empty);
        let name = p.get("name").and_then(Json::as_str);
        let outcome =
            name.and_then(|n| call::call(self.modules, self.store_flag, n, p.get("arguments")));
        let outcome = outcome.ok_or_else(|| rpc(-32602, "unknown tool"))?;
        let doc = to_json(&document(&outcome));
        Ok(json!({
            "content": [{"type": "text", "text": doc.to_string()}],
            "structuredContent": doc,
            "isError": outcome.is_err(),
        }))
    }

    /// Serves lines of `input` until EOF, answering on `out` in request order.
    pub fn serve(&self, input: impl BufRead, mut out: impl Write) -> std::io::Result<()> {
        for line in input.lines() {
            let line = line?;
            if line.trim().is_empty() {
                continue;
            }
            if let Some(r) = self.handle(&line) {
                writeln!(out, "{r}")?;
                out.flush()?;
            }
        }
        Ok(())
    }
}
