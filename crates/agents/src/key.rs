//! Deterministic ids, canonical keys, text hygiene (ST-33 RG-ST33-1.7, 3.4, 5.3).

use arbitre_core::{Value, encode};

const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

/// FNV-1a 64 bits.
pub fn fnv1a64(bytes: &[u8]) -> u64 {
    bytes.iter().fold(FNV_OFFSET, |h, b| {
        (h ^ u64::from(*b)).wrapping_mul(FNV_PRIME)
    })
}

/// `<prefix><16 hex of fnv(key)>`.
// ponytail: not collision-proof; the stored key is the guard (`gesture_key_collision`).
pub fn id(prefix: &str, key: &str) -> String {
    format!("{prefix}{:016x}", fnv1a64(key.as_bytes()))
}

/// `p-<16 hex>/<name>`: a record key of a project (ST-134 RG-134-1).
pub fn scoped(project: &str, name: &str) -> String {
    format!("{}/{name}", id("p-", project))
}

/// `(Some(prefix), name)` for a key with the `p-<16 lowercase hex>/` shape, else `(None, key)`.
pub fn unscope(key: &str) -> (Option<&str>, &str) {
    match key.split_at_checked(18) {
        Some((p, rest)) if is_prefix(p) && rest.len() > 1 && rest.starts_with('/') => {
            (Some(p), &rest[1..])
        }
        _ => (None, key),
    }
}

/// `p-` and 16 lowercase hex.
pub fn is_prefix(s: &str) -> bool {
    s.len() == 18
        && s.starts_with("p-")
        && s[2..]
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// Id of generation `n` of a deposit key (RG-ST33-1.7).
pub fn generation_id(key: &str, n: u32) -> String {
    id("g-", &format!("{key}#{n}"))
}

/// Canonical text of `fields`: sorted keys, so the order of the pairs never matters.
pub fn canonical(fields: Vec<(&str, Value)>) -> String {
    encode(&Value::Object(
        fields.into_iter().map(|(k, v)| (k.into(), v)).collect(),
    ))
}

pub fn text(s: &str) -> Value {
    Value::Str(s.into())
}

pub fn texts(v: &[String]) -> Value {
    Value::List(v.iter().map(|s| text(s)).collect())
}

/// Characters that display as nothing or reorder text (RG-ST33-3.4).
pub fn invisible(c: char) -> bool {
    matches!(c, '\u{ad}' | '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}'
        | '\u{2060}'..='\u{2064}' | '\u{2066}'..='\u{2069}' | '\u{feff}')
}

/// Removes control characters, ANSI escape sequences and invisible characters.
pub fn strip_control(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\u{1b}' && chars.peek() == Some(&'[') {
            chars.next();
            for f in chars.by_ref() {
                if ('\u{40}'..='\u{7e}').contains(&f) {
                    break;
                }
            }
        } else if !c.is_control() && !invisible(c) {
            out.push(c);
        }
    }
    out
}

/// Directory inside the copy, normalized; `None` if absolute, containing `..` or control characters.
pub fn rel_dir(s: &str) -> Option<String> {
    if s.starts_with('/') || s.chars().any(|c| c.is_control() || invisible(c)) {
        return None;
    }
    let mut parts = Vec::new();
    for p in s.split('/') {
        match p {
            "" | "." => {}
            ".." => return None,
            p => parts.push(p),
        }
    }
    Some(if parts.is_empty() {
        ".".into()
    } else {
        parts.join("/")
    })
}
