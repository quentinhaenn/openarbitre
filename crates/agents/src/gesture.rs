//! Rules of a gesture deposit, pure (ST-33 RG-ST33-1.3, 3.1 to 3.5, 4.1, 4.2, 5.1, 5.3, 6.1).
//!
//! `check` applies the rules that need no I/O, in the fixed order title, form, scope,
//! objects, category, copy path; the first failure wins. `Gesture::seal` then applies
//! the facts read from the copy.

use anvil_core::{ItemType, Recipient, Value, decode, encode};

use crate::key::{canonical, invisible, rel_dir, strip_control, text, texts};
use crate::refusal::*;
use crate::settings::Settings;

pub const COMMAND_MAX: usize = 4096;
pub const TITLE_MIN_LETTERS: usize = 3;
pub const TITLE_TOKEN_MAX: usize = 20;
pub const OTHER_LOCATOR_MAX: usize = 200;
pub const SCOPES: [&str; 4] = ["draft", "preprod", "merge", "production"];
pub const CATEGORIES: [&str; 5] = ["console", "strong_auth", "secret", "approval", "decision"];
const BY_HAND_CATEGORIES: [&str; 4] = ["console", "strong_auth", "secret", "approval"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Form {
    Authorize,
    ByHand,
    Decision,
}

impl Form {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Authorize => "authorize",
            Self::ByHand => "by_hand",
            Self::Decision => "decision",
        }
    }

    /// `pending_decision ⇔ decision` (RG-ST33-1.1).
    pub fn item_type(self) -> ItemType {
        match self {
            Self::Decision => ItemType::PendingDecision,
            _ => ItemType::Gesture,
        }
    }
}

/// What the caller gave; empty text = absent. Fields of other forms stay empty.
#[derive(Debug, Clone)]
pub struct Deposit {
    pub form: Form,
    pub title: String,
    pub tool: String,
    pub chantier: String,
    pub repo: String,
    pub copy: String,
    pub dir: String,
    pub revision: String,
    pub recipient: Recipient,
    pub category: String,
    pub command: String,
    pub scope: String,
    pub target: String,
    pub objects: Vec<String>,
    pub steps: Vec<String>,
    pub address: String,
    pub question: String,
    pub options: Vec<String>,
}

impl Deposit {
    pub fn new(form: Form) -> Self {
        Self {
            form,
            title: String::new(),
            tool: String::new(),
            chantier: String::new(),
            repo: String::new(),
            copy: String::new(),
            dir: ".".into(),
            revision: String::new(),
            recipient: Recipient::Pilot,
            category: String::new(),
            command: String::new(),
            scope: String::new(),
            target: String::new(),
            objects: Vec::new(),
            steps: Vec::new(),
            address: String::new(),
            question: String::new(),
            options: Vec::new(),
        }
    }

    /// Canonical text of every input, control characters stripped: always computable, even
    /// when a field is malformed (key of a refusal record, RG-ST33-1.6). `unblocks` joins it.
    pub fn raw_key(&self, unblocks: &[String]) -> String {
        let s = |v: &str| text(&strip_control(v));
        let l = |v: &[String]| Value::List(v.iter().map(|x| s(x)).collect());
        canonical(vec![
            ("form", text(self.form.as_str())),
            ("title", s(&self.title)),
            ("tool", s(&self.tool)),
            ("chantier", s(&self.chantier)),
            ("repo", s(&self.repo)),
            ("copy", s(&self.copy)),
            ("dir", s(&self.dir)),
            ("revision", s(&self.revision)),
            ("recipient", text(self.recipient.as_str())),
            ("category", s(&self.category)),
            ("command", s(&self.command)),
            ("scope", s(&self.scope)),
            ("target", s(&self.target)),
            ("objects", l(&self.objects)),
            ("steps", l(&self.steps)),
            ("address", s(&self.address)),
            ("question", s(&self.question)),
            ("options", l(&self.options)),
            ("unblocks", l(unblocks)),
        ])
    }
}

/// `kind:locator@version`; `version` may be empty.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Object {
    pub kind: String,
    pub locator: String,
    pub version: String,
}

impl Object {
    pub fn to_text(&self) -> String {
        match self.version.as_str() {
            "" => format!("{}:{}", self.kind, self.locator),
            v => format!("{}:{}@{v}", self.kind, self.locator),
        }
    }
}

