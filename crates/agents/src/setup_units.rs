//! Setup units, file types, estimate, unread order, history rows (ST-196). Pure: no I/O, no
//! store, no git. Specs: `.ctdd/stories/ST-196/01_story.md` (RG-196-1, 2, 3, 14, 15, 23, 24).

use std::collections::{BTreeMap, BTreeSet};

/// A unit over this many bytes splits by sub-directory (RG-196-2).
pub const UNIT_BYTES_MAX: u64 = 100_000;
/// A file over this many bytes is not readable (RG-196-1).
pub const FILE_BYTES_MAX: u64 = 200_000;
pub const SESSION_OVERHEAD_TOKENS: u64 = 12_000;
pub const OUTPUT_TOKENS_MAX: u64 = 4_000;
pub const BATCHES_MAX: usize = 60;
pub const UNREAD_ROWS_MAX: usize = 50;
pub const HISTORY_ROWS_MAX: usize = 30;
pub const HISTORY_SHAS_MAX: usize = 5;
/// The file types, in the order a unit lists its batches.
pub const FTYPES: [&str; 5] = ["code", "tests", "docs", "specs", "config"];
/// `git log` arguments `history_rows` parses: `@<sha>TAB<unix seconds>TAB<subject>`, then
/// one `<status>TAB<path>` line per file (`R<n>TAB<old>TAB<new>` for a rename: the new path counts).
// Same as `LOG_ARGS` in `crates/sources/src/git.rs` (agents cannot depend on sources).
pub const LOG_ARGS: [&str; 2] = ["--name-status", "--format=@%H%x09%ct%x09%s"];

/// The readable files of one file type inside one unit: one reader run (RG-196-23).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Batch {
    pub ftype: &'static str,
    /// `(path, bytes)`, sorted by path.
    pub files: Vec<(String, u64)>,
}

impl Batch {
    pub fn bytes(&self) -> u64 {
        self.files.iter().map(|f| f.1).sum()
    }
}

/// A slice of the repository's readable files (RG-196-2). `kind` is `code`, `docs` or `ctdd`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unit {
    pub scope: String,
    pub kind: &'static str,
    /// Started on demand only (a `.ctdd/stories/<id>` directory).
    pub off: bool,
    /// Still over `UNIT_BYTES_MAX` with no sub-directory left to split on.
    pub oversize: bool,
    /// Only the files directly in `scope`, the sub-directories being units of their own.
    pub direct: bool,
    /// One per file type present, in `FTYPES` order.
    pub batches: Vec<Batch>,
}

/// State of a batch, read from its record (DA-1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BatchState {
    Never,
    Running,
    Done,
    Cut,
}

impl BatchState {
    pub fn as_str(self) -> &'static str {
        match self {
            BatchState::Never => "never",
            BatchState::Running => "running",
            BatchState::Done => "done",
            BatchState::Cut => "cut",
        }
    }
}

/// A batch's state and, for a `Done` one, the files changed since the head it read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Status {
    pub state: BatchState,
    pub changed: BTreeSet<String>,
}

/// Statuses by `(scope, ftype)`; a batch absent from the map is `Never`.
pub type Statuses = BTreeMap<(String, String), Status>;

