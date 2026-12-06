//! View model of the local interface: pure functions over result documents (ST-35 T-8,
//! RG-ST35-7.1; ST-36 T-3). The browser code (`main.rs`) only draws what these return and fetches.

use arbitre_core::{Value, decode};

pub mod card;
pub mod doc;
pub mod presence;
pub mod refusal;
pub mod stack;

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
