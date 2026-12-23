//! Module `prs`: pull requests for me (ST-53; `.ctdd/stories/ST-53/`). Rules: `anvil_prs`;
//! `gh` adapter: `wiring/pulls.rs`. One GitHub account per environment, stored in
//! `prs/account/<environment>`; every merge leaves `prs/merge/<environment>/<locator>@<head>`.

use std::collections::BTreeSet;

use anvil_core::{
    ActionDescriptor, ActionError, Change, Context, LocalBoxFuture, LoggedAs, Module, ModuleStore,
    Output, Problem, Property, Schema, Status, Store, StoreError, Value, decode, encode,
};
use anvil_prs::{
    Checked, MergeError, PullForge, ReadError, Refusal, Token, Verdict, blocker, decide, head_ok,
    login_ok, message_ok, message_with_override, parse_locator, title_ok,
};

use super::connect::Connect;
use super::foundation::{list, object, prop, string, text};
use super::snapshot;
use crate::serve::refresh::{FLIGHTS, Flights};

pub(crate) const ENVIRONMENTS: [&str; 2] = ["employer", "personal"];

pub struct Prs {
    forge: Box<dyn PullForge>,
    connect: Connect,
    /// The process-wide flights; a private set per module under test (parallel fixtures).
    flights: &'static Flights,
}

impl Prs {
    pub fn new(forge: impl PullForge + 'static) -> Self {
        Self {
            forge: Box::new(forge),
            connect: Connect::new(),
            flights: if cfg!(test) {
                Box::leak(Box::new(Flights::new()))
            } else {
                &FLIGHTS
            },
        }
    }

    #[cfg(test)]
    fn with_connect(self, connect: Connect) -> Self {
        Self { connect, ..self }
    }
}

fn environment() -> Property {
    let words = ENVIRONMENTS.iter().map(ToString::to_string).collect();
    prop(
        "environment",
        "Which GitHub account: employer or personal.",
        true,
        Schema::Enum(words),
    )
}

fn descriptor(
    name: &str,
    summary: &str,
    input: Vec<Property>,
    output: Vec<Property>,
) -> ActionDescriptor {
    ActionDescriptor {
        name: name.into(),
        summary: summary.into(),
        input: Schema::Object(input),
        output: Schema::Object(output),
        mutating: false,
        logged_as: LoggedAs::None,
        requires_network: BTreeSet::new(),
        pilot_only: false,
    }
}

fn int() -> Schema {
    Schema::Integer {
        minimum: Some(0),
        maximum: None,
    }
}

fn pr_props() -> Vec<Property> {
    let s = || string(None);
    let check = Schema::Object(vec![
        prop("name", "Check name.", true, s()),
        prop(
            "state",
            "success, skipped, neutral, failure or pending.",
            true,
            s(),
        ),
    ]);
    vec![
        prop("locator", "owner/repo#n.", true, s()),
        prop("title", "Title.", true, s()),
        prop("author", "Author login.", true, s()),
        prop("base", "Base branch.", true, s()),
        prop("head_ref", "Head branch.", true, s()),
        prop("head", "Head commit.", true, s()),
        prop("state", "open, closed or merged.", true, s()),
        prop("draft", "Draft.", true, Schema::Boolean),
        prop(
            "review_requested",
            "Review requested from the bound account.",
            true,
            Schema::Boolean,
        ),
        prop("cross_repo", "Opened from a fork.", true, Schema::Boolean),
        prop("mergeable", "mergeable, conflicting or unknown.", true, s()),
        prop("merge_state", "GitHub's merge state, lowercase.", true, s()),
        prop("checks", "Rollup of the checks.", true, s()),
        prop("items", "The checks, at most 50.", true, list(check)),
        prop("review", "Review decision.", true, s()),
        prop(
            "roles",
            "assignee and/or review_requested.",
            true,
            list(s()),
        ),
        prop("additions", "Lines added.", true, int()),
        prop("deletions", "Lines removed.", true, int()),
        prop("updated_at", "Last update.", true, s()),
        prop(
            "files",
            "Paths of the changed files, at most 100.",
            true,
            list(s()),
        ),
        prop("changed_files", "Files GitHub counts.", true, int()),
        prop(
            "paths_truncated",
            "More files than paths: the paths are a lower bound.",
            true,
            Schema::Boolean,
        ),
        prop("base_oid", "Base branch commit.", true, s()),
        prop("body_hash", "sha256 of the description.", false, s()),
        prop("group", "Sort group, 1 to 4.", false, int()),
        prop("zone", "full, std, unknown or gen.", false, s()),
        prop("impact", "high, medium, unknown or low.", false, s()),
        prop(
            "decisions",
            "Decisions of the stored summary.",
            false,
            int(),
        ),
        prop("difficulty", "S, M, L or XL.", false, s()),
        prop("crates_touched", "Distinct crates touched.", false, int()),
        prop("blocker", "Why it cannot be merged now.", false, s()),
        prop("blocker_message", "The same, in words.", false, s()),
    ]
}

