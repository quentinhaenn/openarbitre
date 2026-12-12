//! Stored snapshots of an outside source (PRs, calendar): record, version, max age, flight,
//! account binding (ST-178; `.ctdd/stories/ST-178/`). Record `snapshot/<environment>` in the
//! owning module's namespace; reads never fetch, only `refresh` does.

use arbitre_core::{ActionError, Change, ModuleStore, Status, Store, Value, decode};

use super::foundation::object;
use crate::cli::Outcome;
use crate::serve::refresh::Flights;
use crate::store::{block_on, map_apply, wait};

/// Longest stored `status` text.
pub(crate) const STATUS_CAP: usize = 200;

/// One stored snapshot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Snapshot {
    pub body: String,
    /// Last good fetch, ms; 0 when none succeeded.
    pub fetched_at: u64,
    /// Last attempt, ms.
    pub attempted_at: u64,
    pub version: u64,
    /// `ok` or `failed:<words>`.
    pub status: String,
    pub account: String,
}

/// What one `refresh` call asks.
pub(crate) struct Req<'a> {
    pub action: &'a str,
    pub environment: &'a str,
    /// Login bound to the environment; a snapshot of another login is not read.
    pub account: &'a str,
    pub now: u64,
    pub max_age: u64,
    pub force: bool,
}

/// `snapshot.max_age` in ms from the pilot settings (`read(key)` gives the canonical JSON text).
pub(crate) fn max_age_ms(read: impl Fn(&str) -> Option<String>) -> u64 {
    match read("snapshot.max_age").as_deref().and_then(decode) {
        Some(Value::Int(n)) if n > 0 => n as u64 * 1000,
        _ => 120_000,
    }
}

const CATEGORY: &str = "snapshot";

/// Stored record whatever its account; `None` when absent or deleted.
fn stored<S: Store>(
    view: &ModuleStore<'_, S>,
    environment: &str,
) -> Result<Option<(Snapshot, String)>, ActionError> {
    let st = wait(view.state(CATEGORY, environment))?;
    let Some(st) = st.filter(|s| s.status == Status::Present) else {
        return Ok(None);
    };
    let num = |k: &str| st.text(k).and_then(|t| t.parse().ok()).unwrap_or(0);
    let snap = Snapshot {
        body: st.text("body").unwrap_or_default(),
        fetched_at: num("fetched_at"),
        attempted_at: num("attempted_at"),
        version: num("version"),
        status: st.text("status").unwrap_or_default(),
        account: st.text("account").unwrap_or_default(),
    };
    Ok(Some((snap, st.text("hash").unwrap_or_default())))
}

/// The snapshot of `environment`; `None` when never fetched, dropped, or bound to another login.
pub(crate) fn read<S: Store>(
    view: &ModuleStore<'_, S>,
    environment: &str,
    account: &str,
) -> Result<Option<Snapshot>, ActionError> {
    Ok(stored(view, environment)?
        .map(|(s, _)| s)
        .filter(|s| s.account == account))
}

/// Removes the snapshot of `environment` (account rebound, connect, disconnect).
pub(crate) fn remove<S: Store>(
    view: &ModuleStore<'_, S>,
    environment: &str,
) -> Result<(), ActionError> {
    let change = (
        CATEGORY.to_string(),
        environment.to_string(),
        Change::Delete,
    );
    block_on(view.apply(&[change]))?
        .map(|_| ())
        .map_err(map_apply)
}

/// Rewrites the body of the current snapshot with `change` (a write-through): version up when the
/// body changes, `fetched_at`, `attempted_at` and `status` kept. `change` answers `None` for no
/// change. Nothing happens without a snapshot of `account`. Answers whether it wrote.
pub(crate) fn rewrite<S: Store>(
    view: &ModuleStore<'_, S>,
    environment: &str,
    account: &str,
    change: impl FnOnce(&str) -> Option<String>,
) -> Result<bool, ActionError> {
    let Some((s, _)) = stored(view, environment)?.filter(|(s, _)| s.account == account) else {
        return Ok(false);
    };
    let Some(body) = change(&s.body).filter(|b| *b != s.body) else {
        return Ok(false);
    };
    let fields = [
        ("hash", fnv(&body).to_string()),
        ("body", body),
        ("version", (s.version + 1).to_string()),
    ];
    write(view, environment, &fields)?;
    Ok(true)
}

/// FNV-1a 64: stable across builds.
fn fnv(body: &str) -> u64 {
    body.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3)
    })
}

const TOKENS: [&str; 4] = ["ghp_", "gho_", "ghs_", "github_pat_"];

fn holds_credential(body: &str) -> bool {
    body.contains("Bearer ") || TOKENS.iter().any(|t| body.contains(t))
}

