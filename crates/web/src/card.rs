//! The gesture card: a pure function of the `agents.gesture.show` document (ST-36 T-3;
//! RG-ST36-2.1, 2.2, 2.4, 4.7; D-9). Field names are those of the show contract of lane A.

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
pub fn card(_show: &str) -> Result<Card, String> {
    todo!("T-3 RG-ST36-2.1, 2.2")
}

/// `(action name, request body)` for `POST /api/pilot/<name>`; `confirm` and `proof` are added by the page.
pub fn pilot_call(_c: &Card, _a: &Action, _note: Option<&str>) -> (String, String) {
    todo!("T-3 RG-ST36-4.7")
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