fn decision() -> Vec<Property> {
    vec![
        prop(
            "decision_state",
            "pass, fail or unreadable; set by the interface's gate, never by the caller.",
            false,
            string(None),
        ),
        prop(
            "decision_rules",
            "Violated rules, one per line; set by the gate.",
            false,
            string(None),
        ),
        prop(
            "decision_impact",
            "untouched_callers=<n> tests=<m>; set by the gate, never by the caller.",
            false,
            string(None),
        ),
        prop(
            "decision_warning",
            "Set by the gate when decisions could not be extracted; never by the caller.",
            false,
            string(None),
        ),
    ]
}

fn merge_input() -> Vec<Property> {
    let s = || string(None);
    vec![
        environment(),
        prop("locator", "owner/repo#n.", true, s()),
        prop("head", "Head commit the pilot saw.", true, s()),
        prop("base", "Branch the pilot saw it merge into.", true, s()),
        prop("title", "Merge commit title.", true, s()),
        prop("message", "Merge commit message; may be empty.", true, s()),
        prop(
            "override_reason",
            "Why Merge anyway; allows a failed decision summary only.",
            false,
            s(),
        ),
        // stub (ST-223 RG-22): not compared yet
        prop("report", "Id of the report seen.", false, s()),
        prop("review_version", "Review version seen.", false, int()),
    ]
    .into_iter()
    .chain(decision())
    .collect()
}

fn refuse(r: &Refusal) -> ActionError {
    ActionError::refusal(r.id(), r.message())
}

fn invalid(what: &str) -> ActionError {
    ActionError::refusal("pr_input_invalid", what)
}

fn read_error(e: ReadError) -> ActionError {
    match e {
        ReadError::Unreachable => {
            ActionError::tool_error("forge_unreachable", "GitHub cannot be reached")
        }
        ReadError::NotFound => {
            ActionError::refusal("pr_not_found", "the pull request was not found")
        }
        ReadError::Failed(m) => ActionError::tool_error("forge_failed", m),
    }
}

fn store_error(e: StoreError) -> ActionError {
    ActionError::tool_error("storage_unavailable", format!("{e:?}"))
}

fn state_str<T: std::fmt::Debug>(v: T) -> String {
    format!("{v:?}").to_lowercase()
}

