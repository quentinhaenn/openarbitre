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
    /// Option key and its label.
    Choose(String, String),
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
    /// The one plain line asking something of the pilot.
    pub ask: String,
    /// What the main button does, and what sending it back does.
    pub on_yes: String,
    pub on_no: String,
    /// `(label, value)` lines, in display order.
    pub facts: Vec<(String, String)>,
    /// "unverified depositor", "critical target".
    pub markers: Vec<String>,
    /// Blocked, authorized, stale, executing, answered...: the sentence replacing actions.
    pub status: Option<String>,
    pub address: Option<Address>,
    pub steps: Vec<String>,
    pub question: Option<String>,
    pub options: Vec<(String, String)>,
    pub fingerprint: String,
    pub scope: Option<String>,
    /// What a production go must be confirmed with (D-8).
    pub confirm_text: Option<String>,
    pub critical: bool,
    /// Version of the main object as displayed.
    pub main_version: Option<i64>,
}

/// "14:02 UTC" from milliseconds since the epoch.
pub fn clock_text(ms: i64) -> String {
    let m = ms.div_euclid(60_000);
    format!(
        "{:02}:{:02} UTC",
        m.div_euclid(60).rem_euclid(24),
        m.rem_euclid(60)
    )
}

/// The repository a gesture works on: that of its main object, else its working copy's folder.
fn repo_of(locator: Option<&str>, copy: Option<&str>) -> Option<String> {
    let from_object = locator
        .and_then(|l| l.split('#').next())
        .filter(|r| r.contains('/'));
    from_object
        .or_else(|| copy.and_then(|c| c.trim_end_matches('/').rsplit('/').next()))
        .filter(|r| !r.is_empty())
        .map(String::from)
}

/// The one plain line asking something of the pilot, and what yes and no do (Quentin's
/// feedback on ST-33 gestures: what, on what, and the consequence of each answer).
fn wording(
    kind: Kind,
    d: &doc::Obj,
    repo: Option<&str>,
    target: Option<&str>,
) -> (String, String, String) {
    let text = |k: &str| str_of(d, k).filter(|v| !v.is_empty());
    let title = text("title").unwrap_or("this gesture");
    let send_back = "No: send it back; nothing runs, the agent hears your note.";
    match kind {
        Kind::Authorize => {
            let mut ask = format!(
                "Allow the agent to run `{}`",
                text("command").unwrap_or("?")
            );
            if let Some(t) = target {
                ask.push_str(&format!(" on {t}"));
            }
            if let Some(r) = repo {
                ask.push_str(&format!(" in {r}"));
            }
            if text("scope") == Some("production") {
                ask.push_str(" (production)");
            }
            ask.push('?');
            let yes = match target {
                Some(t) => {
                    format!("Yes: the agent runs it on {t}; the go is tied to what you see.")
                }
                None => "Yes: the agent runs it; the go is tied to what you see.".into(),
            };
            (ask, yes, send_back.into())
        }
        Kind::ByHand => (
            format!("Do this yourself: {title}"),
            "Done: marks it done and tells the agent.".into(),
            "No: send it back to the agent; it is not marked done.".into(),
        ),
        Kind::Decision => (
            text("question").unwrap_or(title).to_string(),
            "Pick an answer: the agent is told which.".into(),
            "No: send it back; the agent is told you did not decide.".into(),
        ),
    }
}

