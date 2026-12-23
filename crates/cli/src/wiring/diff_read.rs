//! `diff.excerpt` (ST-206 PR 1, RG-ST206-10, 11): lines of a file at a commit with context.
//! The declared-repository check is shared (`repo::declared`).

use std::path::{Path, PathBuf};

use anvil_core::{
    ActionDescriptor, ActionError, Change, ModuleStore, Output, Schema, Store, StoreError, Value,
    decode,
};
use anvil_diff::account::{self, PrContext};
use anvil_diff::carry::Carry;
use anvil_diff::comparison::{self, Outcome, Versions, key};
use anvil_diff::model::{Comparison, Status};
use anvil_diff::reads::{self, Content, ReadError};
use anvil_diff::{analyzers, checkout, compose, declared, report_zones, zones::Zones};
use anvil_sources::forge::pr_locator;

use super::diff_prepared::Kept;
use super::{COMPARISON, clone_of, diff_current, head_ok, present, refusal};
use crate::modules::foundation::{action, list, object, prop, string, text};
use crate::modules::repo::{int, refused};
use crate::store::{map_apply, map_store};

pub(super) fn descriptor() -> ActionDescriptor {
    action(
        "diff.excerpt",
        "Reads lines of a file at a commit, with context lines, from git objects only; never fetches.",
        vec![
            prop(
                "repo",
                "Absolute path of a repository of a declared project.",
                true,
                string(None),
            ),
            prop(
                "ref",
                "The commit to read: 40 hex or a full refs/ name.",
                true,
                string(Some(200)),
            ),
            prop("path", "A file path of the tree.", true, string(Some(4096))),
            prop(
                "side",
                "old or new: a label echoed back.",
                true,
                Schema::Enum(vec!["old".into(), "new".into()]),
            ),
            prop(
                "start",
                "First line of the range, from 1.",
                true,
                int(1, None),
            ),
            prop("end", "Last line of the range, from 1.", true, int(1, None)),
            prop(
                "context",
                "Context lines each side, 0 to 200.",
                true,
                int(0, Some(200)),
            ),
        ],
        vec![
            prop("ref", "The commit read, 40 hex.", true, string(None)),
            prop("path", "The path read.", true, string(None)),
            prop("side", "The side asked.", true, string(None)),
            prop(
                "range",
                "The range asked: start, end.",
                true,
                Schema::Object(vec![
                    prop("start", "First line.", true, int(1, None)),
                    prop("end", "Last line.", true, int(1, None)),
                ]),
            ),
            prop(
                "window",
                "The lines returned: start, end.",
                true,
                Schema::Object(vec![
                    prop("start", "First line.", true, int(1, None)),
                    prop("end", "Last line.", true, int(1, None)),
                ]),
            ),
            prop(
                "lines",
                "One entry per window line: line, text, in_range.",
                true,
                list(Schema::Object(vec![
                    prop("line", "Line number.", true, int(1, None)),
                    prop("text", "The line without its newline.", true, string(None)),
                    prop("in_range", "Inside the asked range.", true, Schema::Boolean),
                ])),
            ),
        ],
    )
}

pub(super) fn excerpt(input: &Value) -> Result<Output, ActionError> {
    let n = |k: &str| match input {
        Value::Object(o) => match o.get(k) {
            Some(Value::Int(i)) => u64::try_from(*i).unwrap_or(0),
            _ => 0,
        },
        _ => 0,
    };
    let txt = |k| text(input, k).unwrap_or_default();
    let (start, end, context) = (n("start"), n("end"), n("context"));
    let f = reads::read_file(Path::new(txt("repo")), txt("ref"), txt("path")).map_err(refused)?;
    let Content::Text(body) = f.content else {
        return Err(refused(ReadError::NotText));
    };
    let e = reads::excerpt(&body, start, end, context).map_err(refused)?;
    let int = |v: u64| Value::Int(i64::try_from(v).unwrap_or(i64::MAX));
    let span = |a, b| object([("start", int(a)), ("end", int(b))]);
    let lines = e
        .lines
        .iter()
        .map(|l| {
            object([
                ("line", int(l.line)),
                ("text", Value::Str(l.text.clone())),
                ("in_range", Value::Bool(l.in_range)),
            ])
        })
        .collect();
    Ok(object([
        ("ref", Value::Str(f.rev)),
        ("path", Value::Str(f.path)),
        ("side", Value::Str(txt("side").into())),
        ("range", span(start, end)),
        ("window", span(e.window.0, e.window.1)),
        ("lines", Value::List(lines)),
    ]))
}

