//! Phase submission (RG-208-21): check evidence, then fence and submit atomically.
use crate::chantier::{Chantier, Step, Submission, Submitter};
use crate::cycle::{FileFact, Zone};
use crate::precheck::{
    Changed, CodeInput, Finding, Outcome, cycle_docs_in_repo, precheck_code, precheck_sheet,
    tasks_not_done,
};
use crate::refusal::{DOC_CHANGED, PRECHECK_FAILED, Refusal};
use crate::sheet::parse_sheet;
use crate::work::{DocKind, DocRef, TaskStatus};
use anvil_core::{ActionError, Clock};

pub fn precheck_failed(why: String) -> ActionError {
    Refusal::new(PRECHECK_FAILED, "phase", why).to_action_error()
}

fn show(f: &Finding) -> String {
    format!("{} {}:{}", f.rule, f.file, f.line)
}

pub fn missing_document(
    story: bool,
    phase: &str,
    start: u64,
    documents: impl IntoIterator<Item = (DocKind, u64)>,
) -> Option<Finding> {
    if !story {
        return None;
    }
    let (rule, kind) = match phase {
        "sheet" | "skeleton" | "code" => ("sheet_missing", DocKind::Sheet),
        "da" => ("document_missing", DocKind::Da),
        "review" => ("document_missing", DocKind::Review),
        _ => return None,
    };
    let has = documents
        .into_iter()
        .any(|(doc, at)| doc == kind && (kind == DocKind::Sheet || at >= start));
    (!has).then(|| Finding {
        rule,
        file: kind.word().into(),
        line: 0,
    })
}

/// This check precedes any checkout access and still applies without a working copy.
pub fn require_document(
    item: &Chantier,
    story: bool,
    phase: &str,
    documents: impl IntoIterator<Item = (DocKind, u64)>,
) -> Result<(), ActionError> {
    let start = (item.attempt() as usize)
        .checked_sub(1)
        .and_then(|i| item.history.get(i))
        .map_or(0, |e| e.at);
    match missing_document(story, phase, start, documents) {
        Some(f) => Err(precheck_failed(show(&f))),
        None => Ok(()),
    }
}

/// Strictest zone of the sheet's files: a file with no zone, or in the Full-paths list counts `Full`; none gives `None`.
pub fn strictest_zone(files: &[FileFact]) -> Option<Zone> {
    let rank = |f: &FileFact| match f.zone {
        Some(_) if f.full_path => 2,
        Some(Zone::Gen) => 0,
        Some(Zone::Std) => 1,
        Some(Zone::Full) | None => 2,
    };
    let top = files.iter().map(rank).max()?;
    Some([Zone::Gen, Zone::Std, Zone::Full][top])
}

/// The rule ids the tasks of the sheet `text` cite, sorted, once each.
pub fn cited_of(text: &str, num: &str) -> Vec<String> {
    let mut cited: Vec<String> = parse_sheet(text, num)
        .tasks
        .iter()
        .flat_map(|t| t.rules.clone().unwrap_or_default())
        .collect();
    cited.sort();
    cited.dedup();
    cited
}

/// Evidence to persist with the handover. The adapter owns the concrete C-TDD lock format.
#[derive(Default)]
pub struct Checked<L> {
    pub warnings: Vec<String>,
    pub lock: Option<L>,
    pub zone: Option<&'static str>,
}

pub struct Check<'a> {
    pub item: &'a Chantier,
    pub phase: &'a str,
    pub story: &'a str,
    pub num: &'a str,
    pub sheet: &'a str,
    pub lightened: bool,
    pub base: &'a dyn Fn(&str) -> Option<Zone>,
    pub own: &'a dyn Fn(&str) -> Option<Zone>,
}

/// Run only the reads needed by this phase, in refusal order (RG-76-5, RG-197-26).
pub async fn check_submit<L: Default>(
    check: Check<'_>,
    changed: impl FnOnce() -> Result<Vec<Changed>, String>,
    laws: impl FnOnce() -> Result<Vec<Finding>, String>,
    seal: impl FnOnce(&[String]) -> Result<L, Vec<Finding>>,
    tasks: impl AsyncFnOnce() -> Result<Vec<(String, TaskStatus)>, ActionError>,
    violations: impl FnOnce(&str, &[String], &[String]) -> Result<Vec<Finding>, String>,
) -> Result<Checked<L>, ActionError> {
    let Check {
        item,
        phase,
        story,
        num,
        sheet,
        lightened,
        base,
        own,
    } = check;
    let named: Vec<String> = parse_sheet(sheet, num)
        .files()
        .iter()
        .map(|f| f.to_string())
        .collect();
    let mut result = Checked::default();
    let mut outcome = Outcome::default();
    match phase {
        "sheet" => {
            let files: Vec<_> = named
                .into_iter()
                .map(|path| FileFact {
                    zone: own(&path),
                    path,
                    full_path: false,
                })
                .collect();
            // The empty value clears an old plan zone if the story declares no coverage.
            result.zone = Some(if files.iter().all(|f| f.zone.is_none()) {
                ""
            } else {
                match strictest_zone(&files) {
                    Some(Zone::Full) => "full",
                    Some(Zone::Std) => "std",
                    Some(Zone::Gen) => "gen",
                    None => "",
                }
            });
            let has = |file: &str| base(file).is_some() || own(file).is_some();
            outcome.findings = precheck_sheet(sheet, num, has);
            outcome.findings.extend(laws().map_err(precheck_failed)?);
            outcome.findings.extend(cycle_docs_in_repo(
                story,
                &changed().map_err(precheck_failed)?,
            ));
        }
        "skeleton" => {
            let cited = cited_of(sheet, num);
            // No rule cited: an empty lock replaces the record of an earlier pass.
            if cited.is_empty() {
                result.lock = Some(L::default());
            } else {
                match seal(&cited) {
                    Ok(lock) => result.lock = Some(lock),
                    Err(v) => outcome.findings = v,
                }
            }
        }
        "code" => {
            let changed = changed().map_err(precheck_failed)?;
            let phases = |n: &str| item.phases.iter().any(|p| p.name == n);
            let tasks = tasks().await?;
            let input = CodeInput {
                story_id: story,
                tasks: &tasks,
                named: &named,
                changed: &changed,
                light: phases("sheet") && !phases("skeleton"),
                lightened,
            };
            outcome = precheck_code(&input, |p| matches!(base(p), None | Some(Zone::Full)));
            // Recompute the seal at the skeleton head. Even an empty lock of a cited rule bounds code.
            if let Some(head) = item.handed_over("skeleton") {
                let cited = cited_of(sheet, num);
                if !cited.is_empty() {
                    outcome
                        .findings
                        .extend(violations(head, &cited, &named).map_err(precheck_failed)?);
                }
            }
        }
        _ => return Ok(result),
    }
    if !outcome.findings.is_empty() {
        let all: Vec<_> = outcome.findings.iter().take(20).map(show).collect();
        return Err(precheck_failed(all.join("; ")));
    }
    result.warnings = outcome.warnings.iter().map(show).collect();
    Ok(result)
}

