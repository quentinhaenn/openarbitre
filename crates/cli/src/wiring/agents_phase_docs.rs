//! Phase documents of a story read from its `.ctdd` files, and the pilot's verdict on a waiting
//! phase (ST-88). Specs: `.ctdd/stories/ST-88/02_specs.md`. The tool never writes the repository.

use std::path::Path;
use std::time::SystemTime;

use anvil_agents::key;
use anvil_agents::session::valid_name;
use sha2::{Digest, Sha256};

use super::progress::{
    check, edited, made, names, plain_dir, read_state, regular, roots_of, shown_root, stories_of,
};
use super::session::{hex, lock};
use super::*;

pub const DOCUMENTS: &str = "agents.story.documents";
pub const VERDICT: &str = "agents.story.verdict";
pub const VERDICTS: &str = "agents.story.verdicts";
pub const NAMES: [&str; 3] = [DOCUMENTS, VERDICT, VERDICTS];

const CAT: &str = "phase_verdict";
const NOTE_MAX: usize = 500;
/// The only files read; any other name in a story directory is ignored.
const FILES: [&str; 8] = [
    "01_story.md",
    "02_specs.md",
    "03_architecture.md",
    "04_plan.md",
    "05_devil.md",
    "05_da_review.md",
    "07_review.md",
    "arbitrations.md",
];

pub fn descriptors() -> Vec<ActionDescriptor> {
    let repos = || {
        prop(
            "repo",
            "Absolute repository paths (at most 20) whose .ctdd/stories are read.",
            true,
            list(string(None)),
        )
    };
    let doc = vec![
        word("name", "File name.", true),
        word("text", "File content, plain text.", true),
    ];
    let phase = vec![
        word("name", "Phase name.", true),
        word(
            "state",
            "closed, in_progress, to_validate, validated, done, skipped, admin_closed, deferred, abandoned or unknown.",
            true,
        ),
        prop(
            "moved_without_verdict",
            "Validated or done with no approval recorded here, in a story that has verdicts.",
            true,
            Schema::Boolean,
        ),
    ];
    let row = vec![
        word("story", "Story name.", true),
        word("phase", "Phase name.", true),
        word("verdict", "approve or changes.", true),
        word("note", "The pilot's note.", true),
        word(
            "state",
            "pending, or stale when the files changed since.",
            true,
        ),
        word(
            "source",
            "Copy of the story the verdict was given on.",
            true,
        ),
        word(
            "digest",
            "Digest of the files the verdict was given on.",
            true,
        ),
        word(
            "project",
            "Project of the verdict, empty for a legacy record.",
            false,
        ),
    ];
    let pilot = |a| ActionDescriptor {
        pilot_only: true,
        ..mutating(a)
    };
    vec![
        action(
            DOCUMENTS,
            "Reads the phase documents of a story from its newest copy.",
            vec![word("story", "Story name.", true), repos()],
            vec![
                prop(
                    "found",
                    "A copy of the story exists.",
                    true,
                    Schema::Boolean,
                ),
                word("source", "Root of the copy read.", true),
                word("digest", "Digest of the files read.", true),
                prop(
                    "disagree",
                    "Roots of other copies whose files differ.",
                    true,
                    list(string(None)),
                ),
                word(
                    "progress_source",
                    "Root of the copy that supplied the progress listed, when its files differ from those read; else empty.",
                    true,
                ),
                prop("docs", "Documents.", true, list(Schema::Object(doc))),
                prop("phases", "Phases.", true, list(Schema::Object(phase))),
            ],
        ),
        pilot(action(
            VERDICT,
            "Records the pilot's verdict on a waiting phase; the orchestrator applies it.",
            vec![
                word("story", "Story name.", true),
                repos(),
                word("phase", "Phase name, waiting for the pilot.", true),
                word("verdict", "approve or changes.", true),
                word(
                    "note",
                    "Required with changes, at most 500 characters.",
                    false,
                ),
                word("digest", "Digest read with the documents.", true),
                word("source", "Source read with the documents.", true),
            ],
            vec![word("digest", "Digest the verdict is bound to.", true)],
        )),
        action(
            VERDICTS,
            "Lists the verdicts still waiting to be applied, pending or stale.",
            vec![
                word("story", "Only this story, else all.", false),
                repos(),
                super::scope::project_input(),
            ],
            vec![prop(
                "verdicts",
                "Verdicts.",
                true,
                list(Schema::Object(row)),
            )],
        ),
    ]
}