/// The `body` writes of the comparison record in stamp order, those after the last Delete. The store has no
/// conditional write, so concurrent writers of one key can leave several; the first is the one that counts.
/// (`writes_of` sorts a Delete before every field write, so the cut is by stamp.)
pub(super) async fn bodies<S: Store>(
    view: &ModuleStore<'_, S>,
    key: &str,
) -> Result<Vec<Vec<u8>>, StoreError> {
    let writes = view.writes_of(COMPARISON, key).await?;
    let cut = writes
        .iter()
        .filter(|w| matches!(w.change, Change::Delete))
        .map(|w| w.stamp)
        .max();
    Ok(writes
        .into_iter()
        .filter(|w| cut.is_none_or(|d| w.stamp > d))
        .filter_map(|w| match w.change {
            Change::Field { name, value } if name.0 == "body" => Some(value.0),
            _ => None,
        })
        .collect())
}

/// The earliest body of the record: what every reader serves, never the record's current value (which a
/// concurrent writer, or a process killed before its restore, can leave on another body).
pub(super) async fn earliest_body<S: Store>(
    view: &ModuleStore<'_, S>,
    key: &str,
) -> Result<Option<String>, StoreError> {
    let all = bodies(view, key).await?;
    Ok(all
        .into_iter()
        .next()
        .and_then(|b| String::from_utf8(b).ok()))
}

/// Writes the comparison under its key unless it exists; `true` when written (RG-ST206-27).
/// A different body under the key, before or after the write, is the tool error `comparison_conflict`.
pub(super) async fn store_comparison<S: Store>(
    view: &ModuleStore<'_, S>,
    c: &Comparison,
) -> Result<bool, ActionError> {
    let body = anvil_diff::comparison::encode(c);
    let conflict = || {
        ActionError::tool_error(
            "comparison_conflict",
            format!(
                "comparison {}: a different body is stored under that key",
                c.key
            ),
        )
    };
    match earliest_body(view, &c.key).await.map_err(map_store)? {
        Some(old) if old == body => return Ok(false),
        Some(_) => return Err(conflict()),
        None => {}
    }
    let change = Change::field("body", body.as_bytes());
    view.apply(&[(COMPARISON.into(), c.key.clone(), change)])
        .await
        .map_err(map_apply)?;
    // No conditional write exists: another body in the log means a writer raced us. Readers serve the earliest
    // body only (`earliest_body`), so the record is safe before this point; putting the earliest body back
    // only makes the current value agree with it.
    let all = bodies(view, &c.key).await.map_err(map_store)?;
    if all.iter().all(|b| b == body.as_bytes()) {
        return Ok(true);
    }
    let first = all.into_iter().next().unwrap_or_default();
    let current = view.state(COMPARISON, &c.key).await.map_err(map_store)?;
    let current = present(current).and_then(|s| s.text("body"));
    if current.map(String::into_bytes).as_ref() != Some(&first) {
        let back = Change::field("body", &first);
        view.apply(&[(COMPARISON.into(), c.key.clone(), back)])
            .await
            .map_err(map_apply)?;
    }
    Err(conflict())
}

/// The stored comparison under `key`, if present and readable; always its earliest body.
pub(super) async fn stored_comparison<S: Store>(
    view: &ModuleStore<'_, S>,
    key: &str,
) -> Result<Option<Comparison>, ActionError> {
    let body = earliest_body(view, key).await.map_err(map_store)?;
    Ok(body
        .filter(|b| !comparison_unreadable(key, Some(b)))
        .and_then(|b| decode_comparison(&b)))
}

