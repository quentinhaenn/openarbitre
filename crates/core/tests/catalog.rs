//! Catalogue build, name rule, conformance, text parsers, JSON Schema form (ST-03 T-3;
//! E-ST03-7, E-ST03-9, RG-ST03-1.2, 4.2 to 4.6).

mod support;

use std::collections::{BTreeMap, BTreeSet};

use anvil_core::Value;
use anvil_core::{
    ActionDescriptor, Catalog, CatalogError, FillError, LoggedAs, Network, Property, Schema,
    command_path, conforms, encode, fill_defaults, is_snake, parse_text,
};
use support::{obj, s};

fn prop(name: &str, required: bool, schema: Schema) -> Property {
    Property {
        name: name.into(),
        description: format!("The {name}."),
        required,
        schema,
    }
}

fn string() -> Schema {
    Schema::String {
        min_length: None,
        max_length: None,
    }
}

fn int(minimum: Option<i64>, maximum: Option<i64>) -> Schema {
    Schema::Integer { minimum, maximum }
}

fn list(s: Schema) -> Schema {
    Schema::List(Box::new(s))
}

fn enum_of(vs: &[&str]) -> Schema {
    Schema::Enum(vs.iter().map(|v| v.to_string()).collect())
}

fn empty() -> Schema {
    Schema::Object(vec![])
}

fn action(name: &str) -> ActionDescriptor {
    ActionDescriptor {
        name: name.into(),
        summary: "Does one thing.".into(),
        input: empty(),
        output: empty(),
        mutating: false,
        logged_as: LoggedAs::None,
        requires_network: BTreeSet::new(),
        pilot_only: false,
    }
}

fn with_input(name: &str, props: Vec<Property>) -> ActionDescriptor {
    ActionDescriptor {
        input: Schema::Object(props),
        ..action(name)
    }
}

fn with_output(name: &str, props: Vec<Property>) -> ActionDescriptor {
    ActionDescriptor {
        output: Schema::Object(props),
        ..action(name)
    }
}

/// ST-03 cases, written with the foundation as module `anvil`, split for ST-04's signature.
fn build(modules: &[(&str, Vec<ActionDescriptor>)]) -> Result<Catalog, CatalogError> {
    let (foundation, rest): (Vec<_>, Vec<_>) =
        modules.iter().cloned().partition(|(m, _)| *m == "anvil");
    let foundation: Vec<_> = foundation.into_iter().flat_map(|(_, l)| l).collect();
    Catalog::build(&foundation, &rest)
}

#[track_caller]
fn refused(modules: &[(&str, Vec<ActionDescriptor>)], needles: &[&str]) {
    let e = build(modules).expect_err("catalogue must be refused");
    for n in needles {
        assert!(e.message.contains(n), "{:?} does not name {n:?}", e.message);
    }
}

/// Input schema of `test.echo`; mirror of `crates/cli/src/wiring/test.rs`.
fn echo_input() -> Schema {
    Schema::Object(vec![
        Property {
            name: "text".into(),
            description: "Text to echo.".into(),
            required: true,
            schema: Schema::String {
                min_length: None,
                max_length: Some(200),
            },
        },
        Property {
            name: "count".into(),
            description: "A count.".into(),
            required: false,
            schema: int(Some(0), Some(100)),
        },
        Property {
            name: "flag".into(),
            description: "A flag.".into(),
            required: true,
            schema: Schema::Boolean,
        },
        Property {
            name: "level".into(),
            description: "A level.".into(),
            required: false,
            schema: enum_of(&["low", "medium", "high"]),
        },
        Property {
            name: "due".into(),
            description: "A due date.".into(),
            required: false,
            schema: Schema::Date,
        },
        Property {
            name: "tag".into(),
            description: "A tag, repeatable.".into(),
            required: true,
            schema: list(string()),
        },
        Property {
            name: "note".into(),
            description: "An optional note.".into(),
            required: false,
            schema: string(),
        },
    ])
}

