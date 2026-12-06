//! Opaque page cursor (the index orders hits by `(score, id)`) (RG-ST41-2.1, 2.2; PROP-ST41-3).

use alloc::format;
use alloc::string::String;

use arbitre_core::{ActionError, Hit};

/// Results per page, at most.
pub const PAGE: usize = 20;

/// Cursor of the last hit of a page: `<score bits in hex>.<id>`.
pub fn encode_cursor(hit: &Hit) -> String {
    format!("{:016x}.{}", hit.score.to_bits(), hit.id)
}

pub fn decode_cursor(text: &str) -> Result<Hit, ActionError> {
    let bad = || ActionError::refusal("memory_page_invalid", "the page token is not valid");
    let (bits, id) = text.split_once('.').ok_or_else(bad)?;
    if bits.len() != 16 || id.is_empty() {
        return Err(bad());
    }
    let bits = u64::from_str_radix(bits, 16).map_err(|_| bad())?;
    let score = f64::from_bits(bits);
    if !score.is_finite() {
        return Err(bad());
    }
    Ok(Hit {
        id: id.into(),
        score,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hit(id: &str, score: f64) -> Hit {
        Hit {
            id: id.into(),
            score,
        }
    }

    #[test]
    fn cursor_round_trips_and_is_exact() {
        let h = hit("k1.x", -1.5);
        let text = encode_cursor(&h);
        assert_eq!(text, "bff8000000000000.k1.x");
        assert_eq!(decode_cursor(&text).unwrap(), h);
    }

    #[test]
    fn malformed_cursors_are_refused() {
        for t in [
            "",
            "x",
            "zz.k",
            "bff8000000000000.",
            "bff80000.k",
            "7ff0000000000000.k",
        ] {
            assert_eq!(
                decode_cursor(t).unwrap_err().id(),
                "memory_page_invalid",
                "{t:?}"
            );
        }
    }
}