fn decode_comparison(body: &str) -> Option<Comparison> {
    Comparison::from_value(&decode(body)?).ok()
}

/// Whether the record `id` with `body` is not a comparison whose key is `sha256` of its key fields (RG-ST206-27).
pub(super) fn comparison_unreadable(id: &str, body: Option<&str>) -> bool {
    let Some(c) = body.and_then(decode_comparison) else {
        return true;
    };
    let versions = Versions {
        segmentation: c.segmentation.clone(),
        analyzers: c
            .analyzers
            .iter()
            .map(|a| (a.name.clone(), a.version.clone()))
            .collect(),
    };
    c.key != id || key(&versions, &c.base.requested_oid, &c.head) != id
}

/// The versions a current analysis has: `diff.report` and `diff.interpret` agree on them.
pub(super) fn shipped_versions() -> Versions {
    let all = analyzers::all();
    Versions::of(&all.iter().map(|a| a.as_ref()).collect::<Vec<_>>())
}

/// What a report of one comparison is composed from.
pub(super) struct Analysis {
    pub root: PathBuf,
    pub comparison: Comparison,
    pub pr: PrContext,
    zones: Zones,
    sources: declared::Sources,
}

impl Analysis {
    pub(super) fn new(root: PathBuf, comparison: Comparison, pr: PrContext) -> Self {
        let zones = report_zones(&root, &comparison.base.resolved, &comparison.head);
        let sources = declared::collect(&root, &comparison);
        Self {
            root,
            comparison,
            pr,
            zones,
            sources,
        }
    }

    pub(super) fn inputs(&self) -> compose::Inputs<'_> {
        compose::Inputs {
            root: &self.root,
            comparison: &self.comparison,
            zones: &self.zones,
            sources: &self.sources,
            repo: &self.pr.repo,
        }
    }
}

pub(super) fn report_descriptor() -> ActionDescriptor {
    ActionDescriptor {
        mutating: true,
        ..action(
            "diff.report",
            "Builds the deterministic report of a pull request head against its base from the local clone, storing the comparison and, for the current head of the pull request, the report; never fetches.",
            vec![
                prop("pr", "Pull request <owner>/<repo>#<n>.", true, string(None)),
                prop("head", "Head commit, 40 lowercase hex.", true, string(None)),
                prop(
                    "base",
                    "Base commit, 40 lowercase hex (default: the default branch).",
                    false,
                    string(None),
                ),
                prop(
                    "base_ref",
                    "Name of the base ref, required with base.",
                    false,
                    string(Some(200)),
                ),
            ],
            vec![
                prop("report", "The report.", true, Schema::Any),
                prop(
                    "id",
                    "Id of the stored report, when it is the current one of the pull request.",
                    false,
                    string(None),
                ),
                prop(
                    "comparison",
                    "The comparison; absent when unavailable.",
                    false,
                    Schema::Any,
                ),
            ],
        )
    }
}

fn input_invalid(m: &str) -> ActionError {
    refusal("pr_input_invalid", m)
}

