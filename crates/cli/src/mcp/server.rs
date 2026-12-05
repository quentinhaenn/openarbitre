//! JSON-RPC 2.0 over stdio, one message per line (ST-07 T-5; RG-ST07-2.4, 5.1; Q-ST07-2 b).

use std::io::{BufRead, Write};

use serde_json::Value as Json;

use crate::modules::Modules;

pub struct Server<'a> {
    pub modules: &'a Modules,
    pub store_flag: Option<&'a str>,
}

impl Server<'_> {
    /// The response to one input line; `None` for a notification or a response.
    pub fn handle(&self, _line: &str) -> Option<Json> {
        todo!("T-5: RG-ST07-1.2, 2.4")
    }

    /// Serves lines of `input` until EOF, answering on `out` in request order.
    pub fn serve(&self, _input: impl BufRead, _out: impl Write) -> std::io::Result<()> {
        todo!("T-5: RG-ST07-2.4, 5.1")
    }
}
