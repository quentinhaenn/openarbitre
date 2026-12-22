//! Documents of a work item read from the store (ST-88, ST-197 T-10). Specs: `.ctdd/stories/ST-197/01_story.md`.

use anvil_agents::chantier::{Chantier, Phase, State};
use anvil_agents::session::valid_name;
use anvil_codegraph::rust::items::sha256_hex;

use super::chantier::read_stored;
use super::docs::{Revision, docs_digest, latest, revisions};
use super::*;

pub const DOCUMENTS: &str = "agents.story.documents";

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
            "closed, in_progress, to_validate, validated (by the pilot) or done.",
            true,
        ),
    ];
    vec![action(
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
    )]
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

/// Digest of a story as read: the documents, and the waiting hand-over when there is one (RG-197-9).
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
    pub(super) async fn documents<S: Store>(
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
        let phases = st.rec.phases.iter().map(|p| {
            object([
                ("name", text(&p.name)),
                ("state", text(progress::store_step(&st.rec, p).state)),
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
}

#[cfg(test)]
#[path = "agents_phase_docs_tests.rs"]
mod tests;
