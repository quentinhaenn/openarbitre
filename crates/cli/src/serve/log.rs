//! Refusal log: rate-limited lines for stderr, pure over an injected clock (RG-ST35-3.6, P-6).

/// Lines allowed at once; then one per second.
const BURST: u64 = 10;
/// Bytes written per run before the log goes silent.
const MAX_BYTES: usize = 1 << 20;
const PATH_MAX: usize = 200;
const VALUE_MAX: usize = 100;

pub struct RefusalLog {
    /// Tokens in thousandths: one millisecond refills one.
    tokens: u64,
    last_ms: u64,
    suppressed: u64,
    written: usize,
    full: bool,
}

impl RefusalLog {
    pub fn new(now_ms: u64) -> Self {
        Self {
            tokens: BURST * 1000,
            last_ms: now_ms,
            suppressed: 0,
            written: 0,
            full: false,
        }
    }

    /// The text to write for a refusal at `now_ms` (lines end with `\n`), or `None` when throttled.
    pub fn line(&mut self, now_ms: u64, line: &str) -> Option<String> {
        let gained = now_ms.saturating_sub(self.last_ms);
        self.last_ms = now_ms.max(self.last_ms);
        self.tokens = (self.tokens + gained).min(BURST * 1000);
        if self.full {
            return None;
        }
        if self.tokens < 1000 {
            self.suppressed += 1;
            return None;
        }
        self.tokens -= 1000;
        let mut out = String::new();
        if self.suppressed > 0 {
            out = format!("{} refusals not logged\n", self.suppressed);
            self.suppressed = 0;
        }
        out.push_str(line);
        out.push('\n');
        if self.written + out.len() > MAX_BYTES {
            self.full = true;
            return Some("log full: no more refusals logged in this run\n".into());
        }
        self.written += out.len();
        Some(out)
    }
}

/// `<time> <rule> <method> <path> <value>`, path and value cut, control characters replaced.
pub fn refusal_line(utc: &str, rule: &str, method: &str, path: &str, value: &str) -> String {
    let clean = |s: &str, max: usize| -> String {
        let mut out = String::new();
        for c in s.chars() {
            let c = if c.is_control() { '?' } else { c };
            if out.len() + c.len_utf8() > max {
                break;
            }
            out.push(c);
        }
        out
    };
    format!(
        "{utc} {rule} {} {} {}",
        clean(method, 16),
        clean(path, PATH_MAX),
        clean(value, VALUE_MAX)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn burst_then_one_per_second() {
        let mut l = RefusalLog::new(0);
        let n = (0..200).filter(|_| l.line(0, "x").is_some()).count();
        assert_eq!(n, 10);
        assert_eq!(l.line(999, "x"), None);
        assert_eq!(l.line(1000, "x").unwrap(), "191 refusals not logged\nx\n");
        assert_eq!(l.line(1500, "x"), None);
        assert_eq!(l.line(2000, "y").unwrap(), "1 refusals not logged\ny\n");
    }

    #[test]
    fn a_flood_in_under_a_second_writes_at_most_eleven_lines() {
        let mut l = RefusalLog::new(5);
        let lines: usize = (0..1000)
            .filter_map(|i| l.line(5 + i % 900, "x"))
            .map(|s| s.lines().count())
            .sum();
        assert!(lines <= 11, "{lines}");
    }

    #[test]
    fn the_byte_cap_ends_in_one_log_full_line() {
        let mut l = RefusalLog::new(0);
        let big = "a".repeat(100_000);
        let mut t = 0;
        let mut out = Vec::new();
        for _ in 0..30 {
            t += 1000;
            out.extend(l.line(t, &big));
        }
        // 10 lines of 100001 bytes fit under 1 MiB (1_048_576); the 11th does not.
        assert_eq!(out.len(), 11);
        assert!(out[10].starts_with("log full"));
        assert_eq!(l.line(t + 99_000, "x"), None);
    }

    #[test]
    fn line_format_cuts_and_cleans() {
        let p = "p".repeat(300);
        let v = "v".repeat(300);
        let s = refusal_line("T", "3.1", "GET", &p, &v);
        assert_eq!(s.len(), "T 3.1 GET ".len() + 200 + 1 + 100);
        assert_eq!(
            refusal_line("T", "3.2", "POST", "/a\nb", "é\r"),
            "T 3.2 POST /a?b é?"
        );
        // never splits a character
        assert_eq!(
            refusal_line("T", "r", "m", "", &"é".repeat(60)).len(),
            7 + 100
        );
    }
}