/// Tokens a reader run uses, as a range (RG-196-3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Estimate {
    pub low: u64,
    pub high: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanBatch {
    pub ftype: &'static str,
    pub state: BatchState,
    pub files: usize,
    pub bytes: u64,
    pub unread_bytes: u64,
    pub estimate: Estimate,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanUnit {
    pub scope: String,
    pub kind: &'static str,
    pub off: bool,
    pub oversize: bool,
    pub batches: Vec<PlanBatch>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    pub units: Vec<PlanUnit>,
    /// Sum over the startable batches with unread bytes (at most `BATCHES_MAX`).
    pub total: Estimate,
    pub truncated: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnitUnread {
    pub scope: String,
    pub unread_bytes: u64,
    /// At most `UNREAD_ROWS_MAX` paths.
    pub unread: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommitRef {
    pub sha: String,
    pub subject: String,
}

/// A hot file (RG-196-14).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoryRow {
    pub file: String,
    pub commits: u32,
    /// Unix seconds of the newest commit.
    pub last: u64,
    /// Newest first, at most `HISTORY_SHAS_MAX`.
    pub shas: Vec<CommitRef>,
}

/// RG-196-1: a tracked file a reader may read.
pub fn readable(path: &str, bytes: u64) -> bool {
    let segs: Vec<&str> = path.split('/').collect();
    let name = segs[segs.len() - 1];
    let generated = segs[..segs.len() - 1]
        .iter()
        .any(|d| matches!(*d, "dist" | "node_modules" | "target"));
    let binary = name.rsplit_once('.').is_some_and(|(_, ext)| {
        matches!(
            ext,
            "png" | "jpg" | "jpeg" | "gif" | "ico" | "woff" | "woff2" | "pdf" | "wasm"
        )
    });
    !generated && !name.ends_with(".lock") && !binary && bytes <= FILE_BYTES_MAX
}

/// RG-196-23: the file type of a path, first match wins.
pub fn ftype(path: &str) -> &'static str {
    let segs: Vec<&str> = path.split('/').collect();
    let name = segs[segs.len() - 1];
    let dirs = &segs[..segs.len() - 1];
    if path.starts_with("laws/") || path.starts_with("docs/contract/") || name.ends_with(".law") {
        return "specs";
    }
    let test_name = ["_tests.rs", "_test.rs", ".test.ts", ".test.tsx"]
        .iter()
        .any(|s| name.ends_with(s));
    if test_name || dirs.iter().any(|d| *d == "tests" || *d == "e2e") {
        return "tests";
    }
    if name.ends_with(".md") || name.ends_with(".txt") {
        return "docs";
    }
    let config_ext = [".toml", ".json", ".yml", ".yaml"]
        .iter()
        .any(|s| name.ends_with(s));
    if config_ext || name == "Makefile" || path.starts_with("scripts/") {
        return "config";
    }
    "code"
}

/// Start group of a path: `crates/<x>`, else its first segment, `.` at the root.
fn start_group(path: &str) -> String {
    let segs: Vec<&str> = path.split('/').collect();
    if segs.len() == 1 {
        return ".".into();
    }
    if segs[0] == "crates" && segs.len() >= 3 {
        return format!("{}/{}", segs[0], segs[1]);
    }
    if segs[0] == ".ctdd" && segs.len() >= 4 && segs[1] == "stories" {
        return format!("{}/{}/{}", segs[0], segs[1], segs[2]);
    }
    segs[0].into()
}

/// Kind of a unit from its scope (`.` is `code`, as are the laws).
fn kind_of(scope: &str) -> &'static str {
    if scope == ".ctdd" || scope.starts_with(".ctdd/") {
        "ctdd"
    } else if scope == "docs" || scope.starts_with("docs/") {
        "docs"
    } else {
        "code"
    }
}

fn unit_of(scope: &str, files: &[(String, u64)], direct: bool, oversize: bool) -> Unit {
    let batches = FTYPES
        .iter()
        .filter_map(|t| {
            let files: Vec<(String, u64)> = files
                .iter()
                .filter(|f| ftype(&f.0) == *t)
                .cloned()
                .collect();
            (!files.is_empty()).then_some(Batch { ftype: t, files })
        })
        .collect();
    Unit {
        scope: scope.into(),
        kind: kind_of(scope),
        off: scope.starts_with(".ctdd/stories/"),
        oversize,
        direct,
        batches,
    }
}

/// Splits `prefix` by sub-directory while it is over `UNIT_BYTES_MAX` (RG-196-2).
fn split(prefix: &str, files: Vec<(String, u64)>, out: &mut Vec<Unit>) {
    let rel = |p: &str| -> String {
        if prefix == "." {
            p.to_string()
        } else {
            p[prefix.len() + 1..].to_string()
        }
    };
    let total: u64 = files.iter().map(|f| f.1).sum();
    let has_subs = files.iter().any(|f| rel(&f.0).contains('/'));
    if total <= UNIT_BYTES_MAX || !has_subs {
        out.push(unit_of(prefix, &files, false, total > UNIT_BYTES_MAX));
        return;
    }
    let mut direct = Vec::new();
    let mut subs: BTreeMap<String, Vec<(String, u64)>> = BTreeMap::new();
    for f in files {
        match rel(&f.0).split_once('/') {
            None => direct.push(f),
            Some((first, _)) => {
                let sub = if prefix == "." {
                    first.to_string()
                } else {
                    format!("{prefix}/{first}")
                };
                subs.entry(sub).or_default().push(f);
            }
        }
    }
    if !direct.is_empty() {
        let bytes: u64 = direct.iter().map(|f| f.1).sum();
        out.push(unit_of(prefix, &direct, true, bytes > UNIT_BYTES_MAX));
    }
    for (sub, files) in subs {
        split(&sub, files, out);
    }
}

