//! Reading result documents: the data object of a success, the banner text of anything else.

use std::collections::BTreeMap;

use arbitre_core::{Value, decode};

pub type Obj = BTreeMap<String, Value>;

pub const UNEXPECTED: &str = "The server sent an answer this page does not understand.";

pub fn str_of<'a>(o: &'a Obj, k: &str) -> Option<&'a str> {
    match o.get(k) {
        Some(Value::Str(s)) => Some(s),
        _ => None,
    }
}

pub fn int_of(o: &Obj, k: &str) -> Option<i64> {
    match o.get(k) {
        Some(Value::Int(n)) => Some(*n),
        _ => None,
    }
}

pub fn bool_of(o: &Obj, k: &str) -> bool {
    matches!(o.get(k), Some(Value::Bool(true)))
}

pub fn list_of<'a>(o: &'a Obj, k: &str) -> Option<&'a [Value]> {
    match o.get(k) {
        Some(Value::List(l)) => Some(l),
        _ => None,
    }
}

pub fn strings_of(o: &Obj, k: &str) -> Vec<String> {
    list_of(o, k)
        .unwrap_or_default()
        .iter()
        .filter_map(|v| match v {
            Value::Str(s) => Some(s.clone()),
            _ => None,
        })
        .collect()
}

/// A document refused or not understood: the banner text (the catalogue's message, verbatim).
pub fn data(text: &str) -> Result<Obj, String> {
    let Some(Value::Object(d)) = decode(text) else {
        return Err(UNEXPECTED.into());
    };
    match d.get("ok") {
        Some(Value::Bool(true)) => match d.get("data") {
            Some(Value::Object(o)) => Ok(o.clone()),
            _ => Err(UNEXPECTED.into()),
        },
        Some(Value::Bool(false)) => match d.get("error") {
            Some(Value::Object(e)) => Err(str_of(e, "message")
                .unwrap_or("The read was refused.")
                .into()),
            _ => Err(UNEXPECTED.into()),
        },
        _ => Err(UNEXPECTED.into()),
    }
}

/// `(id, message)` of a refused document.
pub fn refusal(text: &str) -> Option<(String, String)> {
    let Some(Value::Object(d)) = decode(text) else {
        return None;
    };
    let Some(Value::Object(e)) = d.get("error") else {
        return None;
    };
    Some((
        str_of(e, "id")?.into(),
        str_of(e, "message").unwrap_or_default().into(),
    ))
}