/// Error text safe to store: no control chars, no token words, capped at `STATUS_CAP`.
fn scrub(msg: &str) -> String {
    let clean: String = msg
        .chars()
        .filter(|c| !c.is_control() || *c == ' ')
        .collect();
    let mut after_bearer = false;
    let words: Vec<&str> = clean
        .split_whitespace()
        .map(|w| {
            let hide = after_bearer || TOKENS.iter().any(|t| w.starts_with(t));
            after_bearer = w == "Bearer";
            if hide { "[redacted]" } else { w }
        })
        .collect();
    words.join(" ").chars().take(STATUS_CAP).collect()
}

fn write<S: Store>(
    view: &ModuleStore<'_, S>,
    environment: &str,
    fields: &[(&str, String)],
) -> Result<(), ActionError> {
    let changes: Vec<_> = fields
        .iter()
        .map(|(k, v)| {
            let c = Change::field(k, v.as_bytes());
            (CATEGORY.to_string(), environment.to_string(), c)
        })
        .collect();
    block_on(view.apply(&changes))?
        .map(|_| ())
        .map_err(map_apply)
}

fn answer(ran: bool, wrote: bool, version: u64, fetched_at: u64, status: &str) -> Outcome {
    Ok(object([
        ("ran", Value::Bool(ran)),
        ("wrote", Value::Bool(wrote)),
        ("version", Value::Int(version as i64)),
        ("fetched_at", Value::Int(fetched_at as i64)),
        ("status", Value::Str(status.into())),
    ]))
}

/// The only fetcher: one flight per (action, environment). Answers an object
/// `{ran, wrote, version, fetched_at, status}`; `fetch` gives the body or an error text.
pub(crate) fn refresh<S: Store>(
    view: &ModuleStore<'_, S>,
    flights: &Flights,
    req: &Req<'_>,
    fetch: impl FnOnce() -> Result<String, String>,
) -> Outcome {
    flights.joined(req.action, req.environment, || run(view, req, fetch))
}

fn run<S: Store>(
    view: &ModuleStore<'_, S>,
    req: &Req<'_>,
    fetch: impl FnOnce() -> Result<String, String>,
) -> Outcome {
    let env = req.environment;
    let prev = stored(view, env)?.filter(|(s, _)| s.account == req.account);
    let age = |s: &Snapshot| req.now.saturating_sub(s.fetched_at);
    if let Some((s, _)) = &prev
        && !req.force
        && s.status == "ok"
        && age(s) < req.max_age
    {
        return answer(false, false, s.version, s.fetched_at, &s.status);
    }
    let got = fetch().and_then(|b| {
        if holds_credential(&b) {
            Err("response held a credential".to_string())
        } else {
            Ok(b)
        }
    });
    let now = req.now.to_string();
    match got {
        Ok(body) => {
            let hash = fnv(&body).to_string();
            if let Some((s, h)) = &prev
                && *h == hash
            {
                if s.status == "ok" && age(s) < req.max_age / 2 {
                    return answer(true, false, s.version, s.fetched_at, "ok");
                }
                return commit(view, req, &s.body, s.version, &hash);
            }
            // ponytail: two writers racing between this re-read and the write may both bump; upgrade is one conditional write.
            let latest = stored(view, env)?.filter(|(s, _)| s.account == req.account);
            let version = latest.map_or(0, |(s, _)| s.version) + 1;
            commit(view, req, &body, version, &hash)
        }
        Err(msg) => {
            let status = format!("failed:{}", scrub(&msg));
            let (body, version, fetched, hash) = prev
                .map_or((String::new(), 0, 0, String::new()), |(s, h)| {
                    (s.body, s.version, s.fetched_at, h)
                });
            let fields = [
                ("body", body),
                ("fetched_at", fetched.to_string()),
                ("attempted_at", now),
                ("version", version.to_string()),
                ("hash", hash),
                ("status", status.clone()),
                ("account", req.account.to_string()),
            ];
            write(view, env, &fields)?;
            answer(true, true, version, fetched, &status)
        }
    }
}

/// Writes a good fetch: one apply, all fields.
fn commit<S: Store>(
    view: &ModuleStore<'_, S>,
    req: &Req<'_>,
    body: &str,
    version: u64,
    hash: &str,
) -> Outcome {
    let now = req.now.to_string();
    let fields = [
        ("body", body.to_string()),
        ("fetched_at", now.clone()),
        ("attempted_at", now),
        ("version", version.to_string()),
        ("hash", hash.to_string()),
        ("status", "ok".to_string()),
        ("account", req.account.to_string()),
    ];
    write(view, req.environment, &fields)?;
    answer(true, true, version, req.now, "ok")
}

#[cfg(test)]
#[path = "snapshot_tests.rs"]
mod tests;