/// One copy of a story's directory, read within the ST-52 limits.
struct Copy {
    source: String,
    docs: Vec<(String, String)>,
    phases: Vec<(String, &'static str)>,
    digest: String,
    /// Changed since its worktree was made, then its date: the order of ST-233 R-3.
    rank: (bool, SystemTime),
}

/// The copy of `story` (lowercase) under `root`; nothing when a symlink is on the way.
fn read_copy(root: &Path, story: &str) -> Option<Copy> {
    let stories = stories_of(root)?;
    let dir = names(&stories)
        .into_iter()
        .find(|d| d.to_lowercase() == story)?;
    let dir = stories.join(dir);
    plain_dir(&dir).then_some(())?;
    let meta = regular(&dir.join("state.json"))?;
    let state = std::fs::read_to_string(dir.join("state.json")).ok()?;
    let mut sha = Sha256::new();
    sha.update(state.as_bytes());
    let mut docs = Vec::new();
    for name in FILES {
        let Some(text) =
            regular(&dir.join(name)).and_then(|_| std::fs::read_to_string(dir.join(name)).ok())
        else {
            continue;
        };
        sha.update(name.as_bytes());
        sha.update([0]);
        sha.update(text.as_bytes());
        docs.push((name.to_string(), text));
    }
    let at = meta.modified().unwrap_or(SystemTime::UNIX_EPOCH);
    let phases = read_state(&state)
        .map(|p| p.steps.into_iter().map(|s| (s.name, s.state)).collect())
        .unwrap_or_default();
    Some(Copy {
        source: root.to_string_lossy().into_owned(),
        docs,
        phases,
        digest: hex(&sha.finalize()),
        rank: (edited(made(root), at), at),
    })
}

/// A checkout, or a worktree named after the story (`st-52`, `st-52-w1`, never `st-520`); other
/// agents' worktrees never count.
fn own_root(root: &Path, story: &str) -> bool {
    let in_worktrees = root
        .parent()
        .is_some_and(|p| p.ends_with(".claude/worktrees"));
    !in_worktrees
        || root
            .file_name()
            .and_then(|n| {
                n.to_string_lossy()
                    .to_lowercase()
                    .strip_prefix(story)
                    .map(|r| r.is_empty() || r.starts_with('-'))
            })
            .unwrap_or(false)
}

/// The newest copy (checkout first on a tie) and the roots of the others that differ.
fn newest(repos: &[String], story: &str) -> Option<(Copy, Vec<String>)> {
    let mut all: Vec<Copy> = Vec::new();
    for repo in repos {
        let mut checkout = None;
        for (i, root) in roots_of(Path::new(repo)).into_iter().enumerate() {
            let Some(c) = own_root(&root, story)
                .then(|| read_copy(&root, story))
                .flatten()
            else {
                continue;
            };
            if i == 0 {
                checkout = Some(c.digest.clone());
            } else if checkout.as_ref() == Some(&c.digest) {
                continue; // the checkout's very files, only dated again by a merge
            }
            all.push(c);
        }
    }
    let mut best = 0;
    for (i, c) in all.iter().enumerate() {
        if c.rank > all[best].rank {
            best = i;
        }
    }
    (!all.is_empty()).then(|| {
        let c = all.remove(best);
        let other = all.into_iter().filter(|o| o.digest != c.digest);
        let other: Vec<String> = other.map(|o| o.source).collect();
        (c, other)
    })
}

/// Root of the copy that supplied the progress listed, when its files differ from those of `c`.
fn progress_source(repos: &[String], story: &str, c: &Copy) -> String {
    let home = repos.iter().find(|r| Path::new(&c.source).starts_with(r));
    let shown = home.and_then(|r| shown_root(Path::new(r), story));
    shown
        .filter(|root| read_copy(root, story).is_none_or(|o| o.digest != c.digest))
        .map(|root| root.to_string_lossy().into_owned())
        .unwrap_or_default()
}

fn story_key(input: &Value) -> Result<String, ActionError> {
    let story = s(input, "story").to_lowercase();
    if valid_name(&story) {
        return Ok(story);
    }
    Err(ActionError::refusal(
        "path_refused",
        "story: lowercase letters, digits and `-` only",
    ))
}

fn text(v: &str) -> Value {
    Value::Str(v.into())
}

impl<R: anvil_core::Repo> Agents<R> {
    pub(super) async fn phase_docs_action<S: Store>(
        &self,
        name: &str,
        input: &Value,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        let repos = strings(input, "repo");
        check(&repos)?;
        match name {
            DOCUMENTS => self.documents(input, &repos, ctx).await,
            VERDICT => self.verdict(input, &repos, ctx).await,
            _ => self.verdicts(input, &repos, ctx).await,
        }
    }