// --- E-ST03-7: catalogue build ---

#[test]
fn valid_catalogue_builds_sorted() {
    let c = build(&[
        ("test", vec![action("test.write"), action("test.echo")]),
        ("anvil", vec![action("anvil.test-foundation")]),
    ])
    .expect("valid");
    let names: Vec<&str> = c.actions().iter().map(|a| a.name.as_str()).collect();
    assert_eq!(names, ["anvil.test-foundation", "test.echo", "test.write"]);
}

#[test]
fn empty_catalogue_builds() {
    assert!(build(&[]).expect("valid").actions().is_empty());
}

#[test]
fn action_and_group_on_one_path_accepted() {
    // Q-B (a).
    build(&[(
        "test",
        vec![action("test.group"), action("test.group.child")],
    )])
    .expect("valid");
    build(&[("plan", vec![action("plan"), action("plan.add")])]).expect("valid");
}

#[test]
fn duplicate_name_refused() {
    refused(
        &[("test", vec![action("test.echo"), action("test.echo")])],
        &["test.echo"],
    );
}

#[test]
fn duplicate_command_path_refused() {
    refused(
        &[
            ("export", vec![action("export")]),
            ("anvil", vec![action("anvil.export")]),
        ],
        &["export", "anvil.export"],
    );
}

#[test]
fn ill_formed_names_refused() {
    let long_ok = format!("test.{}", "a".repeat(59));
    assert_eq!(long_ok.len(), 64);
    build(&[("test", vec![action(&long_ok)])]).expect("64 characters accepted");
    let long = format!("test.{}", "a".repeat(60));
    for name in [
        "Test.echo",
        "test..echo",
        "test.echo-",
        "test.-echo",
        "test.e--cho",
        "test.1echo",
        "test_echo",
        "test.echo_x",
        "test.écho",
        "test.",
        ".test",
        long.as_str(),
    ] {
        refused(&[("test", vec![action(name)])], &[name]);
    }
    refused(&[("test", vec![action("")])], &["test"]);
    refused(&[("anvil", vec![action("anvil")])], &["anvil"]);
}

#[test]
fn first_segment_must_be_the_module_id() {
    refused(&[("test", vec![action("plan.add")])], &["plan.add", "test"]);
    refused(
        &[("test", vec![action("anvil.export")])],
        &["anvil.export", "test"],
    );
}

#[test]
fn input_schemas_outside_the_subset_refused() {
    let bad: Vec<(&str, Vec<Property>)> = vec![
        (
            "optional boolean",
            vec![prop("flag", false, Schema::Boolean)],
        ),
        ("optional list", vec![prop("tag", false, list(string()))]),
        (
            "list of list",
            vec![prop("tag", true, list(list(string())))],
        ),
        (
            "list of boolean",
            vec![prop("tag", true, list(Schema::Boolean))],
        ),
        ("list of object", vec![prop("tag", true, list(empty()))]),
        ("nested object", vec![prop("sub", true, empty())]),
        ("empty enum", vec![prop("level", true, enum_of(&[]))]),
        (
            "duplicate enum",
            vec![prop("level", true, enum_of(&["a", "a"]))],
        ),
        (
            "ill-formed enum value",
            vec![prop("level", true, enum_of(&["Big"]))],
        ),
        (
            "minimum > maximum",
            vec![prop("count", true, int(Some(5), Some(4)))],
        ),
        (
            "minLength > maxLength",
            vec![prop(
                "text",
                true,
                Schema::String {
                    min_length: Some(3),
                    max_length: Some(2),
                },
            )],
        ),
        ("reserved json", vec![prop("json", true, string())]),
        ("reserved store", vec![prop("store", true, string())]),
        ("reserved help", vec![prop("help", true, string())]),
        ("reserved version", vec![prop("version", true, string())]),
        ("ill-formed name Text", vec![prop("Text", true, string())]),
        ("ill-formed name a-b", vec![prop("a-b", true, string())]),
        ("ill-formed name a__b", vec![prop("a__b", true, string())]),
        ("ill-formed name _a", vec![prop("_a", true, string())]),
        ("ill-formed name a_", vec![prop("a_", true, string())]),
        (
            "missing description",
            vec![Property {
                description: String::new(),
                ..prop("text", true, string())
            }],
        ),
        (
            "duplicate property",
            vec![prop("text", true, string()), prop("text", false, string())],
        ),
    ];
    for (case, props) in bad {
        let e = build(&[("test", vec![with_input("test.echo", props)])]).expect_err(case);
        assert!(e.message.contains("test.echo"), "{case}: {:?}", e.message);
    }
}

