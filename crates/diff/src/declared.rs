//! Declared sources (ST-207 wave 2, `02b_wave2.md` W2-A): what authors wrote, verbatim, with its provenance; no model.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::rc::Rc;

use crate::blocks::run_git_output;
use anvil_core::Value;

use crate::blobs::Blobs;
use crate::checkout::{entry_at, read_at};
use crate::compose::reference_value;
use crate::mechanical::{HASH_EXT, SENSITIVE_NAMES, SLASH_EXT};
use crate::model::{Comparison, Range, Ref, Side};
use crate::reads::ReadError;

/// Newest non-merge commits read; more is the limit `declared_truncated`.
pub const MAX_COMMITS: usize = 50;
/// Byte cap of the commit messages read.
const MAX_LOG: u64 = 4 * 1024 * 1024;

/// Heading phrases of each role (A2).
const PHRASES: [(Role, &str); 4] = [
    (
        Role::Justification,
        "why,rationale,reason,reasons,motivation,justification,problem",
    ),
    (
        Role::Prior,
        "before,prior state,current state,what exists,existing,today,previously",
    ),
    (
        Role::Target,
        "after,target state,target behaviour,acceptance criteria,expected,goal,goals,what changes",
    ),
    (
        Role::Unknown,
        "open question,open questions,unknown,unknowns,hypotheses,assumptions,to confirm",
    ),
];

/// From the source's own heading only (A2); `Unsorted` when it names zero or two roles.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Prior,
    Target,
    Justification,
    Unknown,
    Unsorted,
}

impl Role {
    pub fn as_str(self) -> &'static str {
        match self {
            Role::Prior => "prior",
            Role::Target => "target",
            Role::Justification => "justification",
            Role::Unknown => "unknown",
            Role::Unsorted => "unsorted",
        }
    }
}

/// One verbatim passage (A1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Declared {
    pub id: String,
    pub role: Role,
    /// `commit`, `comment`, `cycle_doc`, `pr_title` or `pr_body`.
    pub source: &'static str,
    pub reference: Ref,
    pub section: Option<String>,
    pub path: Option<String>,
    pub range: Option<Range>,
    pub text: String,
}

impl Declared {
    pub fn to_value(&self) -> Value {
        let s = |x: &str| Value::Str(x.into());
        let mut m = BTreeMap::from([
            ("id".to_string(), s(&self.id)),
            ("role".into(), s(self.role.as_str())),
            ("source".into(), s(self.source)),
            (
                "ref".into(),
                Value::Object(reference_value(&self.reference).into_iter().collect()),
            ),
            ("text".into(), s(&self.text)),
        ]);
        m.extend(self.section.as_deref().map(|x| ("section".into(), s(x))));
        m.extend(self.path.as_deref().map(|x| ("path".into(), s(x))));
        m.extend(self.range.map(|r| {
            let line = |n: u32| Value::Int(n.into());
            let r = BTreeMap::from([
                ("start".to_string(), line(r.start)),
                ("end".to_string(), line(r.end)),
            ]);
            ("range".into(), Value::Object(r))
        }));
        Value::Object(m)
    }
}

/// A passage of a Markdown text: its nearest heading, role, 1-based lines and exact text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Passage {
    pub section: Option<String>,
    pub role: Role,
    pub range: Range,
    pub text: String,
}

/// Role named by a heading, closed word list (A2).
pub fn role_of(heading: &str) -> Role {
    own_role(heading).unwrap_or(Role::Unsorted)
}

