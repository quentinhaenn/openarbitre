//! ST-207 PR 1a, T-4 red tests: run record and outcome mapping (RG-ST207-23, 25, 26, 33, 34, 46).
//! `Value` has no null: an absent `answer` key encodes "no raw answer" and an absent `failure` key encodes null.

mod interpret_common;

use std::collections::BTreeMap;

use anvil_core::{AiError, Category, Value};
use anvil_diff::interpret::{
    Attempt, Built, Cost, Outcome, RunInput, Withheld, failure_error, outcome, run_record,
};
use interpret_common::{add, answer_valid, f1, int, list, obj, parse, request_valid, s, set};

const REQ_SHA: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const RUN_ID: &str = "66329c848b6bee69099ba21c3b863073ee3da80cf377ab4b27d8a8b230b6f696";
const ARGV_SHA: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const HEAD: &str = "0123456789abcdef0123456789abcdef01234567";
const STDIN: &str = r#"{"items":[{"id":"a.rs#1:new:1","kind":"fragment","line":1,"path":"a.rs","side":"new","text":"hi"},{"id":"x1","kind":"context_excerpt","path":"a.rs","range":{"end":5,"start":1},"side":"new","text":"ctx"}],"pr":{"number":476,"repo":"o/r"},"schema":1,"task":"interpret"}"#;

fn built() -> Built {
    Built {
        origin: Default::default(),
        request: parse(STDIN),
        bytes: STDIN.into(),
        sha256: REQ_SHA.into(),
        kinds: BTreeMap::from([("fragment".into(), 1), ("context_excerpt".into(), 1)]),
        withheld: vec![Withheld {
            id: ".env#1:new:1".into(),
            reason: "excluded_path".into(),
        }],
    }
}

fn att(n: i64, outcome: &str, ms: i64, cost: Cost) -> Attempt {
    Attempt {
        n,
        outcome: outcome.into(),
        duration_ms: ms,
        cost,
    }
}

fn record(
    attempts: &[Attempt],
    out: &Outcome,
    model_id: Option<&str>,
    version: Option<&str>,
) -> Value {
    run_record(
        &RunInput {
            repo: "o/r",
            pr: 476,
            head: HEAD,
            trigger: "explicit",
            started_ms: 1_766_000_000_000,
            model_id,
            claude_version: version,
            argv_sha256: ARGV_SHA,
            attempts,
            outcome: out,
        },
        &built(),
    )
}

fn failed(id: &str, detail: Option<&str>, offline: bool) -> Outcome {
    Outcome::Failed {
        id: id.into(),
        detail: detail.map(Into::into),
        offline,
    }
}

fn expected_record(
    extra: &str,
    cost: &str,
    attempts: &str,
    model_id: &str,
    version: &str,
    outcome: &str,
) -> Value {
    parse(&format!(
        r#"{{"schema":1,"run":"{RUN_ID}","repo":"o/r","pr":476,"head":"{HEAD}","trigger":"explicit",
"started_ms":1766000000000,"model":"sonnet","model_id":"{model_id}","effort":"medium","budget_microusd":1000000,
"claude_version":"{version}","kinds":{{"context_excerpt":1,"fragment":1}},
"withheld":[{{"id":".env#1:new:1","reason":"excluded_path"}}],"bytes":{len},"request_sha256":"{REQ_SHA}",
"request":{req},"argv_sha256":"{ARGV_SHA}","attempts":{attempts},"outcome":"{outcome}","cost":{cost},
"expires_ms":1768592000000{extra}}}"#,
        len = STDIN.len(),
        req = anvil_core::encode(&s(STDIN)),
    ))
}

#[test]
fn a_successful_record_is_exactly_the_rg25_shape() {
    let attempts = [
        att(1, "ok", 1200, Cost::Micro(1200)),
        att(2, "ok", 41873, Cost::Micro(41873)),
    ];
    let want = expected_record(
        "",
        r#"{"microusd":43073}"#,
        r#"[{"n":1,"outcome":"ok","duration_ms":1200,"cost":{"microusd":1200}},{"n":2,"outcome":"ok","duration_ms":41873,"cost":{"microusd":41873}}]"#,
        "claude-sonnet-x",
        "2.1.353",
        "ok",
    );
    let got = record(
        &attempts,
        &Outcome::Ok(anvil_diff::interpret::Answer { decisions: vec![] }),
        Some("claude-sonnet-x"),
        Some("2.1.353"),
    );
    assert_eq!(got, want);
}