fn pr_value(pr: &anvil_prs::Pr) -> Value {
    let s = |x: &str| Value::Str(x.into());
    let n = |x: u64| Value::Int(i64::try_from(x).unwrap_or(i64::MAX));
    let items = pr
        .items
        .iter()
        .map(|c| object([("name", s(&c.name)), ("state", s(&state_str(c.state)))]))
        .collect();
    let roles = pr
        .roles
        .iter()
        .map(|r| {
            s(match r {
                anvil_prs::Role::Assignee => "assignee",
                anvil_prs::Role::ReviewRequested => "review_requested",
                anvil_prs::Role::Authored => "authored",
            })
        })
        .collect();
    let mut v = vec![
        ("locator", s(&pr.locator)),
        ("title", s(&pr.title)),
        ("author", s(&pr.author)),
        ("base", s(&pr.base)),
        ("head_ref", s(&pr.head_ref)),
        ("head", s(&pr.head)),
        ("state", s(&state_str(pr.state))),
        ("draft", Value::Bool(pr.draft)),
        (
            "review_requested",
            Value::Bool(pr.roles.contains(&anvil_prs::Role::ReviewRequested)),
        ),
        ("cross_repo", Value::Bool(pr.cross_repo)),
        ("mergeable", s(&state_str(pr.mergeable))),
        ("merge_state", s(&pr.merge_state)),
        ("checks", s(&state_str(pr.checks))),
        ("items", Value::List(items)),
        ("review", s(&pr.review)),
        ("roles", Value::List(roles)),
        ("additions", n(pr.additions)),
        ("deletions", n(pr.deletions)),
        ("updated_at", s(&pr.updated_at)),
        (
            "files",
            Value::List(pr.files.iter().map(|f| s(f)).collect()),
        ),
        ("changed_files", n(pr.changed_files)),
        ("paths_truncated", Value::Bool(pr.paths_truncated)),
        ("base_oid", s(&pr.base_oid)),
        ("body_hash", s(&pr.body_hash)),
    ];
    if pr.state == anvil_prs::PrState::Open
        && let Some(b) = blocker(pr)
    {
        v.push(("blocker", s(b.id())));
        v.push(("blocker_message", s(&b.message())));
    }
    object(v)
}

pub(crate) async fn login_of<S: Store>(
    view: &ModuleStore<'_, S>,
    env: &str,
) -> Result<Option<String>, StoreError> {
    let state = view.state("account", env).await?;
    Ok(state
        .filter(|s| s.status == Status::Present)
        .and_then(|s| s.text("login")))
}

impl Prs {
    /// The token of the account bound to `env`: never the ambient one (RG-ST53-5.1).
    async fn token<S: Store>(
        &self,
        view: &ModuleStore<'_, S>,
        env: &str,
    ) -> Result<Token, ActionError> {
        let login = login_of(view, env)
            .await
            .map_err(store_error)?
            .ok_or_else(|| {
                ActionError::refusal(
                    "pr_account_unset",
                    format!("no GitHub account is set for {env}"),
                )
            })?;
        self.forge.token(&login).map_err(|e| {
            let anvil_prs::AccountError::Unavailable(m) = e;
            ActionError::refusal("pr_account_unavailable", m)
        })
    }

    /// The bound login of `env`, or the `pr_account_unset` refusal.
    async fn login<S: Store>(view: &ModuleStore<'_, S>, env: &str) -> Result<String, ActionError> {
        let login = login_of(view, env).await.map_err(store_error)?;
        login.ok_or_else(|| {
            ActionError::refusal(
                "pr_account_unset",
                format!("no GitHub account is set for {env}"),
            )
        })
    }

