//! Documents of a work item in the store: `story_doc` records, one per revision (ST-197 RG-197-2, 3, 4, 19, 21).
//! Rules: `anvil_agents::work`. Specs: `.ctdd/stories/ST-197/01_story.md`.

use anvil_agents::chantier::State;
use anvil_agents::key::scoped;
use anvil_agents::refusal::{
    DOC_KIND_INVALID, DOC_UNKNOWN, INPUT_INVALID, PHASE_ROLE_REFUSED, PHASE_TRANSITION_REFUSED,
};
use anvil_agents::work::{DocKind, DocRef, doc_state, doc_text, docs_preimage, next_revision};
use anvil_codegraph::rust::items::sha256_hex;
use anvil_core::Status;

use super::chantier::{fence_under_lock, story_of, unknown_chantier, write_stored};
use super::scope::ProjectOf;
use super::session::{caller, lock};
use super::*;

pub const SUBMIT: &str = "agents.story.doc.submit";
pub const SHOW: &str = "agents.story.doc.show";
pub const NAMES: [&str; 2] = [SUBMIT, SHOW];

/// Record `<story>.<kind>.<n>`, scoped by project; fields `story`, `kind`, `n`, `author`, `role`, `at` (ms), `digest`, `text`, `project`.
pub(super) const DOC_CAT: &str = "story_doc";

pub fn descriptors() -> Vec<ActionDescriptor> {
    let submit = vec![
        word("kind", "sheet, da or review.", true),
        word("text", "The whole document, at most 256 KiB.", true),
    ];
    let show = vec![
        word("story", "Work item.", true),
        word(
            "kind",
            "sheet, da or review; absent: the latest of each.",
            false,
        ),
        prop("n", "Revision number.", false, int()),
        super::scope::project_input(),
    ];
    let row = vec![
        word("story", "Work item.", true),
        word("kind", "Document kind.", true),
        prop("n", "Revision number.", true, int()),
        word("author", "Session id.", true),
        word("role", "Role of the author.", true),
        word("at", "Time of the revision.", true),
        word("digest", "sha256 of the text, hex.", true),
        word("text", "The document.", true),
        word("ref", "`<story>.<kind>.<n>`.", true),
    ];
    vec![
        mutating(action(
            SUBMIT,
            "Writes a new revision of a document of your work item (role of its phase).",
            submit,
            vec![
                word("story", "Work item.", true),
                word("kind", "Document kind.", true),
                prop("n", "Revision number.", true, int()),
                word("digest", "sha256 of the stored text, hex.", true),
            ],
        )),
        action(
            SHOW,
            "Reads the revisions of the documents of a work item.",
            show,
            vec![prop("docs", "Revisions.", true, list(Schema::Object(row)))],
        ),
    ]
}

/// One stored revision.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Revision {
    pub doc: DocRef,
    /// Session id.
    pub author: String,
    pub role: String,
    pub at: u64,
    pub text: String,
}

/// Every revision of `story` in `project`, in kind order, latest first; a record that does not decode is an error.
pub(super) async fn revisions<S: Store>(
    view: &ModuleStore<'_, S>,
    project: &str,
    story: &str,
) -> Result<Vec<Revision>, ActionError> {
    let prefix = scoped(project, &format!("{story}."));
    let mut out = Vec::new();
    for (key, st) in view.records(DOC_CAT).await.map_err(map_store)? {
        if st.status != Status::Present || !key.starts_with(&prefix) {
            continue;
        }
        let row = || {
            Some(Revision {
                doc: DocRef {
                    story: st.text("story")?,
                    kind: DocKind::parse(&st.text("kind")?)?,
                    n: st.text("n")?.parse().ok()?,
                    digest: st.text("digest")?,
                },
                author: st.text("author")?,
                role: st.text("role")?,
                at: st.text("at")?.parse().ok()?,
                text: st.text("text")?,
            })
        };
        let Some(row) = row() else {
            let why = format!("story_doc {key}: a stored field does not decode");
            return Err(ActionError::tool_error("chantier_record_invalid", why));
        };
        if row.doc.story == story {
            out.push(row);
        }
    }
    out.sort_by_key(|r| (r.doc.kind as u8, std::cmp::Reverse(r.doc.n)));
    Ok(out)
}

