//! Documents of a work item read from the store, and the pilot's verdict on its waiting phase
//! (ST-88, ST-197 T-10). Specs: `.ctdd/stories/ST-197/01_story.md`.

use anvil_agents::chantier::{Chantier, Phase, State};
use anvil_agents::key;
use anvil_agents::session::valid_name;
use anvil_codegraph::rust::items::sha256_hex;

use super::chantier::{read_stored, stored_from, write_stored};
use super::docs::{Revision, docs_digest, latest, revisions};
use super::session::lock;
use super::*;

pub const DOCUMENTS: &str = "agents.story.documents";
pub const VERDICT: &str = "agents.story.verdict";
pub const VERDICTS: &str = "agents.story.verdicts";
pub const NAMES: [&str; 3] = [DOCUMENTS, VERDICT, VERDICTS];

const CAT: &str = "phase_verdict";
const NOTE_MAX: usize = 500;
pub fn descriptors() -> Vec<ActionDescriptor> {
    let doc = vec![
        word("name", "Document kind: sheet, da or review.", true),
        word("text", "Document content, plain text.", true),
        prop("n", "Revision number.", true, int()),
        word("at", "When the revision was written, ISO.", true),
    ];
    let phase = vec![
        word("name", "Phase name.", true),
        word(
            "state",
            "closed, in_progress, to_validate, validated or skipped.",
            true,
        ),
        prop(
            "moved_without_verdict",
            "Validated with no approval recorded here, in a story that has verdicts.",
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
            "pending, or stale when the documents changed since.",
            true,
        ),
        word(
            "digest",
            "Digest of the documents the verdict was given on.",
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
            "Reads the latest cycle documents and the phases of a story.",
            vec![
                word("story", "Story name.", true),
                super::scope::project_input(),
            ],
            vec![
                prop(
                    "found",
                    "A work item of that name exists.",
                    true,
                    Schema::Boolean,
                ),
                word(
                    "digest",
                    "Digest of the documents read and of the hand-over that waits, if any; empty when neither.",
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
                super::scope::project_input(),
                word("phase", "Phase name, waiting for the pilot.", true),
                word("verdict", "approve or changes.", true),
                word(
                    "note",
                    "Required with changes, at most 500 characters.",
                    false,
                ),
                word("digest", "Digest read with the documents.", true),
            ],
            vec![word("digest", "Digest the verdict is bound to.", true)],
        )),
        action(
            VERDICTS,
            "Lists the verdicts still waiting to be applied, pending or stale.",
            vec![
                word("story", "Only this story, else all.", false),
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

fn waiting(rec: &Chantier) -> Option<&Phase> {
    rec.phases.iter().find(|p| p.state == State::ToValidate)
}

/// What a verdict is bound to: the documents, and the waiting hand-over when there is one (RG-197-9).
fn digest(rec: &Chantier, latest: &[Revision]) -> String {
    let docs = docs_digest(latest);
    // the count of hand-overs, not `round`: an amend starts the rounds again
    let n = rec.history.iter().filter(|e| e.kind == "submitted").count();
    match waiting(rec) {
        Some(p) => sha256_hex(format!("{docs}\0{}\0{n}", p.name).as_bytes()),
        None => docs,
    }
}

impl<R: anvil_core::Repo> Agents<R> {
    pub(super) async fn phase_docs_action<S: Store>(
        &self,
        name: &str,
        input: &Value,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        match name {
            DOCUMENTS => self.documents(input, ctx).await,
            VERDICT => self.verdict(input, ctx).await,
            _ => self.verdicts(input, ctx).await,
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

    async fn documents<S: Store>(
        &self,
        input: &Value,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        let story = story_key(input)?;
        let Some(st) = read_stored(ctx, &story, &s(input, "project")).await? else {
            return Ok(object([
                ("found", Value::Bool(false)),
                ("digest", text("")),
                ("docs", Value::List(vec![])),
                ("phases", Value::List(vec![])),
            ]));
        };
        // the record before the documents: a change in between only makes the digest stale
        let docs = latest(&revisions(&ctx.store, &st.project, &story).await?);
        let project = Some(st.project.as_str()).filter(|p| !p.is_empty());
        let given = Self::recorded(ctx, &story, project).await?;
        // Phases before the first verdict predate verdicts: never flagged.
        let first = st
            .rec
            .phases
            .iter()
            .position(|p| given.iter().any(|(n, _)| *n == p.name));
        let phases = st.rec.phases.iter().enumerate().map(|(i, p)| {
            let approved = given.iter().any(|(n, v)| *n == p.name && v == "approve");
            let moved = p.state == State::Validated && first.is_some_and(|f| i >= f) && !approved;
            object([
                ("name", text(&p.name)),
                ("state", text(p.state.as_str())),
                ("moved_without_verdict", Value::Bool(moved)),
            ])
        });
        let digest = digest(&st.rec, &docs);
        let mut rows = Vec::new();
        for r in docs {
            let Some(at) = progress::iso(r.at) else {
                let why = format!("story_doc {}: time out of range", r.doc.id());
                return Err(ActionError::tool_error("chantier_record_invalid", why));
            };
            rows.push(object([
                ("name", text(r.doc.kind.word())),
                ("text", text(&r.text)),
                ("n", Value::Int(r.doc.n.into())),
                ("at", text(&at)),
            ]));
        }
        Ok(object([
            ("found", Value::Bool(true)),
            ("digest", text(&digest)),
            ("docs", Value::List(rows)),
            ("phases", Value::List(phases.collect())),
        ]))
    }

    async fn verdict<S: Store>(
        &self,
        input: &Value,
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
        self.seam("called");
        let _lock = lock(&self.data()?)?;
        let Some(st) = write_stored(ctx, &story, &s(input, "project")).await? else {
            return Err(ActionError::refusal(
                "story_unknown",
                format!("no work item {story}"),
            ));
        };
        if waiting(&st.rec).is_none_or(|p| p.name != phase) {
            let why = format!("{phase} is not waiting for the pilot");
            return Err(ActionError::refusal("phase_not_waiting", why));
        }
        let docs = latest(&revisions(&ctx.store, &st.project, &story).await?);
        let digest = digest(&st.rec, &docs);
        if digest != s(input, "digest") {
            let why = "the story changed since it was read: read it again";
            return Err(ActionError::refusal("gesture_changed", why));
        }
        let fields = vec![
            ("verdict", verdict),
            ("note", note),
            ("digest", digest.clone()),
            ("project", st.project.clone()),
        ];
        let id = key::scoped(&st.project, &format!("{story}.{phase}"));
        let w = record(CAT, &id, fields);
        ctx.store.apply(&w).await.map_err(map_apply)?;
        Ok(object([("digest", text(&digest))]))
    }

    async fn verdicts<S: Store>(
        &self,
        input: &Value,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        let only = match s(input, "story").as_str() {
            "" => String::new(),
            _ => story_key(input)?,
        };
        let mut rows = Vec::new();
        let (who, pick) = (scope::caller_project(ctx).await?, s(input, "project"));
        let reg = scope::Registry(ctx.projects);
        let who = scope::Scope::of(&who);
        let items = scope::rows(&ctx.store, &reg, who, super::chantier::CAT).await?;
        for r in scope::rows(&ctx.store, &reg, who, CAT).await? {
            let Some((story, phase)) = r.name.split_once('.') else {
                continue;
            };
            if (!only.is_empty() && story != only) || (!pick.is_empty() && r.project != pick) {
                continue;
            }
            let mut same_name = items.iter().filter(|c| c.name == story);
            let Some(c) = same_name.find(|c| c.project == r.project) else {
                continue;
            };
            let Some(item) = stored_from(&c.key, &c.state)? else {
                continue;
            };
            if waiting(&item.rec).is_none_or(|p| p.name != phase) {
                continue; // applied: the phase moved on
            }
            let docs = latest(&revisions(&ctx.store, &r.project, story).await?);
            let field = |k: &str| r.state.text(k).unwrap_or_default();
            let same = field("digest") == digest(&item.rec, &docs);
            rows.push(object([
                ("story", text(story)),
                ("project", text(&r.project)),
                ("phase", text(phase)),
                ("verdict", text(&field("verdict"))),
                ("note", text(&field("note"))),
                ("state", text(if same { "pending" } else { "stale" })),
                ("digest", text(&field("digest"))),
            ]));
        }
        Ok(object([("verdicts", Value::List(rows))]))
    }
}

#[cfg(test)]
#[path = "agents_phase_docs_tests.rs"]
mod tests;
