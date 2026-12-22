//! Rules of the pilot actions on gestures, pure (ST-44 RG-ST44-1.1 to 1.5, 1.7, 2.1, 2.2).
//!
//! Each function decides from `Facts` read by the wiring; the wiring writes. Field codecs
//! (`authorized`, `stale`, `sent_back`, `executing`, `last_outcome`) live here too:
//! canonical JSON in a text field, empty text = absent, an unreadable field = `Err`.

use std::collections::BTreeMap;

use anvil_core::{Item, PortError, Recipient, StoredStatus, Value, decode};

use crate::exec::{Executing, Interrupt};
use crate::gesture::parse_object;
use crate::key::{canonical, strip_control, text, texts};
use crate::refusal::*;

pub const NOTE_MAX: usize = 200;
pub const TARGET_MAX: usize = 200;
pub const RESULTS: [&str; 3] = ["success", "failure", "unknown"];
/// Longest deferral, in minutes (one week); the action's schema bounds the input the same way.
pub const DEFER_MAX_MINUTES: i64 = 10_080;

pub(crate) type Obj = BTreeMap<String, Value>;

/// A stored field that does not decode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Malformed;

pub(crate) fn object(t: &str) -> Result<Option<Obj>, Malformed> {
    if t.is_empty() {
        return Ok(None);
    }
    match decode(t) {
        Some(Value::Object(o)) => Ok(Some(o)),
        _ => Err(Malformed),
    }
}

pub(crate) fn str_of(o: &Obj, k: &str) -> Result<String, Malformed> {
    match o.get(k) {
        Some(Value::Str(s)) => Ok(s.clone()),
        _ => Err(Malformed),
    }
}

pub(crate) fn int_of(o: &Obj, k: &str) -> Result<i64, Malformed> {
    match o.get(k) {
        Some(Value::Int(n)) => Ok(*n),
        _ => Err(Malformed),
    }
}

/// `{"fingerprint","at"}`, and for a merge the branch it goes into (ST-208 T-e).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Authorized {
    pub fingerprint: String,
    pub at: i64,
    pub target_branch: String,
}

impl Authorized {
    pub fn encode(&self) -> String {
        let at = Value::Int(self.at);
        let mut f = vec![("fingerprint", text(&self.fingerprint)), ("at", at)];
        if !self.target_branch.is_empty() {
            f.push(("target_branch", text(&self.target_branch)));
        }
        canonical(f)
    }

    pub fn decode(t: &str) -> Result<Option<Self>, Malformed> {
        let Some(o) = object(t)? else { return Ok(None) };
        Ok(Some(Self {
            fingerprint: str_of(&o, "fingerprint")?,
            at: int_of(&o, "at")?,
            target_branch: match o.contains_key("target_branch") {
                true => str_of(&o, "target_branch")?,
                false => String::new(),
            },
        }))
    }
}

/// `{"reason","seen_head","at"}`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stale {
    pub reason: String,
    pub seen_head: String,
    pub at: i64,
}

impl Stale {
    pub fn encode(&self) -> String {
        canonical(vec![
            ("reason", text(&self.reason)),
            ("seen_head", text(&self.seen_head)),
            ("at", Value::Int(self.at)),
        ])
    }

    pub fn decode(t: &str) -> Result<Option<Self>, Malformed> {
        let Some(o) = object(t)? else { return Ok(None) };
        Ok(Some(Self {
            reason: str_of(&o, "reason")?,
            seen_head: str_of(&o, "seen_head")?,
            at: int_of(&o, "at")?,
        }))
    }
}

/// `{"note","at"}`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SentBack {
    pub note: String,
    pub at: i64,
}

impl SentBack {
    pub fn encode(&self) -> String {
        canonical(vec![
            ("note", text(&self.note)),
            ("at", Value::Int(self.at)),
        ])
    }

    pub fn decode(t: &str) -> Result<Option<Self>, Malformed> {
        let Some(o) = object(t)? else { return Ok(None) };
        Ok(Some(Self {
            note: str_of(&o, "note")?,
            at: int_of(&o, "at")?,
        }))
    }
}

/// `{"result","at","copy_changed"}` plus optional `cause`, `code`; written by ST-37, read here.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {
    pub result: String,
    pub at: i64,
    pub copy_changed: bool,
    /// Absent or of another type reads as `None` (records written before ST-37).
    pub cause: Option<String>,
    pub code: Option<i64>,
}

impl Outcome {
    pub fn decode(t: &str) -> Result<Option<Self>, Malformed> {
        let Some(o) = object(t)? else { return Ok(None) };
        let result = str_of(&o, "result")?;
        let Some(Value::Bool(copy_changed)) = o.get("copy_changed").cloned() else {
            return Err(Malformed);
        };
        if !RESULTS.contains(&result.as_str()) {
            return Err(Malformed);
        }
        Ok(Some(Self {
            result,
            at: int_of(&o, "at")?,
            copy_changed,
            cause: str_of(&o, "cause").ok(),
            code: int_of(&o, "code").ok(),
        }))
    }
}