pub struct Ready<'a> {
    pub phase: &'a str,
    pub story: bool,
    pub docs: Vec<DocRef>,
    pub submission: Submission<'a>,
    pub clock: &'a dyn Clock,
}

pub struct Current<'a> {
    pub item: &'a Chantier,
    pub project: &'a str,
    pub has_copy: bool,
    pub by: Submitter<'a>,
}

/// Own the guard across the reload, rechecks and one write of the step and handover evidence.
pub async fn submit_by<G, T>(
    ready: Ready<'_>,
    lock: impl FnOnce() -> Result<G, ActionError>,
    reload_fenced: impl AsyncFnOnce() -> Result<T, ActionError>,
    current: impl Fn(&T) -> Current<'_>,
    tasks: impl AsyncFnOnce(&str) -> Result<Vec<(String, TaskStatus)>, ActionError>,
    docs: impl AsyncFnOnce(&str) -> Result<Vec<DocRef>, ActionError>,
    write: impl AsyncFnOnce(&T, &Step, u64) -> Result<(), ActionError>,
) -> Result<Step, ActionError> {
    let _guard = lock()?;
    let stored = reload_fenced().await?;
    let now = current(&stored);
    // Task writes do not advance the revision (RG-197-10).
    if ready.phase == "code" && now.has_copy && ready.story {
        let open = tasks_not_done(&tasks(now.project).await?);
        if !open.is_empty() {
            let all: Vec<_> = open.iter().map(show).collect();
            return Err(precheck_failed(all.join("; ")));
        }
    }
    let at = ready.clock.now();
    let step = now
        .item
        .submit_as(&now.by, &ready.submission, at)
        .map_err(|r| r.to_action_error())?;
    let new = docs(now.project).await?;
    let of = |docs: &[DocRef], kind| {
        docs.iter()
            .find(|r| r.kind == kind)
            .map(|r| r.digest.clone())
    };
    if let Some(k) = DocKind::ALL
        .into_iter()
        .find(|k| of(&ready.docs, *k) != of(&new, *k))
    {
        let why = "a document changed since the prechecks: submit again";
        return Err(Refusal::new(DOC_CHANGED, k.word(), why).to_action_error());
    }
    write(&stored, &step, at).await?;
    Ok(step)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_current_attempt_can_supply_da_or_review() {
        let docs = [(DocKind::Sheet, 2), (DocKind::Da, 9), (DocKind::Review, 10)];
        let missing = |phase| missing_document(true, phase, 10, docs);
        assert_eq!(
            missing("da"),
            Some(Finding {
                rule: "document_missing",
                file: "da".into(),
                line: 0
            })
        );
        assert_eq!(missing("review"), None);
        assert_eq!(missing("code"), None);
        assert_eq!(missing_document(false, "skeleton", 10, []), None);
        assert_eq!(
            missing_document(true, "skeleton", 10, []),
            Some(Finding {
                rule: "sheet_missing",
                file: "sheet".into(),
                line: 0
            })
        );
    }

    #[test]
    fn missing_zone_and_full_path_outweigh_declared_std() {
        let file = |zone, full_path| FileFact {
            path: "src/lib.rs".into(),
            zone,
            full_path,
        };
        let std = file(Some(Zone::Std), false);
        assert_eq!(strictest_zone(&[]), None);
        assert_eq!(
            strictest_zone(&[std.clone(), file(Some(Zone::Gen), false)]),
            Some(Zone::Std)
        );
        assert_eq!(
            strictest_zone(&[std.clone(), file(None, false)]),
            Some(Zone::Full)
        );
        assert_eq!(
            strictest_zone(&[std, file(Some(Zone::Gen), true)]),
            Some(Zone::Full)
        );
    }
}