/// The latest revision of each kind, from the result of `revisions`.
pub(super) fn latest(all: &[Revision]) -> Vec<Revision> {
    let mut out = all.to_vec();
    out.dedup_by_key(|r| r.doc.kind);
    out
}

/// sha256 of `work::docs_preimage` of `latest`; empty when there is none (RG-197-9, RG-197-20).
#[allow(dead_code, reason = "called by ST-204 and ST-211")]
pub(super) fn docs_digest(latest: &[Revision]) -> String {
    if latest.is_empty() {
        return String::new();
    }
    let refs: Vec<DocRef> = latest.iter().map(|r| r.doc.clone()).collect();
    sha256_hex(docs_preimage(&refs).as_bytes())
}

/// The latest revision of `kind`, for the freshness of a `cycle_doc_revision` (RG-197-21).
#[allow(dead_code, reason = "called by ST-204 and ST-211")]
pub(crate) async fn latest_doc_ref<S: Store>(
    view: &ModuleStore<'_, S>,
    project: &str,
    story: &str,
    kind: DocKind,
) -> Result<Option<DocRef>, String> {
    let all = revisions(view, project, story)
        .await
        .map_err(|e| format!("{e:?}"))?;
    Ok(all.into_iter().map(|r| r.doc).find(|d| d.kind == kind))
}

/// Whether this revision, with this digest, is stored in `project`; `Err` only when the store cannot be read (RG-197-21).
#[allow(dead_code, reason = "called by ST-204 and ST-211")]
pub(crate) async fn doc_ref_exists<S: Store>(
    view: &ModuleStore<'_, S>,
    project: &str,
    doc: &DocRef,
) -> Result<bool, String> {
    let all = revisions(view, project, &doc.story)
        .await
        .map_err(|e| format!("{e:?}"))?;
    Ok(all.iter().any(|r| r.doc == *doc))
}

fn refusal(id: &'static str, field: &str, why: &str) -> ActionError {
    Refusal::new(id, field, why).to_action_error()
}

fn row(r: Revision) -> Result<Value, ActionError> {
    let Some(at) = progress::iso(r.at) else {
        let why = format!("story_doc {}: time out of range", r.doc.id());
        return Err(ActionError::tool_error("chantier_record_invalid", why));
    };
    let id = r.doc.id();
    Ok(object([
        ("story", Value::Str(r.doc.story)),
        ("kind", Value::Str(r.doc.kind.word().into())),
        ("n", Value::Int(r.doc.n.into())),
        ("author", Value::Str(r.author)),
        ("role", Value::Str(r.role)),
        ("at", Value::Str(at)),
        ("digest", Value::Str(r.doc.digest)),
        ("text", Value::Str(r.text)),
        ("ref", Value::Str(id)),
    ]))
}

/// RG-197-4: a session reads its project; the pilot names one, else the work item's, else the only one.
async fn doc_show<S: Store>(input: &Value, ctx: &Context<'_, S>) -> Result<Output, ActionError> {
    let Value::Object(o) = input else {
        return Err(refusal(INPUT_INVALID, "story", "an object"));
    };
    let story = s(input, "story");
    let kind = input_text(input, "kind");
    let n = match o.get("n") {
        Some(Value::Int(n)) => Some(*n),
        _ => None,
    };
    if n.is_some() && kind.is_none() {
        return Err(refusal(INPUT_INVALID, "n", "needs `kind`"));
    }
    let project = match scope::caller_project(ctx).await? {
        Some(mine) => mine,
        None => match s(input, "project") {
            given if !given.is_empty() => given,
            _ => match scope::resolve(ctx, "chantier", &story, "").await? {
                scope::Found::One { state, .. } => state.text("project").unwrap_or_default(),
                _ => match scope::Registry(ctx.projects).names().as_slice() {
                    [only] => only.clone(),
                    _ => String::new(),
                },
            },
        },
    };
    let mut rows = revisions(&ctx.store, &project, &story).await?;
    if let Some(word) = kind {
        let kind = DocKind::parse(word);
        rows.retain(|r| Some(r.doc.kind) == kind);
        if let (Some(n), Some(_)) = (n, kind) {
            rows.retain(|r| i64::from(r.doc.n) == n);
            if rows.is_empty() {
                return Err(refusal(DOC_UNKNOWN, "n", "no such revision"));
            }
        }
    } else {
        rows = latest(&rows);
    }
    let docs = rows.into_iter().map(row).collect::<Result<_, _>>()?;
    Ok(object([("docs", Value::List(docs))]))
}

