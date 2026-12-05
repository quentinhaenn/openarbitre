//! View model of the local interface: pure functions over result documents (ST-35 T-8,
//! RG-ST35-7.1). The browser code (`main.rs`) only draws what these return and fetches.

use arbitre_core::{Value, decode};

/// One line of the first screen, in the CLI's order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub id: String,
    pub title: String,
    pub kind: String,
    pub status: String,
    pub due: Option<String>,
    pub overdue: bool,
}

impl Row {
    /// The due column: the date, and the word "overdue" when it is (not colour alone).
    pub fn due_text(&self) -> String {
        match (&self.due, self.overdue) {
            (Some(d), true) => format!("{d} overdue"),
            (Some(d), false) => d.clone(),
            (None, _) => String::new(),
        }
    }
}

/// What the page shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Screen {
    Loading,
    /// No items: the sentence names the command that adds one.
    Empty,
    /// The catalogue's own message, verbatim.
    Banner(String),
    Table(Vec<Row>),
}

pub const EMPTY_TEXT: &str = "No items yet. Add one: arbitre item add ...";

/// Link to the change channel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Conn {
    Live,
    Reconnecting,
}

/// What happened on the change channel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    /// A request was answered: the server is there.
    Answered,
    /// A request failed or the server said it cannot signal.
    Failed,
}

impl Conn {
    pub fn on(self, e: Event) -> Conn {
        match e {
            Event::Answered => Conn::Live,
            Event::Failed => Conn::Reconnecting,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Conn::Live => "live",
            Conn::Reconnecting => "reconnecting",
        }
    }
}

fn str_of<'a>(o: &'a std::collections::BTreeMap<String, Value>, k: &str) -> Option<&'a str> {
    match o.get(k) {
        Some(Value::Str(s)) => Some(s),
        _ => None,
    }
}

fn unexpected() -> Screen {
    Screen::Banner("The server sent an answer this page does not understand.".into())
}

/// The screen for the text of an `arbitre.item.list` document; `today` is `YYYY-MM-DD`.
pub fn screen(document: &str, today: &str) -> Screen {
    let Some(Value::Object(d)) = decode(document) else {
        return unexpected();
    };
    match d.get("ok") {
        Some(Value::Bool(false)) => {
            let Some(Value::Object(e)) = d.get("error") else {
                return unexpected();
            };
            Screen::Banner(
                str_of(e, "message")
                    .unwrap_or("The read was refused.")
                    .into(),
            )
        }
        Some(Value::Bool(true)) => match rows(d.get("data"), today) {
            Some(r) if r.is_empty() => Screen::Empty,
            Some(r) => Screen::Table(r),
            None => unexpected(),
        },
        _ => unexpected(),
    }
}

fn rows(data: Option<&Value>, today: &str) -> Option<Vec<Row>> {
    let Some(Value::Object(data)) = data else {
        return None;
    };
    let Some(Value::List(items)) = data.get("items") else {
        return None;
    };
    items
        .iter()
        .map(|i| {
            let Value::Object(o) = i else { return None };
            let status = str_of(o, "status")?;
            let due = str_of(o, "due").map(String::from);
            Some(Row {
                id: str_of(o, "id")?.into(),
                title: str_of(o, "title")?.into(),
                kind: str_of(o, "type")?.into(),
                status: status.into(),
                overdue: status == "active" && due.as_deref().is_some_and(|d| d < today),
                due,
            })
        })
        .collect()
}

