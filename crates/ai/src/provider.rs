//! Providers, their constant table, the port and the settings record (ST-30 RG-ST30-1).

use arbitre_core::{Value, decode, encode};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Provider {
    Claude,
    Gpt,
    Mistral,
    Local,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wire {
    Anthropic,
    OpenAi,
}

pub const DEFAULT_PORT: u16 = 11434;
const MAX_MODEL: usize = 100;

impl Provider {
    pub fn parse(name: &str) -> Result<Provider, String> {
        match name {
            "claude" => Ok(Provider::Claude),
            "gpt" => Ok(Provider::Gpt),
            "mistral" => Ok(Provider::Mistral),
            "local" => Ok(Provider::Local),
            _ => Err(format!(
                "unknown provider {name:?}: claude, gpt, mistral or local"
            )),
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Provider::Claude => "claude",
            Provider::Gpt => "gpt",
            Provider::Mistral => "mistral",
            Provider::Local => "local",
        }
    }

    pub fn remote(self) -> bool {
        self != Provider::Local
    }

    /// Fixed API host; `None` for `local` (the constant `127.0.0.1`, see `url`).
    pub fn host(self) -> Option<&'static str> {
        match self {
            Provider::Claude => Some("api.anthropic.com"),
            Provider::Gpt => Some("api.openai.com"),
            Provider::Mistral => Some("api.mistral.ai"),
            Provider::Local => None,
        }
    }

    pub fn wire(self) -> Wire {
        match self {
            Provider::Claude => Wire::Anthropic,
            _ => Wire::OpenAi,
        }
    }

    pub fn key_var(self) -> Option<&'static str> {
        match self {
            Provider::Claude => Some("ANTHROPIC_API_KEY"),
            Provider::Gpt => Some("OPENAI_API_KEY"),
            Provider::Mistral => Some("MISTRAL_API_KEY"),
            Provider::Local => None,
        }
    }

    /// Request path of the wire format.
    pub fn path(self) -> &'static str {
        match self.wire() {
            Wire::Anthropic => "/v1/messages",
            Wire::OpenAi => "/v1/chat/completions",
        }
    }

    /// Fixed URL; `local` is the constant `127.0.0.1` plus `port` (no host ever comes from a file).
    pub fn url(self, port: u16) -> String {
        match self.host() {
            Some(h) => format!("https://{h}{}", self.path()),
            None => format!("http://127.0.0.1:{port}{}", self.path()),
        }
    }
}

/// A port: decimal digits only, 1 to 65535.
pub fn port(s: &str) -> Result<u16, String> {
    s.bytes()
        .all(|b| b.is_ascii_digit())
        .then(|| s.parse::<u16>().ok())
        .flatten()
        .filter(|p| *p >= 1)
        .ok_or_else(|| format!("invalid port {s:?}: 1 to 65535"))
}

/// The chosen provider, written by `arbitre ai use` only.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settings {
    pub provider: Provider,
    pub model: String,
    /// `local` only; 0 is representable so that a hand-edited file is refused by `permitted`.
    pub port: Option<u16>,
}

impl Settings {
    /// Validated: model 1 to 100 bytes without control character; a port only for `local`.
    pub fn new(provider: Provider, model: &str, port: Option<u16>) -> Result<Settings, String> {
        if model.is_empty() || model.len() > MAX_MODEL || model.chars().any(char::is_control) {
            return Err("invalid model: 1 to 100 bytes, no control character".into());
        }
        let port = match (provider, port) {
            (Provider::Local, p) => Some(p.unwrap_or(DEFAULT_PORT)),
            (_, None) => None,
            (_, Some(_)) => return Err("--port is only for local".into()),
        };
        Ok(Settings {
            provider,
            model: model.into(),
            port,
        })
    }

    /// Canonical JSON: `{"model":..,"port":..,"provider":..}`, `port` for `local` only.
    pub fn to_body(&self) -> String {
        let mut o = BTreeMap::new();
        o.insert("model".into(), Value::Str(self.model.clone()));
        o.insert("provider".into(), Value::Str(self.provider.name().into()));
        if let Some(p) = self.port {
            o.insert("port".into(), Value::Int(p.into()));
        }
        encode(&Value::Object(o))
    }

