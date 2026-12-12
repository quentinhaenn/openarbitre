//! Triage fields and order of the `prs.list` rows (ST-181, `.ctdd/stories/ST-181/`).

use std::collections::BTreeMap;
use std::path::PathBuf;

use arbitre_core::{Author, Clock, ModuleStore, Value};
use arbitre_diff::zones::{Zone, Zones, declared_zone};
use arbitre_prs::triage::{self, Key};
use arbitre_sqlite::SqliteStore;

use super::diff::{clone_of, decision_count};
use crate::cli::Outcome;
use crate::store::block_on;

type Row = BTreeMap<String, Value>;

/// Adds `group, zone, impact, decisions, difficulty, crates_touched` to the rows of `prs.list` and
/// sorts them; any other action or a failure passes through. Local git reads only.
pub(crate) fn with_triage(
    name: &str,
    mut r: Outcome,
    store: &SqliteStore,
    author: Author,
    clock: &dyn Clock,
) -> Outcome {
    if name == "prs.list"
        && let Ok(Value::Object(out)) = &mut r
        && let Some(Value::List(rows)) = out.get_mut("prs")
    {
        let view = ModuleStore::new(store, "diff", author, clock);
        annotate(rows, &view);
    }
    r
}

fn text<'a>(row: &'a Row, key: &str) -> &'a str {
    match row.get(key) {
        Some(Value::Str(s)) => s,
        _ => "",
    }
}

fn number(row: &Row, key: &str) -> u64 {
    match row.get(key) {
        Some(Value::Int(n)) => u64::try_from(*n).unwrap_or(0),
        _ => 0,
    }
}

fn texts<'a>(row: &'a Row, key: &str) -> Vec<&'a str> {
    let Some(Value::List(items)) = row.get(key) else {
        return Vec::new();
    };
    let item = |v: &'a Value| match v {
        Value::Str(s) => Some(s.as_str()),
        _ => None,
    };
    items.iter().filter_map(item).collect()
}

/// What one list read already looked up.
// ponytail: clones and zones are re-read from git on every list read; keep them across reads if slow.
#[derive(Default)]
struct Seen {
    clones: BTreeMap<String, Option<PathBuf>>,
    zones: BTreeMap<(String, String), Option<Zones>>,
}

impl Seen {
    /// The zones of the base tree of the row, from the registered clone of its repository.
    fn zones(&mut self, view: &ModuleStore<'_, SqliteStore>, row: &Row) -> Option<&Zones> {
        let (owner, repo, _) = arbitre_prs::parse_locator(text(row, "locator"))?;
        let id = format!("{owner}/{repo}");
        let root = self.clones.entry(id.clone()).or_insert_with(|| {
            block_on(clone_of(view, owner, repo))
                .ok()
                .and_then(Result::ok)
        });
        let base = text(row, "base_oid");
        let root = root.as_deref()?;
        self.zones
            .entry((id, base.to_string()))
            .or_insert_with(|| arbitre_diff::base_zones(root, base))
            .as_ref()
    }
}

/// The triage fields of one row and its sort values.
fn score(row: &mut Row, seen: &mut Seen, view: &ModuleStore<'_, SqliteStore>) {
    let files = texts(row, "files");
    let zone = seen.zones(view, row).map_or(triage::Zone::Unknown, |z| {
        let word = |p: &&str| declared_zone(p, z).map(Zone::as_str);
        triage::strictest(&files.iter().map(word).collect::<Vec<_>>())
    });
    let crates = triage::crates_touched(&files);
    let difficulty = triage::difficulty(
        number(row, "additions").saturating_add(number(row, "deletions")),
        number(row, "changed_files").max(files.len() as u64),
        crates,
    );
    let group = triage::group(
        text(row, "state") == "open",
        row.get("draft") == Some(&Value::Bool(true)),
        row.get("review_requested") == Some(&Value::Bool(true)),
        texts(row, "roles").contains(&"authored"),
    );
    let decisions = block_on(decision_count(view, text(row, "head")))
        .ok()
        .flatten();
    let int = |n: u64| Value::Int(i64::try_from(n).unwrap_or(i64::MAX));
    let word = |w: &str| Value::Str(w.into());
    let mut fields = vec![
        ("group", int(group.into())),
        ("zone", word(zone.word())),
        ("impact", word(zone.impact())),
        ("difficulty", word(difficulty.word())),
        ("crates_touched", int(crates)),
    ];
    fields.extend(decisions.map(|n| ("decisions", int(n))));
    row.extend(fields.into_iter().map(|(k, v)| (k.to_string(), v)));
}

/// The sort values, read back from a scored row.
fn key(row: &Row) -> Key<'_> {
    let zone = [triage::Zone::Full, triage::Zone::Std, triage::Zone::Gen]
        .into_iter()
        .find(|z| z.word() == text(row, "zone"))
        .unwrap_or(triage::Zone::Unknown);
    let difficulty = [
        triage::Difficulty::S,
        triage::Difficulty::M,
        triage::Difficulty::L,
    ]
    .into_iter()
    .find(|d| d.word() == text(row, "difficulty"))
    .unwrap_or(triage::Difficulty::Xl);
    Key {
        group: u8::try_from(number(row, "group")).unwrap_or(4),
        red_ci: text(row, "checks") == "failure",
        zone,
        decisions: row.get("decisions").map(|_| number(row, "decisions")),
        difficulty,
        updated_at: text(row, "updated_at"),
        locator: text(row, "locator"),
    }
}

fn annotate(rows: &mut [Value], view: &ModuleStore<'_, SqliteStore>) {
    let mut seen = Seen::default();
    for row in rows.iter_mut() {
        if let Value::Object(row) = row {
            score(row, &mut seen, view);
        }
    }
    rows.sort_by(|a, b| match (a, b) {
        (Value::Object(a), Value::Object(b)) => triage::compare(&key(a), &key(b)),
        _ => std::cmp::Ordering::Equal,
    });
}

#[cfg(test)]
#[path = "prs_triage_tests.rs"]
mod tests;