/// RG-196-2: the units of the tracked `(path, bytes)` pairs, readable ones only, sorted by path.
pub fn units(files: &[(String, u64)]) -> Vec<Unit> {
    let mut groups: BTreeMap<String, Vec<(String, u64)>> = BTreeMap::new();
    for (p, n) in files.iter().filter(|(p, n)| readable(p, *n)) {
        groups
            .entry(start_group(p))
            .or_default()
            .push((p.clone(), *n));
    }
    let mut out = Vec::new();
    for (scope, mut files) in groups {
        files.sort();
        split(&scope, files, &mut out);
    }
    out.sort_by(|a, b| a.scope.cmp(&b.scope));
    out
}

/// Whether `path` is in `scope` (`.` is the files at the root).
pub fn in_scope(scope: &str, path: &str) -> bool {
    if scope == "." {
        return !path.contains('/');
    }
    path.strip_prefix(scope).is_some_and(|r| r.starts_with('/'))
}

/// RG-196-3: `low = overhead + bytes / 4`, `high = overhead + bytes / 3 + OUTPUT_TOKENS_MAX`.
pub fn estimate(bytes: u64) -> Estimate {
    Estimate {
        low: SESSION_OVERHEAD_TOKENS + bytes / 4,
        high: SESSION_OVERHEAD_TOKENS + bytes / 3 + OUTPUT_TOKENS_MAX,
    }
}

fn status(statuses: &Statuses, scope: &str, ftype: &str) -> Status {
    statuses
        .get(&(scope.to_string(), ftype.to_string()))
        .cloned()
        .unwrap_or(Status {
            state: BatchState::Never,
            changed: BTreeSet::new(),
        })
}

/// The files of a batch still to read, by state (RG-196-15).
fn unread_of<'a>(b: &'a Batch, st: &Status) -> Vec<&'a (String, u64)> {
    match st.state {
        BatchState::Never | BatchState::Cut => b.files.iter().collect(),
        BatchState::Done => b
            .files
            .iter()
            .filter(|f| st.changed.contains(&f.0))
            .collect(),
        BatchState::Running => Vec::new(),
    }
}

/// RG-196-3: the plan rows and the total over the startable batches that still have unread bytes.
pub fn plan(units: &[Unit], statuses: &Statuses) -> Plan {
    let mut out = Vec::new();
    // (unread bytes, batch bytes) of each startable batch with unread bytes.
    let mut startable: Vec<(u64, u64)> = Vec::new();
    for u in units {
        let mut batches = Vec::new();
        for b in &u.batches {
            let st = status(statuses, &u.scope, b.ftype);
            let unread_bytes: u64 = unread_of(b, &st).iter().map(|f| f.1).sum();
            if !u.off && unread_bytes > 0 {
                startable.push((unread_bytes, b.bytes()));
            }
            batches.push(PlanBatch {
                ftype: b.ftype,
                state: st.state,
                files: b.files.len(),
                bytes: b.bytes(),
                unread_bytes,
                estimate: estimate(b.bytes()),
            });
        }
        out.push(PlanUnit {
            scope: u.scope.clone(),
            kind: u.kind,
            off: u.off,
            oversize: u.oversize,
            batches,
        });
    }
    startable.sort_by_key(|b| std::cmp::Reverse(b.0));
    let truncated = startable.len() > BATCHES_MAX;
    startable.truncate(BATCHES_MAX);
    let total = startable
        .iter()
        .fold(Estimate { low: 0, high: 0 }, |t, (_, bytes)| {
            let e = estimate(*bytes);
            Estimate {
                low: t.low + e.low,
                high: t.high + e.high,
            }
        });
    Plan {
        units: out,
        total,
        truncated,
    }
}

/// RG-196-15: per non-`off` unit with unread bytes, in unit order. Unread files are those of
/// `Never` and `Cut` batches plus the `changed` ones of `Done` batches; a `Running` batch has
/// none. Listed not-anchored first, then by bytes (largest first), then by path.
pub fn unread(units: &[Unit], statuses: &Statuses, anchored: &BTreeSet<String>) -> Vec<UnitUnread> {
    let mut out = Vec::new();
    for u in units.iter().filter(|u| !u.off) {
        let mut files: Vec<&(String, u64)> = Vec::new();
        for b in &u.batches {
            let st = status(statuses, &u.scope, b.ftype);
            files.extend(unread_of(b, &st));
        }
        if files.is_empty() {
            continue;
        }
        files.sort_by(|a, b| {
            anchored
                .contains(&a.0)
                .cmp(&anchored.contains(&b.0))
                .then(b.1.cmp(&a.1))
                .then(a.0.cmp(&b.0))
        });
        out.push(UnitUnread {
            scope: u.scope.clone(),
            unread_bytes: files.iter().map(|f| f.1).sum(),
            unread: files
                .iter()
                .take(UNREAD_ROWS_MAX)
                .map(|f| f.0.clone())
                .collect(),
        });
    }
    out
}

