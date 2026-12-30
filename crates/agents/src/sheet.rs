//! Parser of the one-sheet story file `01_story.md` (ST-76 RG-76-5): rule ids and plan tasks.

/// A plan task: `**T-n title**` followed by `Rules`, `Files` and `Reuse` bullets.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Task {
    pub id: String,
    /// 1-based line of the task header.
    pub line: usize,
    /// `None` when the bullet is missing.
    pub rules: Option<Vec<String>>,
    pub files: Option<Vec<String>>,
    pub reuse: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Sheet {
    /// `(id, line)` of every rule defined as `**RG-<story>-<m> ...**` at the start of a line.
    pub rules: Vec<(String, usize)>,
    pub tasks: Vec<Task>,
}

fn digits(s: &str) -> String {
    s.chars().take_while(char::is_ascii_digit).collect()
}

fn list(v: &str) -> Vec<String> {
    v.split(',')
        .map(|x| x.trim().trim_matches('`').to_string())
        .filter(|x| !x.is_empty())
        .collect()
}

/// `story` is the story number (`76` for `ST-76`).
pub fn parse_sheet(text: &str, story: &str) -> Sheet {
    let prefix = format!("**RG-{story}-");
    let mut sheet = Sheet::default();
    for (i, line) in text.lines().enumerate() {
        let n = i + 1;
        let line = line.trim_start();
        // a rule or task header may be a list item (`- **RG-…`, `- **T-…`)
        let header = line.strip_prefix("- ").unwrap_or(line);
        let rule = header
            .strip_prefix(&prefix)
            .map(digits)
            .filter(|m| !m.is_empty());
        let task = header
            .strip_prefix("**T-")
            .map(digits)
            .filter(|d| !d.is_empty());
        if let Some(m) = rule {
            sheet.rules.push((format!("RG-{story}-{m}"), n));
        } else if let Some(d) = task {
            sheet.tasks.push(Task {
                id: format!("T-{d}"),
                line: n,
                ..Task::default()
            });
        } else if let Some(t) = sheet.tasks.last_mut() {
            if let Some(v) = line.strip_prefix("- Rules:") {
                t.rules = Some(list(v));
            } else if let Some(v) = line.strip_prefix("- Files:") {
                t.files = Some(list(v));
            } else if line.starts_with("- Reuse:") {
                t.reuse = true;
            }
        }
    }
    sheet
}

impl Sheet {
    /// Every file named in a task's `Files` bullet.
    pub fn files(&self) -> Vec<&str> {
        self.tasks
            .iter()
            .flat_map(|t| t.files.iter().flatten().map(String::as_str))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIXTURE: &str = "\
# ST-76: demo

**RG-76-1 Two built-in cycles** (default).
- Full: `sheet`.
Mentions RG-76-9 in passing.

**RG-76-2 The machine proposes**, only the pilot confirms.

**T-2 Two cycles** (PR 1)
- Rules: RG-76-1
- Files: crates/agents/src/chantier.rs, crates/cli/src/wiring/agents_chantier.rs
- Reuse: `Spec::new`

**T-3 Parser** (PR 1)
- Rules: RG-76-5, RG-76-2
- Files: `crates/agents/src/sheet.rs`
";

    #[test]
    fn the_fixture_parses_to_the_expected_ids_and_files() {
        let s = parse_sheet(FIXTURE, "76");
        assert_eq!(
            s.rules,
            [("RG-76-1".to_string(), 3), ("RG-76-2".to_string(), 7)]
        );
        let ids: Vec<&str> = s.tasks.iter().map(|t| t.id.as_str()).collect();
        assert_eq!(ids, ["T-2", "T-3"]);
        assert_eq!(s.tasks[0].line, 9);
        assert_eq!(s.tasks[0].rules, Some(vec!["RG-76-1".to_string()]));
        assert!(s.tasks[0].reuse && !s.tasks[1].reuse);
        assert_eq!(s.tasks[1].rules.as_ref().unwrap(), &["RG-76-5", "RG-76-2"]);
        assert_eq!(
            s.files(),
            [
                "crates/agents/src/chantier.rs",
                "crates/cli/src/wiring/agents_chantier.rs",
                "crates/agents/src/sheet.rs"
            ]
        );
    }

    #[test]
    fn another_story_number_finds_no_rule_and_a_missing_bullet_is_none() {
        assert_eq!(parse_sheet(FIXTURE, "77").rules, []);
        let s = parse_sheet("**T-1 x**\n- Reuse: y\n", "76");
        assert_eq!(
            (s.tasks[0].rules.clone(), s.tasks[0].files.clone()),
            (None, None)
        );
        assert_eq!(parse_sheet("**RG-76-** none\n", "76").rules, []);
    }

    // CTDD: RG-252-11
    #[test]
    fn rules_and_tasks_written_as_list_items_read_the_same() {
        // the form a real planner gave (live run of 2026-12-30): list items, indented bullets
        let s = parse_sheet(
            "- **RG-1-2**: tiers.\n- **T-1**: x\n  - Rules: RG-1-2\n  - Files: a.rs, `b.rs`\n  - Reuse: none\n",
            "1",
        );
        assert_eq!(s.rules, [("RG-1-2".to_string(), 1)]);
        assert_eq!(s.tasks.len(), 1);
        assert_eq!((s.tasks[0].id.as_str(), s.tasks[0].line), ("T-1", 2));
        assert_eq!(s.tasks[0].rules, Some(vec!["RG-1-2".to_string()]));
        assert_eq!(s.files(), ["a.rs", "b.rs"]);
        assert!(s.tasks[0].reuse);
        // a rule named inside a sentence is still no definition
        assert_eq!(parse_sheet("See **RG-1-9**.\n", "1").rules, []);
    }

    #[test]
    fn sheet_reads_law_ids() {
        let s = parse_sheet("**T-1 x**\n- Rules: REF-04, RG-9-1\n", "9");
        assert_eq!(
            s.tasks[0].rules,
            Some(vec!["REF-04".to_string(), "RG-9-1".to_string()])
        );
    }
}