/// The extension record of a gesture, decoded. An unreadable field counts as absent and is
/// named in `unreadable`.
#[derive(Debug, Clone, Default)]
pub struct Extension {
    pub form: String,
    pub fingerprint: String,
    pub revision: String,
    pub session: String,
    pub tool: String,
    pub copy: String,
    pub authorized: Option<Authorized>,
    pub stale: Option<Stale>,
    pub sent_back: Option<SentBack>,
    /// Non-empty `executing` field, whether or not it decodes.
    pub executing: bool,
    pub started: Option<i64>,
    /// `executing.pgid`, once the command is launched (ST-37).
    pub pgid: Option<i64>,
    /// `interrupt.at`, written by the pilot's interrupt (ST-37).
    pub interrupt: Option<i64>,
    pub chantier: String,
    /// Declared scope (`merge` is gated by the work item's phases, ST-39).
    pub scope: String,
    pub repo: String,
    pub command: String,
    /// Locator of the first object when it is a code review.
    pub review: String,
    /// The depositor was a started session proven by its token (`verified` = 1).
    pub verified: bool,
    pub last_outcome: Option<Outcome>,
    /// `deferred_until` (ms): the request sits lower in the pilot's list until then (ST-58).
    pub deferred_until: Option<i64>,
    pub unreadable: Vec<&'static str>,
}

fn field<T>(
    bad: &mut Vec<&'static str>,
    name: &'static str,
    r: Result<Option<T>, Malformed>,
) -> Option<T> {
    r.unwrap_or_else(|Malformed| {
        bad.push(name);
        None
    })
}

impl Extension {
    /// `get` returns the text of a field, `None` if absent.
    pub fn read(get: impl Fn(&str) -> Option<String>) -> Self {
        let t = |k: &str| get(k).unwrap_or_default();
        let mut bad = Vec::new();
        let authorized = field(&mut bad, "authorized", Authorized::decode(&t("authorized")));
        let stale = field(&mut bad, "stale", Stale::decode(&t("stale")));
        let sent_back = field(&mut bad, "sent_back", SentBack::decode(&t("sent_back")));
        let last_outcome = field(
            &mut bad,
            "last_outcome",
            Outcome::decode(&t("last_outcome")),
        );
        let run = field(&mut bad, "executing", Executing::decode(&t("executing")));
        let interrupt = field(&mut bad, "interrupt", Interrupt::decode(&t("interrupt")));
        Self {
            form: t("form"),
            fingerprint: t("fingerprint"),
            revision: t("revision"),
            session: t("session"),
            tool: t("tool"),
            copy: t("copy"),
            authorized,
            stale,
            sent_back,
            executing: !t("executing").is_empty(),
            started: run.as_ref().map(|r| r.started),
            pgid: run.and_then(|r| r.pgid),
            interrupt: interrupt.map(|i| i.at),
            chantier: t("chantier"),
            scope: t("scope"),
            repo: t("repo"),
            command: t("command"),
            review: match decode(&t("objects")) {
                Some(Value::List(l)) => match l.into_iter().next() {
                    Some(Value::Str(o)) => parse_object(&o)
                        .filter(|o| o.kind == "code_review")
                        .map_or_else(String::new, |o| o.locator),
                    _ => String::new(),
                },
                _ => String::new(),
            },
            verified: t("verified") == "1",
            last_outcome,
            deferred_until: t("deferred_until").parse().ok(),
            unreadable: bad,
        }
    }
}

/// What the wiring read: the item, its extension, and the graph facts.
pub struct Facts<'a> {
    pub item: &'a Item,
    pub ext: &'a Extension,
    pub playable: bool,
    /// Ids of the active blockers (an unknown one counts as active).
    pub blockers: Vec<String>,
}

fn refuse<T>(id: &'static str, field: &str, why: impl Into<String>) -> Result<T, Refusal> {
    Err(Refusal::new(id, field, why))
}

fn not_authorizable<T>(why: &str) -> Result<T, Refusal> {
    refuse(NOT_AUTHORIZABLE, "gesture", why)
}

fn executing<T>() -> Result<T, Refusal> {
    refuse(EXECUTING, "gesture", "executing, interrupt it first")
}

fn changed<T>() -> Result<T, Refusal> {
    let why = "the gesture changed since it was displayed";
    refuse(CHANGED, "fingerprint", why)
}