/// The work item a gesture comes from.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum WorkItem {
    /// It names none and nothing ties it to one.
    #[default]
    None,
    /// Its record key, with its project (`p-<hash>/<name>`).
    Key(String),
    /// It has one that no project can be found for.
    Unresolved,
}

/// Where a gesture comes from, sealed by its go: a go holds for this origin only.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Origin {
    pub item: WorkItem,
    /// The project that owns its repository, empty when none does.
    pub project: String,
}

impl Origin {
    fn sealed(&self) -> [String; 2] {
        let item = match &self.item {
            WorkItem::None => "",
            WorkItem::Key(k) => k,
            WorkItem::Unresolved => "?",
        };
        [item.into(), self.project.clone()]
    }

    /// `fingerprint` was sealed for this origin; one sealed before origins were holds for none.
    pub fn holds(&self, fingerprint: &str) -> bool {
        let own = self.sealed().map(Value::Str);
        matches!(decode(fingerprint), Some(Value::List(l)) if l.len() == 10 && l[7..9] == own)
    }
}

/// A deposit that passed the rules. `revision` and `fingerprint` are set by `seal`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Gesture {
    pub form: Form,
    pub title: String,
    pub tool: String,
    pub chantier: String,
    pub repo: String,
    pub copy: String,
    pub rel_dir: String,
    pub revision: String,
    pub recipient: Recipient,
    pub category: String,
    pub command: String,
    pub scope: String,
    pub target: String,
    pub objects: Vec<Object>,
    pub steps: Vec<String>,
    pub address: String,
    pub address_dropped: String,
    pub question: String,
    pub options: Vec<(String, String)>,
    pub fingerprint: String,
    /// Set by the wiring.
    pub origin: Origin,
}

/// What the copy says (RG-ST33-5.1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CopyFacts {
    Absent,
    Present { head: String, tracked_clean: bool },
}

fn refuse<T>(id: &'static str, field: &str, reason: impl Into<String>) -> Result<T, Refusal> {
    Err(Refusal::new(id, field, reason))
}

/// RG-ST33-1.3.
fn plain_title(raw: &str) -> Result<String, Refusal> {
    let title = strip_control(raw).trim().to_string();
    let letters = title.chars().filter(|c| c.is_alphabetic()).count();
    let one_token =
        !title.contains(char::is_whitespace) && title.chars().count() >= TITLE_TOKEN_MAX;
    if letters < TITLE_MIN_LETTERS || one_token {
        return refuse(
            TITLE_UNCLEAR,
            "title",
            "reduced to an identifier; say what it is (e.g. \"merge PR #33 of repo X\")",
        );
    }
    Ok(title)
}

fn clean_line(raw: &str) -> String {
    strip_control(raw).trim().to_string()
}

/// A command keeps `\n`, `\t` and `\r\n`; any other control or invisible character refuses.
fn command_chars_ok(c: &str) -> bool {
    let mut it = c.chars().peekable();
    while let Some(ch) = it.next() {
        let ok = match ch {
            '\n' | '\t' => true,
            '\r' => it.peek() == Some(&'\n'),
            c => !c.is_control() && !invisible(c),
        };
        if !ok {
            return false;
        }
    }
    true
}

/// Lexical path, `..` resolved; `None` if it climbs above the root.
fn normalize(path: &str) -> Option<Vec<&str>> {
    let mut parts = Vec::new();
    for p in path.split('/') {
        match p {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            p => parts.push(p),
        }
    }
    Some(parts)
}

/// RG-ST33-3.1: an explicit executable path must stay under the copy.
fn executable_ok(command: &str, copy: &str) -> bool {
    let word = command.split_whitespace().next().unwrap_or_default();
    if word.starts_with('~') {
        return false;
    }
    if !word.contains('/') {
        return true;
    }
    let joined = if word.starts_with('/') {
        word.to_string()
    } else {
        format!("{copy}/{word}")
    };
    match (normalize(&joined), normalize(copy)) {
        (Some(p), Some(c)) => p.starts_with(&c),
        _ => false,
    }
}

fn authorize_form(command: &str, copy: &str) -> Result<(), Refusal> {
    if command.trim().is_empty() {
        return refuse(FORM_INVALID, "command", "empty");
    }
    if command.chars().count() > COMMAND_MAX {
        return refuse(
            FORM_INVALID,
            "command",
            format!("over {COMMAND_MAX} characters"),
        );
    }
    if !command_chars_ok(command) {
        return refuse(
            FORM_INVALID,
            "command",
            "control or invisible character (only newline and tab are allowed)",
        );
    }
    if !executable_ok(command, copy) {
        return refuse(FORM_INVALID, "command", "executable path outside the copy");
    }
    Ok(())
}