    /// The stored verdicts as `(phase, verdict)` of `story`, any digest.
    async fn recorded<S: Store>(
        ctx: &Context<'_, S>,
        story: &str,
        project: Option<&str>,
    ) -> Result<Vec<(String, String)>, ActionError> {
        let who = scope::caller_project(ctx).await?;
        let reg = scope::Registry(ctx.projects);
        let mut out = Vec::new();
        for r in scope::rows(&ctx.store, &reg, scope::Scope::of(&who), CAT).await? {
            let Some(phase) = r.name.strip_prefix(&format!("{story}.")) else {
                continue;
            };
            if project.is_none_or(|p| r.project == p) {
                out.push((
                    phase.to_string(),
                    r.state.text("verdict").unwrap_or_default(),
                ));
            }
        }
        Ok(out)
    }

    /// The project of a story (RG-134-2): its work item's, else the owner of the repository
    /// the copy was read in.
    async fn story_project<S: Store>(
        ctx: &Context<'_, S>,
        story: &str,
        repos: &[String],
        source: &str,
    ) -> Result<String, ActionError> {
        if let Ok(Some((_, st))) = scope::read(ctx, "chantier", story, "").await
            && let Some(p) = st.text("project").filter(|p| !p.is_empty())
        {
            return Ok(p);
        }
        let reg = scope::Registry(ctx.projects);
        let home = repos.iter().find(|r| Path::new(source).starts_with(r));
        scope::project_of_repo(&reg, home.map_or("", String::as_str))
    }

    async fn documents<S: Store>(
        &self,
        input: &Value,
        repos: &[String],
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        let story = story_key(input)?;
        let Some((c, other)) = newest(repos, &story) else {
            return Ok(object([
                ("found", Value::Bool(false)),
                ("source", text("")),
                ("digest", text("")),
                ("disagree", Value::List(vec![])),
                ("progress_source", text("")),
                ("docs", Value::List(vec![])),
                ("phases", Value::List(vec![])),
            ]));
        };
        let project = Self::story_project(ctx, &story, repos, &c.source)
            .await
            .ok();
        let given = Self::recorded(ctx, &story, project.as_deref()).await?;
        // Phases before the first verdict predate verdicts: never flagged.
        let first = c
            .phases
            .iter()
            .position(|(n, _)| given.iter().any(|(p, _)| p == n));
        let phases = c.phases.iter().enumerate().map(|(i, (n, st))| {
            let approved = given.iter().any(|(p, v)| p == n && v == "approve");
            let moved =
                matches!(*st, "validated" | "done") && first.is_some_and(|f| i >= f) && !approved;
            object([
                ("name", text(n)),
                ("state", text(st)),
                ("moved_without_verdict", Value::Bool(moved)),
            ])
        });
        let docs = c
            .docs
            .iter()
            .map(|(n, t)| object([("name", text(n)), ("text", text(t))]));
        Ok(object([
            ("found", Value::Bool(true)),
            ("source", text(&c.source)),
            ("digest", text(&c.digest)),
            (
                "disagree",
                Value::List(other.iter().map(|o| text(o)).collect()),
            ),
            ("progress_source", text(&progress_source(repos, &story, &c))),
            ("docs", Value::List(docs.collect())),
            ("phases", Value::List(phases.collect())),
        ]))
    }