    /// Stored snapshot fields shared by `prs.list` and `prs.version`.
    fn meta(snap: Option<&snapshot::Snapshot>) -> [(&'static str, Value); 3] {
        let (at, v, status) = snap.map_or((0, 0, "never"), |s| {
            (s.fetched_at, s.version, s.status.as_str())
        });
        [
            ("fetched_at", Value::Int(at as i64)),
            ("snapshot_version", Value::Int(v as i64)),
            ("status", Value::Str(status.into())),
        ]
    }

    async fn list_prs<S: Store>(
        &self,
        view: &ModuleStore<'_, S>,
        env: &str,
    ) -> Result<Output, ActionError> {
        let login = Self::login(view, env).await?;
        let snap = snapshot::read(view, env, &login)?;
        let body = snap.as_ref().and_then(|s| match decode(&s.body) {
            Some(Value::Object(m)) => Some(m),
            _ => None,
        });
        let get = |k: &str, d: Value| body.as_ref().and_then(|m| m.get(k)).cloned().unwrap_or(d);
        let mut v = vec![
            ("environment", Value::Str(env.into())),
            ("viewer", get("viewer", Value::Str(String::new()))),
            ("truncated", get("truncated", Value::Bool(false))),
            ("prs", get("prs", Value::List(vec![]))),
        ];
        v.extend(Self::meta(snap.as_ref()));
        Ok(object(v))
    }

    async fn version<S: Store>(
        view: &ModuleStore<'_, S>,
        env: &str,
    ) -> Result<Output, ActionError> {
        let login = Self::login(view, env).await?;
        let snap = snapshot::read(view, env, &login)?;
        let mut v = vec![("environment", Value::Str(env.into()))];
        v.extend(Self::meta(snap.as_ref()));
        Ok(object(v))
    }

    async fn refresh<S: Store>(
        &self,
        ctx: &Context<'_, S>,
        env: &str,
        force: bool,
    ) -> Result<Output, ActionError> {
        let login = Self::login(&ctx.store, env).await?;
        let req = snapshot::Req {
            action: "prs.refresh",
            environment: env,
            account: &login,
            now: ctx.clock.now(),
            max_age: snapshot::max_age_ms(|_| None),
            force,
        };
        let fetch = || {
            let token = self.forge.token(&login).map_err(|e| match e {
                anvil_prs::AccountError::Unavailable(m) => m,
            })?;
            let l = self.forge.list(&token).map_err(|e| match e {
                ReadError::Unreachable => "GitHub cannot be reached".to_string(),
                ReadError::NotFound => "not found".to_string(),
                ReadError::Failed(m) => m,
            })?;
            Ok(encode(&object([
                ("viewer", Value::Str(l.viewer)),
                ("truncated", Value::Bool(l.truncated)),
                ("prs", Value::List(l.prs.iter().map(pr_value).collect())),
            ])))
        };
        let out = snapshot::refresh(&ctx.store, self.flights, &req, fetch)?;
        Ok(match out {
            Value::Object(mut m) => {
                if let Some(v) = m.remove("version") {
                    m.insert("snapshot_version".into(), v);
                }
                Value::Object(m)
            }
            other => other,
        })
    }

    async fn accounts<S: Store>(&self, view: &ModuleStore<'_, S>) -> Result<Output, ActionError> {
        let mut rows = Vec::new();
        for env in ENVIRONMENTS {
            let mut row = vec![("environment", Value::Str(env.into()))];
            if let Some(login) = login_of(view, env).await.map_err(store_error)? {
                row.push(("login", Value::Str(login)));
            }
            rows.push(object(row));
        }
        Ok(object([("accounts", Value::List(rows))]))
    }

    fn gh_logins(&self) -> Result<Output, ActionError> {
        let rows = self
            .connect
            .available()
            .map_err(|(id, why)| ActionError::refusal(id, why))?
            .into_iter()
            .map(|(login, active)| {
                object([
                    ("login", Value::Str(login)),
                    ("active", Value::Bool(active)),
                ])
            })
            .collect();
        Ok(object([("logins", Value::List(rows))]))
    }

    /// True when an environment other than `env` is bound to `login` (one account per environment).
    async fn taken<S: Store>(
        view: &ModuleStore<'_, S>,
        env: &str,
        login: &str,
    ) -> Result<bool, ActionError> {
        for e in ENVIRONMENTS.iter().filter(|e| **e != env) {
            let bound = login_of(view, e).await.map_err(store_error)?;
            if bound.is_some_and(|b| b.eq_ignore_ascii_case(login)) {
                return Ok(true);
            }
        }
        Ok(false)
    }

    async fn set_account<S: Store>(
        &self,
        view: &ModuleStore<'_, S>,
        env: &str,
        login: &str,
    ) -> Result<Output, ActionError> {
        if !login_ok(login) {
            return Err(invalid(
                "a GitHub login is 1 to 39 letters, digits or hyphens",
            ));
        }
        if Self::taken(view, env, login).await? {
            return Err(ActionError::refusal(
                "login_other_environment",
                format!("{login} is bound to the other environment"),
            ));
        }
        let before = login_of(view, env).await.map_err(store_error)?;
        let change = (
            "account".to_string(),
            env.to_string(),
            Change::field("login", login.as_bytes()),
        );
        view.apply(&[change])
            .await
            .map_err(|e| ActionError::tool_error("storage_unavailable", format!("{e:?}")))?;
        if before.is_some_and(|b| !b.eq_ignore_ascii_case(login)) {
            snapshot::remove(view, env)?;
        }
        Ok(object([
            ("environment", Value::Str(env.into())),
            ("login", Value::Str(login.into())),
        ]))
    }

    /// The login obtained by the running or last connect; refused when the other environment
    /// holds it (one account per environment). Binding stays `prs.account.set`.
    async fn connect_status<S: Store>(
        &self,
        view: &ModuleStore<'_, S>,
    ) -> Result<Output, ActionError> {
        let snap = self.connect.snapshot();
        let mut v = vec![("environment", Value::Str(snap.env.clone()))];
        let mut put = |k: &'static str, x: Option<String>| {
            if let Some(x) = x {
                v.push((k, Value::Str(x)));
            }
        };
        put("code", snap.code);
        put("url", snap.url);
        let result = match snap.result {
            Some(Ok(login)) => {
                if Self::taken(view, &snap.env, &login).await? {
                    Some(Err((
                        "login_other_environment",
                        format!("{login} is bound to the other environment"),
                    )))
                } else {
                    Some(Ok(login))
                }
            }
            r => r,
        };
        let state = match &result {
            Some(Ok(_)) => "done",
            Some(Err(_)) => "failed",
            None if snap.running => "running",
            None => "idle",
        };
        put("state", Some(state.into()));
        match result {
            Some(Ok(login)) => put("login", Some(login)),
            Some(Err((id, why))) => {
                put("refusal", Some(id.into()));
                put("reason", Some(why));
            }
            None => {}
        }
        Ok(object(v))
    }