#[test]
fn input_and_output_must_be_objects() {
    for s in [string(), Schema::Boolean, list(string())] {
        let a = ActionDescriptor {
            input: s.clone(),
            ..action("test.echo")
        };
        refused(&[("test", vec![a])], &["test.echo"]);
        let a = ActionDescriptor {
            output: s,
            ..action("test.echo")
        };
        refused(&[("test", vec![a])], &["test.echo"]);
    }
}

#[test]
fn output_schemas_nest_freely() {
    let nested = vec![
        prop(
            "sub",
            true,
            Schema::Object(vec![prop("x", true, Schema::Boolean)]),
        ),
        prop(
            "items",
            false,
            list(Schema::Object(vec![prop(
                "tags",
                true,
                list(list(string())),
            )])),
        ),
    ];
    build(&[("test", vec![with_output("test.read", nested)])]).expect("valid");
    build(&[(
        "test",
        vec![with_input(
            "test.echo",
            match echo_input() {
                Schema::Object(p) => p,
                _ => unreachable!(),
            },
        )],
    )])
    .expect("echo input is in the subset");
}

#[test]
fn bounds_equal_accepted() {
    build(&[(
        "test",
        vec![with_input(
            "test.echo",
            vec![prop("count", true, int(Some(3), Some(3)))],
        )],
    )])
    .expect("minimum = maximum");
}

#[test]
fn logged_as_without_mutating_refused() {
    for l in [LoggedAs::Delete, LoggedAs::Move] {
        let a = ActionDescriptor {
            logged_as: l,
            ..action("test.write")
        };
        refused(&[("test", vec![a.clone()])], &["test.write"]);
        build(&[(
            "test",
            vec![ActionDescriptor {
                mutating: true,
                ..a
            }],
        )])
        .expect("mutating + logged_as");
    }
}

#[test]
fn bad_summary_refused() {
    for summary in ["", "two\nlines", "carriage\rreturn"] {
        let a = ActionDescriptor {
            summary: summary.into(),
            ..action("test.echo")
        };
        refused(&[("test", vec![a])], &["test.echo"]);
    }
}

// --- RG-ST03-4.2: command path, MCP name ---

#[test]
fn command_paths() {
    assert_eq!(command_path("test.echo"), ["test", "echo"]);
    assert_eq!(command_path("test.group.child"), ["test", "group", "child"]);
    assert_eq!(command_path("anvil.test-foundation"), ["test-foundation"]);
    assert_eq!(command_path("anvil.module.enable"), ["module", "enable"]);
    assert_eq!(command_path("plan"), ["plan"]);
}

// --- RG-ST03-1.2, 4.4: text parsers (matrix US-1 rows 3-7) ---

#[test]
fn integer_text() {
    let s = int(Some(-5), Some(100));
    assert_eq!(parse_text(&s, "42"), Ok(Value::Int(42)));
    assert_eq!(parse_text(&s, "-5"), Ok(Value::Int(-5)));
    assert_eq!(parse_text(&s, "100"), Ok(Value::Int(100)));
    for bad in ["101", "-6", "1000", "abc", "", "4.2", "1e2", " 4", "0x10"] {
        assert!(parse_text(&s, bad).is_err(), "{bad:?}");
    }
    let free = int(None, None);
    assert_eq!(
        parse_text(&free, "-9223372036854775808"),
        Ok(Value::Int(i64::MIN))
    );
    assert!(parse_text(&free, "9223372036854775808").is_err());
}