/// RG-196-14: hot files in `scope` from `git log` text in the `LOG_ARGS` format, ranked by
/// commit count then path, at most `HISTORY_ROWS_MAX`.
pub fn history_rows(log: &str, scope: &str) -> Vec<HistoryRow> {
    let mut rows: BTreeMap<String, HistoryRow> = BTreeMap::new();
    let mut commit: Option<(CommitRef, u64)> = None;
    for line in log.lines() {
        if let Some(rest) = line.strip_prefix('@') {
            let mut it = rest.splitn(3, '\t');
            let sha = it.next().unwrap_or("").to_string();
            let ts = it.next().and_then(|t| t.parse().ok()).unwrap_or(0);
            let subject = it.next().unwrap_or("").to_string();
            commit = Some((CommitRef { sha, subject }, ts));
            continue;
        }
        let Some((c, ts)) = &commit else { continue };
        let fields: Vec<&str> = line.split('\t').collect();
        // A rename or copy counts its new path.
        let path = match fields.first().and_then(|s| s.chars().next()) {
            Some('R' | 'C') => fields.get(2),
            _ => fields.get(1),
        };
        let Some(path) = path else { continue };
        if !in_scope(scope, path) {
            continue;
        }
        let row = rows.entry(path.to_string()).or_insert_with(|| HistoryRow {
            file: path.to_string(),
            commits: 0,
            last: 0,
            shas: Vec::new(),
        });
        row.commits += 1;
        row.last = row.last.max(*ts);
        if row.shas.len() < HISTORY_SHAS_MAX {
            row.shas.push(c.clone());
        }
    }
    let mut v: Vec<HistoryRow> = rows.into_values().collect();
    v.sort_by(|a, b| b.commits.cmp(&a.commits).then(a.file.cmp(&b.file)));
    v.truncate(HISTORY_ROWS_MAX);
    v
}

