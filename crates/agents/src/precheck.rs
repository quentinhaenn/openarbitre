//! Deterministic prechecks at `submit` (ST-76 RG-76-5): pure functions, no I/O, no LLM.
//! Zones, diffs and file reads are the caller's: it passes data and closures.

use crate::sheet::parse_sheet;
use crate::work::TaskStatus;

/// The bound of a cargo error line kept in a refusal (RG-253-14).
pub const ERROR_LINE_MAX: usize = 200;

/// The first error line of a cargo run (RG-253-14): the first line of `stderr` that starts
/// with `error`, else the first line of `stdout` that starts with `error`, cut at
/// `ERROR_LINE_MAX` characters with the cut marked; `None` when cargo printed no error line.
pub fn first_error_line(stdout: &str, stderr: &str) -> Option<String> {
    let find = |text: &str| {
        text.lines().find(|l| l.starts_with("error")).map(|l| {
            if l.chars().count() > ERROR_LINE_MAX {
                let kept: String = l.chars().take(ERROR_LINE_MAX).collect();
                format!("{kept} [cut]")
            } else {
                l.to_string()
            }
        })
    };
    // da A3: cargo prints status lines and warnings to stderr, so only an `error` line counts.
    find(stderr).or_else(|| find(stdout))
}

/// One reason a submit is refused (`precheck_failed`) or warned about.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub rule: &'static str,
    pub file: String,
    /// 1-based; 0 when the finding is about the whole file.
    pub line: usize,
}

fn found(rule: &'static str, file: &str, line: usize) -> Finding {
    Finding {
        rule,
        file: file.into(),
        line,
    }
}

const SHEET: &str = "sheet";

/// `sheet` phase. `story` is the story number; `has_zone(file)`: the file has a zone on the base
/// or is declared in the story's own `zones.toml`.
pub fn precheck_sheet(text: &str, story: &str, has_zone: impl Fn(&str) -> bool) -> Vec<Finding> {
    let sheet = parse_sheet(text, story);
    let mut out = Vec::new();
    for (id, line) in &sheet.rules {
        let planned = sheet
            .tasks
            .iter()
            .any(|t| t.rules.iter().flatten().any(|r| r == id));
        if !planned {
            out.push(found("rule_not_planned", SHEET, *line));
        }
    }
    for t in &sheet.tasks {
        if t.rules.is_none() || t.files.is_none() || !t.reuse {
            out.push(found("task_bullet_missing", SHEET, t.line));
        }
        for f in t.files.iter().flatten().filter(|f| !has_zone(f)) {
            out.push(found("file_without_zone", f, t.line));
        }
    }
    out
}

/// A file changed since the launch base, with its added lines `(line, text)`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Changed {
    pub path: String,
    pub added: Vec<(usize, String)>,
}

pub struct CodeInput<'a> {
    /// `ST-76`: the id an `#[ignore]` reason must carry.
    pub story_id: &'a str,
    /// The story's tasks as the store holds them: `(T-n, status)` (ST-197 RG-197-10).
    pub tasks: &'a [(String, TaskStatus)],
    /// Files named in the sheet's task bullets.
    pub named: &'a [String],
    pub changed: &'a [Changed],
    pub light: bool,
    /// The pilot lightened a Full proposal (`cycle_lightened`): Full files warn, not refuse.
    pub lightened: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Outcome {
    pub findings: Vec<Finding>,
    pub warnings: Vec<Finding>,
}

/// `crates/<c>/` of a path, if any.
fn crate_of(path: &str) -> Option<&str> {
    let rest = path.strip_prefix("crates/")?;
    let end = rest.find('/')?;
    Some(&path[..="crates/".len() + end])
}

fn excluded(path: &str, story: &str, named: &[String]) -> bool {
    let story_dir = format!(".ctdd/stories/{story}/");
    if path.starts_with(&story_dir) || path.starts_with("crates/web/dist/") || path == "Cargo.lock"
    {
        return true;
    }
    let file = path.rsplit('/').next().unwrap_or(path);
    let glue = matches!(file, "lib.rs" | "mod.rs") || path.contains("/tests/");
    glue && crate_of(path).is_some_and(|c| named.iter().any(|n| crate_of(n) == Some(c)))
}

