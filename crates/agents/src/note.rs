//! Optional deposit fields: why a request asks, and its sub-steps (ST-60, ST-56).
//! Sheet: `.ctdd/stories/ST-60/01_story.md`.

use arbitre_core::{Value, decode, encode};

use crate::key::{strip_control, texts};
use crate::refusal::{FORM_INVALID, Refusal};

pub const WHY_MAX: usize = 300;
pub const SUBS_MAX: usize = 12;
pub const SUB_MAX: usize = 200;

/// The cleaned optional fields of one deposit.
pub struct Extra {
    pub why: String,
    pub subs: Vec<String>,
}

fn invalid<T>(field: &str, reason: &str) -> Result<T, Refusal> {
    Err(Refusal::new(FORM_INVALID, field, reason))
}

/// The cleaned reason; empty means none.
pub fn why(raw: &str) -> Result<String, Refusal> {
    let t = strip_control(raw).trim().to_string();
    if t.chars().count() > WHY_MAX {
        return invalid("why", "300 characters at most");
    }
    Ok(t)
}

fn one(raw: &str) -> Result<String, Refusal> {
    let t = strip_control(raw).trim().to_string();
    match t.chars().count() {
        0 => invalid("sub", "empty"),
        n if n > SUB_MAX => invalid("sub", "200 characters at most"),
        _ => Ok(t),
    }
}

/// The cleaned sub-steps of a deposit.
pub fn subs(raw: &[String]) -> Result<Vec<String>, Refusal> {
    if raw.len() > SUBS_MAX {
        return invalid("sub", "12 sub-steps at most");
    }
    raw.iter().map(|r| one(r)).collect()
}

/// `current` plus one more.
pub fn add(current: &[String], raw: &str) -> Result<Vec<String>, Refusal> {
    if current.len() >= SUBS_MAX {
        return invalid("text", "12 sub-steps at most");
    }
    let mut v = current.to_vec();
    v.push(one(raw).map_err(|r| Refusal::new(r.id, "text", r.reason))?);
    Ok(v)
}

/// The ticked indexes after setting `index` to `on`; sorted.
pub fn tick(done: &[usize], count: usize, index: usize, on: bool) -> Result<Vec<usize>, Refusal> {
    if index >= count {
        return invalid("index", "no such sub-step");
    }
    let mut v: Vec<usize> = done.iter().copied().filter(|d| *d != index).collect();
    if on {
        v.push(index);
    }
    v.sort_unstable();
    Ok(v)
}

pub fn encode_list(v: &[String]) -> String {
    encode(&texts(v))
}

/// An unreadable or absent value is an empty list.
pub fn decode_list(raw: &str) -> Vec<String> {
    match decode(raw) {
        Some(Value::List(l)) => l
            .into_iter()
            .filter_map(|x| match x {
                Value::Str(s) => Some(s),
                _ => None,
            })
            .collect(),
        _ => Vec::new(),
    }
}

pub fn encode_done(v: &[usize]) -> String {
    encode_list(&v.iter().map(usize::to_string).collect::<Vec<_>>())
}

pub fn decode_done(raw: &str) -> Vec<usize> {
    decode_list(raw)
        .iter()
        .filter_map(|s| s.parse().ok())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(n: usize) -> String {
        "a".repeat(n)
    }

    #[test]
    fn why_is_cleaned_and_bounded() {
        assert_eq!(why("  needs\u{1b}[31m main\n  ").unwrap(), "needs main");
        assert_eq!(why("  \t ").unwrap(), "");
        assert_eq!(why(&s(300)).unwrap().len(), 300);
        let r = why(&s(301)).unwrap_err();
        assert_eq!((r.id, r.field.as_str()), (FORM_INVALID, "why"));
    }

    #[test]
    fn subs_are_bounded_in_number_and_length() {
        let twelve = vec!["x".to_string(); 12];
        assert_eq!(subs(&twelve).unwrap().len(), 12);
        assert_eq!(subs(&[s(200)]).unwrap()[0].len(), 200);
        assert_eq!(subs(&[" a ".into()]).unwrap(), ["a"]);
        assert!(subs(&[s(201)]).is_err());
        assert!(subs(&[" ".into()]).is_err());
        assert!(subs(&vec!["x".to_string(); 13]).is_err());
        assert!(subs(&[]).unwrap().is_empty());
    }

    #[test]
    fn add_stops_at_twelve_and_names_the_text_field() {
        let eleven = vec!["x".to_string(); 11];
        assert_eq!(add(&eleven, "y").unwrap().last().unwrap(), "y");
        let r = add(&vec!["x".to_string(); 12], "y").unwrap_err();
        assert_eq!(r.field, "text");
        assert_eq!(add(&eleven, &s(201)).unwrap_err().field, "text");
    }

    #[test]
    fn tick_sets_and_clears_one_index() {
        assert_eq!(tick(&[2], 3, 0, true).unwrap(), [0, 2]);
        assert_eq!(tick(&[0, 2], 3, 0, false).unwrap(), [2]);
        assert_eq!(tick(&[0], 3, 0, true).unwrap(), [0]);
        assert_eq!(tick(&[], 3, 2, true).unwrap(), [2]);
        assert_eq!(tick(&[], 3, 3, true).unwrap_err().field, "index");
    }

    #[test]
    fn lists_round_trip() {
        let v = vec!["a b".to_string(), "c\"d".to_string()];
        assert_eq!(decode_list(&encode_list(&v)), v);
        assert_eq!(decode_done(&encode_done(&[0, 5])), [0, 5]);
        assert!(decode_list("garbage").is_empty());
    }
}
