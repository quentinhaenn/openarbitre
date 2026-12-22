//! One comparison per merge base, kept beside the store (`docs/decisions/review-precompute.md`, step B). Best effort:
//! whatever goes wrong here is a miss, and nothing here can reach a verdict, a decision or a stored report.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use anvil_codegraph::EXTRACTOR_VERSION;
use anvil_codegraph::rust::items::sha256_hex;
use anvil_core::{Store, Value, decode, encode};
use anvil_diff::comparison::{self, Outcome, Versions};
use anvil_diff::model::Comparison;
use anvil_sqlite::SqliteStore;
use anvil_sqlite::prepared::{Prepared, Row};

use super::diff_current;
use crate::modules::foundation::{object, text};
use crate::store::wait;

/// The file, in the directory of the selected store.
pub(super) const FILE: &str = "comparison-cache.sqlite";
/// Most bytes of content kept (256 MiB: the decision record says why).
const MAX_BYTES: u64 = 268_435_456;
/// The one unavailable reason an entry keeps, in place of the text of a comparison.
const TOO_LARGE: &str = "comparison_too_large";

/// What the entries of this store are checked and dropped by, from the snapshots of `prs.refresh`: `store`
/// (`<device>/<file name>`), `complete` (every bound environment has a snapshot, none truncated) and `open` (the
/// open pull requests, `<owner/repo#n>` in lower case to head).
pub(super) fn listed(store: &SqliteStore) -> Option<Value> {
    let device = wait(store.device()).ok()?;
    let device: String = device.0.iter().map(|b| format!("{b:02x}")).collect();
    let name = store.path().file_name()?.to_string_lossy();
    let mut complete = true;
    let mut lists = Vec::new();
    for snapshot in diff_current::snapshots(store) {
        let list = snapshot.and_then(|(at, body)| Some((at, diff_current::list_of(&body)?)));
        complete &= matches!(list, Some((_, (_, false))));
        lists.extend(list);
    }
    // the latest list of a pull request wins
    lists.sort_by_key(|l| l.0);
    let mut open = BTreeMap::new();
    for row in lists.iter().flat_map(|(_, (rows, _))| rows) {
        let Some(pr) = text(row, "locator").and_then(diff_current::pr_key) else {
            continue;
        };
        match (text(row, "state"), text(row, "head")) {
            (Some("open"), Some(head)) => open.insert(pr, Value::Str(head.into())),
            _ => open.remove(&pr),
        };
    }
    Some(object([
        ("store", Value::Str(format!("{device}/{name}"))),
        ("complete", Value::Bool(complete)),
        ("open", Value::Object(open)),
    ]))
}

/// The place of one comparison in the file.
pub(super) struct Kept {
    file: PathBuf,
    owner: String,
    open: BTreeMap<String, Value>,
    complete: bool,
    pr: String,
    versions: Versions,
    merge_base: String,
    head: String,
}

impl Kept {
    /// `input` is the action's, with `prepared` as `listed` gives it; `None` without it.
    pub(super) fn of(
        input: &Value,
        data: &Path,
        pr: &str,
        versions: &Versions,
        merge_base: &str,
        head: &str,
    ) -> Option<Self> {
        let Value::Object(input) = input else {
            return None;
        };
        let Value::Object(told) = input.get("prepared")? else {
            return None;
        };
        let (Value::Str(owner), Value::Bool(complete), Value::Object(open)) =
            (told.get("store")?, told.get("complete")?, told.get("open")?)
        else {
            return None;
        };
        Some(Self {
            file: data.join(FILE),
            owner: owner.clone(),
            open: open.clone(),
            complete: *complete,
            pr: pr.into(),
            versions: versions.clone(),
            merge_base: merge_base.into(),
            head: head.into(),
        })
    }

    /// Whether the last list has the pull request open at this head.
    pub(super) fn current(&self) -> bool {
        matches!(self.open.get(&self.pr), Some(Value::Str(h)) if *h == self.head)
    }

    fn db(&self) -> Option<Prepared> {
        Prepared::open(&self.file, &self.owner)
    }

    /// What was kept, now asked against the base `requested`; an entry that does not hold together is dropped.
    pub(super) fn read(&self, requested: &str) -> Option<Outcome> {
        let db = self.db()?;
        let label = versions_text(&self.versions, EXTRACTOR_VERSION);
        let row = db.get(&self.pr, &label, &self.merge_base, &self.head)?;
        let outcome = self.outcome(&row, requested);
        if outcome.is_none() {
            db.remove(&self.pr);
        }
        outcome
    }

    fn outcome(&self, row: &Row, requested: &str) -> Option<Outcome> {
        if row.sum != sum(row) {
            return None;
        }
        if row.body == TOO_LARGE {
            return Some(Outcome::Unavailable { reason: TOO_LARGE });
        }
        let mut c = Comparison::from_value(&decode(&row.body)?).ok()?;
        let analyzers: BTreeMap<String, String> = c
            .analyzers
            .iter()
            .map(|a| (a.name.clone(), a.version.clone()))
            .collect();
        if c.base.resolved != self.merge_base
            || c.head != self.head
            || c.segmentation != self.versions.segmentation
            || analyzers != self.versions.analyzers
        {
            return None;
        }
        c.base.requested_oid = requested.into();
        c.key = comparison::key(&self.versions, requested, &self.head);
        Some(Outcome::Built(c))
    }

    /// Keeps a sound result: a comparison, or that it is too large. Any other outcome is not kept.
    pub(super) fn write(&self, outcome: &Outcome) {
        let body = match outcome {
            Outcome::Built(c) => comparison::encode(c),
            Outcome::Unavailable { reason } if *reason == TOO_LARGE => TOO_LARGE.into(),
            Outcome::Unavailable { .. } => return,
        };
        let mut row = Row {
            pr: self.pr.clone(),
            versions: versions_text(&self.versions, EXTRACTOR_VERSION),
            merge_base: self.merge_base.clone(),
            head: self.head.clone(),
            sum: String::new(),
            body,
        };
        row.sum = sum(&row);
        let Some(db) = self.db() else { return };
        db.put(&row, MAX_BYTES, &|pr, head| match self.open.get(pr) {
            Some(Value::Str(listed)) => listed == head,
            _ => !self.complete,
        });
    }

    /// Drops the entry of the pull request.
    pub(super) fn forget(&self) {
        if let Some(db) = self.db() {
            db.remove(&self.pr);
        }
    }
}

/// The fingerprint of a row over its key and its text.
fn sum(row: &Row) -> String {
    let parts = [
        &row.pr,
        &row.versions,
        &row.merge_base,
        &row.head,
        &row.body,
    ];
    let parts = parts.map(|p| Value::Str(p.clone()));
    sha256_hex(encode(&Value::List(parts.to_vec())).as_bytes())
}

/// The versions an entry is good for: segmentation, analyzers and code extractor.
pub(super) fn versions_text(versions: &Versions, extractor: u32) -> String {
    let mut out = format!("{} extractor={extractor}", versions.segmentation);
    for (name, version) in &versions.analyzers {
        out.push_str(&format!(" {name}={version}"));
    }
    out
}