    async fn merge<S: Store>(
        &self,
        ctx: &Context<'_, S>,
        input: &Value,
    ) -> Result<Output, ActionError> {
        let t = |k: &str| text(input, k).unwrap_or_default();
        let (env, locator, head, base, title, message) = (
            t("environment"),
            t("locator"),
            t("head"),
            t("base"),
            t("title"),
            t("message"),
        );
        if parse_locator(locator).is_none() {
            return Err(invalid("the locator is owner/repo#n"));
        }
        if !head_ok(head) {
            return Err(invalid("the head is 40 lowercase hexadecimal digits"));
        }
        if base.is_empty() {
            return Err(invalid("the base is the branch shown"));
        }
        if !title_ok(title) {
            return Err(invalid("the title is 1 to 256 characters on one line"));
        }
        if !message_ok(message) {
            return Err(invalid("the message is at most 20000 characters"));
        }
        let verdict = verdict_of(input);
        let token = self.token(&ctx.store, env).await?;
        let pr = self.forge.get(&token, locator).map_err(read_error)?;
        let reason = text(input, "override_reason");
        let checked = decide(&pr, head, base, verdict.as_ref(), reason).map_err(|r| refuse(&r))?;
        let sent = match (checked, reason, &verdict) {
            (Checked::Overridden, Some(r), Some(v)) => message_with_override(message, r, v),
            _ => message.to_string(),
        };
        let merge_sha = match self.forge.merge(&token, locator, head, title, &sent) {
            Ok(a) => a.merge_sha,
            Err(MergeError::Unknown) => self.confirm(&token, locator, head)?,
            Err(e) => return Err(merge_error(e)),
        };
        let mut fields = vec![
            ("environment", env.to_string()),
            ("locator", locator.to_string()),
            ("head", head.to_string()),
            ("method", "merge".to_string()),
            ("title", title.to_string()),
            ("merge_sha", merge_sha.clone()),
            ("at", ctx.clock.now().to_string()),
        ];
        if let (Checked::Overridden, Some(r), Some(v)) = (checked, reason, &verdict) {
            fields.push(("override_reason", r.trim().to_string()));
            let check = if matches!(v, Verdict::Unreadable) {
                "unreadable"
            } else {
                "fail"
            };
            fields.push(("override_check", check.to_string()));
        }
        let id = format!("{env}/{locator}@{head}");
        let changes: Vec<_> = fields
            .iter()
            .map(|(k, v)| {
                (
                    "merge".to_string(),
                    id.clone(),
                    Change::field(k, v.as_bytes()),
                )
            })
            .collect();
        let recorded = ctx.store.apply(&changes).await.is_ok();
        let _ = login_of(&ctx.store, env).await.map(|l| {
            l.map(|l| snapshot::rewrite(&ctx.store, env, &l, |b| mark_merged(b, locator)))
        });
        let check = match checked {
            Checked::Done => "checked",
            Checked::Overridden => "overridden",
            Checked::NotAvailable => "not_available",
        };
        Ok(object([
            ("environment", Value::Str(env.into())),
            ("locator", Value::Str(locator.into())),
            ("merge_sha", Value::Str(merge_sha)),
            ("head_ref", Value::Str(pr.head_ref.clone())),
            ("cross_repo", Value::Bool(pr.cross_repo)),
            ("recorded", Value::Bool(recorded)),
            ("decision_check", Value::Str(check.into())),
        ]))
    }