#[test]
fn date_text() {
    for ok in [
        "2024-02-29",
        "2000-02-29",
        "0001-01-01",
        "9999-12-31",
        "2026-04-30",
    ] {
        assert_eq!(parse_text(&Schema::Date, ok), Ok(s(ok)), "{ok}");
    }
    for bad in [
        "2023-02-29",
        "1900-02-29",
        "2026-02-31",
        "2026-04-31",
        "0000-01-01",
        "2026-1-01",
        "2026-01-1",
        "31/02",
        "2026-13-01",
        "2026-00-10",
        "2026-01-00",
        "10000-01-01",
        "2026-01-01 ",
        "",
    ] {
        assert!(parse_text(&Schema::Date, bad).is_err(), "{bad:?}");
    }
}

#[test]
fn enum_text() {
    let e = enum_of(&["low", "medium", "high"]);
    assert_eq!(parse_text(&e, "high"), Ok(s("high")));
    for bad in ["huge", "Low", "", "low "] {
        assert!(parse_text(&e, bad).is_err(), "{bad:?}");
    }
}

#[test]
fn string_text_length_in_characters() {
    let st = Schema::String {
        min_length: Some(1),
        max_length: Some(3),
    };
    assert_eq!(parse_text(&st, "a"), Ok(s("a")));
    assert_eq!(parse_text(&st, "abc"), Ok(s("abc")));
    assert_eq!(parse_text(&st, "été"), Ok(s("été")));
    assert!(parse_text(&st, "").is_err());
    assert!(parse_text(&st, "abcd").is_err());
    assert_eq!(parse_text(&string(), "free \n text"), Ok(s("free \n text")));
}

// --- RG-ST03-4.4, 4.5: conformance ---

fn echo_value(extra: &[(&str, Value)]) -> Value {
    let mut m: BTreeMap<String, Value> = [
        ("text", s("hi")),
        ("flag", Value::Bool(false)),
        ("tag", Value::List(vec![])),
    ]
    .into_iter()
    .map(|(k, v)| (k.to_string(), v))
    .collect();
    for (k, v) in extra {
        m.insert(k.to_string(), v.clone());
    }
    Value::Object(m)
}

#[test]
fn conforming_inputs_accepted() {
    let schema = echo_input();
    assert_eq!(conforms(&schema, &echo_value(&[])), Ok(()));
    let full = echo_value(&[
        ("count", Value::Int(100)),
        ("level", s("high")),
        ("due", s("2024-02-29")),
        ("tag", Value::List(vec![s("a"), s("b"), s("a")])),
        ("note", s("n")),
        ("flag", Value::Bool(true)),
    ]);
    assert_eq!(conforms(&schema, &full), Ok(()));
}

#[test]
fn non_conforming_inputs_refused() {
    let schema = echo_input();
    let mut missing_text = echo_value(&[]);
    let mut missing_flag = echo_value(&[]);
    let mut missing_tag = echo_value(&[]);
    if let (Value::Object(a), Value::Object(b), Value::Object(c)) =
        (&mut missing_text, &mut missing_flag, &mut missing_tag)
    {
        a.remove("text");
        b.remove("flag");
        c.remove("tag");
    }
    let bad = [
        ("missing required", missing_text),
        ("missing boolean", missing_flag),
        ("missing list", missing_tag),
        ("extra key", echo_value(&[("bogus", s("x"))])),
        ("wrong type", echo_value(&[("count", s("3"))])),
        ("above maximum", echo_value(&[("count", Value::Int(101))])),
        ("below minimum", echo_value(&[("count", Value::Int(-1))])),
        ("non-existent date", echo_value(&[("due", s("2026-02-31"))])),
        ("enum outside", echo_value(&[("level", s("huge"))])),
        ("too long", echo_value(&[("text", s(&"x".repeat(201)))])),
        (
            "list item type",
            echo_value(&[("tag", Value::List(vec![Value::Int(1)]))]),
        ),
        ("not an object", s("hi")),
    ];
    for (case, v) in bad {
        assert!(conforms(&schema, &v).is_err(), "{case}");
    }
}