/// `None`: names no role, so the parent's applies; `Some(Unsorted)`: a negation, two roles, or one named in passing (A2).
fn own_role(heading: &str) -> Option<Role> {
    let marks = |c: char| c.is_whitespace() || "#*_`>[".contains(c);
    let lower = heading.to_lowercase();
    let mut h = lower.trim_start_matches(marks);
    if let Some(rest) = h
        .trim_start_matches(|c: char| c.is_ascii_digit())
        .strip_prefix('.')
        .filter(|_| h.starts_with(|c: char| c.is_ascii_digit()))
    {
        h = rest;
    }
    let words: Vec<&str> = h
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect();
    let negated = words
        .iter()
        .any(|w| ["non", "not", "no", "never", "without"].contains(w))
        || words.windows(3).any(|w| w == ["out", "of", "scope"]);
    if negated {
        return Some(Role::Unsorted);
    }
    let (mut start, mut named) = (None, Vec::new());
    for (role, list) in PHRASES {
        for phrase in list.split(',') {
            let p: Vec<&str> = phrase.split(' ').collect();
            if words.starts_with(&p) {
                start = Some(role);
            }
            if words.windows(p.len()).any(|w| w == p) {
                named.push(role);
            }
        }
    }
    if named.iter().any(|r| Some(*r) != start) {
        Some(Role::Unsorted)
    } else {
        start
    }
}

/// Level and text of an ATX heading line.
fn heading(line: &str) -> Option<(usize, &str)> {
    let t = line.trim_start_matches(' ');
    let level = t.len() - t.trim_start_matches('#').len();
    let text = t[level..].strip_prefix(' ')?;
    (line.len() - t.len() <= 3 && (1..=6).contains(&level)).then(|| (level, text.trim()))
}

/// Marker character and length of a line opening a fence.
fn fence(line: &str) -> Option<(char, usize)> {
    let t = line.trim_start();
    let mark = t.chars().next().filter(|c| matches!(c, '`' | '~'))?;
    let rest = t.trim_start_matches(mark);
    let len = t.len() - rest.len();
    (len >= 3 && !(mark == '`' && rest.contains('`'))).then_some((mark, len))
}

/// Blank-line paragraphs of `text`; a fenced block is one passage (A2, A3).
pub fn passages(text: &str) -> Vec<Passage> {
    let lines: Vec<&str> = text.lines().collect();
    let blank = |l: &str| l.trim().is_empty();
    let mut out = Vec::new();
    // Open headings: (level, effective role, text).
    let mut open: Vec<(usize, Role, &str)> = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        if blank(lines[i]) {
            i += 1;
            continue;
        }
        if let Some((level, title)) = heading(lines[i]) {
            open.retain(|h| h.0 < level);
            let role =
                own_role(title).unwrap_or_else(|| open.last().map_or(Role::Unsorted, |h| h.1));
            open.push((level, role, title));
            i += 1;
            continue;
        }
        let mut end = i + 1;
        if let Some((mark, len)) = fence(lines[i]) {
            let closes = |l: &str| {
                let t = l.trim();
                t.len() >= len && t.chars().all(|c| c == mark)
            };
            end = match lines[end..].iter().position(|l| closes(l)) {
                Some(n) => end + n + 1,
                None => lines.iter().rposition(|l| !blank(l)).map_or(end, |n| n + 1),
            };
        } else {
            while lines
                .get(end)
                .is_some_and(|l| !blank(l) && heading(l).is_none() && fence(l).is_none())
            {
                end += 1;
            }
        }
        out.push(Passage {
            section: open.last().map(|h| h.2.to_string()),
            role: open.last().map_or(Role::Unsorted, |h| h.1),
            range: Range {
                start: line_no(i),
                end: line_no(end - 1),
            },
            text: lines[i..end].join("\n"),
        });
        i = end;
    }
    out
}

/// 1-based line number of index `i`.
fn line_no(i: usize) -> u32 {
    u32::try_from(i + 1).unwrap_or(u32::MAX)
}

/// What `collect` returns: items in the order commits, comments, cycle documents, and the limits `(code, text)`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Sources {
    pub items: Vec<Declared>,
    pub limits: Vec<(String, String)>,
}

/// Local sources of `c` (A4 to A7), read from git objects only; never fetches.
pub fn collect(root: &Path, c: &Comparison) -> Sources {
    let mut out = Sources::default();
    commits(root, c, &mut out);
    let blobs = Blobs::new(root);
    comments(&blobs, c, &mut out);
    cycle_docs(&blobs, c, &mut out);
    out.limit(
        "pr_body_unavailable",
        "the pull request body is not stored locally",
    );
    out
}