/// One `cycle_doc_in_repo` per changed cycle document of the story's own folder (ST-197 RG-197-12).
pub fn cycle_docs_in_repo(story_id: &str, changed: &[Changed]) -> Vec<Finding> {
    let dir = format!(".ctdd/stories/{story_id}/");
    let doc = |c: &&Changed| {
        let name = c.path.strip_prefix(&dir);
        name.is_some_and(|n| n != "zones.toml" && n != "mutants_equivalents.toml")
    };
    let found = |c: &Changed| found("cycle_doc_in_repo", &c.path, 0);
    changed.iter().filter(doc).map(found).collect()
}

/// An assertion that only checks presence, not a value (`AGENTS.md`, tests must be able to fail).
fn weak(line: &str) -> bool {
    let l = line.trim();
    l.starts_with("assert!(")
        && !l.contains("==")
        && (l.contains(".is_some()")
            || l.contains(".is_ok()")
            || l.contains("!") && l.contains(".is_empty()"))
}

/// One finding per task not done; `*` when the story has none (ST-197 RG-197-10).
pub fn tasks_not_done(tasks: &[(String, TaskStatus)]) -> Vec<Finding> {
    if tasks.is_empty() {
        return vec![found("tasks_not_done", "story_task:*", 0)];
    }
    let open = tasks.iter().filter(|(_, s)| *s != TaskStatus::Done);
    open.map(|(id, _)| found("tasks_not_done", &format!("story_task:{id}"), 0))
        .collect()
}