/// `diff.report`: the stored comparison under its key, else built from the local clone (RG-ST206-42).
pub(super) async fn report<S: Store>(
    input: &Value,
    view: &ModuleStore<'_, S>,
    now: u64,
) -> Result<Output, ActionError> {
    let (owner, repo_name, n) = text(input, "pr")
        .and_then(pr_locator)
        .ok_or_else(|| input_invalid("pr must be <owner>/<repo>#<n>"))?;
    let head = text(input, "head")
        .filter(|h| head_ok(h))
        .ok_or_else(|| input_invalid("head must be 40 lowercase hex characters"))?;
    let (base, base_ref) = (text(input, "base"), text(input, "base_ref"));
    if base.is_some_and(|b| !head_ok(b))
        || base_ref.is_some_and(|r| r.is_empty() || r.starts_with('-') || r.len() > 200)
        || base.is_some() != base_ref.is_some()
    {
        return Err(input_invalid(
            "base is 40 lowercase hex and comes with base_ref, a ref name of at most 200 bytes",
        ));
    }
    // `current` as it was before the analysis (S6).
    let pr_key = format!("{owner}/{repo_name}#{n}").to_ascii_lowercase();
    let seen = diff_current::current(view, &pr_key).await?;
    let root = clone_of(view, owner, repo_name).await?;
    comparison::guards(&root).map_err(|e| refusal(e.id(), format!("{e:?}")))?;
    if !checkout::has_commit(&root, head) {
        return Err(refusal(
            "head_unavailable",
            "the head is not in the local clone",
        ));
    }
    let base_gone = || refusal("base_unavailable", "the base is not in the local clone");
    let (oid, requested_ref) = match base {
        Some(b) if checkout::has_commit(&root, b) => {
            (b.to_string(), base_ref.unwrap_or_default().to_string())
        }
        Some(_) => return Err(base_gone()),
        None => {
            let name = checkout::default_base(&root).ok_or_else(base_gone)?;
            (
                checkout::commit_sha(&root, &name).ok_or_else(base_gone)?,
                name,
            )
        }
    };
    let all = analyzers::all();
    let refs: Vec<&dyn comparison::Analyzer> = all.iter().map(|a| a.as_ref()).collect();
    let versions = shipped_versions();
    let mut pr = PrContext {
        repo: format!("{owner}/{repo_name}"),
        pr: u32::try_from(n).map_err(|_| input_invalid("pr number is over 4294967295"))?,
        requested_ref,
    };
    // `kept`: the place of this comparison in the file, when the stored one is missing.
    let (built, kept) = match stored_comparison(view, &key(&versions, &oid, head)).await? {
        Some(c) => (Outcome::Built(c), None),
        None => {
            // a base the caller named neither reads nor replaces the entry
            let data = text(input, "data_dir").filter(|_| base.is_none());
            let kept = data.and_then(|data| {
                let merge_base = comparison::merge_base(&root, &oid, head).ok()??;
                let data = Path::new(data);
                Kept::of(input, data, &pr_key, &versions, &merge_base, head).filter(Kept::current)
            });
            let built = match kept.as_ref().and_then(|k| k.read(&oid)) {
                Some(out) => out,
                None => {
                    let db = crate::modules::code::cache_db();
                    let (out, sound) = super::with_cached_index(&db, |index| {
                        comparison::build_checked(&root, &oid, head, &refs, &index)
                    })
                    .0
                    .map_err(|e| refusal(e.id(), format!("{e:?}")))?;
                    if let Some(kept) = kept.as_ref().filter(|_| sound) {
                        kept.write(&out);
                    }
                    out
                }
            };
            (built, kept)
        }
    };
    let data = diff_current::current_able(input, head, base.zip(base_ref), &pr.requested_ref);
    if data.is_some() {
        pr.repo.make_ascii_lowercase();
    }
    match built {
        Outcome::Unavailable { reason } => {
            let r = account::unavailable(&pr, &versions, (&oid, head), reason);
            match data {
                Some(data) => {
                    let body = diff_current::forge(input, "body_hash");
                    diff_current::unavailable(view, &data, r, seen.as_ref(), body).await
                }
                None => Ok(object([("report", r.to_value())])),
            }
        }
        Outcome::Built(c) => {
            if c.analyzers.iter().all(|a| a.status == Status::Ok)
                && let Err(e) = store_comparison(view, &c).await
            {
                if let Some(kept) = kept.filter(|_| e.id() == "comparison_conflict") {
                    kept.forget();
                }
                return Err(e);
            }
            let a = Analysis::new(root, c, pr);
            if let Some(data) = data {
                let body = diff_current::forge(input, "body_hash");
                let at = (body, i64::try_from(now).unwrap_or(i64::MAX));
                return diff_current::built(view, &data, &a, seen.as_ref(), at).await;
            }
            let r = compose::report(&a.inputs(), &a.pr, Carry::default(), None);
            Ok(object([
                ("report", r.to_value()),
                ("comparison", a.comparison.to_value()),
            ]))
        }
    }
}