    /// `None` for anything but that shape; unknown keys (an old `endpoint`) are ignored.
    pub fn from_body(body: &str) -> Option<Settings> {
        let Value::Object(o) = decode(body)? else {
            return None;
        };
        let Some(Value::Str(p)) = o.get("provider") else {
            return None;
        };
        let Some(Value::Str(m)) = o.get("model") else {
            return None;
        };
        let provider = Provider::parse(p).ok()?;
        let port = match (provider, o.get("port")) {
            (Provider::Local, Some(Value::Int(n))) => Some(u16::try_from(*n).ok()?),
            (Provider::Local, _) => return None,
            _ => None,
        };
        Settings::new(provider, m, port).ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_1_provider_names() {
        for (s, p) in [
            ("claude", Provider::Claude),
            ("gpt", Provider::Gpt),
            ("mistral", Provider::Mistral),
            ("local", Provider::Local),
        ] {
            assert_eq!(Provider::parse(s), Ok(p));
            assert_eq!(p.name(), s);
        }
        for s in ["Claude", "openai", ""] {
            let e = Provider::parse(s).unwrap_err();
            assert!(e.contains("claude, gpt, mistral or local"), "{e}");
        }
    }

    #[test]
    fn case_2_port() {
        assert_eq!(port("11434"), Ok(11434));
        assert_eq!(port("1"), Ok(1));
        assert_eq!(port("65535"), Ok(65535));
        for s in ["0", "65536", "-1", "+5", "80x", ""] {
            assert!(port(s).is_err(), "{s:?}");
        }
    }

    #[test]
    fn table() {
        assert!(!Provider::Local.remote() && Provider::Claude.remote());
        assert_eq!(
            Provider::Claude.url(1),
            "https://api.anthropic.com/v1/messages"
        );
        assert_eq!(
            Provider::Gpt.url(1),
            "https://api.openai.com/v1/chat/completions"
        );
        assert_eq!(
            Provider::Mistral.url(1),
            "https://api.mistral.ai/v1/chat/completions"
        );
        assert_eq!(
            Provider::Local.url(8080),
            "http://127.0.0.1:8080/v1/chat/completions"
        );
        assert_eq!(Provider::Gpt.key_var(), Some("OPENAI_API_KEY"));
        assert_eq!(Provider::Mistral.key_var(), Some("MISTRAL_API_KEY"));
        assert_eq!(Provider::Claude.key_var(), Some("ANTHROPIC_API_KEY"));
        assert_eq!(Provider::Local.key_var(), None);
        assert_eq!(Provider::Claude.wire(), Wire::Anthropic);
        assert_eq!(Provider::Mistral.wire(), Wire::OpenAi);
    }

    #[test]
    fn settings_body_is_canonical_and_round_trips() {
        let s = Settings::new(Provider::Local, "m", None).unwrap();
        assert_eq!(
            s.to_body(),
            r#"{"model":"m","port":11434,"provider":"local"}"#
        );
        assert_eq!(Settings::from_body(&s.to_body()), Some(s));
        let c = Settings::new(Provider::Claude, "opus", None).unwrap();
        assert_eq!(c.to_body(), r#"{"model":"opus","provider":"claude"}"#);
        assert_eq!(Settings::from_body(&c.to_body()), Some(c));
    }

    #[test]
    fn settings_validation() {
        assert!(Settings::new(Provider::Claude, "", None).is_err());
        assert!(Settings::new(Provider::Claude, "a\nb", None).is_err());
        assert!(Settings::new(Provider::Claude, &"x".repeat(101), None).is_err());
        assert!(Settings::new(Provider::Claude, &"x".repeat(100), None).is_ok());
        assert!(Settings::new(Provider::Claude, "m", Some(80)).is_err());
    }

    #[test]
    fn settings_decoder_refuses_and_ignores() {
        for b in [
            r#"{"model":"m","provider":"x"}"#,
            r#"{"provider":"claude"}"#,
            r#"{"model":"","provider":"claude"}"#,
            r#"{"model":"m","provider":"local"}"#,
            r#"{"model":"m","port":70000,"provider":"local"}"#,
            r#"{"model":"m","port":"1","provider":"local"}"#,
            "[]",
            "nope",
        ] {
            assert_eq!(Settings::from_body(b), None, "{b}");
        }
        // port 0 decodes (so `permitted` refuses it); a stored `endpoint` is ignored.
        let s = Settings::from_body(
            r#"{"endpoint":"http://evil.example","model":"m","port":0,"provider":"local"}"#,
        )
        .unwrap();
        assert_eq!(s.port, Some(0));
        let c = Settings::from_body(r#"{"model":"m","port":9,"provider":"claude"}"#).unwrap();
        assert_eq!(c.port, None);
    }
}