/// `code` phase; `is_full(path)`: zone `Full` on the base.
pub fn precheck_code(i: &CodeInput, is_full: impl Fn(&str) -> bool) -> Outcome {
    let mut o = Outcome::default();
    o.findings.extend(tasks_not_done(i.tasks));
    o.findings.extend(cycle_docs_in_repo(i.story_id, i.changed));
    let own = format!(".ctdd/stories/{}/", i.story_id);
    for c in i.changed {
        if !excluded(&c.path, i.story_id, i.named) && !i.named.contains(&c.path) {
            o.findings.push(found("file_not_planned", &c.path, 0));
        }
        if !c.path.ends_with(".rs") || c.path.starts_with(&own) {
            continue;
        }
        for (n, text) in &c.added {
            if text.contains("#[ignore") && !(text.contains("= \"") && text.contains(i.story_id)) {
                o.findings.push(found("ignore_without_reason", &c.path, *n));
            }
        }
        // ponytail: per file, not per test function; per-function scan if it misses real cases.
        let asserts: Vec<_> = c
            .added
            .iter()
            .filter(|(_, t)| t.trim().starts_with("assert"))
            .collect();
        if let Some((n, _)) = asserts
            .first()
            .filter(|_| asserts.iter().all(|(_, t)| weak(t)))
        {
            o.findings.push(found("weak_assertions_only", &c.path, *n));
        }
    }
    if i.light {
        let sink = if i.lightened {
            &mut o.warnings
        } else {
            &mut o.findings
        };
        let counted = |c: &&Changed| !excluded(&c.path, i.story_id, i.named) && is_full(&c.path);
        for c in i.changed.iter().filter(counted) {
            sink.push(found("full_zone_in_light", &c.path, 0));
        }
    }
    o
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rules(f: &[Finding]) -> Vec<(&str, &str, usize)> {
        f.iter()
            .map(|x| (x.rule, x.file.as_str(), x.line))
            .collect()
    }

    const GOOD: &str = "\
**RG-76-1 One** text
**T-2 Two** (PR 1)
- Rules: RG-76-1
- Files: crates/a/src/x.rs
- Reuse: y
";

    #[test]
    fn a_complete_sheet_passes() {
        assert_eq!(precheck_sheet(GOOD, "76", |_| true), []);
    }

    #[test]
    fn a_rule_in_no_task_is_refused_at_its_line() {
        let sheet = format!("{GOOD}\n**RG-76-3 Orphan**\n");
        assert_eq!(
            rules(&precheck_sheet(&sheet, "76", |_| true)),
            [("rule_not_planned", "sheet", 7)]
        );
    }

    #[test]
    fn a_task_without_its_three_bullets_is_refused_at_its_header() {
        let sheet = "**T-1 Bare**\n- Rules: RG-76-1\n- Files: a.rs\n";
        assert_eq!(
            rules(&precheck_sheet(sheet, "76", |_| true)),
            [("task_bullet_missing", "sheet", 1)]
        );
    }

    #[test]
    fn a_named_file_with_no_zone_is_refused_and_the_others_pass() {
        let sheet = GOOD.replace(
            "crates/a/src/x.rs",
            "crates/a/src/x.rs, crates/a/src/new.rs",
        );
        let out = precheck_sheet(&sheet, "76", |f| f == "crates/a/src/x.rs");
        assert_eq!(
            rules(&out),
            [("file_without_zone", "crates/a/src/new.rs", 2)]
        );
    }

    fn tasks(list: &[(&str, TaskStatus)]) -> Vec<(String, TaskStatus)> {
        list.iter().map(|(id, s)| ((*id).into(), *s)).collect()
    }

    fn done() -> Vec<(String, TaskStatus)> {
        tasks(&[("T-2", TaskStatus::Done), ("T-3", TaskStatus::Done)])
    }

    fn code<'a>(
        named: &'a [String],
        changed: &'a [Changed],
        tasks: &'a [(String, TaskStatus)],
    ) -> CodeInput<'a> {
        CodeInput {
            story_id: "ST-76",
            tasks,
            named,
            changed,
            light: false,
            lightened: false,
        }
    }

    fn ch(path: &str, added: &[&str]) -> Changed {
        Changed {
            path: path.into(),
            added: added
                .iter()
                .enumerate()
                .map(|(i, t)| (i + 1, (*t).into()))
                .collect(),
        }
    }

    fn named() -> Vec<String> {
        vec!["crates/a/src/x.rs".into()]
    }

    #[test]
    fn a_clean_code_submit_passes_with_zones_and_dist_and_lock_changed() {
        let changed = [
            ch("crates/a/src/x.rs", &["assert_eq!(f(), 3);"]),
            ch(".ctdd/stories/ST-76/zones.toml", &[]),
            ch(".ctdd/stories/ST-76/mutants_equivalents.toml", &[]),
            ch("crates/web/dist/app.js", &[]),
            ch("Cargo.lock", &[]),
            ch("crates/a/src/lib.rs", &[]),
            ch("crates/a/tests/t.rs", &[]),
        ];
        let n = named();
        assert_eq!(
            precheck_code(&code(&n, &changed, &done()), |_| false),
            Outcome::default()
        );
    }

    // CTDD: RG-197-10, RG-197-26
    #[test]
    fn a_task_not_done_is_refused_by_its_id() {
        let n = named();
        for bad in [
            TaskStatus::Todo,
            TaskStatus::InProgress,
            TaskStatus::Blocked,
        ] {
            let t = tasks(&[("T-2", TaskStatus::Done), ("T-3", bad)]);
            let o = precheck_code(&code(&n, &[], &t), |_| false);
            assert_eq!(
                rules(&o.findings),
                [("tasks_not_done", "story_task:T-3", 0)],
                "{bad:?}"
            );
        }
    }

    // CTDD: RG-197-10, RG-197-26
    #[test]
    fn no_task_at_all_is_refused() {
        let n = named();
        let o = precheck_code(&code(&n, &[], &[]), |_| false);
        assert_eq!(rules(&o.findings), [("tasks_not_done", "story_task:*", 0)]);
    }

    #[test]
    fn a_file_outside_the_sheet_is_refused_but_glue_of_another_crate_is_too() {
        let n = named();
        let changed = [ch("crates/a/src/y.rs", &[]), ch("crates/b/src/lib.rs", &[])];
        let o = precheck_code(&code(&n, &changed, &done()), |_| false);
        assert_eq!(
            rules(&o.findings),
            [
                ("file_not_planned", "crates/a/src/y.rs", 0),
                ("file_not_planned", "crates/b/src/lib.rs", 0)
            ]
        );
    }

    #[test]
    fn an_ignore_needs_a_reason_and_the_story_id() {
        let n = named();
        for (text, refused) in [
            ("#[ignore]", true),
            ("#[ignore = \"x\"]", true),
            ("#[ignore = \"live run, ST-76\"]", false),
        ] {
            let changed = [ch("crates/a/src/x.rs", &["assert_eq!(1, 1);", text])];
            let o = precheck_code(&code(&n, &changed, &done()), |_| false);
            let want: &[(&str, &str, usize)] = if refused {
                &[("ignore_without_reason", "crates/a/src/x.rs", 2)]
            } else {
                &[]
            };
            assert_eq!(rules(&o.findings), want, "{text}");
        }
    }

    #[test]
    fn weak_assertions_alone_are_refused_one_value_assertion_saves_the_file() {
        let n = named();
        let weak_only = [ch(
            "crates/a/src/x.rs",
            &["assert!(r.is_ok());", "assert!(!v.is_empty());"],
        )];
        let o = precheck_code(&code(&n, &weak_only, &done()), |_| false);
        assert_eq!(
            rules(&o.findings),
            [("weak_assertions_only", "crates/a/src/x.rs", 1)]
        );
        let mixed = [ch(
            "crates/a/src/x.rs",
            &["assert!(r.is_ok());", "assert_eq!(v, 2);"],
        )];
        assert_eq!(
            precheck_code(&code(&n, &mixed, &done()), |_| false),
            Outcome::default()
        );
        let value = [ch("crates/a/src/x.rs", &["assert!(r.is_some() == true);"])];
        assert_eq!(
            precheck_code(&code(&n, &value, &done()), |_| false),
            Outcome::default()
        );
    }

    #[test]
    fn light_does_not_count_the_excluded_files_even_when_their_zone_is_full() {
        let n = named();
        let changed = [
            ch(".ctdd/stories/ST-76/zones.toml", &[]),
            ch("crates/web/dist/app.js", &[]),
            ch("Cargo.lock", &[]),
        ];
        let t = done();
        let mut i = code(&n, &changed, &t);
        i.light = true;
        assert_eq!(precheck_code(&i, |_| true), Outcome::default());
    }

    #[test]
    fn the_story_directory_is_the_story_id_not_the_lowercased_work_item() {
        let n = named();
        let changed = [ch(".ctdd/stories/st-76/state.json", &[])];
        let o = precheck_code(&code(&n, &changed, &done()), |_| false);
        assert_eq!(
            rules(&o.findings),
            [("file_not_planned", ".ctdd/stories/st-76/state.json", 0)]
        );
    }

    // CTDD: RG-197-12
    #[test]
    fn a_cycle_document_of_the_own_folder_is_found_the_two_toml_files_are_not() {
        let changed = [
            ch(".ctdd/stories/ST-9/01_story.md", &[]),
            ch(".ctdd/stories/ST-9/06_skeleton.md", &[]),
            ch(".ctdd/stories/ST-9/state.json", &[]),
            ch(".ctdd/stories/ST-9/zones.toml", &[]),
            ch(".ctdd/stories/ST-9/mutants_equivalents.toml", &[]),
            ch(".ctdd/stories/ST-90/01_story.md", &[]),
            ch("crates/a/src/x.rs", &[]),
        ];
        assert_eq!(
            rules(&cycle_docs_in_repo("ST-9", &changed)),
            [
                ("cycle_doc_in_repo", ".ctdd/stories/ST-9/01_story.md", 0),
                ("cycle_doc_in_repo", ".ctdd/stories/ST-9/06_skeleton.md", 0),
                ("cycle_doc_in_repo", ".ctdd/stories/ST-9/state.json", 0),
            ]
        );
    }

    // CTDD: RG-197-12
    #[test]
    fn a_code_submit_finds_the_cycle_document_even_when_a_task_names_it() {
        let path = ".ctdd/stories/ST-76/01_story.md";
        let named = vec![path.to_string()];
        let changed = [ch(path, &[])];
        let t = done();
        let mut i = code(&named, &changed, &t);
        i.light = true;
        let o = precheck_code(&i, |_| true);
        assert_eq!(rules(&o.findings), [("cycle_doc_in_repo", path, 0)]);
    }

    #[test]
    fn light_refuses_a_full_file_unless_the_pilot_lightened_then_it_warns() {
        let n = named();
        let changed = [ch("crates/a/src/x.rs", &[])];
        let t = done();
        let mut i = code(&n, &changed, &t);
        i.light = true;
        let o = precheck_code(&i, |p| p == "crates/a/src/x.rs");
        assert_eq!(
            rules(&o.findings),
            [("full_zone_in_light", "crates/a/src/x.rs", 0)]
        );
        assert_eq!(o.warnings, []);
        i.lightened = true;
        let o = precheck_code(&i, |p| p == "crates/a/src/x.rs");
        assert_eq!(o.findings, []);
        assert_eq!(
            rules(&o.warnings),
            [("full_zone_in_light", "crates/a/src/x.rs", 0)]
        );
        i.light = false;
        assert_eq!(precheck_code(&i, |_| true), Outcome::default());
    }
}