    /// The merge request may have reached GitHub: read again and decide (RG-ST53-3.5). Ours only
    /// if it is merged, of the head the pilot saw, with a merge commit; else unconfirmed.
    fn confirm(&self, token: &Token, locator: &str, head: &str) -> Result<String, ActionError> {
        match self.forge.get(token, locator) {
            Ok(pr) if pr.state == anvil_prs::PrState::Merged && pr.head == head => {
                match pr.merge_sha.filter(|m| !m.is_empty()) {
                    Some(sha) => Ok(sha),
                    None => Err(unconfirmed(
                        "merged, but GitHub gave no merge commit: refresh the list",
                    )),
                }
            }
            Ok(pr) if pr.state == anvil_prs::PrState::Merged => Err(unconfirmed(
                "the pull request was merged at another commit than the one you saw",
            )),
            Ok(_) => Err(unconfirmed("the merge did not happen; ask again")),
            Err(_) => Err(unconfirmed(
                "GitHub did not answer: cannot tell whether it merged",
            )),
        }
    }
}

/// The snapshot body with the row of `locator` merged and its blocker dropped.
fn mark_merged(body: &str, locator: &str) -> Option<String> {
    let Some(Value::Object(mut m)) = decode(body) else {
        return None;
    };
    let Some(Value::List(rows)) = m.get_mut("prs") else {
        return None;
    };
    for r in rows.iter_mut() {
        if let Value::Object(row) = r
            && row.get("locator") == Some(&Value::Str(locator.into()))
        {
            row.insert("state".into(), Value::Str("merged".into()));
            row.remove("blocker");
            row.remove("blocker_message");
        }
    }
    Some(encode(&Value::Object(m)))
}

fn unconfirmed(m: &str) -> ActionError {
    ActionError::refusal("pr_merge_unconfirmed", m)
}

fn merge_error(e: MergeError) -> ActionError {
    match e {
        MergeError::HeadMoved => refuse(&Refusal::HeadMoved),
        MergeError::Refused(m) => ActionError::refusal("pr_merge_refused", m),
        MergeError::Forbidden => {
            ActionError::refusal("pr_forbidden", "this account may not merge here")
        }
        MergeError::NotFound => read_error(ReadError::NotFound),
        MergeError::Unreachable => read_error(ReadError::Unreachable),
        MergeError::Unknown => unconfirmed("cannot tell whether it merged"),
    }
}

