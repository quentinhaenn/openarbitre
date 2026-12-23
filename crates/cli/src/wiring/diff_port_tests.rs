//! ST-244: what the agents module reads and writes in Review, on the real records.

use anvil_agents::delivery::Asked;

use super::interpret_tests::{fixture, list, obj, s, txt};
use crate::modules::review_port::{Answering, Body, Reviews, StoreReviews};

const PR: &str = "o/r#7";

#[test]
fn a_question_of_the_pilot_and_the_answer_of_a_session_meet_in_one_record() {
    let fx = fixture("port");
    fx.explained(&fx.h1, &[("d-five", &[5])]);
    let port = StoreReviews::at(fx.dir.join("s.db"));
    assert_eq!(port.prs().unwrap(), [PR], "a report is enough to be known");
    let revision = txt(&fx.row("d-five"), "review_revision");
    let on = [("decision", s("d-five")), ("review_revision", s(&revision))];
    let id = txt(&fx.ask(&on).unwrap(), "request");
    let of = port.of("O/R#7").unwrap();
    let [
        Asked {
            question,
            about,
            files,
            ..
        },
    ] = &of.asked[..]
    else {
        panic!("{:?}", of.asked)
    };
    assert_eq!(question, "Why this value?");
    assert!(about.contains("d-five"));
    assert_eq!(files, &["src/a.txt"]);
    assert_eq!(of.revisions.get("d-five"), Some(&revision));
    assert_eq!(of.rejections, Ok((vec![], None)));
    let say = |event: &str| {
        port.answer(&Answering {
            pr: PR,
            request: &id,
            event,
            responder: "session:s-1",
            body: Body::Text("Because of the limit.".into()),
        })
    };
    let first = say("e-1").unwrap();
    assert!(!first.already && first.applicable);
    assert!(say("e-1").unwrap().already);
    let all = fx
        .call("diff.reviews", obj(&[("pr", s(PR))]), None)
        .unwrap();
    let request = &list(&all, "requests")[0];
    assert_eq!(
        txt(&list(request, "answers")[0], "responder"),
        "session:s-1"
    );
    let of = port.of(PR).unwrap();
    assert!(of.asked.is_empty() && of.known.contains(&id));
    assert!(
        of.replies.is_empty(),
        "only the pilot's answers are sent back"
    );
    let none = port.answer(&Answering {
        pr: PR,
        request: "q-none",
        event: "e-2",
        responder: "session:s-1",
        body: Body::Text("x".into()),
    });
    let none = none.err().map(|e| e.id().to_string());
    assert_eq!(none.as_deref(), Some("request_not_found"));
    fx.answer(PR, &id, "p-1").unwrap();
    let replies = port.of(PR).unwrap().replies;
    assert_eq!(replies.len(), 1);
    assert_eq!(replies[0].request, id);
    assert_eq!(replies[0].text, "Because of the limit.");
}

#[test]
fn a_refusal_is_read_with_its_time_and_a_damaged_record_is_unknown() {
    let fx = fixture("port-refusal");
    fx.explained(&fx.h1, &[("d-five", &[5])]);
    let port = StoreReviews::at(fx.dir.join("s.db"));
    fx.judge("d-five", "rejected", Some("no")).unwrap();
    let (ids, since) = port.of(PR).unwrap().rejections.unwrap();
    assert_eq!(ids, ["d-five"]);
    assert!(since.is_some());
    // a new head, then one that cannot be analysed: still owed
    fx.explained(&fx.h2, &[("d-five", &[5])]);
    assert_eq!(port.of(PR).unwrap().rejections.unwrap().0, ["d-five"]);
    let head = fx.too_large();
    fx.move_to(&head);
    fx.report(&head);
    assert_eq!(port.of(PR).unwrap().rejections.unwrap().0, ["d-five"]);
    fx.write("review-log", &format!("{PR}/x/1"), "body", "{nope");
    assert!(port.of(PR).unwrap().rejections.is_err());
}