impl Sources {
    fn limit(&mut self, code: &str, text: impl Into<String>) {
        self.limits.push((code.into(), text.into()));
    }

    fn unreadable(&mut self, what: impl Into<String>) {
        self.limit("declared_unreadable", what);
    }
}

fn git_bytes(root: &Path, args: &[&str]) -> Option<Vec<u8>> {
    let out = run_git_output(root, args, MAX_LOG).ok()?;
    out.status.success().then_some(out.stdout)
}

fn commits(root: &Path, c: &Comparison, out: &mut Sources) {
    let range = format!("{}..{}", c.base.resolved, c.head);
    let count = git_bytes(
        root,
        &[
            "--no-replace-objects",
            "rev-list",
            "--count",
            "--no-merges",
            &range,
            "--",
        ],
    )
    .and_then(|t| String::from_utf8(t).ok()?.trim().parse::<usize>().ok());
    let newest = format!("--max-count={MAX_COMMITS}");
    let log = git_bytes(
        root,
        &[
            "--no-replace-objects",
            "log",
            "--no-merges",
            "--reverse",
            "--no-show-signature",
            "--encoding=UTF-8",
            &newest,
            "-z",
            "--format=%H%x00%B",
            &range,
            "--",
        ],
    );
    let (Some(count), Some(log)) = (count, log) else {
        out.unreadable(format!("commits {range}"));
        return;
    };
    if count > MAX_COMMITS {
        out.limit(
            "declared_truncated",
            format!("{MAX_COMMITS} of {count} commits read"),
        );
    }
    let fields: Vec<&[u8]> = log.split(|b| *b == 0).collect();
    for [sha, message] in fields.as_chunks::<2>().0 {
        let sha = String::from_utf8_lossy(sha);
        match std::str::from_utf8(message) {
            Ok(message) => commit_items(&sha, message, out),
            Err(_) => out.unreadable(format!("commit {}", short(&sha))),
        }
    }
}

fn short(sha: &str) -> &str {
    sha.get(..12).unwrap_or(sha)
}

fn commit_items(sha: &str, message: &str, out: &mut Sources) {
    let mut lines = message
        .lines()
        .filter(|l| !is_trailer(l))
        .skip_while(|l| l.trim().is_empty());
    let subject: Vec<&str> = lines
        .by_ref()
        .take_while(|l| !l.trim().is_empty())
        .collect();
    let body: Vec<&str> = lines.collect();
    let subject = (!subject.is_empty()).then(|| (None, subject.join("\n")));
    let body = passages(&body.join("\n"))
        .into_iter()
        .map(|p| (p.section, p.text));
    for (n, (section, text)) in subject.into_iter().chain(body).enumerate() {
        out.items.push(Declared {
            id: format!("s-commit-{}-{}", short(sha), n + 1),
            role: Role::Unsorted,
            source: "commit",
            reference: Ref {
                ty: "git_commit".into(),
                id: sha.into(),
                revision: sha.into(),
            },
            section,
            path: None,
            range: None,
            text,
        });
    }
}

/// A `...-by:` trailer line with an address (A4).
fn is_trailer(line: &str) -> bool {
    // Quote and list markers before the key do not hide it.
    let line = line.trim_start_matches(|c: char| !c.is_alphanumeric());
    line.split_once(':').is_some_and(|(key, who)| {
        !key.contains(char::is_whitespace)
            && key.to_ascii_lowercase().ends_with("-by")
            && who.contains('@')
    })
}

/// The text of `path` at the head; what the shared reader has no text for is read alone, to know why.
fn head_text(blobs: &Blobs, c: &Comparison, path: &str) -> Result<Rc<str>, ReadError> {
    if let Some(text) = blobs.text(&c.head, path) {
        return Ok(text);
    }
    let bytes = read_at(blobs.root(), &entry_at(blobs.root(), &c.head, path)?)?;
    let text = String::from_utf8(bytes).map_err(|_| ReadError::Git("not UTF-8".into()))?;
    Ok(text.into())
}