// At the top level of the file, not inside `mod tests`: the seal attributes a run by the
// test's last name segment, and an inline module would prefix the symbol (`tests::`).
#[cfg(test)]
// CTDD: RG-253-14
#[test]
fn first_error_line_takes_the_first_error_line_of_stderr_then_of_stdout() {
    // not the first stderr line: cargo prints status lines and warnings to stderr (da A3)
    assert_eq!(
        first_error_line(
            "running 1 test\n",
            "   Compiling a v0.0.0\nwarning: unused variable\nerror[E0308]: mismatched types\n"
        ),
        Some("error[E0308]: mismatched types".to_string())
    );
    // no error line on stderr: the first stdout line that starts with error
    assert_eq!(
        first_error_line(
            "error: test failed, to rerun pass `-p a`\n",
            "warning: unused\n"
        ),
        Some("error: test failed, to rerun pass `-p a`".to_string())
    );
    // stderr wins over stdout
    assert_eq!(
        first_error_line("error: stdout line\n", "error: stderr line\n"),
        Some("error: stderr line".to_string())
    );
    // a line that merely contains the word is not an error line
    assert_eq!(
        first_error_line("test result: error\n", "note: error happened\n"),
        None
    );
    // no error line anywhere
    assert_eq!(
        first_error_line(
            "running 1 test\ntest t ... ok\n",
            "   Compiling a\n    Finished dev\n"
        ),
        None
    );
    assert_eq!(first_error_line("", ""), None);
}

#[cfg(test)]
// CTDD: RG-253-14
#[test]
fn first_error_line_is_cut_at_its_bound_with_the_cut_marked() {
    let long = format!("error: {}", "x".repeat(300));
    let got = first_error_line("", &long).expect("an error line");
    assert_eq!(got.chars().count(), ERROR_LINE_MAX + " [cut]".len());
    assert!(got.starts_with("error: "));
    assert!(got.ends_with(" [cut]"), "{got:?}");
    // at the bound exactly: no cut
    let exact = format!("error: {}", "x".repeat(ERROR_LINE_MAX - "error: ".len()));
    assert_eq!(first_error_line("", &exact), Some(exact.clone()));
    // one over: cut
    let over = format!("{exact}y");
    assert_eq!(first_error_line("", &over), Some(format!("{exact} [cut]")));
}
