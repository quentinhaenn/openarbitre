//! Presence window and authenticator record (ST-36 T-1; specs RG-ST36-3.1, 3.4, 6.2).
//! Pure: the clock and the lock state come in as arguments. Why: `docs/decisions/ST-36-presence.md`.

use alloc::string::{String, ToString};
use alloc::vec::Vec;

/// Default window, minutes (RG-ST36-6.2).
pub const W_DEFAULT: u32 = 15;
pub const W_MIN: u32 = 1;
pub const W_MAX: u32 = 480;
/// Authenticators enrolled at most (RG-ST36-3.4).
pub const AUTHENTICATORS_MAX: usize = 8;
pub const LABEL_MAX: usize = 40;

/// What the screen lock reader saw.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lock {
    Locked,
    Unlocked,
    Unreadable,
}

/// Why a window is not open.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CloseReason {
    Expired,
    ScreenLocked,
    LockUnreadable,
    Closed,
}

impl CloseReason {
    /// Stable id shown by `GET /api/presence`.
    pub fn id(self) -> &'static str {
        match self {
            Self::Expired => "expired",
            Self::ScreenLocked => "screen_locked",
            Self::LockUnreadable => "lock_unreadable",
            Self::Closed => "closed",
        }
    }
}

/// `{opened_at, minutes, closed}` (RG-ST36-3.1); times in seconds on the machine's clock.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PresenceWindow {
    opened_at: u64,
    minutes: u32,
    closed: Option<CloseReason>,
}

impl PresenceWindow {
    pub fn open(now: u64, minutes: u32) -> Self {
        Self {
            opened_at: now,
            minutes,
            closed: None,
        }
    }

    /// A `Locked` or `Unreadable` observation closes the window for good.
    pub fn observe(&mut self, lock: Lock) {
        let why = match lock {
            Lock::Unlocked => return,
            Lock::Locked => CloseReason::ScreenLocked,
            Lock::Unreadable => CloseReason::LockUnreadable,
        };
        self.closed.get_or_insert(why);
    }

    pub fn close(&mut self) {
        self.closed.get_or_insert(CloseReason::Closed);
    }

    /// `Ok(seconds left)` while open, else why not.
    pub fn status(&self, now: u64) -> Result<u64, CloseReason> {
        if let Some(why) = self.closed {
            return Err(why);
        }
        // A clock that went back counts as elapsed 0.
        let elapsed = now.saturating_sub(self.opened_at);
        let total = u64::from(self.minutes) * 60;
        total
            .checked_sub(elapsed)
            .filter(|left| *left > 0)
            .ok_or(CloseReason::Expired)
    }

    pub fn is_open(&self, now: u64) -> bool {
        self.status(now).is_ok()
    }
}

/// `arbitre.presence_minutes` as stored (canonical JSON text): in limits or `W_DEFAULT`.
pub fn minutes_from_setting(stored: Option<&str>) -> u32 {
    stored
        .and_then(|t| t.parse::<u32>().ok())
        .filter(|m| (W_MIN..=W_MAX).contains(m))
        .unwrap_or(W_DEFAULT)
}

/// An enrolled public key (RG-ST36-3.4). Binary fields are base64url text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Authenticator {
    pub credential_id: String,
    pub spki: String,
    pub alg: i64,
    pub label: String,
    pub created_at: i64,
    /// Last WebAuthn signature counter seen (0 = none yet).
    pub sign_count: u32,
}

impl Authenticator {
    /// Record fields `(name, text)`.
    pub fn fields(&self) -> Vec<(&'static str, String)> {
        vec![
            ("credential_id", self.credential_id.clone()),
            ("spki", self.spki.clone()),
            ("alg", self.alg.to_string()),
            ("label", self.label.clone()),
            ("created_at", self.created_at.to_string()),
            ("sign_count", self.sign_count.to_string()),
        ]
    }

    /// Back from the stored fields; `None` if one is missing or malformed.
    pub fn from_fields(get: impl Fn(&str) -> Option<String>) -> Option<Self> {
        Some(Self {
            credential_id: get("credential_id")?,
            spki: get("spki")?,
            alg: get("alg")?.parse().ok()?,
            label: get("label")?,
            created_at: get("created_at")?.parse().ok()?,
            sign_count: match get("sign_count") {
                None => 0,
                Some(n) => n.parse().ok()?,
            },
        })
    }
}