/// The generation of a `/api/changes` answer.
pub fn generation(document: &str) -> Option<i64> {
    let Some(Value::Object(d)) = decode(document) else {
        return None;
    };
    let Some(Value::Object(data)) = d.get("data") else {
        return None;
    };
    match data.get("generation") {
        Some(Value::Int(g)) => Some(*g),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TODAY: &str = "2026-12-05";

    fn item(id: &str, status: &str, due: Option<&str>) -> String {
        let due = due.map(|d| format!(r#","due":"{d}""#)).unwrap_or_default();
        format!(
            r#"{{"creator":"pilot","id":"{id}","playable":true,"recipient":"pilot","status":"{status}","stored_status":"{status}","title":"T {id}","type":"gesture","unblocks":0,"unblocks_direct":0{due}}}"#
        )
    }

    fn list(items: &[String]) -> String {
        format!(
            r#"{{"data":{{"bad_records":[],"items":[{}]}},"format":1,"ok":true}}"#,
            items.join(",")
        )
    }

    #[test]
    fn rows_keep_the_documents_order_and_columns() {
        let doc = list(&[
            item("b", "active", None),
            item("a", "done", Some("2026-12-06")),
        ]);
        let Screen::Table(r) = screen(&doc, TODAY) else {
            panic!("table expected")
        };
        let ids: Vec<_> = r.iter().map(|r| r.id.as_str()).collect();
        assert_eq!(ids, ["b", "a"]);
        assert_eq!(
            r[1],
            Row {
                id: "a".into(),
                title: "T a".into(),
                kind: "gesture".into(),
                status: "done".into(),
                due: Some("2026-12-06".into()),
                overdue: false
            }
        );
    }

    #[test]
    fn overdue_is_text_and_only_for_an_active_item_before_today() {
        let doc = list(&[
            item("past", "active", Some("2026-12-04")),
            item("today", "active", Some("2026-12-05")),
            item("done", "done", Some("2026-01-01")),
            item("none", "active", None),
        ]);
        let Screen::Table(r) = screen(&doc, TODAY) else {
            panic!("table expected")
        };
        let text: Vec<_> = r.iter().map(Row::due_text).collect();
        assert_eq!(text, ["2026-12-04 overdue", "2026-12-05", "2026-01-01", ""]);
    }

    #[test]
    fn an_empty_store_is_the_empty_screen() {
        assert_eq!(screen(&list(&[]), TODAY), Screen::Empty);
        assert!(EMPTY_TEXT.contains("arbitre item add"));
    }

    #[test]
    fn a_refused_read_shows_the_catalogue_message_verbatim() {
        let doc = r#"{"error":{"category":"module_not_enabled","code":4,"id":"module_not_enabled","message":"module plan is not enabled; run: arbitre module enable --module plan"},"format":1,"ok":false}"#;
        assert_eq!(
            screen(doc, TODAY),
            Screen::Banner(
                "module plan is not enabled; run: arbitre module enable --module plan".into()
            )
        );
    }

    #[test]
    fn what_is_not_a_list_document_is_a_banner() {
        for doc in [
            "",
            "nope",
            "[]",
            r#"{"ok":true}"#,
            r#"{"ok":true,"data":{"items":[1]}}"#,
        ] {
            assert!(matches!(screen(doc, TODAY), Screen::Banner(_)), "{doc}");
        }
    }

    #[test]
    fn the_connection_follows_the_channel() {
        assert_eq!(Conn::Live.on(Event::Failed), Conn::Reconnecting);
        assert_eq!(Conn::Reconnecting.on(Event::Answered), Conn::Live);
        assert_eq!(Conn::Live.on(Event::Answered), Conn::Live);
        assert_eq!(Conn::Reconnecting.on(Event::Failed), Conn::Reconnecting);
        assert_eq!(
            (Conn::Live.label(), Conn::Reconnecting.label()),
            ("live", "reconnecting")
        );
    }

    #[test]
    fn the_generation_of_a_change_answer() {
        assert_eq!(
            generation(r#"{"data":{"generation":7},"format":1,"ok":true}"#),
            Some(7)
        );
        assert_eq!(generation(r#"{"ok":false}"#), None);
        assert_eq!(generation("x"), None);
    }

    /// Value of custom property `--name` in `css`, at its first declaration after `from`.
    fn var(css: &str, from: usize, name: &str) -> (u8, u8, u8) {
        let at = css[from..].find(&format!("--{name}: #")).expect(name) + from;
        let hex = &css[at + name.len() + 5..][..6];
        let c = |i: usize| u8::from_str_radix(&hex[i..i + 2], 16).unwrap();
        (c(0), c(2), c(4))
    }

    fn luminance((r, g, b): (u8, u8, u8)) -> f64 {
        let f = |v: u8| {
            let v = f64::from(v) / 255.0;
            if v <= 0.03928 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * f(r) + 0.7152 * f(g) + 0.0722 * f(b)
    }

    fn contrast(a: (u8, u8, u8), b: (u8, u8, u8)) -> f64 {
        let (x, y) = (luminance(a), luminance(b));
        (x.max(y) + 0.05) / (x.min(y) + 0.05)
    }

    #[test]
    fn text_contrast_is_at_least_4_5_in_both_colour_schemes() {
        // UX criterion: light and dark palettes of `style.css`
        let css = include_str!("../style.css");
        let dark = css.find("prefers-color-scheme: dark").expect("dark block");
        for (scheme, from) in [("light", 0), ("dark", dark)] {
            let bg = var(css, from, "bg");
            for name in ["fg", "muted", "warn"] {
                let ratio = contrast(var(css, from, name), bg);
                assert!(ratio >= 4.5, "{scheme} {name}: {ratio:.2}");
            }
        }
        assert!((contrast((0, 0, 0), (255, 255, 255)) - 21.0).abs() < 1e-9);
    }
}