#[test]
fn expires_is_started_plus_thirty_days_and_run_hashes_request_sha_and_start() {
    let got = record(&[], &failed("ai_timeout", None, false), None, None);
    let Value::Object(m) = got else { panic!() };
    assert_eq!(m["expires_ms"], int(1_766_000_000_000 + 2_592_000_000));
    assert_eq!(m["run"], s(RUN_ID), "sha256(request_sha256 ++ started_ms)");
}

#[test]
fn one_unknown_attempt_cost_makes_the_run_cost_unknown() {
    let attempts = [
        att(1, "unreachable", 3012, Cost::Unknown),
        att(2, "ok", 41873, Cost::Micro(48210)),
    ];
    let want = expected_record(
        r#","failure":"ai_unreachable""#,
        r#""unknown""#,
        r#"[{"n":1,"outcome":"unreachable","duration_ms":3012,"cost":"unknown"},{"n":2,"outcome":"ok","duration_ms":41873,"cost":{"microusd":48210}}]"#,
        "m",
        "2.1.353",
        "failed",
    );
    let got = record(
        &attempts,
        &failed("ai_unreachable", None, true),
        Some("m"),
        Some("2.1.353"),
    );
    assert_eq!(got, want);
}

#[test]
fn missing_model_and_version_are_unknown_and_detail_is_recorded() {
    let want = expected_record(
        r#","failure":"output_invalid","detail":"V5 decisions[1].fragments[0]""#,
        r#"{"microusd":0}"#,
        r#"[{"n":1,"outcome":"ok","duration_ms":10,"cost":{"microusd":0}}]"#,
        "unknown",
        "unknown",
        "failed",
    );
    let got = record(
        &[att(1, "ok", 10, Cost::Micro(0))],
        &failed(
            "output_invalid",
            Some("V5 decisions[1].fragments[0]"),
            false,
        ),
        None,
        None,
    );
    assert_eq!(got, want);
}

#[test]
fn the_record_never_carries_an_env_value_or_the_argument_vector() {
    let Value::Object(m) = record(&[], &failed("ai_timeout", None, false), None, None) else {
        panic!()
    };
    let keys: Vec<&str> = m.keys().map(String::as_str).collect();
    assert_eq!(
        keys,
        [
            "argv_sha256",
            "attempts",
            "budget_microusd",
            "bytes",
            "claude_version",
            "cost",
            "effort",
            "expires_ms",
            "failure",
            "head",
            "kinds",
            "model",
            "model_id",
            "outcome",
            "pr",
            "repo",
            "request",
            "request_sha256",
            "run",
            "schema",
            "started_ms",
            "trigger",
            "withheld"
        ]
    );
}

#[test]
fn kinds_in_the_record_recount_the_serialised_request() {
    let Value::Object(m) = record(&[], &failed("ai_timeout", None, false), None, None) else {
        panic!()
    };
    assert_eq!(
        m["kinds"],
        obj(&[("context_excerpt", int(1)), ("fragment", int(1))])
    );
    assert_eq!(
        m["withheld"],
        list(vec![obj(&[
            ("id", s(".env#1:new:1")),
            ("reason", s("excluded_path"))
        ])])
    );
}

// ---- outcome mapping, row by row ----

fn ok_value(answer: Option<Value>, failure: Option<&str>) -> Result<Value, AiError> {
    let mut meta = vec![
        ("attempts", list(vec![])),
        ("cost", s("unknown")),
        ("claude_version", s("2.1.353")),
        ("model_id", s("m")),
        ("num_turns", int(1)),
    ];
    if let Some(f) = failure {
        meta.push(("failure", s(f)));
    }
    let mut top = vec![("meta", obj(&meta))];
    if let Some(a) = answer {
        top.push(("answer", a));
    }
    Ok(obj(&top))
}

