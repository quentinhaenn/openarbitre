//! `PullForge` by the GitHub CLI: fixed argument vectors, never a shell, one account's token per
//! call (ST-53 RG-ST53-1.1, 3.4, 3.7, 5.1). Free text only after `-f`, never `-F` (which reads
//! `@file`). Why: `docs/decisions/ST-53-pull-requests.md`.

use anvil_codegraph::rust::items::sha256_hex;
use anvil_core::PortError;
use anvil_prs::{
    AccountError, Check, CheckState, ItemState, Listing, MergeAnswer, MergeError, Mergeable, Pr,
    PrState, PullForge, ReadError, Role, Token, head_ok, login_ok, parse_locator,
};
use serde_json::Value;

use anvil_sources::forge::{Auth, Gh};

/// List query; `FILES` is the number of paths asked per pull request.
const LIST_QUERY: &str = "query($qa: String!, $qr: String!, $qm: String!) {
  viewer { login }
  a: search(query: $qa, type: ISSUE, first: 50) { issueCount nodes { ...F } }
  r: search(query: $qr, type: ISSUE, first: 50) { issueCount nodes { ...F } }
  m: search(query: $qm, type: ISSUE, first: 50) { issueCount nodes { ...F } }
}
fragment F on PullRequest {
  number title state isDraft isCrossRepository additions deletions updatedAt
  headRefName headRefOid baseRefName baseRefOid body mergeable mergeStateStatus reviewDecision
  author { login }
  repository { nameWithOwner }
  mergeCommit { oid }
  FILES_PART
  commits(last: 1) { nodes { commit { statusCheckRollup { state contexts(first: 50) { nodes {
    __typename
    ... on CheckRun { name status conclusion }
    ... on StatusContext { context state }
  } } } } } }
}";

const ASSIGNED: &str = "is:pr is:open archived:false assignee:@me";
const REVIEW: &str = "is:pr is:open archived:false review-requested:@me";
const AUTHORED: &str = "is:pr is:open archived:false author:@me";

/// The list query asking `files` paths per pull request.
fn list_query(files: usize) -> String {
    let part = format!("files(first: {files}) {{ nodes {{ path }} }} changedFiles");
    LIST_QUERY.replace("FILES_PART", &part)
}

/// The light fragment of `LIST_QUERY` reused by `get` (no files).
fn fragment() -> String {
    let q = LIST_QUERY.replace("FILES_PART\n  ", "");
    q[q.find("fragment F").expect("fragment")..].to_string()
}

/// GitHub through `gh`. `read` lists and reads (longer timeout), `act` merges.
pub struct GhPulls {
    read: Gh,
    act: Gh,
}

impl GhPulls {
    pub fn new(read_ms: u64, act_ms: u64) -> Self {
        Self {
            read: Gh::new(read_ms),
            act: Gh::new(act_ms),
        }
    }

    /// Another executable (tests).
    #[cfg(test)]
    pub fn with_bin(bin: &str, read_ms: u64, act_ms: u64) -> Self {
        Self {
            read: Gh::with_bin(bin, read_ms),
            act: Gh::with_bin(bin, act_ms),
        }
    }
}

fn s(x: &str) -> String {
    x.to_string()
}

/// `gh auth token --user <login>`.
pub fn token_argv(login: &str) -> Result<Vec<String>, PortError> {
    if !login_ok(login) {
        return Err(PortError::Failed(format!("invalid login {login:?}")));
    }
    Ok(vec![s("auth"), s("token"), s("--user"), s(login)])
}

/// The one call that lists the pull requests for the token's account.
pub fn list_argv() -> Vec<String> {
    list_argv_with(100)
}

fn list_argv_with(files: usize) -> Vec<String> {
    let f = |k: &str, v: &str| [s("-f"), format!("{k}={v}")];
    let mut a = vec![s("api"), s("graphql")];
    a.extend(f("query", &list_query(files)));
    a.extend(f("qa", ASSIGNED));
    a.extend(f("qr", REVIEW));
    a.extend(f("qm", AUTHORED));
    a
}

/// One pull request by GraphQL; owner, repository and number are inlined after the locator
/// grammar (no quote or brace can pass it).
pub fn get_argv(locator: &str) -> Result<Vec<String>, PortError> {
    let Some((o, r, n)) = parse_locator(locator) else {
        return Err(PortError::Failed(format!("invalid locator {locator:?}")));
    };
    let q = format!(
        "query {{ repository(owner: \"{o}\", name: \"{r}\") {{ pullRequest(number: {n}) {{ ...F }} }} }}\n{}",
        fragment()
    );
    Ok(vec![s("api"), s("graphql"), s("-f"), format!("query={q}")])
}

/// What a merge gesture shows as its command: the call, derived from the record.
pub fn merge_text(locator: &str, head: &str) -> Option<String> {
    let args = merge_argv(locator, head, None).ok()?;
    Some(format!("gh {}", args.join(" ")))
}