impl<R: anvil_core::Repo> Agents<R> {
    /// `doc.submit` (a proven session on its own work item) and `doc.show`.
    pub(super) async fn docs_action<S: Store>(
        &self,
        action: &str,
        input: &Value,
        ctx: &Context<'_, S>,
    ) -> Result<Output, ActionError> {
        if action == SHOW {
            return doc_show(input, ctx).await;
        }
        let Some(by) = caller(&ctx.store, ctx.principal.session()).await? else {
            let why = "a proven session";
            return Err(refusal(PHASE_TRANSITION_REFUSED, "chantier", why));
        };
        self.seam("called");
        let data = self.data()?;
        let _lock = lock(&data)?;
        let name = by.chantier.clone();
        let st = write_stored(ctx, &name, "")
            .await?
            .ok_or_else(unknown_chantier)?;
        if story_of(&name).is_none() {
            let why = "only a work item named after a story has documents";
            return Err(refusal(PHASE_TRANSITION_REFUSED, "chantier", why));
        }
        let by = fence_under_lock(ctx, &st, &by).await?;
        let owner = DocKind::parse(&s(input, "kind")).and_then(|kind| {
            let phase = st.rec.phases.iter().find(|p| p.name == kind.word())?;
            Some((kind, phase))
        });
        let Some((kind, phase)) = owner else {
            let why = "sheet, da or review, with its phase in the cycle";
            return Err(refusal(DOC_KIND_INVALID, "kind", why));
        };
        let not_yours = || refusal(PHASE_ROLE_REFUSED, "phase", "not your phase or role");
        if !phase.roles.contains(&by.role) {
            return Err(not_yours());
        }
        let all = revisions(&ctx.store, &st.project, &name).await?;
        let last = all
            .iter()
            .find(|r| r.doc.kind == kind)
            .map_or(0, |r| r.doc.n);
        // ponytail: two devices writing one story can collide on the id; one writing device; a stamp-based id then
        let n =
            next_revision(doc_state(last, phase.state), last).map_err(|r| r.to_action_error())?;
        if phase.state != State::InProgress {
            return Err(not_yours());
        }
        let text = doc_text(&s(input, "text")).map_err(|r| r.to_action_error())?;
        let doc = DocRef {
            digest: sha256_hex(text.as_bytes()),
            story: name,
            kind,
            n,
        };
        let fields = vec![
            ("story", doc.story.clone()),
            ("kind", kind.word().to_string()),
            ("n", n.to_string()),
            ("author", by.id),
            ("role", by.role),
            ("at", ctx.clock.now().to_string()),
            ("digest", doc.digest.clone()),
            ("text", text),
            ("project", st.project.clone()),
        ];
        let w = record(DOC_CAT, &scoped(&st.project, &doc.id()), fields);
        ctx.store.apply(&w).await.map_err(map_apply)?;
        Ok(object([
            ("story", Value::Str(doc.story)),
            ("kind", Value::Str(kind.word().into())),
            ("n", Value::Int(n.into())),
            ("digest", Value::Str(doc.digest)),
        ]))
    }
}

#[cfg(test)]
#[path = "agents_docs_tests.rs"]
mod tests;