#[test]
fn adapter_errors_map_to_their_ids() {
    let req = request_valid();
    let table = [
        (
            AiError::NotConfigured,
            failed("ai_not_configured", None, false),
        ),
        (AiError::Unreachable, failed("ai_unreachable", None, true)),
        (AiError::Timeout, failed("ai_timeout", None, false)),
        (AiError::KeyRefused, failed("ai_key_refused", None, false)),
    ];
    for (e, want) in table {
        assert_eq!(outcome(&Err(e), &req), want, "{e:?}");
    }
}

#[test]
fn a_valid_answer_is_accepted() {
    let Outcome::Ok(a) = outcome(&ok_value(Some(answer_valid()), None), &request_valid()) else {
        panic!("not accepted")
    };
    let ids: Vec<&str> = a.decisions.iter().map(|d| d.id.as_str()).collect();
    assert_eq!(ids, ["d-one", "d-two"]);
    assert_eq!(a.decisions[0].fragments[0], f1());
}

#[test]
fn an_invalid_answer_is_output_invalid_with_check_and_path() {
    let bad = set(
        &answer_valid(),
        "decisions.1.fragments",
        list(vec![s("nope#1:new:1")]),
    );
    assert_eq!(
        outcome(&ok_value(Some(bad), None), &request_valid()),
        failed(
            "output_invalid",
            Some("V5 decisions[1].fragments[0]"),
            false
        )
    );
    let root_key = add(&answer_valid(), "", "verdict", s("accepted"));
    assert_eq!(
        outcome(&ok_value(Some(root_key), None), &request_valid()),
        failed("output_invalid", Some("V2 verdict"), false)
    );
    assert_eq!(
        outcome(&ok_value(Some(list(vec![])), None), &request_valid()),
        failed("output_invalid", Some("V1"), false),
        "an empty path leaves just the check id"
    );
}

#[test]
fn an_answer_the_adapter_could_not_read_is_output_invalid_v1() {
    let req = request_valid();
    assert_eq!(
        outcome(&ok_value(None, None), &req),
        failed("output_invalid", Some("V1"), false)
    );
}

#[test]
fn the_adapters_failure_text_is_the_detail() {
    let req = request_valid();
    for f in [
        "tool_activity",
        "too_large",
        "structured_output_retries",
        "subtype:error_max_turns",
        "subtype:error_max_budget_usd",
    ] {
        assert_eq!(
            outcome(&ok_value(None, Some(f)), &req),
            failed("output_invalid", Some(f), false),
            "{f}"
        );
    }
}

#[test]
fn a_failure_flag_wins_over_a_present_valid_answer() {
    let req = request_valid();
    assert_eq!(
        outcome(&ok_value(Some(answer_valid()), Some("tool_activity")), &req),
        failed("output_invalid", Some("tool_activity"), false)
    );
}

// ---- error ids and categories (RG-34) ----

#[test]
fn each_id_has_its_category() {
    let table = [
        ("request_too_large", Category::Refusal),
        ("output_invalid", Category::ToolError),
        ("confinement_unsafe", Category::ToolError),
        ("ai_not_configured", Category::ToolError),
        ("ai_unreachable", Category::ToolError),
        ("ai_key_refused", Category::ToolError),
        ("ai_timeout", Category::ToolError),
    ];
    for (id, cat) in table {
        let e = failure_error(id, Some("V5 decisions[0].fragments[0]"));
        assert_eq!((e.id(), e.category()), (id, cat));
    }
}

#[test]
fn f5_outcome_on_a_request_without_items_is_output_invalid_not_a_panic() {
    let res = Ok(obj(&[("answer", answer_valid())]));
    match outcome(&res, &obj(&[("schema", int(1))])) {
        Outcome::Failed { id, detail, .. } => {
            assert_eq!(
                (id.as_str(), detail.as_deref()),
                ("output_invalid", Some("V1"))
            );
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn f7_a_cost_sum_overflow_is_unknown_not_a_panic() {
    let rec = record(
        &[
            att(1, "ok", 1, Cost::Micro(i64::MAX)),
            att(2, "ok", 1, Cost::Micro(1)),
        ],
        &failed("ai_timeout", None, false),
        None,
        None,
    );
    let Value::Object(m) = rec else { panic!() };
    assert_eq!(m["cost"], s("unknown"));
}