/// The gate's verdict carried by `decision_state`; `None` when the gate sent none.
fn verdict_of(input: &Value) -> Option<Verdict> {
    let rules = text(input, "decision_rules")
        .map(|r| r.lines().map(str::to_string).collect())
        .unwrap_or_default();
    Some(match text(input, "decision_state")? {
        "pass" => Verdict::Pass,
        "fail" => Verdict::Fail(rules),
        _ => Verdict::Unreadable,
    })
}

impl<S: Store> Module<S> for Prs {
    fn id(&self) -> &'static str {
        "prs"
    }

    fn actions(&self) -> Vec<ActionDescriptor> {
        let pilot = |a: ActionDescriptor| ActionDescriptor {
            pilot_only: true,
            mutating: true,
            ..a
        };
        vec![
            descriptor(
                "prs.account.list",
                "The GitHub login bound to each environment.",
                vec![],
                vec![prop(
                    "accounts",
                    "One row per environment.",
                    true,
                    list(Schema::Object(vec![
                        prop("environment", "Environment.", true, string(None)),
                        prop(
                            "login",
                            "Bound login; absent when none.",
                            false,
                            string(None),
                        ),
                    ])),
                )],
            ),
            descriptor(
                "prs.account.logins",
                "The github.com logins signed in with gh on this machine (no token).",
                vec![],
                vec![prop(
                    "logins",
                    "One row per login.",
                    true,
                    list(Schema::Object(vec![
                        prop("login", "GitHub login.", true, string(None)),
                        prop("active", "gh's active account.", true, Schema::Boolean),
                    ])),
                )],
            ),
            pilot(descriptor(
                "prs.account.set",
                "Binds a GitHub login to an environment.",
                vec![
                    environment(),
                    prop("login", "GitHub login.", true, string(None)),
                ],
                vec![
                    prop("environment", "Environment.", true, string(None)),
                    prop("login", "Bound login.", true, string(None)),
                ],
            )),
            pilot(descriptor(
                "prs.account.connect",
                "Starts gh's web login; the login obtained is read with prs.account.connection.",
                vec![environment()],
                vec![prop("environment", "Environment.", true, string(None))],
            )),
            // Interface only: the device code would let an agent finish the login.
            pilot(descriptor(
                "prs.account.connection",
                "State of the GitHub login: its one-time code and URL, then the login obtained.",
                vec![],
                vec![
                    prop("environment", "Environment asked.", true, string(None)),
                    prop(
                        "state",
                        "idle, running, done or failed.",
                        true,
                        string(None),
                    ),
                    prop("code", "One-time code.", false, string(None)),
                    prop("url", "Where to type it.", false, string(None)),
                    prop("login", "Login obtained (done).", false, string(None)),
                    prop("refusal", "Refusal id (failed).", false, string(None)),
                    prop("reason", "Why (failed).", false, string(None)),
                ],
            )),
            descriptor(
                "prs.list",
                "Open pull requests assigned to the account or waiting for its review.",
                vec![environment()],
                vec![
                    prop("environment", "Environment.", true, string(None)),
                    prop(
                        "viewer",
                        "Login GitHub reports for the token.",
                        true,
                        string(None),
                    ),
                    prop(
                        "truncated",
                        "More exist than are listed.",
                        true,
                        Schema::Boolean,
                    ),
                    prop(
                        "prs",
                        "Pull requests.",
                        true,
                        list(Schema::Object(pr_props())),
                    ),
                    prop("fetched_at", "Last good fetch, ms; 0 never.", true, int()),
                    prop(
                        "snapshot_version",
                        "Rises when the snapshot changes.",
                        true,
                        int(),
                    ),
                    prop("status", "never, ok or failed:<words>.", true, string(None)),
                ],
            ),
            descriptor(
                "prs.version",
                "Version, fetch time and status of the snapshot, without the rows.",
                vec![environment()],
                vec![
                    prop("environment", "Environment.", true, string(None)),
                    prop("fetched_at", "Last good fetch, ms; 0 never.", true, int()),
                    prop(
                        "snapshot_version",
                        "Rises when the snapshot changes.",
                        true,
                        int(),
                    ),
                    prop("status", "never, ok or failed:<words>.", true, string(None)),
                ],
            ),
            ActionDescriptor {
                mutating: true,
                ..descriptor(
                    "prs.refresh",
                    "Fetches the pull requests into the snapshot unless it is younger than the max age.",
                    vec![
                        environment(),
                        prop(
                            "force",
                            "yes: fetch whatever the age.",
                            false,
                            Schema::Enum(vec!["yes".into()]),
                        ),
                    ],
                    vec![
                        prop("ran", "A fetch was made.", true, Schema::Boolean),
                        prop("wrote", "The snapshot was written.", true, Schema::Boolean),
                        prop("snapshot_version", "Snapshot version.", true, int()),
                        prop("fetched_at", "Last good fetch, ms.", true, int()),
                        prop("status", "ok or failed:<words>.", true, string(None)),
                    ],
                )
            },
            pilot(descriptor(
                "prs.merge",
                "Merges a pull request with a merge commit.",
                merge_input(),
                vec![
                    prop("environment", "Environment.", true, string(None)),
                    prop("locator", "owner/repo#n.", true, string(None)),
                    prop("merge_sha", "The merge commit.", true, string(None)),
                    prop(
                        "recorded",
                        "The merge record was written.",
                        true,
                        Schema::Boolean,
                    ),
                    prop(
                        "decision_check",
                        "checked, not_available or overridden.",
                        true,
                        string(None),
                    ),
                    prop(
                        "head_ref",
                        "Head branch of the merged pull request.",
                        false,
                        string(None),
                    ),
                    prop(
                        "cross_repo",
                        "The head branch is of another repository (a fork).",
                        false,
                        Schema::Boolean,
                    ),
                    prop(
                        "warnings",
                        "close_not_ready or close_failed: the work item of the branch was not ended.",
                        false,
                        list(string(None)),
                    ),
                ],
            )),
        ]
    }

    fn execute<'a>(
        &'a self,
        action: &'a str,
        input: Value,
        ctx: &'a Context<'a, S>,
    ) -> LocalBoxFuture<'a, Result<Output, ActionError>> {
        Box::pin(async move {
            let env = text(&input, "environment").unwrap_or_default();
            match action {
                "prs.list" => self.list_prs(&ctx.store, env).await,
                "prs.version" => Self::version(&ctx.store, env).await,
                "prs.refresh" => {
                    self.refresh(ctx, env, text(&input, "force") == Some("yes"))
                        .await
                }
                "prs.account.list" => self.accounts(&ctx.store).await,
                "prs.account.connect" => {
                    snapshot::remove(&ctx.store, env)?;
                    self.connect
                        .start(env)
                        .map_err(|(id, why)| ActionError::refusal(id, why))?;
                    Ok(object([("environment", Value::Str(env.into()))]))
                }
                "prs.account.logins" => self.gh_logins(),
                "prs.account.connection" => self.connect_status(&ctx.store).await,
                "prs.account.set" => {
                    let login = text(&input, "login").unwrap_or_default();
                    self.set_account(&ctx.store, env, login).await
                }
                _ => self.merge(ctx, &input).await,
            }
        })
    }

    fn revalidate<'a>(
        &'a self,
        _records: &'a [(String, String)],
        _view: &'a ModuleStore<'a, S>,
    ) -> LocalBoxFuture<'a, Result<Vec<Problem>, StoreError>> {
        Box::pin(async { Ok(Vec::new()) })
    }
}

#[cfg(test)]
#[path = "prs_tests.rs"]
mod tests;
