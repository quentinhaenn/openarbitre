//! The stack screen: a pure function of the `plan.list` and `plan.now` documents and the source
//! ages (ST-36 T-3, T-9; RG-ST36-1.1, 7.1).

use arbitre_core::{Value, encode};

use crate::doc::{self, Obj, int_of, list_of, str_of};

/// One source module's reading: seconds since the last good reading and the limit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceAge {
    pub name: String,
    pub age_s: u64,
    pub limit_s: u64,
    /// The last reading failed.
    pub failed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub id: String,
    pub title: String,
    pub kind: String,
    pub position: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Current {
    pub id: String,
    pub title: String,
    pub why: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pinned {
    pub id: String,
    pub title: String,
    pub waiting: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stack {
    pub rows: Vec<Row>,
    pub current: Option<Current>,
    pub pinned: Option<Pinned>,
    /// One line per source whose last reading failed.
    pub unknown: Vec<String>,
    /// Shown when there are no rows: "Nothing to do" or "Not up to date".
    pub empty_text: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StackScreen {
    Loading,
    Banner(String),
    Stack(Stack),
}

/// "20 s", "5 min", "2 h".
pub fn age_text(_s: u64) -> String {
    todo!("T-3 RG-ST36-1.1")
}

pub fn stack_screen(_list: &str, _now: &str, _ages: &[SourceAge]) -> StackScreen {
    todo!("T-3 RG-ST36-1.1, INV-ST36-1")
}

/// The `plan.move` input for "put `id` at place `to`" (1-based), or `None` when nothing to do.
pub fn move_request(_rows: &[Row], _id: &str, _to: usize) -> Option<String> {
    todo!("T-9 RG-ST36-7.1")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn list(items: &[(&str, &str)]) -> String {
        let items: Vec<String> = items
            .iter()
            .enumerate()
            .map(|(i, (id, title))| {
                format!(
                    r#"{{"id":"{id}","position":{},"title":"{title}","type":"gesture"}}"#,
                    i + 1
                )
            })
            .collect();
        format!(
            r#"{{"data":{{"items":[{}]}},"format":1,"ok":true}}"#,
            items.join(",")
        )
    }

    const NOW: &str = r#"{"data":{"current":{"id":"a","title":"Merge it","why":"oldest first"},"question":{"id":"q","title":"Which?","waiting":"2 more waiting"}},"format":1,"ok":true}"#;
    const NOW_EMPTY: &str = r#"{"data":{"note":"nothing"},"format":1,"ok":true}"#;

    fn age(name: &str, age_s: u64, failed: bool) -> SourceAge {
        SourceAge {
            name: name.into(),
            age_s,
            limit_s: 300,
            failed,
        }
    }

    fn shown(s: StackScreen) -> Stack {
        let StackScreen::Stack(s) = s else {
            panic!("stack expected: {s:?}")
        };
        s
    }

    #[test]
    fn rows_keep_the_documents_order_with_current_and_pinned() {
        let s = shown(stack_screen(
            &list(&[("b", "B"), ("a", "A")]),
            NOW,
            &[age("gh", 20, false)],
        ));
        let ids: Vec<_> = s.rows.iter().map(|r| r.id.as_str()).collect();
        assert_eq!(ids, ["b", "a"]);
        assert_eq!(
            s.rows[1],
            Row {
                id: "a".into(),
                title: "A".into(),
                kind: "gesture".into(),
                position: 2
            }
        );
        assert_eq!(
            s.current,
            Some(Current {
                id: "a".into(),
                title: "Merge it".into(),
                why: "oldest first".into()
            })
        );
        assert_eq!(
            s.pinned,
            Some(Pinned {
                id: "q".into(),
                title: "Which?".into(),
                waiting: Some("2 more waiting".into())
            })
        );
        assert_eq!((s.unknown.len(), s.empty_text), (0, None));
    }

    #[test]
    fn an_empty_stack_with_fresh_sources_says_nothing_to_do() {
        let s = shown(stack_screen(&list(&[]), NOW_EMPTY, &[age("gh", 20, false)]));
        assert_eq!(
            s.empty_text.as_deref(),
            Some("Nothing to do. Sources read 20 s ago.")
        );
    }

    #[test]
    fn an_empty_stack_with_a_stale_source_is_never_nothing_to_do() {
        let s = shown(stack_screen(
            &list(&[]),
            NOW_EMPTY,
            &[age("gh", 20, false), age("ci", 900, false)],
        ));
        assert_eq!(
            s.empty_text.as_deref(),
            Some("Not up to date: ci not read for 15 min.")
        );
        let s = shown(stack_screen(&list(&[]), NOW_EMPTY, &[age("gh", 20, true)]));
        assert_eq!(
            s.empty_text.as_deref(),
            Some("Not up to date: gh not read for 20 s.")
        );
    }

    #[test]
    fn a_failed_source_is_unknown_with_the_age_of_its_last_good_reading() {
        let s = shown(stack_screen(
            &list(&[("a", "A")]),
            NOW,
            &[age("gh", 840, true)],
        ));
        assert_eq!(s.unknown, ["gh: unknown, last good reading 14 min ago"]);
    }

    #[test]
    fn no_source_at_all_is_still_nothing_to_do() {
        let s = shown(stack_screen(&list(&[]), NOW_EMPTY, &[]));
        assert_eq!(s.empty_text.as_deref(), Some("Nothing to do."));
    }

    #[test]
    fn age_words() {
        assert_eq!(
            [0, 59, 60, 119, 3599, 3600, 7300].map(age_text),
            ["0 s", "59 s", "1 min", "1 min", "59 min", "1 h", "2 h"]
        );
    }

    #[test]
    fn a_refused_read_shows_the_message_and_garbage_the_does_not_understand_banner() {
        let refused = r#"{"error":{"category":"module_not_enabled","code":4,"id":"module_not_enabled","message":"module plan is not enabled"},"format":1,"ok":false}"#;
        assert_eq!(
            stack_screen(refused, NOW, &[]),
            StackScreen::Banner("module plan is not enabled".into())
        );
        assert_eq!(
            stack_screen(&list(&[]), refused, &[]),
            StackScreen::Banner("module plan is not enabled".into())
        );
        for bad in [
            "",
            "nope",
            "[]",
            r#"{"ok":true}"#,
            r#"{"ok":true,"data":{"items":[1]}}"#,
        ] {
            assert_eq!(
                stack_screen(bad, NOW, &[]),
                StackScreen::Banner(crate::doc::UNEXPECTED.into()),
                "{bad}"
            );
            assert_eq!(
                stack_screen(&list(&[]), bad, &[]),
                StackScreen::Banner(crate::doc::UNEXPECTED.into()),
                "{bad}"
            );
        }
    }

    fn rows() -> Vec<Row> {
        ["a", "b", "c"]
            .iter()
            .enumerate()
            .map(|(i, id)| Row {
                id: (*id).into(),
                title: (*id).into(),
                kind: "gesture".into(),
                position: i as i64 + 1,
            })
            .collect()
    }

    #[test]
    fn move_to_place_builds_the_plan_move_input() {
        assert_eq!(
            move_request(&rows(), "c", 1).as_deref(),
            Some(r#"{"id":"c","to":1}"#)
        );
        assert_eq!(
            move_request(&rows(), "a", 3).as_deref(),
            Some(r#"{"id":"a","to":3}"#)
        );
    }

    #[test]
    fn move_to_place_refuses_what_changes_nothing_or_does_not_exist() {
        assert_eq!(move_request(&rows(), "b", 2), None, "own place");
        assert_eq!(move_request(&rows(), "b", 0), None);
        assert_eq!(move_request(&rows(), "b", 4), None, "len + 1");
        assert_eq!(move_request(&rows(), "zz", 1), None);
    }
}
