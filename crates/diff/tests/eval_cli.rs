//! `diff-eval status` and `score` through the binary, on the synthetic set (ST-25 specs cases 8 to 15, 22, 24, 33; INV-ST25-6).

mod eval_support;

use eval_support::{copy_set, eval, fixtures, put, tmp};
use std::fs;

const ALL: &str = "\
extractor eval, split all: 5 cases scored, 1 unlabelled skipped
category      gold  predicted  hit   recall  precision
dependency       2          3    2   100.0%      66.7%
public_api       3          3    2    66.7%      66.7%
migration        1          1    1   100.0%     100.0%
module           2          1    1    50.0%     100.0%
config           1          1    0     0.0%       0.0%
cosmetic cases: 1, with a predicted decision: 1
gold with category other: 1 units, not scored
";

#[test]
fn case_24_status_of_the_synthetic_set() {
    let (code, out, err) = eval(&fixtures(), &["status", "--set", "eval"]);
    assert_eq!((code, err.as_str()), (0, ""));
    assert_eq!(
        out,
        "set eval: 6 cases (5 dev, 1 test); labelled: 5, to label: 1\n\
         gold so far: dependency 2, public_api 3, migration 1, module 2, config 1, other 1 (units)\n\
         verifier violations pre-filled on 1 cases\n\
         next:\n  eval/cases/c5.toml   ccccccccccccccccccccccccccccccccccccccc7\n"
    );
}

#[test]
fn score_prints_the_table_and_exits_0_without_a_gate() {
    let (code, out, err) = eval(
        &fixtures(),
        &["score", "--set", "eval", "--predictions", "eval/p1.toml"],
    );
    assert_eq!((code, out.as_str(), err.as_str()), (0, ALL, ""));
}

#[test]
fn a_failed_gate_prints_its_lines_and_exits_1() {
    let (code, out, _) = eval(
        &fixtures(),
        &[
            "score",
            "--set",
            "eval",
            "--predictions",
            "eval/p1.toml",
            "--min-recall",
            "50",
        ],
    );
    assert_eq!(code, 1);
    assert_eq!(out, format!("{ALL}gate: config recall 0.0% < 50%\n"));
    let (code, out, _) = eval(
        &fixtures(),
        &[
            "score",
            "--set",
            "eval",
            "--predictions",
            "eval/p1.toml",
            "--min-precision",
            "70",
            "--min-recall",
            "0",
        ],
    );
    assert_eq!(code, 1);
    assert_eq!(
        out.lines()
            .filter(|l| l.starts_with("gate: "))
            .collect::<Vec<_>>(),
        [
            "gate: dependency precision 66.7% < 70%",
            "gate: public_api precision 66.7% < 70%",
            "gate: config precision 0.0% < 70%"
        ]
    );
}

#[test]
fn usage_errors_exit_2_and_print_no_table() {
    for args in [
        &["score", "--set", "eval"][..],
        &[
            "score",
            "--set",
            "eval",
            "--predictions",
            "eval/p1.toml",
            "--min-recall",
            "abc",
        ],
        &[
            "score",
            "--set",
            "eval",
            "--predictions",
            "eval/p1.toml",
            "--min-recall",
            "101",
        ],
        &[
            "score",
            "--set",
            "eval",
            "--predictions",
            "eval/p1.toml",
            "--min-precision",
            "-1",
        ],
        &[
            "score",
            "--set",
            "eval",
            "--predictions",
            "eval/p1.toml",
            "--min-recall",
            "+5",
        ],
        &[
            "score",
            "--set",
            "eval",
            "--predictions",
            "eval/p1.toml",
            "--split",
            "some",
        ],
        &[
            "score",
            "--set",
            "eval",
            "--predictions",
            "eval/p1.toml",
            "--bogus",
            "1",
        ],
        &["score", "--set", "eval", "--predictions"],
        &["score", "--set", "eval", "--predictions", "eval/nope.toml"],
        &["nope"],
        &[],
    ] {
        let (code, out, err) = eval(&fixtures(), args);
        assert_eq!((code, out.as_str()), (2, ""), "{args:?}");
        assert!(!err.is_empty(), "{args:?}");
    }
    let (_, _, err) = eval(
        &fixtures(),
        &[
            "score",
            "--set",
            "eval",
            "--predictions",
            "eval/p1.toml",
            "--min-recall",
            "101",
        ],
    );
    assert!(
        err.starts_with("--min-recall must be an integer from 0 to 100\nusage:"),
        "{err}"
    );
}

