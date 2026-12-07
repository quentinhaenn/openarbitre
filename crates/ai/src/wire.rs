//! Request bodies, answers, the constants-only curl config and status mapping (ST-30 RG-ST30-5, 7).

use crate::provider::{Provider, Wire};
use arbitre_core::{AiError, Value, encode};
use std::collections::BTreeMap;

const MAX_PROMPT: usize = 200_000;
const MAX_SYSTEM: usize = 20_000;
const MAX_TOKENS: i64 = 8_192;
const DEFAULT_TOKENS: i64 = 1_024;
/// `anthropic-version` of the documented examples (platform.claude.com/docs/en/get-started).
const ANTHROPIC_VERSION: &str = "2026-10-21";

/// The request every consumer builds: `{prompt, system?, max_tokens?}`.
pub fn request(system: Option<&str>, prompt: &str, max_tokens: Option<i64>) -> Value {
    let mut o = BTreeMap::new();
    o.insert("prompt".into(), Value::Str(prompt.into()));
    if let Some(s) = system {
        o.insert("system".into(), Value::Str(s.into()));
    }
    if let Some(n) = max_tokens {
        o.insert("max_tokens".into(), Value::Int(n));
    }
    Value::Object(o)
}

fn msg(role: &str, content: &str) -> Value {
    Value::Object(BTreeMap::from([
        ("content".into(), Value::Str(content.into())),
        ("role".into(), Value::Str(role.into())),
    ]))
}

/// The vendor's JSON body (canonical); a request that does not fit is `Unreachable`.
// ponytail: one OpenAI-style body for gpt, mistral and local (`max_tokens`, `system` role); recent
// OpenAI models may want `max_completion_tokens` and `developer`. Unverified: per-provider bodies
// if the PR 2 live test is refused (04_plan T-5).
pub fn body(provider: Provider, model: &str, req: &Value) -> Result<String, AiError> {
    let Value::Object(o) = req else {
        return Err(AiError::Unreachable);
    };
    let Some(Value::Str(prompt)) = o.get("prompt") else {
        return Err(AiError::Unreachable);
    };
    if prompt.is_empty() || prompt.len() > MAX_PROMPT {
        return Err(AiError::Unreachable);
    }
    let system = match o.get("system") {
        None => None,
        Some(Value::Str(s)) if s.len() <= MAX_SYSTEM => Some(s.as_str()).filter(|s| !s.is_empty()),
        Some(_) => return Err(AiError::Unreachable),
    };
    let tokens = match o.get("max_tokens") {
        None => DEFAULT_TOKENS,
        Some(Value::Int(n)) if (1..=MAX_TOKENS).contains(n) => *n,
        Some(_) => return Err(AiError::Unreachable),
    };
    let mut b = BTreeMap::new();
    b.insert("max_tokens".into(), Value::Int(tokens));
    b.insert("model".into(), Value::Str(model.into()));
    let mut messages = Vec::new();
    match (provider.wire(), system) {
        (Wire::Anthropic, Some(s)) => {
            b.insert("system".into(), Value::Str(s.into()));
        }
        (Wire::OpenAi, Some(s)) => messages.push(msg("system", s)),
        (_, None) => {}
    }
    messages.push(msg("user", prompt));
    b.insert("messages".into(), Value::List(messages));
    Ok(encode(&Value::Object(b)))
}

/// `{"text": ...}` from the vendor's answer; anything unusable is `Unreachable`.
pub fn answer(provider: Provider, raw: &str) -> Result<Value, AiError> {
    let v: serde_json::Value = serde_json::from_str(raw).map_err(|_| AiError::Unreachable)?;
    let text = match provider.wire() {
        Wire::Anthropic => v["content"].as_array().map(|parts| {
            parts
                .iter()
                .filter(|p| p["type"] == "text")
                .filter_map(|p| p["text"].as_str())
                .collect::<String>()
        }),
        Wire::OpenAi => v["choices"][0]["message"]["content"]
            .as_str()
            .map(str::to_string),
    };
    match text {
        Some(t) if !t.is_empty() => Ok(Value::Object(BTreeMap::from([(
            "text".into(),
            Value::Str(t),
        )]))),
        _ => Err(AiError::Unreachable),
    }
}

