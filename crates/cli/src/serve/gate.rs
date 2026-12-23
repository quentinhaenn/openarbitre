//! The gate of `POST /api/pilot/<action>`: ordered checks, then the action as `UiUser`
//! (ST-36 T-5; RG-ST36-4.1 to 4.7, 6.2). First failure wins and writes nothing.
//! Why each check: `docs/decisions/ST-36-presence.md`.

use anvil_core::{
    ActionDescriptor, ActionError, Catalog, Category, ForgeKind, ForgeState, PortError, Principal,
    Value, W_MAX, W_MIN,
};
use anvil_sqlite::SqliteStore;

use super::presence::{get, text, verify_proof};
use super::routes::{CallFn, Ctx};
use super::webauthn::Purpose;
use crate::cli::Outcome;
use crate::dispatch::{self, DispatchError};
use crate::modules::Modules;
use crate::store::block_on;

/// A production go waits this long after the command last changed (RG-ST36-4.4).
const PRODUCTION_DELAY_MS: u64 = 30_000;
const SHOW: &str = "agents.gesture.show";

/// What the gate calls through: the catalogue of this request, the store, the dispatcher.
pub struct Run<'a> {
    pub catalog: &'a Catalog,
    pub modules: &'a Modules,
    pub store: &'a SqliteStore,
    pub call: CallFn,
}

/// The facts of one `agents.gesture.show` read (D-9).
pub struct Gesture {
    pub fingerprint: String,
    pub critical: bool,
    pub scope: String,
    pub target: String,
    pub modified_at: u64,
    /// First object: its forge kind, locator and the version pinned at deposit.
    pub main: Option<(ForgeKind, String, Option<u64>)>,
    /// Repository the depositor declared; its environment picks the account that re-reads (ST-148).
    pub repo: String,
}

fn refuse(id: &str, msg: impl Into<String>) -> ActionError {
    ActionError::refusal(id, msg)
}

fn unavailable(msg: &str) -> ActionError {
    ActionError::tool_error("storage_unavailable", msg)
}

/// The gesture `id`, or `None` when it is not one (or the agents module is off).
pub fn read_card(run: &Run, id: &str) -> Result<Option<Gesture>, ActionError> {
    let Some(show) = run.catalog.actions().iter().find(|a| a.name == SHOW) else {
        return Ok(None);
    };
    let input = Value::Object([("id".to_string(), Value::Str(id.into()))].into());
    let v = match (run.call)(show, input, Principal::Pilot, run.modules, run.store) {
        Ok(v) => v,
        Err(e) if e.category() == Category::Refusal => return Ok(None),
        Err(e) => return Err(e),
    };
    let s = |k: &str| text(&v, k).unwrap_or_default().to_string();
    let modified_at = match get(&v, "modified_at") {
        Some(Value::Int(n)) => u64::try_from(*n).unwrap_or(0),
        _ => return Err(unavailable("the gesture card has no modified_at")),
    };
    let main = match get(&v, "objects") {
        Some(Value::List(l)) => l.first().and_then(|o| {
            let kind = match text(o, "kind")? {
                "code_review" => ForgeKind::Review,
                "ci_run" => ForgeKind::CiRun,
                _ => return None,
            };
            let version = text(o, "seen_version").and_then(|v| v.parse().ok());
            Some((kind, text(o, "locator")?.to_string(), version))
        }),
        _ => None,
    };
    Ok(Some(Gesture {
        fingerprint: s("fingerprint"),
        critical: !matches!(get(&v, "critical"), Some(Value::Bool(false))),
        scope: s("scope"),
        target: s("target"),
        modified_at,
        main,
        repo: s("repo"),
    }))
}

pub fn window(ctx: &Ctx) -> Result<(), ActionError> {
    if ctx.presence.is_open() {
        Ok(())
    } else {
        Err(refuse(
            "presence_required",
            "open the presence window first (Touch ID)",
        ))
    }
}

/// What a production go must be typed with: the target, else the main object's locator (D-8).
fn expected(g: &Gesture) -> &str {
    if g.target.is_empty() {
        g.main.as_ref().map_or("", |m| m.1.as_str())
    } else {
        &g.target
    }
}

fn production(ctx: &Ctx, g: &Gesture, confirm: Option<&str>) -> Result<(), ActionError> {
    let want = expected(g);
    if want.is_empty() {
        return Err(refuse(
            "nothing_to_name",
            "no target and no object names this change",
        ));
    }
    let typed = confirm.map(|c| {
        let c = c.strip_prefix(' ').unwrap_or(c);
        c.strip_suffix(' ').unwrap_or(c)
    });
    if typed != Some(want) {
        return Err(refuse(
            "confirmation_required",
            format!("type {want} to confirm"),
        ));
    }
    let elapsed = ctx.presence.now_ms().saturating_sub(g.modified_at);
    if elapsed < PRODUCTION_DELAY_MS {
        let left = (PRODUCTION_DELAY_MS - elapsed).div_ceil(1000);
        return Err(refuse("production_too_recent", format!("{left} s left")));
    }
    Ok(())
}