#[test]
fn case_13_an_unknown_id_refuses_the_predictions() {
    let d = copy_set("pred");
    let p1 = fs::read_to_string(d.join("eval/p1.toml")).unwrap();
    put(
        &d,
        "eval/zz.toml",
        &format!("{p1}\n[[case]]\nid = \"zz\"\n"),
    );
    let (code, out, err) = eval(
        &d,
        &["score", "--set", "eval", "--predictions", "eval/zz.toml"],
    );
    assert_eq!((code, out.as_str()), (2, ""));
    assert_eq!(err, "eval/zz.toml:66:6: unknown case id \"zz\"\n");
}

#[test]
fn case_14_a_scored_case_without_predictions_is_refused_unless_out_of_split() {
    let d = copy_set("missing");
    let p1 = fs::read_to_string(d.join("eval/p1.toml")).unwrap();
    let without_c6 = p1.split("\n[[case]]\nid = \"c6\"").next().unwrap();
    put(&d, "eval/no-c6.toml", without_c6);
    let (code, out, err) = eval(
        &d,
        &["score", "--set", "eval", "--predictions", "eval/no-c6.toml"],
    );
    assert_eq!((code, out.as_str()), (2, ""));
    assert_eq!(
        err,
        "eval/no-c6.toml: scored case \"c6\" has no [[case]] entry\n"
    );
    let (code, out, _) = eval(
        &d,
        &[
            "score",
            "--set",
            "eval",
            "--predictions",
            "eval/no-c6.toml",
            "--split",
            "test",
        ],
    );
    assert_eq!(code, 0);
    assert!(
        out.starts_with("extractor eval, split test: 1 cases scored"),
        "{out}"
    );
}

#[test]
fn case_15_a_prediction_of_other_is_refused_with_its_line() {
    let d = copy_set("other");
    let p1 = fs::read_to_string(d.join("eval/p1.toml")).unwrap();
    put(
        &d,
        "eval/o.toml",
        &p1.replace("category = \"module\"", "category = \"other\""),
    );
    let (code, _, err) = eval(
        &d,
        &["score", "--set", "eval", "--predictions", "eval/o.toml"],
    );
    assert_eq!(code, 2);
    assert_eq!(
        err,
        "eval/o.toml:40:12: unknown category \"other\" (dependency, public_api, migration, module, config)\n"
    );
}

#[test]
fn case_22_a_refused_set_scores_nothing() {
    let d = copy_set("refused");
    for (c, text) in [("c3", "format = 2\n"), ("c5", "nope\n")] {
        put(&d, &format!("eval/cases/{c}.toml"), text);
    }
    put(&d, "eval/cases/stray.txt", "x");
    let (code, out, err) = eval(
        &d,
        &["score", "--set", "eval", "--predictions", "eval/p1.toml"],
    );
    assert_eq!((code, out.as_str()), (2, ""));
    let missing: String = ["id", "repo", "base", "head", "split", "changed"]
        .iter()
        .map(|k| format!("eval/cases/c3.toml:1:1: missing key \"{k}\"\n"))
        .collect();
    assert!(err.starts_with(&missing), "{err}");
    assert!(
        err.contains("eval/cases/c3.toml:1:10: format must be 1\n"),
        "{err}"
    );
    assert!(
        err.contains("eval/cases/c5.toml:1:5: invalid TOML: "),
        "{err}"
    );
    assert!(
        err.ends_with("eval/cases/stray.txt: not a case file (expected .toml)\n"),
        "{err}"
    );
    let (code, out, _) = eval(&d, &["status", "--set", "eval"]);
    assert_eq!((code, out.as_str()), (2, ""));
}

#[test]
fn case_33_an_empty_set_is_a_message_and_exit_2() {
    let d = tmp("none");
    fs::create_dir_all(d.join("eval/cases")).unwrap();
    for cmd in [
        &["status", "--set", "eval"][..],
        &["score", "--set", "eval", "--predictions", "x.toml"],
    ] {
        let (code, out, err) = eval(&d, cmd);
        assert_eq!(
            (code, out.as_str(), err.as_str()),
            (2, "", "eval/cases: no case file\n"),
            "{cmd:?}"
        );
    }
}
