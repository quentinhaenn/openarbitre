//! Structured value, canonical JSON, human rendering (ST-03 specs RG-ST03-2.3, 2.4).

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt::Write;

/// A structured value: no null, no float. Objects are sorted by key (UTF-8 bytes).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    Bool(bool),
    Int(i64),
    Str(String),
    List(Vec<Value>),
    Object(BTreeMap<String, Value>),
}

/// The success result of an action (glossary `Output`, plan P-11).
pub type Output = Value;

/// Canonical JSON of `v` (RG-ST03-2.4): sorted keys, no whitespace, shortest decimal
/// integers, the escaping table of RG-ST03-2.4. Same value ⇒ same bytes.
pub fn encode(v: &Value) -> String {
    let mut out = String::new();
    enc(v, &mut out);
    out
}

/// Parses canonical JSON (no null, no float) back into a `Value`; `None` if it is anything else.
pub fn decode(s: &str) -> Option<Value> {
    let mut p = Parser { s, i: 0 };
    let v = p.value(0)?;
    p.ws();
    (p.i == s.len()).then_some(v)
}

/// Nesting beyond this is refused: stored values come from other devices.
const MAX_DEPTH: usize = 32;

struct Parser<'a> {
    s: &'a str,
    i: usize,
}

impl Parser<'_> {
    fn peek(&self) -> Option<u8> {
        self.s.as_bytes().get(self.i).copied()
    }

    fn ws(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t' | b'\n' | b'\r')) {
            self.i += 1;
        }
    }

    fn eat(&mut self, b: u8) -> Option<()> {
        (self.peek() == Some(b)).then(|| self.i += 1)
    }

    fn word(&mut self, w: &str) -> Option<()> {
        self.s
            .get(self.i..)?
            .starts_with(w)
            .then(|| self.i += w.len())
    }

    fn value(&mut self, depth: usize) -> Option<Value> {
        if depth > MAX_DEPTH {
            return None;
        }
        self.ws();
        match self.peek()? {
            b'"' => self.string().map(Value::Str),
            b'[' => self.list(depth),
            b'{' => self.object(depth),
            b't' => self.word("true").map(|()| Value::Bool(true)),
            b'f' => self.word("false").map(|()| Value::Bool(false)),
            b'-' | b'0'..=b'9' => self.int(),
            _ => None,
        }
    }

    fn int(&mut self) -> Option<Value> {
        let start = self.i;
        self.eat(b'-');
        let digits = self.i;
        while self.peek().is_some_and(|b| b.is_ascii_digit()) {
            self.i += 1;
        }
        let n = self.i - digits;
        let leading_zero = self.s.as_bytes().get(digits) == Some(&b'0');
        if n == 0 || (leading_zero && n > 1) {
            return None;
        }
        self.s[start..self.i].parse().ok().map(Value::Int)
    }

    fn string(&mut self) -> Option<String> {
        self.eat(b'"')?;
        let mut out = String::new();
        loop {
            let c = self.s.get(self.i..)?.chars().next()?;
            self.i += c.len_utf8();
            match c {
                '"' => return Some(out),
                '\\' => out.push(self.escape()?),
                c if c < ' ' => return None,
                c => out.push(c),
            }
        }
    }

    fn escape(&mut self) -> Option<char> {
        let b = self.peek()?;
        self.i += 1;
        Some(match b {
            b'"' => '"',
            b'\\' => '\\',
            b'/' => '/',
            b'b' => '\u{8}',
            b'f' => '\u{c}',
            b'n' => '\n',
            b'r' => '\r',
            b't' => '\t',
            b'u' => {
                let hi = self.hex4()?;
                let cp = match hi {
                    // a high surrogate must be followed by a low one (`\uXXXX` pair)
                    0xD800..=0xDBFF => {
                        self.eat(b'\\')?;
                        self.eat(b'u')?;
                        let lo = self.hex4()?;
                        (0xDC00..=0xDFFF)
                            .contains(&lo)
                            .then(|| 0x10000 + ((hi - 0xD800) << 10) + (lo - 0xDC00))?
                    }
                    0xDC00..=0xDFFF => return None,
                    _ => hi,
                };
                char::from_u32(cp)?
            }
            _ => return None,
        })
    }

    fn hex4(&mut self) -> Option<u32> {
        let hex = self.s.get(self.i..self.i + 4)?;
        self.i += 4;
        u32::from_str_radix(hex, 16)
            .ok()
            .filter(|_| hex.bytes().all(|b| b.is_ascii_hexdigit()))
    }

    fn list(&mut self, depth: usize) -> Option<Value> {
        self.eat(b'[')?;
        let mut items = Vec::new();
        self.ws();
        if self.eat(b']').is_some() {
            return Some(Value::List(items));
        }
        loop {
            items.push(self.value(depth + 1)?);
            self.ws();
            if self.eat(b']').is_some() {
                return Some(Value::List(items));
            }
            self.eat(b',')?;
        }
    }

    fn object(&mut self, depth: usize) -> Option<Value> {
        self.eat(b'{')?;
        let mut map = BTreeMap::new();
        self.ws();
        if self.eat(b'}').is_some() {
            return Some(Value::Object(map));
        }
        loop {
            self.ws();
            let k = self.string()?;
            self.ws();
            self.eat(b':')?;
            let v = self.value(depth + 1)?;
            if map.insert(k, v).is_some() {
                return None;
            }
            self.ws();
            if self.eat(b'}').is_some() {
                return Some(Value::Object(map));
            }
            self.eat(b',')?;
        }
    }
}

