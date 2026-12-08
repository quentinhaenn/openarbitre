//! Event id derived from a block key (RG-ST15B-3, `.ctdd/stories/ST-15b/02_specs.md`). Pure.

use jiff::civil::Date;

const ALPHABET: &[u8; 32] = b"0123456789abcdefghijklmnopqrstuv";

/// base32hex, lowercase, no padding, of the key bytes; `None` outside Google's 5 to 1024 characters.
pub fn event_id(key: &str) -> Option<String> {
    let mut out = String::new();
    let (mut acc, mut bits) = (0u32, 0);
    for b in key.bytes() {
        acc = (acc << 8) | u32::from(b);
        bits += 8;
        while bits >= 5 {
            bits -= 5;
            out.push(ALPHABET[(acc >> bits & 31) as usize] as char);
        }
        acc &= (1 << bits) - 1;
    }
    if bits > 0 {
        out.push(ALPHABET[(acc << (5 - bits) & 31) as usize] as char);
    }
    (5..=1024).contains(&out.len()).then_some(out)
}

/// `<YYYY-MM-DD>/<token>`: a real date, a non-empty token (same shape as the sim of ST-15a).
pub fn well_formed(key: &str) -> bool {
    key.split_once('/')
        .is_some_and(|(d, t)| d.len() == 10 && d.parse::<Date>().is_ok() && !t.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn decode(id: &str) -> Vec<u8> {
        let (mut acc, mut bits, mut out) = (0u32, 0, Vec::new());
        for c in id.bytes() {
            acc = (acc << 5) | ALPHABET.iter().position(|&a| a == c).unwrap() as u32;
            bits += 5;
            if bits >= 8 {
                bits -= 8;
                out.push((acc >> bits) as u8);
                acc &= (1 << bits) - 1;
            }
        }
        out
    }

    #[test]
    fn known_values_have_no_padding() {
        // RFC 4648 base32hex vectors, lowercased, padding dropped.
        assert_eq!(event_id("foobar").as_deref(), Some("cpnmuoj1e8"));
        assert_eq!(event_id("fooba").as_deref(), Some("cpnmuoj1"));
        assert_eq!(event_id("foob").as_deref(), Some("cpnmuog"));
        assert_eq!(event_id("foo").as_deref(), Some("cpnmu"));
        assert_eq!(
            event_id("2026-12-08/daily").as_deref(),
            Some("68o34dhd64p2qc1o5ti62qbcf4")
        );
    }

    #[test]
    fn round_trip_and_no_collision() {
        for k in ["2026-12-08/daily", "2026-12-08/a1b2c3", "2026-12-09/daily"] {
            assert_eq!(decode(&event_id(k).unwrap()), k.as_bytes());
        }
        assert_ne!(event_id("2026-12-08/daily"), event_id("2026-12-09/daily"));
        assert_ne!(event_id("2026-12-08/a"), event_id("2026-12-08/b"));
    }

    #[test]
    fn length_bounds() {
        assert_eq!(event_id("ab"), None, "4 characters");
        assert!(event_id("abc").is_some(), "5 characters");
        assert!(event_id(&"x".repeat(640)).is_some(), "1024 characters");
        assert_eq!(event_id(&"x".repeat(641)), None, "1025 characters");
    }

    #[test]
    fn keys_of_the_shape_date_slash_token() {
        for ok in ["2026-12-08/daily", "2026-02-28/0a1b2c", "2026-12-08/a/b"] {
            assert!(well_formed(ok), "{ok}");
        }
        for bad in [
            "",
            "no-slash",
            "2026-13-40/x",
            "2026-02-30/x",
            "2026-12-08/",
            "2026-12-08",
            "2026-1-8/x",
            "2026-12-08x/y",
        ] {
            assert!(!well_formed(bad), "{bad}");
        }
    }
}