/// `[A-Za-z0-9._-]+`: every vendor key matches, nothing that curl's config grammar reads does.
pub fn valid_key(k: &str) -> bool {
    !k.is_empty()
        && k.bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
}

/// Inside a quoted config string only `"`, `\` and control characters are special (a space is
/// fine: the macOS data directory is `Application Support`).
fn valid_path(p: &str) -> bool {
    !p.is_empty() && !p.chars().any(|c| c.is_control() || matches!(c, '"' | '\\'))
}

/// The curl config for stdin: constants, the validated key and the body file path; no request byte.
pub fn config(
    provider: Provider,
    url: &str,
    key: Option<&str>,
    body_path: &str,
) -> Result<String, AiError> {
    let url_ok = url
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-' | b'/' | b':'));
    if !url_ok || !valid_path(body_path) || key.is_some_and(|k| !valid_key(k)) {
        return Err(AiError::Unreachable);
    }
    let auth = match (provider.wire(), key) {
        (_, None) if !provider.remote() => String::new(),
        (Wire::Anthropic, Some(k)) => {
            format!(
                "header = \"x-api-key: {k}\"\nheader = \"anthropic-version: {ANTHROPIC_VERSION}\"\n"
            )
        }
        (Wire::OpenAi, Some(k)) => format!("header = \"authorization: Bearer {k}\"\n"),
        _ => return Err(AiError::NotConfigured),
    };
    Ok(format!(
        "url = \"{url}\"\n{auth}header = \"content-type: application/json\"\ndata-binary = \"@{body_path}\"\n"
    ))
}

/// HTTP status: 200 is fine, 401 and 403 are the key, the rest is `Unreachable`.
pub fn status(code: u16) -> Result<(), AiError> {
    match code {
        200 => Ok(()),
        401 | 403 => Err(AiError::KeyRefused),
        _ => Err(AiError::Unreachable),
    }
}

