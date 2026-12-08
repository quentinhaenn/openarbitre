//! `arbitre calendar connect | status | disconnect` (ST-10, RG-ST10-7): a human gesture outside
//! the action catalogue (no MCP tool, no HTTP action). Nothing here prints a credential: only
//! account ids, counts and error ids.

use std::ffi::OsString;
use std::io::Write;
use std::process::{Command, Stdio};

use arbitre_calendar::oauth::{self, Client, WAIT};
use arbitre_calendar::{CalError, Curl, Google, system_now};
use arbitre_core::Clock;

use crate::clock::SystemClock;
use crate::modules::calendar::{client, store};

const USAGE: &str = "usage: arbitre calendar connect --client-id ID [--secret-stdin] | status | disconnect [--account ID]";
/// Window of the `status` read.
const STATUS_DAYS: i64 = 14;

/// Runs on `args` (what follows `calendar`); the exit code.
pub fn run(args: &[&str]) -> u8 {
    match go(args) {
        Ok(text) => {
            print!("{text}");
            let _ = std::io::stdout().flush();
            0
        }
        Err((code, msg)) => {
            eprintln!("error: {msg}");
            code
        }
    }
}

type Failed = (u8, String);

fn go(args: &[&str]) -> Result<String, Failed> {
    let store = store().ok_or((1, "no home directory for the calendar credentials".into()))?;
    match args {
        ["connect", rest @ ..] => connect(&store, rest),
        ["status"] => status(&store),
        ["disconnect", rest @ ..] => disconnect(&store, rest),
        _ => Err((2, USAGE.into())),
    }
}

fn connect(store: &arbitre_calendar::Store, rest: &[&str]) -> Result<String, Failed> {
    let (mut id, mut stdin_secret) = (None, false);
    let mut it = rest.iter();
    while let Some(a) = it.next() {
        match *a {
            "--client-id" => id = it.next().copied().filter(|v| !v.is_empty()),
            "--secret-stdin" => stdin_secret = true,
            _ => return Err((2, USAGE.into())),
        }
    }
    // No `--client-id`: the configured client (env or `google-client.json`, ST-84 A-3).
    let configured = if id.is_none() { client() } else { None };
    let id = id
        .map(String::from)
        .or_else(|| configured.as_ref().map(|c| c.id.clone()))
        .ok_or((2, USAGE.to_string()))?;
    let secret = if stdin_secret {
        let mut line = String::new();
        std::io::stdin().read_line(&mut line).map_err(|_| {
            (
                1,
                "cannot read the client secret on standard input".to_string(),
            )
        })?;
        let line = line.trim_end_matches(['\r', '\n']).to_string();
        if line.is_empty() {
            return Err((2, "the client secret on standard input is empty".into()));
        }
        Some(line)
    } else {
        configured.and_then(|c| c.secret)
    };
    let client = Client {
        id: &id,
        secret: secret.as_deref(),
    };
    let now_s = system_now() / 1000;
    let open = |url: &str| {
        println!("opening the browser; if it did not start, open this address:\n{url}");
        let _ = std::io::stdout().flush();
        launch(
            &opener(
                std::env::var_os("ARBITRE_OPEN"),
                cfg!(feature = "test-actions"),
            ),
            url,
        );
    };
    oauth::connect(&Curl::system(), store, &client, &open, WAIT, now_s)
        .map(|account| format!("connected {account}\n"))
        .map_err(|e| (1, format!("{}: {}", e.id(), e.hint())))
}

/// The program that opens a URL; `ARBITRE_OPEN` replaces it under `test-actions` only.
pub(crate) fn opener(over: Option<OsString>, allowed: bool) -> OsString {
    match over {
        Some(b) if allowed => b,
        _ if cfg!(target_os = "macos") => "/usr/bin/open".into(),
        _ => "xdg-open".into(),
    }
}

pub(crate) fn launch(bin: &OsString, url: &str) {
    let _ = Command::new(bin)
        .arg(url)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

fn status(store: &arbitre_calendar::Store) -> Result<String, Failed> {
    let ids = store
        .list()
        .map_err(|_| (1, "the account list is unreadable".to_string()))?;
    let Some(used) = ids.first() else {
        return Ok("no account connected; run: arbitre calendar connect --client-id ID\n".into());
    };
    let mut out = format!("scope: {}\n", oauth::SCOPE);
    for id in &ids {
        let mark = if id == used { " (used)" } else { "" };
        out += &format!("account: {id}{mark}\n");
    }
    let now = i64::try_from(system_now()).unwrap_or(i64::MAX);
    let google = Google::new(
        Box::new(Curl::system()),
        store.clone(),
        used,
        SystemClock.timezone(),
        Box::new(system_now),
    );
    match google.events(now, now + STATUS_DAYS * 86_400_000) {
        Ok(events) => {
            let n = |f: &dyn Fn(&arbitre_calendar::CalEvent) -> bool| {
                events.iter().filter(|e| f(e)).count()
            };
            out += "agenda: read\n";
            out += &format!(
                "events in the next {STATUS_DAYS} days: {} (all-day {}, free {}, own {}, declined {})\n",
                events.len(),
                n(&|e| e.all_day),
                n(&|e| e.free),
                n(&|e| e.own),
                n(&|e| e.response == arbitre_calendar::CalResponse::Declined),
            );
            Ok(out)
        }
        Err(e) => {
            let id = match e {
                CalError::Unreachable(_) => "agenda_unreachable",
                CalError::CredentialsUnavailable => "agenda_credentials",
                CalError::Refused => "agenda_refused",
            };
            Err((1, format!("{}agenda: {id}", out)))
        }
    }
}

fn disconnect(store: &arbitre_calendar::Store, rest: &[&str]) -> Result<String, Failed> {
    let account = match rest {
        [] => None,
        ["--account", id] => Some((*id).to_string()),
        _ => return Err((2, USAGE.into())),
    };
    let account = match account {
        Some(a) => a,
        None => store
            .list()
            .ok()
            .and_then(|l| l.into_iter().next())
            .ok_or((1, "no account connected".to_string()))?,
    };
    let done = oauth::disconnect(&Curl::system(), store, &account).map_err(|_| {
        (
            1,
            "the credential could not be deleted (unknown account id or store unavailable)"
                .to_string(),
        )
    })?;
    let mut out = format!("disconnected {account}\n");
    if !done.revoked {
        out += "the token was not revoked at Google: remove arbitre from the third-party access of your Google account\n";
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_browser_program_can_be_replaced_only_in_a_test_build() {
        let fake = Some(OsString::from("/tmp/fake-open"));
        assert_eq!(opener(fake.clone(), true), "/tmp/fake-open");
        let shipped = opener(fake, false);
        assert_ne!(shipped, "/tmp/fake-open");
        assert_eq!(
            shipped,
            if cfg!(target_os = "macos") {
                "/usr/bin/open"
            } else {
                "xdg-open"
            }
        );
        assert_eq!(opener(None, true), shipped);
    }
}
