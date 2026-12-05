//! The gesture card: a pure function of the `agents.gesture.show` document (ST-36 T-3;
//! RG-ST36-2.1, 2.2, 2.4, 4.7; D-9). Field names are those of the show contract of lane A.

use arbitre_core::{Value, encode};

use crate::doc::{self, int_of, str_of};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Authorize,
    ByHand,
    Decision,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Waiting,
    Blocked,
    Authorized,
    Stale,
    Executing,
    Answered,
    Done,
    SentBack,
    Withdrawn,
}

/// What the pilot can do with a card, the closed set of RG-ST36-2.2.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    Go,
    Withdraw,
    SendBack,
    Done,
    Choose(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Address {
    /// `https://` only.
    Link(String),
    Text(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Card {
    pub id: String,
    pub kind: Kind,
    pub state: State,
    pub actions: Vec<Action>,
    /// `(label, value)` lines, in display order.
    pub facts: Vec<(String, String)>,
    /// "unverified depositor", "critical target".
    pub markers: Vec<String>,
    /// Blocked, authorized, stale, executing, answered...: the sentence replacing actions.
    pub status: Option<String>,
    pub address: Option<Address>,
    pub steps: Vec<String>,
    pub question: Option<String>,
    pub options: Vec<String>,
    pub fingerprint: String,
    pub scope: Option<String>,
    /// What a production go must be confirmed with (D-8).
    pub confirm_text: Option<String>,
    pub critical: bool,
    /// Version of the main object as displayed.
    pub main_version: Option<i64>,
}

/// `Err` is the banner text.
pub fn card(show: &str) -> Result<Card, String> {
    {
        let d = doc::data(show)?;
        let bad = || doc::UNEXPECTED.to_string();
        let text = |k: &str| str_of(&d, k).map(String::from);
        let kind = match text("kind").as_deref() {
            Some("authorize") => Kind::Authorize,
            Some("by_hand") => Kind::ByHand,
            Some("decision") => Kind::Decision,
            _ => return Err(bad()),
        };
        let stored = match text("state").as_deref() {
            Some("waiting") => State::Waiting,
            Some("authorized") => State::Authorized,
            Some("stale") => State::Stale,
            Some("executing") => State::Executing,
            Some("answered") => State::Answered,
            Some("done") => State::Done,
            Some("sent_back") => State::SentBack,
            Some("withdrawn") => State::Withdrawn,
            _ => return Err(bad()),
        };
        let id = text("id").ok_or_else(bad)?;
        let fingerprint = text("fingerprint").ok_or_else(bad)?;
        let state = if stored == State::Waiting && !doc::bool_of(&d, "playable") {
            State::Blocked
        } else {
            stored
        };
        let options = doc::strings_of(&d, "options");
        let actions = match (state, kind) {
            (State::Waiting, Kind::Authorize) => vec![Action::Go, Action::SendBack, Action::Done],
            (State::Waiting, Kind::ByHand) => vec![Action::Done, Action::SendBack],
            (State::Waiting, Kind::Decision) => options
                .iter()
                .cloned()
                .map(Action::Choose)
                .chain([Action::SendBack])
                .collect(),
            (State::Authorized, _) => vec![Action::Withdraw, Action::SendBack],
            (State::Stale, _) => vec![Action::SendBack],
            _ => vec![],
        };
        let main = match doc::list_of(&d, "objects").and_then(<[_]>::first) {
            Some(Value::Object(o)) => Some(o),
            _ => None,
        };
        let locator = main.and_then(|o| str_of(o, "locator")).map(String::from);
        let target = text("target").filter(|t| !t.is_empty());
        let g = |k: &str| text(k).unwrap_or_default();
        let status = match state {
            State::Blocked => {
                let names: Vec<String> = doc::strings_of(&d, "blockers")
                    .into_iter()
                    .map(|b| {
                        if b == "unknown" {
                            "unknown (source unreachable)".into()
                        } else {
                            b
                        }
                    })
                    .collect();
                Some(format!("Blocked by: {}", names.join(", ")))
            }
            State::Authorized => Some(format!(
                "Authorized at {}, fingerprint {fingerprint}",
                g("authorized_at")
            )),
            State::Stale => Some(format!(
                "Stale ({}): {}",
                g("stale_reason"),
                g("stale_instruction")
            )),
            State::Executing => Some(format!("Executing since {}", g("executing_since"))),
            State::Answered => Some(format!("Answered: {}", g("answer"))),
            State::Done => Some("Done".into()),
            State::SentBack => Some(match text("note").filter(|n| !n.is_empty()) {
                Some(n) => format!("Sent to the agent: {n}"),
                None => "Sent to the agent".into(),
            }),
            State::Withdrawn => Some("Withdrawn by the agent".into()),
            State::Waiting => None,
        };
        let mut facts = Vec::new();
        let mut fact = |label: &str, v: Option<String>| {
            if let Some(v) = v.filter(|v| !v.is_empty()) {
                facts.push((label.to_string(), v));
            }
        };
        if kind == Kind::Authorize {
            fact("Command", text("command"));
            fact("Scope", text("scope"));
            fact("Target", target.clone());
            fact("Copy", text("copy"));
            fact("Revision", text("revision"));
            fact("Directory", text("directory"));
            fact("Main object", locator.clone());
            fact("Fingerprint", Some(fingerprint.clone()));
            fact(
                "Branch",
                match text("branch").as_deref() {
                    Some("protected") => Some("protected branch".into()),
                    Some("working") => Some("a working branch revision".into()),
                    _ => None,
                },
            );
        }
        fact("Category", text("category"));
        let mut markers = Vec::new();
        if !doc::bool_of(&d, "verified") {
            markers.push("unverified depositor".to_string());
        }
        let critical = doc::bool_of(&d, "critical");
        if critical {
            markers.push("critical target".into());
        }
        let address = text("address").map(|a| {
            if a.starts_with("https://") {
                Address::Link(a)
            } else {
                Address::Text(a)
            }
        });
        Ok(Card {
            id,
            kind,
            state,
            actions,
            facts,
            markers,
            status,
            address,
            steps: doc::strings_of(&d, "steps"),
            question: text("question"),
            options,
            fingerprint,
            scope: text("scope"),
            confirm_text: target.or(locator),
            critical,
            main_version: main.and_then(|o| int_of(o, "version")),
        })
    }
}

/// `(action name, request body)` for `POST /api/pilot/<name>`; `confirm` and `proof` are added by the page.
pub fn pilot_call(c: &Card, a: &Action, note: Option<&str>) -> (String, String) {
    {
        let obj = |pairs: &[(&str, Option<Value>)]| {
            Value::Object(
                pairs
                    .iter()
                    .filter_map(|(k, v)| Some((k.to_string(), v.clone()?)))
                    .collect(),
            )
        };
        let s = |v: &str| Some(Value::Str(v.into()));
        let id = s(&c.id);
        let (name, input) = match a {
            Action::Go => (
                "agents.gesture.grant",
                obj(&[("id", id), ("fingerprint", s(&c.fingerprint))]),
            ),
            Action::Withdraw => ("agents.gesture.revoke", obj(&[("id", id)])),
            Action::Done => ("agents.gesture.done", obj(&[("id", id)])),
            Action::SendBack => (
                "agents.gesture.send-back",
                obj(&[
                    ("id", id),
                    ("note", note.filter(|n| !n.is_empty()).and_then(s)),
                ]),
            ),
            Action::Choose(o) => ("arbitre.item.choose", obj(&[("id", id), ("option", s(o))])),
        };
        let seen = obj(&[
            ("fingerprint", s(&c.fingerprint)),
            ("version", c.main_version.map(Value::Int)),
        ]);
        let body = obj(&[("input", Some(input)), ("seen", Some(seen))]);
        (name.into(), encode(&body))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn show(extra: &str) -> String {
        format!(
            r#"{{"data":{{"blockers":[],"category":"deploy","command":"deploy.sh","critical":false,"fingerprint":"fp1","id":"g1","kind":"authorize","modified_at":100,"objects":[{{"kind":"review","locator":"o/r#7","version":7}}],"playable":true,"scope":"merge","state":"waiting","target":"prod-eu","verified":true{extra}}},"format":1,"ok":true}}"#
        )
    }

    fn c(extra: &str) -> Card {
        card(&show(extra)).unwrap()
    }

    fn fact<'a>(c: &'a Card, label: &str) -> Option<&'a str> {
        c.facts
            .iter()
            .find(|(l, _)| l == label)
            .map(|(_, v)| v.as_str())
    }

    #[test]
    fn an_authorize_card_shows_its_facts_and_offers_go_send_back_done() {
        let c = c(r#","revision":"r2","copy":"/w/c","directory":"/w""#);
        assert_eq!((c.kind, c.state), (Kind::Authorize, State::Waiting));
        assert_eq!(c.actions, [Action::Go, Action::SendBack, Action::Done]);
        for (l, v) in [
            ("Command", "deploy.sh"),
            ("Scope", "merge"),
            ("Target", "prod-eu"),
            ("Copy", "/w/c"),
            ("Revision", "r2"),
            ("Directory", "/w"),
            ("Main object", "o/r#7"),
            ("Category", "deploy"),
            ("Fingerprint", "fp1"),
        ] {
            assert_eq!(fact(&c, l), Some(v), "{l}");
        }
        assert_eq!((c.main_version, c.fingerprint.as_str()), (Some(7), "fp1"));
        assert!(c.markers.is_empty() && c.status.is_none());
    }

    #[test]
    fn the_branch_line_is_text_and_absent_when_unknown() {
        assert_eq!(
            fact(&c(r#","branch":"protected""#), "Branch"),
            Some("protected branch")
        );
        assert_eq!(
            fact(&c(r#","branch":"working""#), "Branch"),
            Some("a working branch revision")
        );
        assert_eq!(fact(&c(""), "Branch"), None);
    }

    #[test]
    fn markers_for_an_unverified_depositor_and_a_critical_target() {
        let s = show("")
            .replace(r#""verified":true"#, r#""verified":false"#)
            .replace(r#""critical":false"#, r#""critical":true"#);
        let c = card(&s).unwrap();
        assert_eq!(c.markers, ["unverified depositor", "critical target"]);
        assert!(c.critical);
    }

    #[test]
    fn a_by_hand_card_offers_done_and_send_back_and_a_https_address_is_a_link() {
        let s = show(r#","address":"https://x.test/a","steps":["open it","click"]"#)
            .replace("authorize", "by_hand");
        let c = card(&s).unwrap();
        assert_eq!(c.actions, [Action::Done, Action::SendBack]);
        assert_eq!(c.address, Some(Address::Link("https://x.test/a".into())));
        assert_eq!(c.steps, ["open it", "click"]);
    }

    #[test]
    fn an_http_or_odd_address_is_text() {
        for a in [
            "http://x.test",
            "javascript:alert(1)",
            "//x.test",
            "HTTPS://x.test",
        ] {
            let s = show(&format!(r#","address":"{a}""#)).replace("authorize", "by_hand");
            assert_eq!(
                card(&s).unwrap().address,
                Some(Address::Text(a.into())),
                "{a}"
            );
        }
    }

    #[test]
    fn a_decision_card_offers_one_button_per_option_and_send_back() {
        let s = show(r#","question":"Which?","options":["a","b","c"]"#)
            .replace("authorize", "decision");
        let c = card(&s).unwrap();
        assert_eq!(c.question.as_deref(), Some("Which?"));
        assert_eq!(
            c.actions,
            [
                Action::Choose("a".into()),
                Action::Choose("b".into()),
                Action::Choose("c".into()),
                Action::SendBack
            ]
        );
    }

    #[test]
    fn a_blocked_card_offers_nothing_and_names_its_blockers() {
        let s = show(r#","x":1"#)
            .replace(r#""playable":true"#, r#""playable":false"#)
            .replace(r#""blockers":[]"#, r#""blockers":["b1","unknown"]"#);
        let c = card(&s).unwrap();
        assert_eq!(c.state, State::Blocked);
        assert!(c.actions.is_empty());
        assert_eq!(
            c.status.as_deref(),
            Some("Blocked by: b1, unknown (source unreachable)")
        );
    }

    fn in_state(state: &str, extra: &str) -> Card {
        card(&show(extra).replace(r#""state":"waiting""#, &format!(r#""state":"{state}""#)))
            .unwrap()
    }

    #[test]
    fn the_other_states_offer_exactly_their_rows() {
        let a = in_state("authorized", r#","authorized_at":"14:02""#);
        assert_eq!(a.actions, [Action::Withdraw, Action::SendBack]);
        assert_eq!(
            a.status.as_deref(),
            Some("Authorized at 14:02, fingerprint fp1")
        );
        let s = in_state(
            "stale",
            r#","stale_reason":"head_moved","stale_instruction":"redeposit""#,
        );
        assert_eq!(s.actions, [Action::SendBack]);
        assert_eq!(s.status.as_deref(), Some("Stale (head_moved): redeposit"));
        let e = in_state("executing", r#","executing_since":"14:05""#);
        assert!(e.actions.is_empty());
        assert_eq!(e.status.as_deref(), Some("Executing since 14:05"));
        let d = in_state("done", "");
        assert!(d.actions.is_empty());
        assert_eq!(d.status.as_deref(), Some("Done"));
        assert_eq!(
            in_state("answered", r#","answer":"b""#).status.as_deref(),
            Some("Answered: b")
        );
        assert_eq!(
            in_state("sent_back", r#","note":"redo""#).status.as_deref(),
            Some("Sent to the agent: redo")
        );
        assert_eq!(
            in_state("sent_back", "").status.as_deref(),
            Some("Sent to the agent")
        );
        let w = in_state("withdrawn", "");
        assert!(w.actions.is_empty());
        assert_eq!(w.status.as_deref(), Some("Withdrawn by the agent"));
    }

    #[test]
    fn the_confirmation_text_is_the_target_then_the_main_locator_then_none() {
        assert_eq!(c("").confirm_text.as_deref(), Some("prod-eu"));
        let no_target = show("").replace(r#""target":"prod-eu","#, "");
        assert_eq!(
            card(&no_target).unwrap().confirm_text.as_deref(),
            Some("o/r#7")
        );
        let neither = no_target.replace(
            r#""objects":[{"kind":"review","locator":"o/r#7","version":7}],"#,
            r#""objects":[],"#,
        );
        let n = card(&neither).unwrap();
        assert_eq!((n.confirm_text, n.main_version), (None, None));
    }

    #[test]
    fn a_refused_or_odd_document_is_a_banner() {
        assert!(card("nope").is_err());
        assert!(
            card(r#"{"data":{"id":"g"},"ok":true}"#).is_err(),
            "missing fields"
        );
        let bad_kind = show("").replace("authorize", "mystery");
        assert!(card(&bad_kind).is_err());
        let refused = r#"{"error":{"id":"x","message":"no such gesture"},"ok":false}"#;
        assert_eq!(card(refused), Err("no such gesture".into()));
    }

    #[test]
    fn pilot_calls_map_the_screen_to_the_actions() {
        let g = c("");
        let (name, body) = pilot_call(&g, &Action::Go, None);
        assert_eq!(name, "agents.gesture.grant");
        assert_eq!(
            body,
            r#"{"input":{"fingerprint":"fp1","id":"g1"},"seen":{"fingerprint":"fp1","version":7}}"#
        );
        assert_eq!(
            pilot_call(&g, &Action::Withdraw, None).0,
            "agents.gesture.revoke"
        );
        assert_eq!(pilot_call(&g, &Action::Done, None).0, "agents.gesture.done");
        let (n, b) = pilot_call(&g, &Action::SendBack, Some("not now"));
        assert_eq!(n, "agents.gesture.send-back");
        assert!(b.contains(r#""input":{"id":"g1","note":"not now"}"#), "{b}");
        let (_, b) = pilot_call(&g, &Action::SendBack, None);
        assert!(b.contains(r#""input":{"id":"g1"}"#), "{b}");
        let (n, b) = pilot_call(&g, &Action::Choose("a".into()), None);
        assert_eq!(n, "arbitre.item.choose");
        assert!(b.contains(r#""input":{"id":"g1","option":"a"}"#), "{b}");
    }

    #[test]
    fn without_a_main_object_seen_has_no_version() {
        let s = show("").replace(
            r#""objects":[{"kind":"review","locator":"o/r#7","version":7}],"#,
            r#""objects":[],"#,
        );
        let g = card(&s).unwrap();
        let (_, body) = pilot_call(&g, &Action::Go, None);
        assert!(body.contains(r#""seen":{"fingerprint":"fp1"}"#), "{body}");
    }
}