fn blocked<T>(f: &Facts) -> Result<T, Refusal> {
    let why = format!("blocked by {}", f.blockers.join(", "));
    Err(Refusal::new(NOT_PLAYABLE, "gesture", why).with_blockers(f.blockers.clone()))
}

/// Done or deleted gestures take no pilot action (RG-ST44-1.5).
fn open<T>(f: &Facts, ok: T) -> Result<T, Refusal> {
    match f.item.stored {
        StoredStatus::Done => not_authorizable("already done"),
        StoredStatus::Deleted => not_authorizable("deleted"),
        StoredStatus::Active => Ok(ok),
    }
}

/// Result of steps 1 to 6 of the go.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Go {
    /// The same go was already given: nothing to write.
    Unchanged,
    /// Read the copy, then `grant_copy`.
    CheckCopy,
}

/// The command merges the pull request `locator` at `head`, and nothing else (ST-208,
/// arbitration 2).
// ponytail: reads the text, not the shell: a command that merges some other way is for the pilot
// to see on the card.
pub fn pinned(command: &str, locator: &str, head: &str) -> Result<(), Refusal> {
    let number = locator.rsplit_once('#').map_or("", |(_, n)| n);
    let want = format!("gh pr merge {number} --match-head-commit {head}");
    let line = command.replace("\\\n", " ");
    let line = line.split_whitespace().collect::<Vec<_>>().join(" ");
    let once = |t: &str| line.matches(t).count() == 1;
    let whole = line
        .split_once(&want)
        .is_some_and(|(_, rest)| !rest.starts_with(|c: char| c.is_alphanumeric()));
    let named = !number.is_empty() && !head.is_empty();
    if named && whole && once("gh pr merge") && once("--match-head-commit") {
        return Ok(());
    }
    let why = format!("deposit it again with `{want}`, once, and the other options after it");
    refuse(MERGE_NOT_PINNED, "command", why)
}

/// RG-ST44-1.1 steps 1 to 6, the first failure wins. `fingerprint` and, for a merge, `branch` are
/// the ones displayed.
pub fn grant_checks(f: &Facts, fingerprint: &str, branch: &str) -> Result<Go, Refusal> {
    if f.ext.form != "authorize" {
        return not_authorizable("not a gesture to authorize");
    }
    open(f, ())?;
    if f.item.recipient == Recipient::Agent {
        return not_authorizable("addressed to an agent");
    }
    match &f.ext.authorized {
        Some(a)
            if a.fingerprint == fingerprint
                && fingerprint == f.ext.fingerprint
                && a.target_branch == branch =>
        {
            return Ok(Go::Unchanged);
        }
        Some(a) if a.fingerprint != fingerprint => return changed(),
        _ => {}
    }
    if f.ext.executing {
        return executing();
    }
    if fingerprint != f.ext.fingerprint {
        return changed();
    }
    if !f.playable {
        return blocked(f);
    }
    Ok(Go::CheckCopy)
}

/// The copy against the stored revision (RG-25.2); shared with ST-37.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CopyState {
    Conforming,
    HeadMoved {
        seen: String,
    },
    TrackedModified,
    Missing,
    /// The copy conforms, but its work item or project is not the one the go was sealed for.
    OriginChanged,
}

/// The copy could not be read (not absent): nothing is decided.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unreadable(pub String);

/// Head first (absent → `Missing`, moved → `HeadMoved`), then cleanliness of tracked files.
pub fn conform(
    revision: &str,
    head: Result<String, PortError>,
    clean: Result<bool, PortError>,
) -> Result<CopyState, Unreadable> {
    let why = |e: PortError| Unreadable(format!("{e:?}"));
    match head {
        Err(PortError::NotFound) => return Ok(CopyState::Missing),
        Err(e) => return Err(why(e)),
        Ok(h) if h != revision => return Ok(CopyState::HeadMoved { seen: h }),
        Ok(_) => {}
    }
    Ok(if clean.map_err(why)? {
        CopyState::Conforming
    } else {
        CopyState::TrackedModified
    })
}

impl CopyState {
    /// `(reason, seen head)` of a non-conforming copy.
    pub fn stale(&self) -> Option<(&'static str, String)> {
        match self {
            Self::Conforming => None,
            Self::HeadMoved { seen } => Some(("head_moved", seen.clone())),
            Self::TrackedModified => Some(("tracked_modified", String::new())),
            Self::Missing => Some(("copy_missing", String::new())),
            Self::OriginChanged => Some(("origin_changed", String::new())),
        }
    }
}

/// Step 7: the `stale` marker to write (and refuse with) when the copy does not conform.
pub fn grant_copy(state: &CopyState, now: i64) -> Option<Stale> {
    let (reason, seen_head) = state.stale()?;
    Some(Stale {
        reason: reason.into(),
        seen_head,
        at: now,
    })
}