/// A label is 1 to 40 characters, one line, no control character.
pub fn label_ok(label: &str) -> bool {
    (1..=LABEL_MAX).contains(&label.chars().count()) && !label.chars().any(char::is_control)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn open_for_15_minutes_closes_at_exactly_900_seconds() {
        let w = PresenceWindow::open(1000, 15);
        assert_eq!(w.status(1000), Ok(900));
        assert_eq!(w.status(1899), Ok(1));
        assert_eq!(w.status(1900), Err(CloseReason::Expired));
        assert!(w.is_open(1899) && !w.is_open(1900));
    }

    #[test]
    fn a_lock_latches_and_a_later_unlock_does_not_reopen() {
        let mut w = PresenceWindow::open(0, 15);
        w.observe(Lock::Unlocked);
        assert!(w.is_open(1));
        w.observe(Lock::Locked);
        w.observe(Lock::Unlocked);
        assert_eq!(w.status(2), Err(CloseReason::ScreenLocked));
    }

    #[test]
    fn unreadable_closes() {
        let mut w = PresenceWindow::open(0, 15);
        w.observe(Lock::Unreadable);
        assert_eq!(w.status(1), Err(CloseReason::LockUnreadable));
    }

    #[test]
    fn close_is_final_and_keeps_its_reason() {
        let mut w = PresenceWindow::open(0, 15);
        w.close();
        w.observe(Lock::Locked);
        assert_eq!(w.status(1), Err(CloseReason::Closed));
    }

    #[test]
    fn a_clock_going_back_never_extends() {
        let w = PresenceWindow::open(1000, 1);
        assert_eq!(w.status(500), Ok(60));
        assert_eq!(w.status(1060), Err(CloseReason::Expired));
    }

    #[test]
    fn reasons_have_stable_ids() {
        let ids = [
            CloseReason::Expired,
            CloseReason::ScreenLocked,
            CloseReason::LockUnreadable,
            CloseReason::Closed,
        ]
        .map(CloseReason::id);
        assert_eq!(
            ids,
            ["expired", "screen_locked", "lock_unreadable", "closed"]
        );
    }

    #[test]
    fn minutes_from_the_setting() {
        for (stored, want) in [
            (None, 15),
            (Some("0"), 15),
            (Some("481"), 15),
            (Some("x"), 15),
            (Some("\"30\""), 15),
            (Some("-3"), 15),
            (Some("1"), 1),
            (Some("30"), 30),
            (Some("480"), 480),
        ] {
            assert_eq!(minutes_from_setting(stored), want, "{stored:?}");
        }
    }

    fn auth() -> Authenticator {
        Authenticator {
            credential_id: "Y3JlZA".into(),
            spki: "c3BraQ".into(),
            alg: -7,
            label: "Touch ID".into(),
            created_at: 1_700_000_000,
            sign_count: 0,
        }
    }

    #[test]
    fn the_record_round_trips_and_a_missing_field_is_none() {
        let a = auth();
        let f = a.fields();
        let get = |k: &str| f.iter().find(|(n, _)| *n == k).map(|(_, v)| v.clone());
        assert_eq!(Authenticator::from_fields(get), Some(a));
        let without = |skip: &'static str| {
            let f = auth().fields();
            Authenticator::from_fields(move |k| {
                (k != skip)
                    .then(|| f.iter().find(|(n, _)| *n == k).map(|(_, v)| v.clone()))
                    .flatten()
            })
        };
        assert_eq!(without("label"), None);
        assert_eq!(without("created_at"), None);
        let bad =
            Authenticator::from_fields(|k| Some(if k == "alg" { "x".into() } else { "a".into() }));
        assert_eq!(bad, None);
    }

    #[test]
    fn labels() {
        assert!(label_ok("a") && label_ok(&"a".repeat(40)) && label_ok("Mon Mac é"));
        assert!(!label_ok("") && !label_ok(&"a".repeat(41)));
        assert!(!label_ok("a\nb") && !label_ok("a\tb") && !label_ok("a\u{7f}"));
    }
}