/// RG-196-24: `None` when the stored blob id still is the current one, else `changed` or `missing`.
pub fn stale_reason(stored: &str, current: Option<&str>) -> Option<&'static str> {
    match current {
        None => Some("missing"),
        Some(c) if c == stored => None,
        Some(_) => Some("changed"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn f(path: &str, bytes: u64) -> (String, u64) {
        (path.to_string(), bytes)
    }

    fn scopes(us: &[Unit]) -> Vec<&str> {
        us.iter().map(|u| u.scope.as_str()).collect()
    }

    fn unit<'a>(us: &'a [Unit], scope: &str) -> &'a Unit {
        us.iter().find(|u| u.scope == scope).expect(scope)
    }

    fn paths(b: &Batch) -> Vec<&str> {
        b.files.iter().map(|f| f.0.as_str()).collect()
    }

    // RG-196-1
    #[test]
    fn a_file_is_readable_unless_generated_binary_locked_or_over_200_kb() {
        let yes = [
            ("a.rs", 0),
            ("crates/x/src/lib.rs", 1),
            ("big.rs", 200_000),
            ("dist.txt", 5),
            ("src/target.rs", 5),
            ("a/distant/b.rs", 5),
            ("Cargo.lock.md", 5),
        ];
        for (p, n) in yes {
            assert!(readable(p, n), "{p}");
        }
        let no = [
            ("big.rs", 200_001),
            ("web/dist/app.js", 5),
            ("dist/app.js", 5),
            ("a/node_modules/x/index.js", 5),
            ("crates/x/target/debug/x.rs", 5),
            ("Cargo.lock", 5),
            ("pkg/yarn.lock", 5),
            ("logo.png", 5),
            ("a.jpg", 5),
            ("a.jpeg", 5),
            ("a.gif", 5),
            ("a.ico", 5),
            ("a.woff", 5),
            ("a.woff2", 5),
            ("a.pdf", 5),
            ("a.wasm", 5),
        ];
        for (p, n) in no {
            assert!(!readable(p, n), "{p}");
        }
    }

    // RG-196-23
    #[test]
    fn each_path_has_one_file_type_and_the_first_match_wins() {
        let table = [
            ("laws/a.law", "specs"),
            ("x/b.law", "specs"),
            ("docs/contract/ST-1.md", "specs"),
            ("crates/x/tests/a.rs", "tests"),
            ("crates/x/src/a_tests.rs", "tests"),
            ("crates/x/src/a_test.rs", "tests"),
            ("ui/src/a.test.ts", "tests"),
            ("ui/src/a.test.tsx", "tests"),
            ("ui/e2e/a.ts", "tests"),
            ("README.md", "docs"),
            ("docs/a.txt", "docs"),
            ("Cargo.toml", "config"),
            ("a.json", "config"),
            ("a.yml", "config"),
            ("a.yaml", "config"),
            ("Makefile", "config"),
            ("scripts/ci.sh", "config"),
            ("scripts/lib/judge.py", "config"),
            ("crates/x/src/lib.rs", "code"),
            ("ui/src/a.tsx", "code"),
            ("x", "code"),
        ];
        for (p, t) in table {
            assert_eq!(ftype(p), t, "{p}");
        }
        // precedence: specs before tests before docs before config
        assert_eq!(ftype("laws/tests/a.md"), "specs");
        assert_eq!(ftype("crates/x/tests/notes.md"), "tests");
        assert_eq!(ftype("crates/x/tests/data.json"), "tests");
        assert_eq!(ftype("docs/contract/a.json"), "specs");
        assert_eq!(ftype("scripts/README.md"), "docs");
    }

    // RG-196-2
    #[test]
    fn a_250_kb_crate_splits_by_sub_directory_and_a_90_kb_one_does_not() {
        let big = [
            f("crates/x/Cargo.toml", 1_000),
            f("crates/x/src/a.rs", 90_000),
            f("crates/x/src/b.rs", 79_000),
            f("crates/x/tests/t.rs", 80_000),
        ];
        let us = units(&big);
        assert_eq!(scopes(&us), ["crates/x", "crates/x/src", "crates/x/tests"]);
        assert!(unit(&us, "crates/x").direct);
        assert!(!unit(&us, "crates/x/tests").direct);
        // 169 kB with no sub-directory left stays whole and says so
        assert!(unit(&us, "crates/x/src").oversize);
        assert!(!unit(&us, "crates/x/tests").oversize);
        assert!(!unit(&us, "crates/x").oversize);

        let small = [
            f("crates/y/Cargo.toml", 1_000),
            f("crates/y/src/a.rs", 50_000),
            f("crates/y/tests/t.rs", 39_000),
        ];
        let us = units(&small);
        assert_eq!(scopes(&us), ["crates/y"]);
        assert!(!us[0].direct && !us[0].oversize);
        // exactly at the cap does not split; one byte over does
        let at = [f("crates/z/a.rs", 100_000), f("crates/z/s/b.rs", 0)];
        assert_eq!(scopes(&units(&at)), ["crates/z"]);
        let over = [f("crates/z/a.rs", 100_000), f("crates/z/s/b.rs", 1)];
        assert_eq!(scopes(&units(&over)), ["crates/z", "crates/z/s"]);
    }

    #[test]
    fn units_have_a_kind_and_the_story_directories_are_off() {
        let us = units(&[
            f("README.md", 10),
            f("Cargo.toml", 10),
            f("docs/decisions/d.md", 10),
            f("scripts/ci.sh", 10),
            f("crates/x/src/lib.rs", 10),
            f(".ctdd/stories/ST-1/01_story.md", 10),
            f(".ctdd/stories/ST-2/01_story.md", 10),
        ]);
        assert_eq!(
            scopes(&us),
            [
                ".",
                ".ctdd/stories/ST-1",
                ".ctdd/stories/ST-2",
                "crates/x",
                "docs",
                "scripts"
            ]
        );
        assert_eq!(unit(&us, ".ctdd/stories/ST-1").kind, "ctdd");
        assert!(unit(&us, ".ctdd/stories/ST-1").off);
        assert!(unit(&us, ".ctdd/stories/ST-2").off);
        assert_eq!(unit(&us, "docs").kind, "docs");
        assert_eq!(unit(&us, "crates/x").kind, "code");
        assert_eq!(unit(&us, "scripts").kind, "code");
        assert!(!unit(&us, "docs").off && !unit(&us, "crates/x").off);
        // the root files form the unit `.`, a batch per file type
        let root: Vec<&str> = unit(&us, ".").batches.iter().map(|b| b.ftype).collect();
        assert_eq!(root, ["docs", "config"]);
    }

    #[test]
    fn every_readable_file_is_in_exactly_one_unit_and_one_batch() {
        let all = vec![
            f("README.md", 10),
            f("Cargo.lock", 10),
            f("crates/x/Cargo.toml", 1_000),
            f("crates/x/src/a.rs", 90_000),
            f("crates/x/src/b.rs", 79_000),
            f("crates/x/tests/t.rs", 80_000),
            f("crates/x/dist/o.js", 5),
            f("crates/x/logo.png", 5),
            f("crates/x/huge.rs", 300_000),
            f("docs/contract/c.md", 10),
            f("docs/n.md", 10),
            f("laws/a.law", 10),
            f(".ctdd/stories/ST-1/01.md", 10),
        ];
        let us = units(&all);
        let mut seen: Vec<String> = us
            .iter()
            .flat_map(|u| {
                u.batches
                    .iter()
                    .flat_map(|b| b.files.iter().map(|f| f.0.clone()))
            })
            .collect();
        seen.sort();
        let mut want: Vec<String> = all
            .iter()
            .filter(|(p, n)| readable(p, *n))
            .map(|f| f.0.clone())
            .collect();
        want.sort();
        assert_eq!(seen, want);
        assert_eq!(want.len(), 9);
        // every file of a batch has the batch's file type
        for u in &us {
            for b in &u.batches {
                assert!(!b.files.is_empty());
                assert!(b.files.iter().all(|(p, _)| ftype(p) == b.ftype), "{u:?}");
            }
        }
        // the direct unit does not swallow its sub-directories
        assert_eq!(
            paths(&unit(&us, "crates/x").batches[0]),
            ["crates/x/Cargo.toml"]
        );
        assert_eq!(unit(&us, "crates/x").batches[0].ftype, "config");
    }

    #[test]
    fn a_unit_lists_one_batch_per_file_type_in_order() {
        let us = units(&[
            f("crates/x/a.md", 10),
            f("crates/x/Cargo.toml", 20),
            f("crates/x/tests/t.rs", 30),
            f("crates/x/src/lib.rs", 40),
        ]);
        let u = unit(&us, "crates/x");
        let order: Vec<&str> = u.batches.iter().map(|b| b.ftype).collect();
        assert_eq!(order, ["code", "tests", "docs", "config"]);
        assert_eq!(u.batches[0].bytes(), 40);
        assert!(units(&[]).is_empty());
        assert!(units(&[f("a.png", 5)]).is_empty());
    }

    // RG-196-3
    #[test]
    fn the_estimate_is_a_range_from_the_bytes() {
        assert_eq!(
            estimate(0),
            Estimate {
                low: 12_000,
                high: 16_000
            }
        );
        assert_eq!(
            estimate(30_000),
            Estimate {
                low: 19_500,
                high: 26_000
            }
        );
        assert_eq!(
            estimate(100_000),
            Estimate {
                low: 37_000,
                high: 49_333
            }
        );
    }

    fn st(state: BatchState, changed: &[&str]) -> Status {
        Status {
            state,
            changed: changed.iter().map(|c| c.to_string()).collect(),
        }
    }

    fn key(scope: &str, ftype: &str) -> (String, String) {
        (scope.to_string(), ftype.to_string())
    }

    #[test]
    fn the_plan_sums_the_startable_batches_that_still_have_unread_bytes() {
        let us = units(&[
            f("crates/a/src/lib.rs", 30_000),
            f("crates/a/Cargo.toml", 600),
            f("crates/b/src/lib.rs", 60_000),
            f("docs/n.md", 9_000),
            f(".ctdd/stories/ST-1/01.md", 5_000),
        ]);
        let mut s = Statuses::new();
        s.insert(key("crates/b", "code"), st(BatchState::Done, &[]));
        s.insert(key("docs", "docs"), st(BatchState::Cut, &[]));
        let p = plan(&us, &s);
        let b = |scope: &str, ftype: &str| {
            let u = p.units.iter().find(|u| u.scope == scope).unwrap();
            u.batches.iter().find(|b| b.ftype == ftype).unwrap().clone()
        };
        let a = b("crates/a", "code");
        assert_eq!(
            (a.state, a.files, a.bytes, a.unread_bytes),
            (BatchState::Never, 1, 30_000, 30_000)
        );
        assert_eq!(a.estimate, estimate(30_000));
        let done = b("crates/b", "code");
        assert_eq!(
            (done.state, done.bytes, done.unread_bytes),
            (BatchState::Done, 60_000, 0)
        );
        let cut = b("docs", "docs");
        assert_eq!((cut.state, cut.unread_bytes), (BatchState::Cut, 9_000));
        // startable with unread bytes: crates/a code, crates/a config, docs docs; not the done
        // batch and not the off unit
        let want = [estimate(30_000), estimate(600), estimate(9_000)];
        assert_eq!(
            p.total,
            Estimate {
                low: want.iter().map(|e| e.low).sum(),
                high: want.iter().map(|e| e.high).sum()
            }
        );
        assert_eq!((p.total.low, p.total.high), (45_900, 61_200));
        assert!(!p.truncated);
        let off = p.units.iter().find(|u| u.off).unwrap();
        assert_eq!(off.scope, ".ctdd/stories/ST-1");
        assert_eq!(off.batches[0].state, BatchState::Never);
    }

    #[test]
    fn the_plan_keeps_the_60_batches_with_most_unread_bytes() {
        let files: Vec<(String, u64)> = (0..61)
            .map(|i| (format!("crates/c{i:02}/lib.rs"), 1_000 + i as u64))
            .collect();
        let p = plan(&units(&files), &Statuses::new());
        assert!(p.truncated);
        // the smallest (c00, 1,000 bytes) is the one left out
        let sum = |bytes: u64| estimate(bytes);
        let kept: Vec<u64> = (1..61).map(|i| 1_000 + i as u64).collect();
        let low: u64 = kept.iter().map(|b| sum(*b).low).sum();
        let high: u64 = kept.iter().map(|b| sum(*b).high).sum();
        assert_eq!(p.total, Estimate { low, high });
        let exactly = plan(&units(&files[..60]), &Statuses::new());
        assert!(!exactly.truncated);
    }

    // RG-196-15
    fn tree() -> Vec<Unit> {
        units(&[
            f("crates/a/src/a1.rs", 500),
            f("crates/a/src/a2.rs", 300),
            f("crates/a/src/a3.rs", 100),
            f("crates/b/src/b1.rs", 700),
            f("crates/b/src/b2.rs", 200),
            f("crates/c/src/c1.rs", 50),
            f(".ctdd/stories/ST-1/01.md", 999),
        ])
    }

    fn set(items: &[&str]) -> BTreeSet<String> {
        items.iter().map(|s| s.to_string()).collect()
    }

    fn row(scope: &str, bytes: u64, files: &[&str]) -> UnitUnread {
        UnitUnread {
            scope: scope.into(),
            unread_bytes: bytes,
            unread: files.iter().map(|s| s.to_string()).collect(),
        }
    }

    #[test]
    fn an_unread_batch_lists_its_files_not_anchored_first_then_largest_first() {
        let got = unread(&tree(), &Statuses::new(), &set(&["crates/a/src/a1.rs"]));
        assert_eq!(
            got,
            [
                row(
                    "crates/a",
                    900,
                    &[
                        "crates/a/src/a2.rs",
                        "crates/a/src/a3.rs",
                        "crates/a/src/a1.rs"
                    ]
                ),
                row(
                    "crates/b",
                    900,
                    &["crates/b/src/b1.rs", "crates/b/src/b2.rs"]
                ),
                row("crates/c", 50, &["crates/c/src/c1.rs"]),
            ]
        );
    }

    #[test]
    fn anchoring_never_makes_a_file_read() {
        // wrong case: counting an anchored file as read would drop a1 and 500 bytes
        let all = set(&[
            "crates/a/src/a1.rs",
            "crates/a/src/a2.rs",
            "crates/a/src/a3.rs",
        ]);
        let got = unread(&tree(), &Statuses::new(), &all);
        assert_eq!(got[0].unread_bytes, 900);
        assert_eq!(got[0].unread.len(), 3);
        // an anchored file that is not readable counts for nothing, a file twice nothing more
        let odd = set(&["crates/a/src/a1.rs", "gone.rs", "crates/a/logo.png"]);
        let got = unread(&tree(), &Statuses::new(), &odd);
        assert_eq!(got[0].unread_bytes, 900);
        assert_eq!(got[0].unread.len(), 3);
    }

    #[test]
    fn a_done_batch_is_unread_only_for_the_files_changed_since_its_head() {
        let mut s = Statuses::new();
        // done, nothing changed, nothing submitted: not unread (an item is no proof of reading)
        s.insert(key("crates/a", "code"), st(BatchState::Done, &[]));
        // done, one file changed since its head
        s.insert(
            key("crates/b", "code"),
            st(BatchState::Done, &["crates/b/src/b2.rs"]),
        );
        // cut: all its files
        s.insert(key("crates/c", "code"), st(BatchState::Cut, &[]));
        let got = unread(&tree(), &s, &BTreeSet::new());
        assert_eq!(
            got,
            [
                row("crates/b", 200, &["crates/b/src/b2.rs"]),
                row("crates/c", 50, &["crates/c/src/c1.rs"]),
            ]
        );
    }

    #[test]
    fn a_running_batch_and_an_off_unit_have_no_unread_files() {
        let mut s = Statuses::new();
        s.insert(key("crates/a", "code"), st(BatchState::Running, &[]));
        let got = unread(&tree(), &s, &BTreeSet::new());
        assert_eq!(scopes_of(&got), ["crates/b", "crates/c"]);
        // a `changed` file of a never-started batch is not listed twice
        let mut s = Statuses::new();
        s.insert(
            key("crates/c", "code"),
            st(BatchState::Never, &["crates/c/src/c1.rs"]),
        );
        let got = unread(&tree(), &s, &BTreeSet::new());
        assert_eq!(got[2], row("crates/c", 50, &["crates/c/src/c1.rs"]));
    }

    fn scopes_of(u: &[UnitUnread]) -> Vec<&str> {
        u.iter().map(|u| u.scope.as_str()).collect()
    }

    #[test]
    fn the_unread_list_stops_at_50_paths_but_the_bytes_count_all() {
        let files: Vec<(String, u64)> = (0..60)
            .map(|i| (format!("crates/a/src/f{i:02}.rs"), 10 + i as u64))
            .collect();
        let got = unread(&units(&files), &Statuses::new(), &BTreeSet::new());
        let total: u64 = (0..60).map(|i| 10 + i as u64).sum();
        assert_eq!(got[0].unread_bytes, total);
        assert_eq!(got[0].unread.len(), 50);
        assert_eq!(got[0].unread[0], "crates/a/src/f59.rs");
        assert_eq!(got[0].unread[49], "crates/a/src/f10.rs");
    }

    // RG-196-14
    const LOG: &str = "\
@aaaaaaa1\t1700000300\tST-3: third
M\tcrates/x/src/lib.rs
A\tcrates/x/src/new.rs
M\tdocs/a.md