impl Stale {
    /// `gesture_revision_stale`, worded by reason (`revision` is the stored one).
    pub fn refusal(&self, revision: &str) -> Refusal {
        let (field, why) = match self.reason.as_str() {
            "head_moved" => (
                "revision",
                format!("head {} is not {revision}", self.seen_head),
            ),
            "tracked_modified" => ("copy", "tracked files modified".into()),
            "origin_changed" => (
                "chantier",
                "its work item or project is not the one it was sealed for: deposit it again"
                    .into(),
            ),
            _ => ("copy", "missing".into()),
        };
        Refusal::new(REVISION_STALE, field, why)
    }
}

/// RG-ST44-1.2: `true` if an authorization is cleared.
pub fn revoke(f: &Facts) -> Result<bool, Refusal> {
    open(f, ())?;
    if f.ext.executing {
        return executing();
    }
    Ok(f.ext.authorized.is_some())
}

/// What `send_back` asks the wiring to write.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SendBack {
    /// Set the recipient to the agent (and clear `authorized`).
    pub flip: bool,
    /// New `sent_back.note`, if the field is written.
    pub note: Option<String>,
}

impl SendBack {
    pub fn changed(&self) -> bool {
        self.flip || self.note.is_some()
    }
}

/// RG-ST44-1.3. `note` is empty when absent.
pub fn send_back(f: &Facts, note: &str) -> Result<SendBack, Refusal> {
    open(f, ())?;
    if f.ext.executing {
        return executing();
    }
    let clean = strip_control(note).trim().to_string();
    if note.contains(['\n', '\r']) || clean.chars().count() > NOTE_MAX {
        let why = format!("a single line of at most {NOTE_MAX} characters");
        return refuse(NOTE_INVALID, "note", why);
    }
    let flip = f.item.recipient == Recipient::Pilot;
    let known = f.ext.sent_back.as_ref().map(|s| s.note.as_str());
    let note = (flip || (!clean.is_empty() && known != Some(clean.as_str()))).then_some(clean);
    Ok(SendBack { flip, note })
}

/// RG-ST58-1.1: the new `deferred_until` (`None` clears), `minutes` clamped to the allowed range.
/// Any state may be deferred: it only orders the pilot's list.
pub fn defer(f: &Facts, minutes: i64, now: i64) -> Result<Option<i64>, Refusal> {
    open(f, ())?;
    if f.item.recipient == Recipient::Agent {
        return not_authorizable("addressed to an agent");
    }
    let m = minutes.clamp(0, DEFER_MAX_MINUTES);
    Ok((m > 0).then(|| now + m * 60_000))
}

/// RG-ST44-1.4: `true` if the item becomes done.
pub fn done(f: &Facts) -> Result<bool, Refusal> {
    match f.item.stored {
        StoredStatus::Done => return Ok(false),
        StoredStatus::Deleted => return not_authorizable("deleted"),
        StoredStatus::Active => {}
    }
    if f.ext.executing {
        return executing();
    }
    if !f.playable {
        return blocked(f);
    }
    Ok(true)
}

/// RG-ST44-2.1: `true` if the session closes it now.
pub fn resolve(f: &Facts) -> Result<bool, Refusal> {
    let not_sent_back = |why| refuse(NOT_SENT_BACK, "gesture", why);
    if f.item.recipient == Recipient::Pilot {
        return not_sent_back("still addressed to the pilot");
    }
    match f.item.stored {
        StoredStatus::Deleted => not_sent_back("deleted"),
        StoredStatus::Done => Ok(false),
        StoredStatus::Active => Ok(true),
    }
}

/// RG-ST44-2.2: `true` if the session withdraws it now.
pub fn withdraw(f: &Facts) -> Result<bool, Refusal> {
    match f.item.stored {
        StoredStatus::Deleted => return Ok(false),
        StoredStatus::Done => return not_authorizable("already decided"),
        StoredStatus::Active => {}
    }
    if f.ext.executing {
        return executing();
    }
    Ok(true)
}

/// RG-ST44-1.7: each element non-empty, clean, single line, at most `TARGET_MAX`, unique.
/// Returns the canonical text to store.
pub fn validate_targets(targets: &[String]) -> Result<String, Refusal> {
    let bad = |why: &str| refuse(SETTINGS_INVALID, "critical_targets", why);
    for (i, t) in targets.iter().enumerate() {
        if t.trim().is_empty() {
            return bad("an element is empty");
        }
        if strip_control(t) != *t {
            return bad("an element has a control or invisible character");
        }
        if t.chars().count() > TARGET_MAX {
            return bad("an element is longer than 200 characters");
        }
        if targets[..i].contains(t) {
            return bad("an element is repeated");
        }
    }
    Ok(anvil_core::encode(&texts(targets)))
}