    async fn verdict<S: Store>(
        &self,
        input: &Value,
        repos: &[String],
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        let story = story_key(input)?;
        let (phase, verdict) = (s(input, "phase"), s(input, "verdict"));
        let note = s(input, "note").trim().to_string();
        let bad = |why: &str| Err(ActionError::refusal("input_invalid", why.to_string()));
        if verdict != "approve" && verdict != "changes" {
            return bad("verdict: approve or changes");
        }
        if note.chars().count() > NOTE_MAX {
            return bad("note: at most 500 characters");
        }
        if verdict == "changes" && note.is_empty() {
            return Err(ActionError::refusal(
                "note_required",
                "changes needs a note",
            ));
        }
        let _lock = lock(&self.data()?)?;
        let Some((c, _)) = newest(repos, &story) else {
            return Err(ActionError::refusal(
                "story_unknown",
                format!("no copy of {story}"),
            ));
        };
        if c.digest != s(input, "digest") || c.source != s(input, "source") {
            let why = "the story files changed since they were read: read them again";
            return Err(ActionError::refusal("gesture_changed", why));
        }
        if !c
            .phases
            .iter()
            .any(|(n, st)| *n == phase && *st == "to_validate")
        {
            let why = format!("{phase} is not waiting for the pilot");
            return Err(ActionError::refusal("phase_not_waiting", why));
        }
        let fields = vec![
            ("verdict", verdict),
            ("note", note),
            ("digest", c.digest.clone()),
            ("source", c.source.clone()),
        ];
        let project = Self::story_project(ctx, &story, repos, &c.source).await?;
        scope::adopt_now(ctx).await?;
        let mut fields = fields;
        fields.push(("project", project.clone()));
        let w = record(
            CAT,
            &key::scoped(&project, &format!("{story}.{phase}")),
            fields,
        );
        ctx.store.apply(&w).await.map_err(map_apply)?;
        Ok(object([("digest", text(&c.digest))]))
    }

    async fn verdicts<S: Store>(
        &self,
        input: &Value,
        repos: &[String],
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        let only = match s(input, "story").as_str() {
            "" => String::new(),
            _ => story_key(input)?,
        };
        let mut rows = Vec::new();
        let (who, pick) = (scope::caller_project(ctx).await?, s(input, "project"));
        let reg = scope::Registry(ctx.projects);
        for r in scope::rows(&ctx.store, &reg, scope::Scope::of(&who), CAT).await? {
            let Some((story, phase)) = r.name.split_once('.') else {
                continue;
            };
            if (!only.is_empty() && story != only) || (!pick.is_empty() && r.project != pick) {
                continue;
            }
            let st = r.state;
            let (digest, source) = (st.text("digest"), st.text("source"));
            let now = newest(repos, story).map(|(c, _)| c);
            let waiting = now.as_ref().is_none_or(|c| {
                c.phases
                    .iter()
                    .any(|(n, s)| n == phase && *s == "to_validate")
            });
            if !waiting {
                continue; // applied: the phase moved on
            }
            let same = now.as_ref().is_some_and(|c| {
                Some(&c.digest) == digest.as_ref() && Some(&c.source) == source.as_ref()
            });
            let field = |k: &str| st.text(k).unwrap_or_default();
            rows.push(object([
                ("story", text(story)),
                ("project", text(&r.project)),
                ("phase", text(phase)),
                ("verdict", text(&field("verdict"))),
                ("note", text(&field("note"))),
                ("state", text(if same { "pending" } else { "stale" })),
                ("source", text(&field("source"))),
                ("digest", text(&field("digest"))),
            ]));
        }
        Ok(object([("verdicts", Value::List(rows))]))
    }
}

#[cfg(test)]
#[path = "agents_phase_docs_tests.rs"]
mod tests;