fn enc(v: &Value, out: &mut String) {
    match v {
        Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Value::Int(i) => write!(out, "{i}").unwrap(),
        Value::Str(s) => enc_str(s, out),
        Value::List(l) => {
            out.push('[');
            for (n, x) in l.iter().enumerate() {
                if n > 0 {
                    out.push(',');
                }
                enc(x, out);
            }
            out.push(']');
        }
        Value::Object(o) => {
            out.push('{');
            for (n, (k, x)) in o.iter().enumerate() {
                if n > 0 {
                    out.push(',');
                }
                enc_str(k, out);
                out.push(':');
                enc(x, out);
            }
            out.push('}');
        }
    }
}

fn enc_str(s: &str, out: &mut String) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{8}' => out.push_str("\\b"),
            '\t' => out.push_str("\\t"),
            '\n' => out.push_str("\\n"),
            '\u{c}' => out.push_str("\\f"),
            '\r' => out.push_str("\\r"),
            c if c < ' ' => write!(out, "\\u{:04x}", c as u32).unwrap(),
            c => out.push(c),
        }
    }
    out.push('"');
}

/// Human rendering of `v` (RG-ST03-2.3): deterministic, key order, one `path: leaf` line
/// per leaf (nested keys dotted, list items repeat the path), strings verbatim; an empty
/// object renders as empty text.
pub fn render(v: &Value) -> String {
    let mut out = String::new();
    walk(v, "", &mut out);
    out
}

fn walk(v: &Value, path: &str, out: &mut String) {
    match v {
        Value::List(l) => l.iter().for_each(|x| walk(x, path, out)),
        Value::Object(o) => {
            for (k, x) in o {
                if path.is_empty() {
                    walk(x, k, out);
                } else {
                    walk(x, &format!("{path}.{k}"), out);
                }
            }
        }
        leaf => {
            if !path.is_empty() {
                out.push_str(path);
                out.push_str(": ");
            }
            match leaf {
                Value::Bool(b) => write!(out, "{b}").unwrap(),
                Value::Int(i) => write!(out, "{i}").unwrap(),
                Value::Str(s) => out.push_str(s),
                _ => {}
            }
            out.push('\n');
        }
    }
}

/// Trim, lowercase, inner whitespace collapsed to one space.
pub fn normal_form(name: &str) -> String {
    let mut out = String::new();
    for w in name.split_whitespace() {
        if !out.is_empty() {
            out.push(' ');
        }
        out.extend(w.chars().flat_map(char::to_lowercase));
    }
    out
}
