#![allow(dead_code, unused_imports, unused_variables)] // ST-197 T-10 skeleton: removed by its implementation

use anvil_agents::key;
use anvil_agents::session::valid_name;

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
        todo!("ST-197 T-10")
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
        todo!("ST-197 T-10")
    }

    async fn verdicts<S: Store>(
        &self,
        input: &Value,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        todo!("ST-197 T-10")
    }
}

#[cfg(test)]
#[path = "agents_phase_docs_tests.rs"]
mod tests;