fn why(e: &PortError) -> String {
    match e {
        PortError::Unreachable => "the forge cannot be reached".into(),
        PortError::NotFound => "the object was not found".into(),
        PortError::Failed(m) => m.clone(),
    }
}

/// Step 6: the main object read again, nothing else held (RG-ST36-4.3).
fn fresh(ctx: &Ctx, run: &Run, g: &Gesture, seen: Option<u64>) -> Result<(), ActionError> {
    let Some((kind, locator, pinned)) = &g.main else {
        return Ok(());
    };
    let projects = block_on(anvil_memory::ops::projects(run.store))?
        .map_err(|_| unavailable("the projects could not be read"))?;
    let forge = crate::modules::envforge::environment_of(&g.repo, &projects)
        .and_then(|e| (ctx.forge_for)(e))
        .ok_or_else(|| {
            refuse(
                "not_verifiable",
                "no GitHub account is set for the environment of this repository",
            )
        })?;
    let o = block_on(forge.read(*kind, locator))?.map_err(|e| refuse("not_verifiable", why(&e)))?;
    if *kind == ForgeKind::Review && o.state != ForgeState::Open {
        return Err(refuse("object_not_open", "the review is no longer open"));
    }
    let moved = |v: Option<u64>| v.is_some_and(|v| v != o.version);
    if moved(seen) || moved(*pinned) {
        return Err(refuse(
            "object_changed",
            format!("the object is now at version {}", o.version),
        ));
    }
    Ok(())
}

fn grant(
    ctx: &Ctx,
    run: &Run,
    id: &str,
    g: &Gesture,
    body: &Value,
    seen: Option<u64>,
) -> Result<(), ActionError> {
    if g.critical {
        let proof = get(body, "proof").ok_or_else(|| {
            refuse(
                "proof_required",
                "this target is critical: a fresh proof is needed",
            )
        })?;
        verify_proof(
            ctx,
            run.store,
            proof,
            Purpose::Go,
            Some((id, &g.fingerprint)),
        )?;
    }
    if g.scope == "production" {
        production(ctx, g, text(body, "confirm"))?;
    }
    fresh(ctx, run, g, seen)?;
    // The lock may have flipped while the forge was read.
    window(ctx)
}

/// `seen.version`: absent, a non-negative Int or a canonical decimal string (u64).
fn seen_version(body: &Value) -> Result<Option<u64>, ActionError> {
    let bad = || ActionError::usage("input_invalid", "seen.version is not a version number");
    match get(body, "seen").and_then(|s| get(s, "version")) {
        None => Ok(None),
        Some(Value::Int(n)) => u64::try_from(*n).map(Some).map_err(|_| bad()),
        Some(Value::Str(t)) => {
            let canonical =
                t == "0" || (!t.starts_with('0') && t.bytes().all(|b| b.is_ascii_digit()));
            if canonical && !t.is_empty() {
                t.parse().map(Some).map_err(|_| bad())
            } else {
                Err(bad())
            }
        }
        Some(_) => Err(bad()),
    }
}

const CARD_ACTIONS: [&str; 7] = [
    "agents.gesture.grant",
    "agents.gesture.revoke",
    "agents.gesture.send-back",
    "agents.gesture.done",
    "agents.gesture.defer",
    "agents.gesture.tick",
    "agents.gesture.sub-add",
];

/// `anvil.presence_minutes` takes a whole number of minutes in limits (RG-ST36-6.2).
fn minutes_ok(input: &Value) -> Result<(), ActionError> {
    if text(input, "key") != Some("anvil.presence_minutes") {
        return Ok(());
    }
    let v = text(input, "value").unwrap_or_default();
    let ok = v
        .parse::<u32>()
        .is_ok_and(|n| (W_MIN..=W_MAX).contains(&n) && n.to_string() == v);
    if ok {
        Ok(())
    } else {
        Err(refuse(
            "settings_invalid",
            format!("the window lasts {W_MIN} to {W_MAX} minutes"),
        ))
    }
}

const STORY: &str = "agents.story.draft";
const TRIAGE: &str = "agents.inbox.triage";

fn needs_declared_repo(action: &str) -> bool {
    action == STORY || action == TRIAGE
}
const PROJECTS: &str = "anvil.memory.project.list";

fn same_dir(a: &str, b: &str) -> bool {
    let canon = |p: &str| std::path::Path::new(p).canonicalize().ok();
    a == b || canon(a).is_some_and(|x| Some(x) == canon(b))
}