fn blob_item(
    c: &Comparison,
    (kind, source): (&str, &'static str),
    path: &str,
    p: Passage,
) -> Declared {
    Declared {
        id: format!("s-{kind}-{path}-{}", p.range.start),
        role: p.role,
        source,
        reference: Ref {
            ty: "git_blob".into(),
            id: path.into(),
            revision: c.head.clone(),
        },
        section: p.section,
        path: Some(path.into()),
        range: Some(p.range),
        text: p.text,
    }
}

/// A comment line without indentation, marker and one space.
fn unmarked<'a>(line: &'a str, prefix: &str) -> &'a str {
    let t = line.trim_start();
    let marker = ["///", "//!", prefix]
        .into_iter()
        .find(|m| m.starts_with(prefix) && t.starts_with(m));
    let t = marker.and_then(|m| t.strip_prefix(m)).unwrap_or(t);
    t.strip_prefix(' ').unwrap_or(t)
}

/// Every full-line comment run of the head holding an added line, one read per file (A5).
fn comments(blobs: &Blobs, c: &Comparison, out: &mut Sources) {
    let mut files: Vec<(&str, BTreeSet<u32>)> = Vec::new();
    for b in &c.blocks {
        let new = b.fragments.iter().filter(|f| f.side == Side::New);
        let new = new.map(|f| f.line);
        match files.iter_mut().find(|f| f.0 == b.path) {
            Some(f) => f.1.extend(new),
            None => files.push((&b.path, new.collect())),
        }
    }
    for (path, new) in files {
        file_comments(blobs, c, path, &new, out);
    }
}

fn file_comments(
    blobs: &Blobs,
    c: &Comparison,
    path: &str,
    new: &BTreeSet<u32>,
    out: &mut Sources,
) {
    let name = path.rsplit('/').next().unwrap_or(path);
    let ext = name.rsplit_once('.').map_or("", |(_, e)| e);
    let prefix = if SLASH_EXT.contains(&ext) {
        "//"
    } else if HASH_EXT.contains(&ext) || SENSITIVE_NAMES.contains(&name) {
        "#"
    } else {
        return;
    };
    if new.is_empty() {
        return;
    }
    let Ok(text) = head_text(blobs, c, path) else {
        out.unreadable(format!("{path} at {}", c.head));
        return;
    };
    let lines: Vec<&str> = text.lines().collect();
    let comment = |i: usize| {
        lines
            .get(i)
            .is_some_and(|l| l.trim_start().starts_with(prefix))
    };
    // Index after the last published run.
    let mut done = 0;
    for &n in new {
        let Some(at) = (n as usize).checked_sub(1) else {
            continue;
        };
        if at < done || !comment(at) {
            continue;
        }
        let (mut start, mut end) = (at, at + 1);
        while start > done && comment(start - 1) {
            start -= 1;
        }
        while comment(end) {
            end += 1;
        }
        done = end;
        let run = lines.get(start..end).unwrap_or_default();
        let text: Vec<&str> = run.iter().map(|l| unmarked(l, prefix)).collect();
        let p = Passage {
            section: None,
            role: Role::Unsorted,
            range: Range {
                start: line_no(start),
                end: line_no(end - 1),
            },
            text: text.join("\n"),
        };
        out.items
            .push(blob_item(c, ("comment", "comment"), path, p));
    }
}

/// The role-bearing passages of the story sheets the change touches (A6).
fn cycle_docs(blobs: &Blobs, c: &Comparison, out: &mut Sources) {
    let stories: BTreeSet<&str> = c
        .blocks
        .iter()
        .filter_map(|b| b.path.strip_prefix(".ctdd/stories/")?.split_once('/'))
        .map(|(id, _)| id)
        .collect();
    for id in stories {
        let path = format!(".ctdd/stories/{id}/01_story.md");
        match head_text(blobs, c, &path) {
            Ok(text) => out.items.extend(
                passages(&text)
                    .into_iter()
                    .filter(|p| p.role != Role::Unsorted)
                    .map(|p| blob_item(c, ("doc", "cycle_doc"), &path, p)),
            ),
            // A story without a sheet has nothing to read.
            Err(ReadError::PathAbsent) => {}
            Err(_) => out.unreadable(format!("{path} at {}", c.head)),
        }
    }
}