/// `Err` is the banner text.
pub fn card(show: &str) -> Result<Card, String> {
    let d = doc::data(show)?;
    let bad = || doc::UNEXPECTED.to_string();
    let text = |k: &str| str_of(&d, k).map(String::from);
    let kind = match text("form").as_deref() {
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
    // Absent for a by-hand or decision gesture.
    let fingerprint = text("fingerprint").unwrap_or_default();
    let state = if stored == State::Waiting && !doc::bool_of(&d, "playable") {
        State::Blocked
    } else {
        stored
    };
    let options: Vec<(String, String)> = doc::list_of(&d, "options")
        .unwrap_or_default()
        .iter()
        .filter_map(|o| match o {
            Value::Object(o) => Some((str_of(o, "key")?.into(), str_of(o, "label")?.into())),
            _ => None,
        })
        .collect();
    let actions = match (state, kind) {
        (State::Waiting, Kind::Authorize) => vec![Action::Go, Action::SendBack, Action::Done],
        (State::Waiting, Kind::ByHand) => vec![Action::Done, Action::SendBack],
        (State::Waiting, Kind::Decision) => options
            .iter()
            .map(|(k, l)| Action::Choose(k.clone(), l.clone()))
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
    let when = |k: &str| int_of(&d, k).map_or(String::new(), clock_text);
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
        State::Authorized => Some(format!("Authorized at {}", when("authorized_at"))),
        State::Stale => Some(format!(
            "Stale ({}): {}",
            g("stale_reason"),
            g("stale_instruction")
        )),
        State::Executing => Some(format!("Executing since {}", when("executing_since"))),
        State::Answered => {
            let label = match d.get("answer") {
                Some(Value::Object(a)) => str_of(a, "label").unwrap_or_default(),
                _ => "",
            };
            Some(format!("Answered: {label}"))
        }
        State::Done => Some("Done".into()),
        State::SentBack => Some(match text("note").filter(|n| !n.is_empty()) {
            Some(n) => format!("Sent to the agent: {n}"),
            None => "Sent to the agent".into(),
        }),
        State::Withdrawn => Some("Withdrawn by the agent".into()),
        State::Waiting => None,
    };
    let repo = repo_of(locator.as_deref(), text("copy").as_deref());
    let (ask, on_yes, on_no) = wording(kind, &d, repo.as_deref(), target.as_deref());
    let mut facts = Vec::new();
    let mut fact = |label: &str, v: Option<String>| {
        if let Some(v) = v.filter(|v| !v.is_empty()) {
            facts.push((label.to_string(), v));
        }
    };
    if kind == Kind::Authorize {
        fact("Scope", text("scope"));
        fact("Working copy", text("copy"));
        fact("Revision", text("revision"));
        fact("Directory", text("directory"));
        fact("Review or run", locator.clone());
        fact("Content id", Some(fingerprint.chars().take(8).collect()));
    }
    fact("Category", text("category").map(|c| category_words(&c)));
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
        ask,
        on_yes,
        on_no,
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
        main_version: main
            .and_then(|o| str_of(o, "seen_version"))
            .and_then(|v| v.parse().ok()),
    })
}

/// The category id in words (ST-33 list).
fn category_words(c: &str) -> String {
    match c {
        "console" => "needs a console",
        "strong_auth" => "needs strong authentication",
        "secret" => "needs a secret",
        "approval" => "needs an approval",
        "decision" => "needs a decision",
        other => other,
    }
    .into()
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
            Action::Choose(o, _) => ("arbitre.item.choose", obj(&[("id", id), ("option", s(o))])),
        };
        let seen = obj(&[
            ("fingerprint", s(&c.fingerprint)),
            ("version", c.main_version.map(Value::Int)),
        ]);
        let body = obj(&[("input", Some(input)), ("seen", Some(seen))]);
        (name.into(), encode(&body))
    }
}

/// `(action name, request body)` for "done" on an item that is not a gesture.
pub fn item_done_call(id: &str) -> (String, String) {
    let input = Value::Object([("id".to_string(), Value::Str(id.into()))].into());
    let body = Value::Object([("input".to_string(), input)].into());
    ("arbitre.item.done".into(), encode(&body))
}

/// What pressing Go needs before the request can be made (RG-ST36-4.4, D-8).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Go {
    Direct,
    /// A production go: the text the pilot must type.
    Confirm(String),
    /// A production go with nothing to name: refused before any request.
    Unnameable,
}

pub fn go_plan(c: &Card) -> Go {
    if c.scope.as_deref() != Some("production") {
        return Go::Direct;
    }
    c.confirm_text.clone().map_or(Go::Unnameable, Go::Confirm)
}