/// `agents.story.draft` only runs on a repository of a declared project (ST-67, pilot decision
/// 2026-12-07). `projects`: the answer of `anvil.memory.project.list`, `None` when the catalogue
/// has none; an error or no list refuses (fail closed). The agents module cannot read projects.
pub fn declared_repo(
    input: &Value,
    projects: Option<Result<Value, ActionError>>,
) -> Result<(), ActionError> {
    let repo = text(input, "repo").unwrap_or_default();
    let known = match projects {
        Some(Ok(Value::Object(o))) => match o.get("projects") {
            Some(Value::List(l)) => l
                .iter()
                .filter_map(|p| get(p, "repos"))
                .any(|r| matches!(r, Value::List(rs) if rs.iter().any(|x| matches!(x, Value::Str(s) if same_dir(s, repo))))),
            _ => false,
        },
        _ => false,
    };
    if known {
        Ok(())
    } else {
        Err(refuse(
            "repo_not_declared",
            "the repository belongs to no declared project",
        ))
    }
}

fn with_declared_repo(run: &Run, input: &Value) -> Result<(), ActionError> {
    let projects = run
        .catalog
        .actions()
        .iter()
        .find(|a| a.name == PROJECTS)
        .map(|a| {
            (run.call)(
                a,
                Value::Object(Default::default()),
                Principal::Pilot,
                run.modules,
                run.store,
            )
        });
    declared_repo(input, projects)
}

/// The gate, then the action (RG-ST36-4.1). `body`: `{input, seen?, confirm?, proof?}`.
pub fn go(ctx: &Ctx, run: &Run, action: &ActionDescriptor, body: &Value) -> Outcome {
    if !action.pilot_only {
        return Err(refuse(
            "not_pilot_action",
            "this route only runs pilot actions",
        ));
    }
    window(ctx)?;
    let input = get(body, "input")
        .cloned()
        .ok_or_else(|| ActionError::usage("input_invalid", "input is missing"))?;
    let input = dispatch::prepare(run.modules, &Principal::Pilot, &action.name, input)
        .map_err(|e| DispatchError::from(e).into_action_error())?;
    let seen_ver = seen_version(body)?;
    let id = text(&input, "id");
    let card = id.map(|id| read_card(run, id)).transpose()?.flatten();
    let unreadable = || refuse("gesture_unreadable", "the gesture could not be read");
    if card.is_none() && CARD_ACTIONS.contains(&action.name.as_str()) {
        return Err(unreadable());
    }
    if let Some(g) = &card {
        if g.fingerprint.is_empty() && action.name == "agents.gesture.grant" {
            return Err(unreadable());
        }
        let seen = get(body, "seen")
            .and_then(|s| text(s, "fingerprint"))
            .unwrap_or_default();
        if seen != g.fingerprint {
            return Err(refuse(
                "gesture_changed",
                "the gesture changed since it was shown",
            ));
        }
    }
    if action.name == "agents.gesture.grant" {
        let g = card.ok_or_else(|| unavailable("the gesture could not be read"))?;
        grant(ctx, run, id.unwrap_or_default(), &g, body, seen_ver)?;
    } else if action.name == "anvil.item.choose"
        && let Some(g) = &card
    {
        fresh(ctx, run, g, seen_ver)?;
    }
    minutes_ok(&input)?;
    if needs_declared_repo(&action.name) {
        with_declared_repo(run, &input)?;
    }
    (run.call)(action, input, Principal::Pilot, run.modules, run.store)
}

#[cfg(test)]
mod declared_repo_tests {
    use super::*;

    fn projects(repos: &[&str]) -> Value {
        let l = |v: &[&str]| Value::List(v.iter().map(|s| Value::Str((*s).into())).collect());
        let p = Value::Object([("repos".to_string(), l(repos))].into());
        Value::Object([("projects".to_string(), Value::List(vec![p]))].into())
    }

    fn input(repo: &str) -> Value {
        Value::Object([("repo".to_string(), Value::Str(repo.into()))].into())
    }

    #[test]
    fn an_undeclared_repository_is_refused() {
        let e = declared_repo(&input("/other"), Some(Ok(projects(&["/a", "/b"])))).unwrap_err();
        assert_eq!(e.id(), "repo_not_declared");
        let e = declared_repo(&input("/a"), None).unwrap_err();
        assert_eq!(e.id(), "repo_not_declared");
        let e = declared_repo(
            &input("/a"),
            Some(Err(ActionError::tool_error("x", "boom"))),
        )
        .unwrap_err();
        assert_eq!(e.id(), "repo_not_declared");
    }

    #[test]
    fn the_story_and_the_triage_launches_need_a_declared_repository() {
        assert!(needs_declared_repo("agents.story.draft"));
        assert!(needs_declared_repo("agents.inbox.triage"));
        assert!(!needs_declared_repo("agents.session.launch"));
    }

    #[test]
    fn a_declared_repository_passes() {
        assert!(declared_repo(&input("/b"), Some(Ok(projects(&["/a", "/b"])))).is_ok());
    }
}