/// The one merge call of Anvil: merge commit, bound to `head`. `words` are the title and the
/// message of the commit; without them GitHub writes its own.
pub fn merge_argv(
    locator: &str,
    head: &str,
    words: Option<(&str, &str)>,
) -> Result<Vec<String>, PortError> {
    let (Some((o, r, n)), true) = (parse_locator(locator), head_ok(head)) else {
        return Err(PortError::Failed("invalid locator or head".into()));
    };
    let mut a = vec![
        s("api"),
        s("-X"),
        s("PUT"),
        format!("repos/{o}/{r}/pulls/{n}/merge"),
    ];
    let mut fields = vec![("merge_method", "merge"), ("sha", head)];
    if let Some((title, message)) = words {
        fields.extend([("commit_title", title), ("commit_message", message)]);
    }
    for (k, v) in fields {
        a.extend([s("-f"), format!("{k}={v}")]);
    }
    Ok(a)
}

fn clean(x: &str, max: usize) -> String {
    x.chars().filter(|c| !c.is_control()).take(max).collect()
}

fn text(v: &Value, k: &str) -> String {
    clean(v[k].as_str().unwrap_or_default(), 300)
}

fn check_state(node: &Value) -> ItemState {
    // CheckRun: `conclusion` once completed; StatusContext: `state`.
    let word = node["conclusion"]
        .as_str()
        .or_else(|| node["state"].as_str())
        .unwrap_or_default();
    match word {
        "SUCCESS" => ItemState::Success,
        "NEUTRAL" => ItemState::Neutral,
        "SKIPPED" => ItemState::Skipped,
        "FAILURE" | "ERROR" | "TIMED_OUT" | "CANCELLED" | "ACTION_REQUIRED" | "STARTUP_FAILURE"
        | "STALE" => ItemState::Failure,
        _ => ItemState::Pending,
    }
}

fn rollup_state(word: Option<&str>) -> CheckState {
    match word {
        None => CheckState::None,
        Some("SUCCESS") => CheckState::Success,
        Some("FAILURE" | "ERROR") => CheckState::Failure,
        Some(_) => CheckState::Pending,
    }
}

/// One `PullRequest` node; `None` for anything that is not one or has a bad locator.
fn parse_node(n: &Value) -> Option<Pr> {
    let number = n["number"].as_u64()?;
    let locator = format!("{}#{number}", n["repository"]["nameWithOwner"].as_str()?);
    parse_locator(&locator)?;
    let state = match n["state"].as_str()? {
        "OPEN" => PrState::Open,
        "MERGED" => PrState::Merged,
        _ => PrState::Closed,
    };
    let rollup = &n["commits"]["nodes"][0]["commit"]["statusCheckRollup"];
    let items = rollup["contexts"]["nodes"]
        .as_array()
        .map(|a| {
            a.iter()
                .take(50)
                .map(|c| Check {
                    name: clean(
                        c["name"]
                            .as_str()
                            .or(c["context"].as_str())
                            .unwrap_or("check"),
                        120,
                    ),
                    state: check_state(c),
                })
                .collect()
        })
        .unwrap_or_default();
    let files: Vec<String> = n["files"]["nodes"]
        .as_array()
        .map(|a| {
            let paths = a.iter().filter_map(|f| f["path"].as_str());
            paths.take(100).map(|p| clean(p, 300)).collect()
        })
        .unwrap_or_default();
    let changed_files = n["changedFiles"].as_u64().unwrap_or(0);
    Some(Pr {
        locator,
        title: text(n, "title"),
        author: clean(n["author"]["login"].as_str().unwrap_or("ghost"), 60),
        base: text(n, "baseRefName"),
        head_ref: text(n, "headRefName"),
        head: n["headRefOid"].as_str()?.to_string(),
        state,
        draft: n["isDraft"].as_bool().unwrap_or(false),
        cross_repo: n["isCrossRepository"].as_bool().unwrap_or(true),
        mergeable: match n["mergeable"].as_str() {
            Some("MERGEABLE") => Mergeable::Mergeable,
            Some("CONFLICTING") => Mergeable::Conflicting,
            _ => Mergeable::Unknown,
        },
        merge_state: n["mergeStateStatus"]
            .as_str()
            .unwrap_or("unknown")
            .to_lowercase(),
        checks: rollup_state(rollup["state"].as_str()),
        items,
        review: n["reviewDecision"]
            .as_str()
            .unwrap_or_default()
            .to_lowercase(),
        roles: vec![],
        additions: n["additions"].as_u64().unwrap_or(0),
        deletions: n["deletions"].as_u64().unwrap_or(0),
        updated_at: text(n, "updatedAt"),
        merge_sha: n["mergeCommit"]["oid"].as_str().map(s),
        paths_truncated: changed_files > files.len() as u64,
        files,
        changed_files,
        base_oid: n["baseRefOid"].as_str().unwrap_or_default().to_string(),
        body_hash: n["body"]
            .as_str()
            .map(|b| sha256_hex(b.as_bytes()))
            .unwrap_or_default(),
    })
}