#[test]
fn output_conformance() {
    let schema = Schema::Object(vec![
        prop("key", true, string()),
        prop(
            "items",
            false,
            list(Schema::Object(vec![prop("n", true, int(Some(0), None))])),
        ),
    ]);
    let item = |n| obj(&[("n", Value::Int(n))]);
    assert_eq!(conforms(&schema, &obj(&[("key", s("k"))])), Ok(()));
    assert_eq!(
        conforms(
            &schema,
            &obj(&[
                ("key", s("k")),
                ("items", Value::List(vec![item(0), item(3)]))
            ])
        ),
        Ok(())
    );
    for (case, v) in [
        ("missing required", obj(&[])),
        (
            "extra key",
            obj(&[("key", s("k")), ("x", Value::Bool(true))]),
        ),
        ("wrong type", obj(&[("key", Value::Int(1))])),
        (
            "nested bound",
            obj(&[("key", s("k")), ("items", Value::List(vec![item(-1)]))]),
        ),
    ] {
        assert!(conforms(&schema, &v).is_err(), "{case}");
    }
    assert_eq!(conforms(&empty(), &obj(&[])), Ok(()));
    assert!(conforms(&empty(), &obj(&[("x", s("y"))])).is_err());
}

// --- E-ST03-9: JSON Schema form ---

#[test]
fn echo_input_json_schema_golden() {
    let d = ActionDescriptor {
        input: echo_input(),
        ..action("test.echo")
    };
    assert_eq!(
        encode(&d.input_json_schema()),
        concat!(
            r#"{"additionalProperties":false,"properties":{"#,
            r#""count":{"description":"A count.","maximum":100,"minimum":0,"type":"integer"},"#,
            r#""due":{"description":"A due date.","format":"date","type":"string"},"#,
            r#""flag":{"description":"A flag.","type":"boolean"},"#,
            r#""level":{"description":"A level.","enum":["low","medium","high"],"type":"string"},"#,
            r#""note":{"description":"An optional note.","type":"string"},"#,
            r#""tag":{"description":"A tag, repeatable.","items":{"type":"string"},"type":"array"},"#,
            r#""text":{"description":"Text to echo.","maxLength":200,"type":"string"}"#,
            r#"},"required":["flag","tag","text"],"type":"object"}"#
        )
    );
}