@bbbbbbb2\t1700000200\tST-2: second
M\tcrates/x/src/lib.rs
R100\tcrates/x/src/old.rs\tcrates/x/src/new.rs

@ccccccc3\t1700000100\tST-1: first
M\tcrates/x/src/lib.rs
M\tcrates/y/src/lib.rs
";

    #[test]
    fn hot_files_are_ranked_by_commits_with_their_shas_newest_first() {
        let got = history_rows(LOG, "crates/x");
        assert_eq!(got.len(), 2);
        assert_eq!(got[0].file, "crates/x/src/lib.rs");
        assert_eq!((got[0].commits, got[0].last), (3, 1_700_000_300));
        let shas: Vec<(&str, &str)> = got[0]
            .shas
            .iter()
            .map(|c| (c.sha.as_str(), c.subject.as_str()))
            .collect();
        assert_eq!(
            shas,
            [
                ("aaaaaaa1", "ST-3: third"),
                ("bbbbbbb2", "ST-2: second"),
                ("ccccccc3", "ST-1: first")
            ]
        );
        // a rename counts for the new path
        assert_eq!(got[1].file, "crates/x/src/new.rs");
        assert_eq!((got[1].commits, got[1].last), (2, 1_700_000_300));
    }

    #[test]
    fn history_stays_in_scope_and_in_the_limits() {
        assert!(history_rows(LOG, "crates/z").is_empty());
        assert!(history_rows("", "crates/x").is_empty());
        // `crates/x` is not the prefix of `crates/xy`
        let log = "@a1a1a1a\t5\ts\nM\tcrates/xy/a.rs\n";
        assert!(history_rows(log, "crates/x").is_empty());
        assert_eq!(history_rows(log, "crates/xy").len(), 1);
        // the root unit is the files directly at the root
        let log = "@a1a1a1a\t5\ts\nM\tREADME.md\nM\tdocs/a.md\n";
        let root = history_rows(log, ".");
        assert_eq!(root.len(), 1);
        assert_eq!(root[0].file, "README.md");
        // 40 hot files give 30 rows; 7 commits on one file give 5 shas
        let mut big = String::new();
        for i in 0..40 {
            big.push_str(&format!("@a{i:06}\t{i}\tc{i}\nM\tf{i:02}.rs\n"));
        }
        assert_eq!(history_rows(&big, ".").len(), 30);
        let mut seven = String::new();
        for i in 0..7 {
            seven.push_str(&format!("@a{i:06}\t{i}\tc{i}\nM\thot.rs\n"));
        }
        let rows = history_rows(&seven, ".");
        assert_eq!(rows[0].commits, 7);
        assert_eq!(rows[0].shas.len(), 5);
        assert_eq!(rows[0].shas[0].sha, "a000000");
        assert_eq!(rows[0].last, 6);
    }

    // RG-196-24
    #[test]
    fn a_stored_blob_is_stale_when_it_differs_or_the_path_is_gone() {
        assert_eq!(stale_reason("abc", Some("abc")), None);
        assert_eq!(stale_reason("abc", Some("abd")), Some("changed"));
        assert_eq!(stale_reason("abc", None), Some("missing"));
        assert_eq!(stale_reason("", Some("abc")), Some("changed"));
    }

    #[test]
    fn the_scope_of_a_path() {
        assert!(in_scope("crates/x", "crates/x/src/a.rs"));
        assert!(!in_scope("crates/x", "crates/xy/a.rs"));
        assert!(in_scope(".", "README.md"));
        assert!(!in_scope(".", "docs/a.md"));
    }
}