fn data(body: &str) -> Result<Value, ReadError> {
    let v: Value =
        serde_json::from_str(body).map_err(|_| ReadError::Failed(s("unparsable answer")))?;
    if v["data"].is_null() {
        let why = v["errors"][0]["message"].as_str().unwrap_or("no data");
        return Err(ReadError::Failed(clean(why, 300)));
    }
    Ok(v["data"].clone())
}

/// The listing of a `list_argv` answer: the three searches merged by locator, roles kept.
pub fn parse_listing(body: &str) -> Result<Listing, ReadError> {
    let d = data(body)?;
    let viewer = d["viewer"]["login"]
        .as_str()
        .ok_or_else(|| ReadError::Failed(s("no viewer in the answer")))?;
    let mut prs: Vec<Pr> = Vec::new();
    let mut truncated = false;
    for (key, role) in [
        ("a", Role::Assignee),
        ("r", Role::ReviewRequested),
        ("m", Role::Authored),
    ] {
        let found = &d[key];
        let nodes = found["nodes"].as_array().map_or(&[][..], Vec::as_slice);
        truncated |= found["issueCount"].as_u64().unwrap_or(0) > nodes.len() as u64;
        for pr in nodes.iter().filter_map(parse_node) {
            match prs.iter_mut().find(|p| p.locator == pr.locator) {
                Some(p) => p.roles.push(role),
                None => prs.push(Pr {
                    roles: vec![role],
                    ..pr
                }),
            }
        }
    }
    Ok(Listing {
        viewer: clean(viewer, 60),
        prs,
        truncated,
    })
}

/// The pull request of a `get_argv` answer.
pub fn parse_get(body: &str) -> Result<Pr, ReadError> {
    let d = data(body)?;
    parse_node(&d["repository"]["pullRequest"]).ok_or(ReadError::NotFound)
}

fn read_err(e: PortError) -> ReadError {
    match e {
        PortError::Unreachable => ReadError::Unreachable,
        PortError::NotFound => ReadError::NotFound,
        PortError::Failed(m) => ReadError::Failed(clean(&m, 300)),
    }
}

/// `(HTTP nnn)` of a failed `gh api`.
fn http_status(stderr: &str) -> Option<u16> {
    let at = stderr.rfind("(HTTP ")? + 6;
    stderr.get(at..at + 3)?.parse().ok()
}

fn merge_err(e: PortError) -> MergeError {
    match e {
        PortError::Unreachable => MergeError::Unreachable,
        PortError::NotFound => MergeError::NotFound,
        PortError::Failed(m) => match http_status(&m) {
            Some(409) => MergeError::HeadMoved,
            Some(405 | 422) => MergeError::Refused(clean(&m, 300)),
            Some(403) => MergeError::Forbidden,
            Some(404) => MergeError::NotFound,
            // Timeout, no status, anything else: the request may have been applied.
            _ => MergeError::Unknown,
        },
    }
}

impl PullForge for GhPulls {
    fn token(&self, login: &str) -> Result<Token, AccountError> {
        let argv = token_argv(login).map_err(|_| AccountError::Unavailable(s("invalid login")))?;
        match self.read.run_as(&argv, &Auth::Bare) {
            Ok(out) if !out.trim().is_empty() => Ok(Token::new(out.trim())),
            Ok(_) => Err(AccountError::Unavailable(format!(
                "{login} is not signed in"
            ))),
            Err(e) => Err(AccountError::Unavailable(match e {
                PortError::Unreachable => s("gh cannot be run"),
                PortError::NotFound => format!("{login} is not signed in"),
                PortError::Failed(m) => clean(&m, 200),
            })),
        }
    }

    fn list(&self, token: &Token) -> Result<Listing, ReadError> {
        let run = |argv: Vec<String>| self.read.run_as(&argv, &Auth::Token(token.expose()));
        let out = match run(list_argv()) {
            Err(PortError::Failed(m)) if m.starts_with("timeout after") => run(list_argv_with(20)),
            r => r,
        }
        .map_err(read_err)?;
        parse_listing(&out)
    }

    fn get(&self, token: &Token, locator: &str) -> Result<Pr, ReadError> {
        let argv = get_argv(locator).map_err(read_err)?;
        let out = self
            .read
            .run_as(&argv, &Auth::Token(token.expose()))
            .map_err(read_err)?;
        parse_get(&out)
    }

    fn merge(
        &self,
        token: &Token,
        locator: &str,
        head: &str,
        title: &str,
        message: &str,
    ) -> Result<MergeAnswer, MergeError> {
        let argv =
            merge_argv(locator, head, Some((title, message))).map_err(|_| MergeError::NotFound)?;
        let out = self
            .act
            .run_as(&argv, &Auth::Token(token.expose()))
            .map_err(merge_err)?;
        let v: Value = serde_json::from_str(&out).map_err(|_| MergeError::Unknown)?;
        match (v["merged"].as_bool(), v["sha"].as_str()) {
            (Some(true), Some(sha)) => Ok(MergeAnswer { merge_sha: s(sha) }),
            _ => Err(MergeError::Unknown),
        }
    }
}

#[cfg(test)]
#[path = "pulls_tests.rs"]
mod tests;