/// A merge gesture that carries a command (ST-208 N-a): refused at deposit, go and run.
pub fn merge_with_command() -> Refusal {
    Refusal::new(
        MERGE_NOT_PINNED,
        "command",
        "a merge names its pull request and carries no command: deposit it again without one",
    )
}

fn by_hand_form(
    raw_steps: &[String],
    raw_address: &str,
) -> Result<(Vec<String>, String, String), Refusal> {
    let steps: Vec<String> = raw_steps.iter().map(|s| clean_line(s)).collect();
    if !(2..=4).contains(&steps.len()) || steps.iter().any(String::is_empty) {
        return refuse(FORM_INVALID, "steps", "2 to 4 steps, none empty");
    }
    Ok(match address(raw_address) {
        Ok(a) => (steps, a, String::new()),
        Err(why) => (steps, String::new(), why),
    })
}

/// RG-ST33-3.2: `https`, a domain name, no user info, port 443 only.
fn address(a: &str) -> Result<String, String> {
    if a.is_empty() {
        return Err("absent".into());
    }
    if a.chars()
        .any(|c| c.is_control() || c.is_whitespace() || invisible(c))
    {
        return Err("control character or space".into());
    }
    let Some(rest) = a.strip_prefix("https://") else {
        return Err("not https".into());
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    if authority.contains('@') {
        return Err("user info".into());
    }
    let host = match authority.rsplit_once(':') {
        Some((h, "443")) => h,
        Some(_) => return Err("port".into()),
        None => authority,
    };
    let labels: Vec<&str> = host.split('.').collect();
    let label_ok =
        |l: &&str| !l.is_empty() && l.chars().all(|c| c.is_ascii_alphanumeric() || c == '-');
    let numeric_tld = labels
        .last()
        .is_some_and(|l| !l.chars().any(|c| c.is_ascii_alphabetic()));
    if labels.len() < 2 || !labels.iter().all(label_ok) {
        return Err("not a domain name".into());
    }
    if numeric_tld {
        return Err("an IP address".into());
    }
    Ok(a.into())
}

/// RG-ST33-3.3: `letter=text`, at least two, consecutive from `a`; returned sorted.
pub fn decision_form(
    question: &str,
    raw: &[String],
) -> Result<(String, Vec<(String, String)>), Refusal> {
    let q = clean_line(question);
    if q.is_empty() {
        return refuse(FORM_INVALID, "question", "empty");
    }
    let mut options = Vec::new();
    for o in raw {
        let Some((k, v)) = o.split_once('=') else {
            return refuse(FORM_INVALID, "options", format!("{o:?} is not letter=text"));
        };
        let (k, v) = (k.trim(), clean_line(v));
        let mut cs = k.chars();
        let single = matches!((cs.next(), cs.next()), (Some(c), None) if c.is_ascii_lowercase());
        if !single || v.is_empty() {
            return refuse(
                FORM_INVALID,
                "options",
                format!("{o:?}: a lowercase letter and a text"),
            );
        }
        options.push((k.to_string(), v));
    }
    options.sort();
    let consecutive = options
        .iter()
        .enumerate()
        .all(|(i, (k, _))| k.as_bytes()[0] == b'a' + i as u8);
    if options.len() < 2 || !consecutive {
        return refuse(
            FORM_INVALID,
            "options",
            "at least 2 options, letters distinct and consecutive from a",
        );
    }
    Ok((q, options))
}

/// True when `target` or a whitespace-delimited token of `command` matches `critical_targets`.
pub fn is_critical(settings: &Settings, target: &str, command: &str) -> bool {
    let word = |t: &String| {
        command
            .split_whitespace()
            .any(|w| w.trim_matches(|c: char| !c.is_alphanumeric() && c != '-' && c != '_') == t)
    };
    settings
        .critical_targets
        .iter()
        .any(|t| t == target || word(t))
}

/// RG-ST33-3.1 scope and target rules; returns `(scope, target)`.
fn scope_rules(d: &Deposit, command: &str, s: &Settings) -> Result<(String, String), Refusal> {
    let scope = if d.scope.is_empty() {
        "production"
    } else {
        d.scope.as_str()
    };
    if !SCOPES.contains(&scope) {
        return refuse(
            SCOPE_INVALID,
            "scope",
            format!("unknown {scope:?}; one of draft, preprod, merge, production"),
        );
    }
    let target = if d.target.is_empty() {
        "repo"
    } else {
        d.target.as_str()
    };
    if is_critical(s, target, command) && scope != "production" {
        return refuse(SCOPE_INVALID, "scope", "critical target needs production");
    }
    let main_kind = d
        .objects
        .first()
        .and_then(|o| o.split_once(':'))
        .map(|(k, _)| k);
    if scope == "merge" && main_kind.is_some_and(|k| k != "code_review") {
        return refuse(
            SCOPE_INVALID,
            "scope",
            "merge needs a code review as first object",
        );
    }
    Ok((scope.into(), target.into()))
}

fn positive(n: &str) -> bool {
    !n.starts_with('0') && !n.is_empty() && n.chars().all(|c| c.is_ascii_digit())
}

fn name_ok(s: &str) -> bool {
    !s.is_empty() && !s.contains(['/', '#']) && !s.contains(char::is_whitespace)
}

/// Parses stored `kind:locator[@version]` text back into an `Object`.
pub fn parse_object(raw: &str) -> Option<Object> {
    object(raw).ok()
}

/// RG-ST33-3.5: `kind:locator[@version]`.
fn object(raw: &str) -> Result<Object, Refusal> {
    let bad = |why: String| refuse(OBJECT_INVALID, "object", why);
    let Some((kind, rest)) = raw.split_once(':') else {
        return bad(format!("{raw:?}: expected kind:locator"));
    };
    let (locator, version) = rest.rsplit_once('@').unwrap_or((rest, ""));
    let ok = match kind {
        "code_review" => locator.split_once('#').is_some_and(|(r, n)| {
            r.split_once('/')
                .is_some_and(|(o, p)| name_ok(o) && name_ok(p))
                && positive(n)
        }),
        "ci_run" => matches!(locator.split('/').collect::<Vec<_>>()[..],
            [o, p, "runs", n] if name_ok(o) && name_ok(p) && positive(n)),
        "other" => {
            !locator.is_empty()
                && locator.chars().count() <= OTHER_LOCATOR_MAX
                && !locator.chars().any(|c| c.is_control() || invisible(c))
        }
        _ => {
            return bad(format!(
                "unknown kind {kind:?}; one of code_review, ci_run, other"
            ));
        }
    };
    if !ok || version.chars().any(|c| c.is_control() || invisible(c)) {
        return bad(format!("malformed locator for {kind}"));
    }
    Ok(Object {
        kind: kind.into(),
        locator: locator.into(),
        version: version.into(),
    })
}

fn objects(d: &Deposit, scope: &str) -> Result<Vec<Object>, Refusal> {
    let objects = d
        .objects
        .iter()
        .map(|o| object(o))
        .collect::<Result<Vec<_>, _>>()?;
    if objects.is_empty() && matches!(scope, "merge" | "production") {
        return refuse(OBJECT_INVALID, "object", format!("required for {scope}"));
    }
    Ok(objects)
}

/// RG-ST33-4.1, 4.2.
fn category(d: &Deposit) -> Result<String, Refusal> {
    let bad = |why: &str| refuse(CATEGORY_INVALID, "category", why.to_string());
    if d.recipient == Recipient::Agent {
        return if d.category.is_empty() {
            Ok(String::new())
        } else {
            bad("an agent-addressed gesture carries no category")
        };
    }
    let given = match (d.category.as_str(), d.form) {
        ("", Form::Authorize) => "approval",
        ("", Form::Decision) => "decision",
        (c, _) => c,
    };
    if given.is_empty() {
        return bad("missing, one of console, strong_auth, secret, approval; returned to an agent");
    }
    if !CATEGORIES.contains(&given) {
        return bad(&format!(
            "{given:?} is not one of {}",
            CATEGORIES.join(", ")
        ));
    }
    let agrees = match d.form {
        Form::Authorize => given == "approval",
        Form::Decision => given == "decision",
        Form::ByHand => BY_HAND_CATEGORIES.contains(&given),
    };
    if !agrees {
        return bad(&format!("{} cannot be {given}", d.form.as_str()));
    }
    Ok(given.into())
}

/// The rules that need no I/O; `settings` are the pilot's.
pub fn check(d: &Deposit, settings: &Settings) -> Result<Gesture, Refusal> {
    let title = plain_title(&d.title)?;
    let (tool, repo, chantier) = (
        clean_line(&d.tool),
        clean_line(&d.repo),
        clean_line(&d.chantier),
    );
    if tool.is_empty() || repo.is_empty() {
        return refuse(
            FORM_INVALID,
            if tool.is_empty() { "tool" } else { "repo" },
            "empty",
        );
    }
    let mut g = Gesture {
        form: d.form,
        title,
        tool,
        chantier,
        repo,
        copy: d.copy.clone(),
        rel_dir: String::new(),
        revision: d.revision.clone(),
        recipient: d.recipient,
        category: String::new(),
        command: String::new(),
        scope: String::new(),
        target: String::new(),
        objects: Vec::new(),
        steps: Vec::new(),
        address: String::new(),
        address_dropped: String::new(),
        question: String::new(),
        options: Vec::new(),
        fingerprint: String::new(),
        origin: Origin::default(),
    };
    match d.form {
        Form::Authorize => {
            if d.scope != "merge" {
                authorize_form(&d.command, &d.copy)?;
                g.command = d.command.clone();
            } else if !d.command.is_empty() {
                return Err(merge_with_command());
            }
            (g.scope, g.target) = scope_rules(d, &d.command, settings)?;
            g.objects = objects(d, &g.scope)?;
        }
        Form::ByHand => {
            (g.steps, g.address, g.address_dropped) = by_hand_form(&d.steps, &d.address)?;
        }
        Form::Decision => (g.question, g.options) = decision_form(&d.question, &d.options)?,
    }
    g.category = category(d)?;
    if !d.copy.starts_with('/') || d.copy.chars().any(|c| c.is_control() || invisible(c)) {
        return refuse(COPY_INVALID, "copy", "not an absolute path");
    }
    let Some(dir) = rel_dir(&d.dir) else {
        return refuse(COPY_INVALID, "dir", "must be relative, without ..");
    };
    g.rel_dir = dir;
    Ok(g)
}

impl Gesture {
    /// Deposit key (RG-ST33-1.7): not the session, the revision, `--unblocks` nor time. The same
    /// deposit from two work items is two gestures.
    pub fn key(&self) -> String {
        let where_ = if self.chantier.is_empty() {
            &self.copy
        } else {
            &self.chantier
        };
        let content = canonical(vec![
            ("command", text(&self.command)),
            ("steps", texts(&self.steps)),
            ("address", text(&self.address)),
            ("question", text(&self.question)),
            (
                "options",
                Value::List(
                    self.options
                        .iter()
                        .map(|(k, v)| texts(&[k.clone(), v.clone()]))
                        .collect(),
                ),
            ),
        ]);
        let mut parts = vec![
            ("tool", text(&self.tool)),
            ("where", text(where_)),
            ("form", text(self.form.as_str())),
            ("title", text(&self.title)),
            ("content", text(&content)),
            ("category", text(&self.category)),
            ("recipient", text(self.recipient.as_str())),
            ("scope", text(&self.scope)),
            ("target", text(&self.target)),
            (
                "objects",
                texts(&self.objects.iter().map(Object::to_text).collect::<Vec<_>>()),
            ),
            ("dir", text(&self.rel_dir)),
        ];
        if let WorkItem::Key(k) = &self.origin.item {
            parts.push(("item", text(k)));
        }
        canonical(parts)
    }

    /// Applies the copy facts (RG-ST33-5.1) and freezes revision and fingerprint (5.2, 5.3).
    pub fn seal(mut self, facts: &CopyFacts) -> Result<Self, Refusal> {
        let CopyFacts::Present {
            head,
            tracked_clean,
        } = facts
        else {
            return refuse(COPY_INVALID, "copy", "absent");
        };
        if self.form == Form::Authorize {
            if !tracked_clean {
                return refuse(COPY_INVALID, "copy", "tracked files modified");
            }
            let declared = &self.revision;
            if !declared.is_empty() && declared != head {
                return refuse(
                    COPY_INVALID,
                    "revision",
                    format!("{declared} is not the head {head}"),
                );
            }
            // a merge has no command: its pull request is what tells two apart
            let seen = match self.objects.first() {
                Some(o) if self.scope == "merge" => o.to_text(),
                o => o.map_or_else(String::new, |o| o.version.clone()),
            };
            let [item, project] = self.origin.sealed();
            self.fingerprint = encode(&texts(&[
                self.command.clone(),
                self.scope.clone(),
                self.target.clone(),
                self.repo.clone(),
                self.copy.clone(),
                head.clone(),
                self.rel_dir.clone(),
                item,
                project,
                seen,
            ]));
        }
        self.revision = head.clone();
        Ok(self)
    }
}