/// curl exit code: 28 is the delay, anything else is `Unreachable`.
pub fn exit(code: i32) -> AiError {
    if code == 28 {
        AiError::Timeout
    } else {
        AiError::Unreachable
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(r: Result<Value, AiError>) -> String {
        match r.unwrap() {
            Value::Object(o) => match &o["text"] {
                Value::Str(s) => s.clone(),
                _ => panic!(),
            },
            _ => panic!(),
        }
    }

    #[test]
    fn case_13_claude_body() {
        let r = request(Some("s"), "hi", Some(5));
        assert_eq!(
            body(Provider::Claude, "m", &r).unwrap(),
            r#"{"max_tokens":5,"messages":[{"content":"hi","role":"user"}],"model":"m","system":"s"}"#
        );
    }

    #[test]
    fn case_14_openai_body_and_default_tokens() {
        let r = request(Some("s"), "hi", Some(5));
        assert_eq!(
            body(Provider::Gpt, "m", &r).unwrap(),
            r#"{"max_tokens":5,"messages":[{"content":"s","role":"system"},{"content":"hi","role":"user"}],"model":"m"}"#
        );
        assert_eq!(
            body(Provider::Local, "m", &request(None, "hi", None)).unwrap(),
            r#"{"max_tokens":1024,"messages":[{"content":"hi","role":"user"}],"model":"m"}"#
        );
    }

    #[test]
    fn request_limits() {
        let ok = |r: Value| body(Provider::Claude, "m", &r).is_ok();
        assert!(ok(request(None, &"x".repeat(200_000), None)));
        assert!(!ok(request(None, &"x".repeat(200_001), None)));
        assert!(!ok(request(None, "", None)));
        assert!(ok(request(Some(&"x".repeat(20_000)), "p", None)));
        assert!(!ok(request(Some(&"x".repeat(20_001)), "p", None)));
        assert!(ok(request(None, "p", Some(8192))));
        assert!(ok(request(None, "p", Some(1))));
        assert!(!ok(request(None, "p", Some(8193))));
        assert!(!ok(request(None, "p", Some(0))));
        assert!(!ok(Value::Str("p".into())));
        assert!(!ok(Value::Object(BTreeMap::new())));
        let wrong = Value::Object(BTreeMap::from([
            ("prompt".into(), Value::Str("p".into())),
            ("max_tokens".into(), Value::Str("5".into())),
        ]));
        assert!(!ok(wrong));
    }

    #[test]
    fn case_15_claude_answer_joins_every_text_part() {
        let raw = r#"{"content":[{"type":"text","text":"a"},{"type":"tool_use","text":"no"},{"type":"text","text":"b"}]}"#;
        assert_eq!(text(answer(Provider::Claude, raw)), "ab");
    }

    #[test]
    fn case_16_openai_answer() {
        let raw = r#"{"choices":[{"message":{"content":"a"}}]}"#;
        assert_eq!(text(answer(Provider::Gpt, raw)), "a");
        assert_eq!(text(answer(Provider::Local, raw)), "a");
    }

    #[test]
    fn case_17_unusable_answers() {
        for (p, raw) in [
            (Provider::Claude, "{}"),
            (Provider::Claude, "not json"),
            (Provider::Claude, r#"{"content":[]}"#),
            (Provider::Gpt, "{}"),
            (Provider::Gpt, r#"{"choices":[]}"#),
            (
                Provider::Gpt,
                r#"{"choices":[{"message":{"content":null}}]}"#,
            ),
            (Provider::Gpt, r#"{"content":[{"type":"text","text":"a"}]}"#),
        ] {
            assert_eq!(answer(p, raw), Err(AiError::Unreachable), "{raw}");
        }
    }

    // Vendor examples copied from their documentation (fetched 2026-12-07), not derived from the code.

    /// platform.claude.com/docs/en/get-started, "API key" cURL tab.
    #[test]
    fn claude_matches_documented_example() {
        let doc_body = r#"{
            "model": "claude-opus-5-5",
            "max_tokens": 1000,
            "messages": [
              {
                "role": "user",
                "content": "What should I search for to find the latest developments in renewable energy?"
              }
            ]
          }"#;
        let r = request(
            None,
            "What should I search for to find the latest developments in renewable energy?",
            Some(1000),
        );
        let ours = body(Provider::Claude, "claude-opus-5-5", &r).unwrap();
        let (a, b): (serde_json::Value, serde_json::Value) = (
            serde_json::from_str(&ours).unwrap(),
            serde_json::from_str(doc_body).unwrap(),
        );
        assert_eq!(a, b);
        let cfg = config(Provider::Claude, &Provider::Claude.url(0), Some("k"), "/b").unwrap();
        // curl https://api.anthropic.com/v1/messages -H "content-type: application/json"
        // -H "x-api-key: $ANTHROPIC_API_KEY" -H "anthropic-version: 2026-10-21"
        assert_eq!(
            cfg,
            "url = \"https://api.anthropic.com/v1/messages\"\nheader = \"x-api-key: k\"\nheader = \"anthropic-version: 2026-10-21\"\nheader = \"content-type: application/json\"\ndata-binary = \"@/b\"\n"
        );
        let doc_answer = r#"{
          "model": "claude-opus-5-5",
          "id": "msg_013mHbppMPd2PrVJzGMZPt2D",
          "type": "message",
          "role": "assistant",
          "content": [
            {
              "type": "text",
              "text": "Here are some effective search strategies:\n\n## General Search Terms"
            }
          ],
          "stop_reason": "end_turn",
          "stop_sequence": null,
          "stop_details": null,
          "usage": { "input_tokens": 21, "output_tokens": 305 }
        }"#;
        assert_eq!(
            text(answer(Provider::Claude, doc_answer)),
            "Here are some effective search strategies:\n\n## General Search Terms"
        );
    }

    /// developers.openai.com/api/reference/resources/chat: `curl https://api.openai.com/v1/chat/completions`,
    /// `-H "Content-Type: application/json"`, `-H "Authorization: Bearer $OPENAI_API_KEY"`; the
    /// documented system message is `developer`, the spec (case 14) keeps `system`, which the API still accepts.
    #[test]
    fn openai_matches_documented_example() {
        let cfg = config(Provider::Gpt, &Provider::Gpt.url(0), Some("k"), "/b").unwrap();
        assert_eq!(
            cfg,
            "url = \"https://api.openai.com/v1/chat/completions\"\nheader = \"authorization: Bearer k\"\nheader = \"content-type: application/json\"\ndata-binary = \"@/b\"\n"
        );
        let r = request(Some("You are a helpful assistant."), "Hello!", None);
        let ours: serde_json::Value =
            serde_json::from_str(&body(Provider::Gpt, "gpt-6.2-astra", &r).unwrap()).unwrap();
        assert_eq!(ours["model"], "gpt-6.2-astra");
        assert_eq!(
            ours["messages"][0]["content"],
            "You are a helpful assistant."
        );
        assert_eq!(ours["messages"][1]["role"], "user");
        assert_eq!(ours["messages"][1]["content"], "Hello!");
        // Response fragments of the same page.
        let doc = r#"{"id":"chatcmpl-B9MBs8CjcvOU2jLn4n570S5qMJKcT","object":"chat.completion","created":1741569952,
            "model":"gpt-6.2-astra","choices":[{"index":0,"message":{"role":"assistant",
            "content":"Hello! How can I assist you today?"},"finish_reason":"stop"}],
            "usage":{"prompt_tokens":19,"completion_tokens":10,"total_tokens":29},"service_tier":"default"}"#;
        assert_eq!(
            text(answer(Provider::Gpt, doc)),
            "Hello! How can I assist you today?"
        );
    }

    /// docs.mistral.ai/api/endpoint/chat: `POST /v1/chat/completions`, model `mistral-large-latest`.
    #[test]
    fn mistral_matches_documented_example() {
        assert_eq!(
            Provider::Mistral.url(0),
            "https://api.mistral.ai/v1/chat/completions"
        );
        let r = request(
            None,
            "Who is the best French painter? Answer in one short sentence.",
            None,
        );
        let ours: serde_json::Value =
            serde_json::from_str(&body(Provider::Mistral, "mistral-large-latest", &r).unwrap())
                .unwrap();
        assert_eq!(ours["model"], "mistral-large-latest");
        assert_eq!(ours["messages"][0]["role"], "user");
        assert_eq!(
            ours["messages"][0]["content"],
            "Who is the best French painter? Answer in one short sentence."
        );
    }

    #[test]
    fn local_config_has_no_key() {
        let cfg = config(
            Provider::Local,
            "http://127.0.0.1:9/v1/chat/completions",
            None,
            "/b",
        )
        .unwrap();
        assert_eq!(
            cfg,
            "url = \"http://127.0.0.1:9/v1/chat/completions\"\nheader = \"content-type: application/json\"\ndata-binary = \"@/b\"\n"
        );
    }

    #[test]
    fn case_29_config_refuses_hostile_pieces() {
        let c = |k: Option<&str>, p: &str, u: &str| config(Provider::Claude, u, k, p);
        let u = "https://api.anthropic.com/v1/messages";
        assert!(c(Some("sk-ant_A.b-1"), "/tmp/b-1.x", u).is_ok());
        for k in ["", "a b", "a\"b", "a\nb", "@x", "a\\b", "a;b", "a\u{7f}"] {
            assert_eq!(c(Some(k), "/b", u), Err(AiError::Unreachable), "{k:?}");
        }
        for p in ["", "/a\"b", "/a\nb", "/a\\b", "/a\rb", "/a\u{7f}b"] {
            assert_eq!(c(Some("k"), p, u), Err(AiError::Unreachable), "{p:?}");
        }
        // a space (macOS `Application Support`) is fine inside the quotes
        assert!(
            c(
                Some("k"),
                "/Users/x/Library/Application Support/arbitre/.b",
                u
            )
            .is_ok()
        );
        assert_eq!(
            c(Some("k"), "/b", "https://x\"y"),
            Err(AiError::Unreachable)
        );
        // a remote provider needs its key
        assert_eq!(c(None, "/b", u), Err(AiError::NotConfigured));
    }

    #[test]
    fn case_19_status() {
        assert_eq!(status(200), Ok(()));
        assert_eq!(status(401), Err(AiError::KeyRefused));
        assert_eq!(status(403), Err(AiError::KeyRefused));
        for s in [429, 500, 302, 201, 0] {
            assert_eq!(status(s), Err(AiError::Unreachable), "{s}");
        }
    }

    #[test]
    fn case_20_exit() {
        assert_eq!(exit(28), AiError::Timeout);
        for c in [7, 6, 56, 1, 0, -1] {
            assert_eq!(exit(c), AiError::Unreachable, "{c}");
        }
    }
}
