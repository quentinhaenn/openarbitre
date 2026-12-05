//! Status bar and presence reading (ST-36 T-3; RG-ST36-3.6, 6.3, D-7).

use crate::doc::{self, int_of, list_of, str_of};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthView {
    pub id: String,
    pub label: String,
    pub created_at: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PresenceView {
    pub open: bool,
    pub remaining_s: u64,
    pub reason: Option<String>,
    pub minutes: u32,
    pub authenticators: Vec<AuthView>,
}

/// What the status bar shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bar {
    pub text: String,
    pub open: bool,
    /// Shown when no authenticator is enrolled.
    pub banner: Option<String>,
}

pub fn presence_view(text: &str) -> Result<PresenceView, String> {
    {
        let d = doc::data(text)?;
        let auths = list_of(&d, "authenticators").ok_or(doc::UNEXPECTED)?;
        let authenticators = auths
            .iter()
            .map(|a| {
                let arbitre_core::Value::Object(o) = a else {
                    return None;
                };
                Some(AuthView {
                    id: str_of(o, "id")?.into(),
                    label: str_of(o, "label")?.into(),
                    created_at: int_of(o, "created_at")?,
                })
            })
            .collect::<Option<Vec<_>>>()
            .ok_or(doc::UNEXPECTED)?;
        Ok(PresenceView {
            open: doc::bool_of(&d, "open"),
            remaining_s: int_of(&d, "remaining_s").unwrap_or(0).max(0) as u64,
            reason: str_of(&d, "reason_closed")
                .filter(|r| !r.is_empty())
                .map(String::from),
            minutes: int_of(&d, "minutes").unwrap_or(15).max(0) as u32,
            authenticators,
        })
    }
}

pub fn bar(v: &PresenceView) -> Bar {
    {
        let text = if v.open {
            match v.remaining_s {
                0..60 => format!("Window open, {} s left", v.remaining_s),
                s => format!("Window open, {} min left", s.div_ceil(60)),
            }
        } else {
            let why = match v.reason.as_deref() {
                Some("expired") => Some("its time ran out"),
                Some("screen_locked") => Some("the screen was locked"),
                Some("lock_unreadable") => Some("the lock state cannot be read"),
                Some("closed") => Some("you closed it"),
                _ => None,
            };
            why.map_or("Window closed".into(), |w| format!("Window closed: {w}"))
        };
        Bar {
            text,
            open: v.open,
            banner: v.authenticators.is_empty().then(|| {
                "No authenticator is enrolled: enrol this device to open a window.".into()
            }),
        }
    }
}

/// The sentence for a page not loaded from `http://localhost:<port>` (D-7); `None` when it is.
pub fn origin_note(origin: &str) -> Option<String> {
    {
        if origin.starts_with("http://localhost:") {
            return None;
        }
        let port = origin
            .rsplit(':')
            .next()
            .filter(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
            .unwrap_or("8406");
        Some(format!(
            "Proofs only work at http://localhost:{port}: open the interface there."
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const OPEN: &str = r#"{"data":{"authenticators":[{"created_at":1700000000,"id":"k1","label":"Touch ID"}],"expires_at":1000,"minutes":15,"open":true,"reason_closed":"","remaining_s":840},"format":1,"ok":true}"#;
    const CLOSED: &str = r#"{"data":{"authenticators":[{"created_at":1,"id":"k1","label":"A"}],"minutes":15,"open":false,"reason_closed":"screen_locked","remaining_s":0},"format":1,"ok":true}"#;
    const NONE: &str = r#"{"data":{"authenticators":[],"minutes":15,"open":false,"reason_closed":"","remaining_s":0},"format":1,"ok":true}"#;

    #[test]
    fn the_view_reads_the_document() {
        let v = presence_view(OPEN).unwrap();
        assert_eq!((v.open, v.remaining_s, v.minutes), (true, 840, 15));
        assert_eq!(
            v.authenticators,
            [AuthView {
                id: "k1".into(),
                label: "Touch ID".into(),
                created_at: 1_700_000_000
            }]
        );
        assert_eq!(
            presence_view(CLOSED).unwrap().reason.as_deref(),
            Some("screen_locked")
        );
        assert_eq!(presence_view(NONE).unwrap().reason, None);
        assert!(presence_view("x").is_err());
        assert!(presence_view(r#"{"data":{},"ok":true}"#).is_err());
    }

    #[test]
    fn an_open_window_shows_the_time_left() {
        assert_eq!(
            bar(&presence_view(OPEN).unwrap()).text,
            "Window open, 14 min left"
        );
        let mut v = presence_view(OPEN).unwrap();
        v.remaining_s = 45;
        assert_eq!(bar(&v).text, "Window open, 45 s left");
        v.remaining_s = 61;
        assert_eq!(bar(&v).text, "Window open, 2 min left");
    }

    #[test]
    fn a_closed_window_says_why_in_words() {
        let b = bar(&presence_view(CLOSED).unwrap());
        assert_eq!(
            (b.text.as_str(), b.open),
            ("Window closed: the screen was locked", false)
        );
        for (reason, text) in [
            ("expired", "Window closed: its time ran out"),
            (
                "lock_unreadable",
                "Window closed: the lock state cannot be read",
            ),
            ("closed", "Window closed: you closed it"),
        ] {
            let mut v = presence_view(CLOSED).unwrap();
            v.reason = Some(reason.into());
            assert_eq!(bar(&v).text, text);
        }
        let b = bar(&presence_view(NONE).unwrap());
        assert_eq!(b.text, "Window closed");
    }

    #[test]
    fn the_enrol_banner_shows_only_without_an_authenticator() {
        assert_eq!(bar(&presence_view(OPEN).unwrap()).banner, None);
        assert_eq!(
            bar(&presence_view(NONE).unwrap()).banner.as_deref(),
            Some("No authenticator is enrolled: enrol this device to open a window.")
        );
    }

    #[test]
    fn only_localhost_can_prove() {
        assert_eq!(origin_note("http://localhost:8406"), None);
        let n = origin_note("http://127.0.0.1:8406").unwrap();
        assert!(n.contains("http://localhost:8406"), "{n}");
        assert!(origin_note("http://evil.test:8406").is_some());
        assert!(origin_note("").is_some());
    }
}
