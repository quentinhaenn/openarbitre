//! ST-244: which question of the pilot reaches which session, once
//! (`.ctdd/stories/ST-223/04b_remaining.md`).

use std::collections::BTreeSet;

use crate::key::{id, strip_control};
use crate::wake::{PushKind, push_text};

/// Room a quoted text gets in a push, so the head of the message is never cut.
const QUOTE_ROOM: usize = 900;
/// Questions a launch message lists.
const NOTE_QUESTIONS: usize = 20;

/// An open question on a pull request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Asked {
    pub pr: String,
    pub id: String,
    pub question: String,
    /// What it is about: the decision or the lines.
    pub about: String,
    pub files: Vec<String>,
    pub at: u64,
}

/// An answer of the pilot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reply {
    pub pr: String,
    pub request: String,
    pub event: String,
    pub text: String,
}

/// The session holding the current attempt of a work item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Holder {
    pub session: String,
    pub attempt: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Route {
    Item {
        project: String,
        name: String,
        holder: Option<Holder>,
    },
    /// No work item, or more than one.
    Unrouted,
}

/// A live work item as the search of its pull request sees it (ST-245 rules 1, 2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Branches {
    pub key: String,
    /// `owner/repo` of its repository; `None` when unreadable.
    pub origin: Option<String>,
    /// The branches of the sessions that count.
    pub branches: BTreeSet<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Owner {
    Nobody,
    Item(String),
    Ambiguous,
}

/// The items a pull request from `branch` of `repo` may belong to; an unread repository counts.
pub fn concerned<'a>(
    items: &'a [Branches],
    repo: &'a str,
    branch: &'a str,
) -> impl Iterator<Item = &'a Branches> {
    items.iter().filter(move |i| {
        let here = i.origin.as_deref();
        i.branches.contains(branch) && here.is_none_or(|o| o.eq_ignore_ascii_case(repo))
    })
}

/// Whose pull request from `branch` of `repo` is.
pub fn owner(items: &[Branches], repo: &str, branch: &str) -> Owner {
    let mut mine = concerned(items, repo, branch);
    match (mine.next(), mine.next()) {
        (None, _) => Owner::Nobody,
        (Some(i), None) if i.origin.is_some() => Owner::Item(i.key.clone()),
        _ => Owner::Ambiguous,
    }
}

/// A push already stored.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sent {
    pub key: String,
    pub origin: String,
    pub kind: String,
    pub session: String,
    pub state: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Push {
    pub key: String,
    pub kind: &'static str,
    pub pr: String,
    pub request: String,
    pub project: String,
    pub name: String,
    pub session: String,
    pub attempt: u32,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step {
    Push(Push),
    /// The key of a pending push to mark `skipped`.
    Skip(String),
}

/// The origin of the pushes about one question.
pub fn origin(pr: &str, request: &str) -> String {
    format!("request:{pr}/{request}")
}

/// `text` on one line of plain characters, at most `max` of them.
pub fn cut(text: &str, max: usize) -> String {
    let text = strip_control(text);
    if text.chars().count() <= max {
        return text;
    }
    let kept: String = text.chars().take(max).collect();
    format!("{kept} [cut]")
}

fn push(
    (kind, pr, request, event): (&'static str, &str, &str, &str),
    (project, name, holder): (String, String, Holder),
    head: &str,
    quoted: &str,
) -> Push {
    let key = [kind, pr, request, &holder.session, event].join("\0");
    let key = id("push-", &key);
    let room = QUOTE_ROOM.saturating_sub(head.chars().count() + " [cut]".len());
    let body = format!("{head} {}", cut(quoted, room));
    let text = push_text(&PushKind::Pilot { text: &body }, &key);
    Push {
        key,
        kind,
        pr: pr.into(),
        request: request.into(),
        project,
        name,
        session: holder.session,
        attempt: holder.attempt,
        text,
    }
}

fn holding(route: Route) -> Option<(String, String, Holder)> {
    match route {
        Route::Item {
            project,
            name,
            holder: Some(holder),
        } => Some((project, name, holder)),
        _ => None,
    }
}

/// What to push and what to withdraw. `told`: `(pr, request, session)` given the question.
pub fn plan(
    open: &[Asked],
    replies: &[Reply],
    route: &dyn Fn(&str) -> Route,
    sent: &[Sent],
    told: &BTreeSet<(String, String, String)>,
) -> Vec<Step> {
    let knows = |pr: &str, request: &str, session: &str| {
        told.contains(&(pr.into(), request.into(), session.into()))
    };
    let mut out = Vec::new();
    for q in open {
        let Some(to) = holding(route(&q.pr)) else {
            continue;
        };
        let session = &to.2.session;
        let origin = origin(&q.pr, &q.id);
        let had = |s: &Sent| {
            s.state != "skipped"
                && s.kind == "request"
                && s.origin == origin
                && &s.session == session
        };
        if knows(&q.pr, &q.id, session) || sent.iter().any(had) {
            continue;
        }
        let head = format!(
            "question {} of the pilot on {} ({}). Answer with agents.request.answer \
             {{request: \"{}\", event, text or head}}. Question:",
            q.id,
            q.pr,
            cut(&q.about, 200),
            q.id
        );
        out.push(Step::Push(push(
            ("request", &q.pr, &q.id, ""),
            to,
            &head,
            &q.question,
        )));
    }
    for r in replies {
        let Some(to) = holding(route(&r.pr)) else {
            continue;
        };
        if !knows(&r.pr, &r.request, &to.2.session) {
            continue;
        }
        let head = format!("the pilot answered question {} on {}:", r.request, r.pr);
        let next = push(("answer", &r.pr, &r.request, &r.event), to, &head, &r.text);
        if !sent
            .iter()
            .any(|s| s.key == next.key && s.state != "skipped")
        {
            out.push(Step::Push(next));
        }
    }
    for s in sent.iter().filter(|s| s.state == "pending") {
        let Some((pr, request)) = s
            .origin
            .strip_prefix("request:")
            .and_then(|o| o.rsplit_once('/'))
        else {
            continue;
        };
        let closed = s.kind == "request" && !open.iter().any(|q| q.pr == pr && q.id == request);
        let moved = holding(route(pr)).is_none_or(|to| to.2.session != s.session);
        if closed || moved {
            out.push(Step::Skip(s.key.clone()));
        }
    }
    out
}

/// Whether the push of an open question failed or is uncertain.
pub fn failed(open: &[Asked], sent: &[Sent]) -> bool {
    sent.iter()
        .filter(|s| matches!(s.state.as_str(), "failed" | "unconfirmed"))
        .any(|s| open.iter().any(|q| s.origin == origin(&q.pr, &q.id)))
}

/// The open questions as a launch message carries them.
pub fn launch_note(open: &[Asked]) -> String {
    if open.is_empty() {
        return String::new();
    }
    let mut out = String::from(
        "Open questions of the pilot. Answer each with agents.request.answer \
         {request, event, text or head}.\n",
    );
    for q in open.iter().take(NOTE_QUESTIONS) {
        out += &format!(
            "- {} on {} ({}; files: {}): {}\n",
            q.id,
            q.pr,
            cut(&q.about, 200),
            cut(&q.files.join(", "), 400),
            strip_control(&q.question)
        );
    }
    let more = open.len().saturating_sub(NOTE_QUESTIONS);
    if more > 0 {
        out += &format!("{more} more not listed.\n");
    }
    out
}