/// `body` of `pilot_call` plus the production confirmation and the proof (a JSON object text).
pub fn with_extras(body: &str, confirm: Option<&str>, proof: Option<&str>) -> String {
    let Some(Value::Object(mut o)) = arbitre_core::decode(body) else {
        return body.into();
    };
    if let Some(c) = confirm {
        o.insert("confirm".into(), Value::Str(c.into()));
    }
    if let Some(p) = proof.and_then(arbitre_core::decode) {
        o.insert("proof".into(), p);
    }
    encode(&Value::Object(o))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn show(extra: &str) -> String {
        format!(
            r#"{{"data":{{"blockers":[],"category":"strong_auth","command":"deploy.sh","critical":false,"fingerprint":"fp1","form":"authorize","id":"g1","modified_at":100,"objects":[{{"kind":"code_review","locator":"o/r#7","seen_version":"7"}}],"playable":true,"scope":"merge","state":"waiting","target":"prod-eu","title":"Deploy it","verified":true{extra}}},"format":1,"ok":true}}"#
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
    fn an_authorize_card_says_what_is_asked_on_what_and_what_yes_and_no_do() {
        let c = c(r#","revision":"r2","copy":"/w/c","directory":"/w""#);
        assert_eq!(
            c.ask,
            "Allow the agent to run `deploy.sh` on prod-eu in o/r?"
        );
        assert_eq!(
            c.on_yes,
            "Yes: the agent runs it on prod-eu; the go is tied to what you see."
        );
        assert_eq!(
            c.on_no,
            "No: send it back; nothing runs, the agent hears your note."
        );
        assert!(c.facts.iter().all(|(l, _)| l != "Command" && l != "Target"));
    }

    #[test]
    fn the_ask_names_production_and_falls_back_to_the_copy_folder_for_the_repo() {
        let s = show(r#","copy":"/w/my-repo/""#)
            .replace(r#""scope":"merge""#, r#""scope":"production""#)
            .replace(
                r#""objects":[{"kind":"code_review","locator":"o/r#7","seen_version":"7"}],"#,
                r#""objects":[],"#,
            )
            .replace(r#""target":"prod-eu","#, "");
        assert_eq!(
            card(&s).unwrap().ask,
            "Allow the agent to run `deploy.sh` in my-repo (production)?"
        );
    }

    #[test]
    fn secondary_facts_are_labelled_in_words_never_a_field_dump() {
        let c = c(r#","revision":"r2","copy":"/w/c","directory":"/w""#);
        for (l, v) in [
            ("Scope", "merge"),
            ("Working copy", "/w/c"),
            ("Revision", "r2"),
            ("Directory", "/w"),
            ("Review or run", "o/r#7"),
            ("Category", "needs strong authentication"),
            ("Content id", "fp1"),
        ] {
            assert_eq!(fact(&c, l), Some(v), "{l}");
        }
        assert!(
            c.facts
                .iter()
                .all(|(l, _)| !l.contains('_') && !l.contains(':'))
        );
        assert_eq!((c.main_version, c.fingerprint.as_str()), (Some(7), "fp1"));
        assert!(c.markers.is_empty() && c.status.is_none());
        assert_eq!(c.actions, [Action::Go, Action::SendBack, Action::Done]);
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
        assert_eq!(c.ask, "Do this yourself: Deploy it");
        assert!(c.on_yes.starts_with("Done:") && c.on_no.starts_with("No:"));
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
        let s = show(
            r#","question":"Which?","options":[{"key":"a","label":"Ship"},{"key":"b","label":"Wait"},{"key":"c","label":"Drop"}]"#,
        )
        .replace("authorize", "decision")
        .replace(r#""fingerprint":"fp1","#, "");
        let c = card(&s).unwrap();
        assert_eq!(c.question.as_deref(), Some("Which?"));
        assert_eq!(c.ask, "Which?");
        assert_eq!(c.fingerprint, "", "a decision has no fingerprint");
        let choose = |k: &str, l: &str| Action::Choose(k.into(), l.into());
        assert_eq!(
            c.actions,
            [
                choose("a", "Ship"),
                choose("b", "Wait"),
                choose("c", "Drop"),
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
        let a = in_state("authorized", r#","authorized_at":50520000"#);
        assert_eq!(a.actions, [Action::Withdraw, Action::SendBack]);
        assert_eq!(a.status.as_deref(), Some("Authorized at 14:02 UTC"));
        let s = in_state(
            "stale",
            r#","stale_reason":"head_moved","stale_instruction":"redeposit""#,
        );
        assert_eq!(s.actions, [Action::SendBack]);
        assert_eq!(s.status.as_deref(), Some("Stale (head_moved): redeposit"));
        let e = in_state("executing", r#","executing_since":50700000"#);
        assert!(e.actions.is_empty());
        assert_eq!(e.status.as_deref(), Some("Executing since 14:05 UTC"));
        let d = in_state("done", "");
        assert!(d.actions.is_empty());
        assert_eq!(d.status.as_deref(), Some("Done"));
        assert_eq!(
            in_state("answered", r#","answer":{"label":"Wait","option":"b"}"#)
                .status
                .as_deref(),
            Some("Answered: Wait")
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
            r#""objects":[{"kind":"code_review","locator":"o/r#7","seen_version":"7"}],"#,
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
        assert_eq!(clock_text(50_520_000), "14:02 UTC");
        assert_eq!(clock_text(86_400_000 + 60_000), "00:01 UTC");
        let (n, b) = pilot_call(&g, &Action::SendBack, Some("not now"));
        assert_eq!(n, "agents.gesture.send-back");
        assert!(b.contains(r#""input":{"id":"g1","note":"not now"}"#), "{b}");
        let (_, b) = pilot_call(&g, &Action::SendBack, None);
        assert!(b.contains(r#""input":{"id":"g1"}"#), "{b}");
        let (n, b) = pilot_call(&g, &Action::Choose("a".into(), "Ship".into()), None);
        assert_eq!(n, "arbitre.item.choose");
        assert!(b.contains(r#""input":{"id":"g1","option":"a"}"#), "{b}");
    }

    #[test]
    fn without_a_main_object_seen_has_no_version() {
        let s = show("").replace(
            r#""objects":[{"kind":"code_review","locator":"o/r#7","seen_version":"7"}],"#,
            r#""objects":[],"#,
        );
        let g = card(&s).unwrap();
        let (_, body) = pilot_call(&g, &Action::Go, None);
        assert!(body.contains(r#""seen":{"fingerprint":"fp1"}"#), "{body}");
    }

    #[test]
    fn a_go_plan_is_direct_unless_production_and_production_needs_a_name() {
        assert_eq!(go_plan(&c("")), Go::Direct);
        let prod =
            |s: String| card(&s.replace(r#""scope":"merge""#, r#""scope":"production""#)).unwrap();
        assert_eq!(go_plan(&prod(show(""))), Go::Confirm("prod-eu".into()));
        let nameless = show("").replace(r#""target":"prod-eu","#, "").replace(
            r#""objects":[{"kind":"code_review","locator":"o/r#7","seen_version":"7"}],"#,
            r#""objects":[],"#,
        );
        assert_eq!(go_plan(&prod(nameless)), Go::Unnameable);
    }

    #[test]
    fn extras_join_the_body_as_a_confirmation_and_a_proof_object() {
        let g = c("");
        let (_, body) = pilot_call(&g, &Action::Go, None);
        let out = with_extras(&body, Some("prod-eu"), Some(r#"{"signature":"x"}"#));
        assert!(out.contains(r#""confirm":"prod-eu""#), "{out}");
        assert!(out.contains(r#""proof":{"signature":"x"}"#), "{out}");
        assert_eq!(with_extras(&body, None, None), body);
        assert_eq!(with_extras(&body, None, Some("not json")), body);
    }

    #[test]
    fn done_on_a_plain_item_calls_the_foundation_action() {
        assert_eq!(
            item_done_call("i1"),
            (
                "arbitre.item.done".to_string(),
                r#"{"input":{"id":"i1"}}"#.to_string()
            )
        );
    }
}