#[test]
fn each_subset_type_json_schema() {
    let cases: Vec<(Schema, &str)> = vec![
        (
            Schema::String {
                min_length: Some(1),
                max_length: Some(5),
            },
            r#"{"description":"The p.","maxLength":5,"minLength":1,"type":"string"}"#,
        ),
        (string(), r#"{"description":"The p.","type":"string"}"#),
        (
            int(Some(-3), Some(7)),
            r#"{"description":"The p.","maximum":7,"minimum":-3,"type":"integer"}"#,
        ),
        (
            int(None, None),
            r#"{"description":"The p.","type":"integer"}"#,
        ),
        (
            Schema::Boolean,
            r#"{"description":"The p.","type":"boolean"}"#,
        ),
        (
            enum_of(&["b", "a"]),
            r#"{"description":"The p.","enum":["b","a"],"type":"string"}"#,
        ),
        (
            Schema::Date,
            r#"{"description":"The p.","format":"date","type":"string"}"#,
        ),
        (
            list(Schema::Date),
            r#"{"description":"The p.","items":{"format":"date","type":"string"},"type":"array"}"#,
        ),
        (
            Schema::Object(vec![prop("x", true, Schema::Boolean)]),
            r#"{"additionalProperties":false,"description":"The p.","properties":{"x":{"description":"The x.","type":"boolean"}},"required":["x"],"type":"object"}"#,
        ),
    ];
    for (schema, want) in cases {
        let d = with_output("test.read", vec![prop("p", true, schema)]);
        assert_eq!(
            encode(&d.output_json_schema()),
            format!(
                r#"{{"additionalProperties":false,"properties":{{"p":{want}}},"required":["p"],"type":"object"}}"#
            )
        );
    }
}

#[test]
fn empty_object_json_schema() {
    assert_eq!(
        encode(&action("test.noop").output_json_schema()),
        r#"{"additionalProperties":false,"properties":{},"required":[],"type":"object"}"#
    );
}

#[test]
fn string_bounds_equal_accepted() {
    let eq = Schema::String {
        min_length: Some(2),
        max_length: Some(2),
    };
    build(&[(
        "test",
        vec![with_input("test.echo", vec![prop("text", true, eq)])],
    )])
    .expect("minLength = maxLength");
}

#[test]
fn nested_output_properties_checked() {
    let bad = Schema::Object(vec![prop("Bad", true, Schema::Boolean)]);
    refused(
        &[(
            "test",
            vec![with_output("test.read", vec![prop("sub", true, bad)])],
        )],
        &["test.read"],
    );
}

#[test]
fn command_path_drops_anvil_only_when_first() {
    assert_eq!(command_path("test.anvil"), ["test", "anvil"]);
}

#[test]
fn snake_case() {
    for ok in ["a", "sync_2", "a1_b2"] {
        assert!(is_snake(ok), "{ok:?}");
    }
    for bad in ["", "A", "1a", "_a", "a_", "a__b", "a-b", "a b"] {
        assert!(!is_snake(bad), "{bad:?}");
    }
}

#[test]
fn date_shape_edges() {
    assert_eq!(parse_text(&Schema::Date, "2023-02-28"), Ok(s("2023-02-28")));
    for bad in ["2026/01/01", "2026-01/01", "2026/01-01", "2026-01-011"] {
        assert!(parse_text(&Schema::Date, bad).is_err(), "{bad:?}");
    }
}

#[test]
fn required_sorted_by_name() {
    let d = with_input(
        "test.echo",
        vec![prop("zeta", true, string()), prop("alpha", true, string())],
    );
    let e = encode(&d.input_json_schema());
    assert!(e.contains(r#""required":["alpha","zeta"]"#), "{e}");
}

#[test]
fn duplicate_module_id_is_refused() {
    refused(
        &[("m", vec![action("m.a")]), ("m", vec![action("m.b")])],
        &["\"m\"", "twice"],
    );
}

#[test]
fn logged_as_and_network_public_names() {
    // The names `module list` gives (07_review R-12).
    let l = [LoggedAs::None, LoggedAs::Delete, LoggedAs::Move].map(LoggedAs::as_str);
    assert_eq!(l, ["none", "delete", "move"]);
    let n = [Network::Calendar, Network::Relay, Network::Ai].map(Network::as_str);
    assert_eq!(n, ["calendar", "relay", "ai"]);
}

#[test]
fn words_reserved_for_later_foundation_commands_are_refused_as_module_ids() {
    // ST-A1 RG-STA1-1.3 / A-5: `memory`, `item`, `serve`, `mcp` are not module ids
    for id in ["memory", "item", "serve", "mcp"] {
        let name = format!("{id}.go");
        let e = build(&[(id, vec![action(&name)])]).expect_err(id);
        assert!(
            e.message.contains(id) && e.message.contains("reserved"),
            "{id}: {:?}",
            e.message
        );
    }
    build(&[("memoir", vec![action("memoir.go")])]).expect("a near word is fine");
}

#[test]
fn pilot_only_requires_mutating() {
    // RG-STA1-9.1, matrix US-9 row 1.
    let pilot = |mutating| ActionDescriptor {
        mutating,
        pilot_only: true,
        ..action("test.approve")
    };
    refused(&[("test", vec![pilot(false)])], &["test.approve"]);
    let c = build(&[("test", vec![pilot(true)])]).expect("a mutating pilot-only action");
    assert!(c.actions().iter().any(|a| a.pilot_only));
}

// --- ST-107 RG-107-1: fill_defaults ---

fn filled(props: Vec<Property>, raw: Value) -> Result<Value, FillError> {
    fill_defaults(&with_input("x.y", props), raw)
}

#[test]
fn fill_defaults_list() {
    let p = || vec![prop("states", true, list(string()))];
    assert_eq!(
        filled(p(), obj(&[])),
        Ok(obj(&[("states", Value::List(vec![]))]))
    );
    let given = obj(&[("states", Value::List(vec![s("a")]))]);
    assert_eq!(filled(p(), given.clone()), Ok(given));
}

#[test]
fn fill_defaults_boolean() {
    let p = || vec![prop("all", true, Schema::Boolean)];
    assert_eq!(
        filled(p(), obj(&[])),
        Ok(obj(&[("all", Value::Bool(false))]))
    );
    let on = obj(&[("all", Value::Bool(true))]);
    assert_eq!(filled(p(), on.clone()), Ok(on));
}

#[test]
fn fill_defaults_leaves_required_string_missing() {
    let a = with_input("x.y", vec![prop("question", true, string())]);
    let v = fill_defaults(&a, obj(&[])).unwrap();
    assert_eq!(v, obj(&[]));
    assert_eq!(
        conforms(&a.input, &v),
        Err("missing key \"question\"".into())
    );
}

#[test]
fn fill_defaults_keeps_unknown_key() {
    let a = with_input("x.y", vec![prop("states", true, list(string()))]);
    let v = fill_defaults(&a, obj(&[("zzz", Value::Int(1))])).unwrap();
    assert_eq!(
        v,
        obj(&[("states", Value::List(vec![])), ("zzz", Value::Int(1))])
    );
    assert_eq!(conforms(&a.input, &v), Err("undeclared key \"zzz\"".into()));
}

#[test]
fn fill_defaults_non_object_is_error() {
    for raw in [Value::Int(1), Value::List(vec![]), s("a")] {
        assert!(filled(vec![], raw.clone()).is_err(), "{raw:?}");
    }
}

// ---- ST-206 PR 3b: the output-only opaque schema (`Schema::Any`) -------------------------------

#[test]
fn any_accepts_every_value_in_an_output_and_is_refused_in_an_input() {
    let out = Schema::Object(vec![prop("report", true, Schema::Any)]);
    for v in [
        s("x"),
        Value::Int(3),
        Value::Bool(true),
        obj(&[("k", s("v"))]),
        Value::List(vec![s("a")]),
    ] {
        assert_eq!(conforms(&out, &obj(&[("report", v)])), Ok(()));
    }
    assert!(
        conforms(&out, &obj(&[])).is_err(),
        "required key still required"
    );
    let ok = ActionDescriptor {
        output: out,
        ..action("test.any")
    };
    assert!(build(&[("test", vec![ok])]).is_ok());
    for (case, input) in [
        ("plain", vec![prop("x", true, Schema::Any)]),
        ("list item", vec![prop("x", true, list(Schema::Any))]),
        ("optional", vec![prop("x", false, Schema::Any)]),
    ] {
        let e = build(&[("test", vec![with_input("test.any", input)])]).expect_err(case);
        assert!(e.message.contains("any"), "{case}: {}", e.message);
    }
}

#[test]
fn any_is_an_empty_json_schema_with_its_description() {
    let a = ActionDescriptor {
        output: Schema::Object(vec![prop("report", true, Schema::Any)]),
        ..action("test.any")
    };
    let enc = encode(&a.output_json_schema());
    assert!(
        enc.contains(r#""report":{"description":"The report."}"#),
        "{enc}"
    );
}
