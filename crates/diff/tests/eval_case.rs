//! Case files, the loader, predictions and `status` text (ST-25 RG-ST25-1, 3, 7; specs cases 13 to 22, 24, 25, 33).

mod eval_support;

use std::collections::BTreeSet;
use std::fs;

use arbitre_diff::eval::case::{
    Case, Category, Decision, NewCase, Split, Violation, load_set, parse_case, parse_predictions,
    skeleton, status,
};
use eval_support::{fixtures, put, tmp};

const BASE: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const HEAD: &str = "ccccccccccccccccccccccccccccccccccccccc4";

/// Lines are numbered in the comments of the tests below.
fn good() -> String {
    format!(
        "format = 1\nid = \"x\"\nrepo = \"https://github.com/a/b\"\nbase = \"{BASE}\"\nhead = \"{HEAD}\"\nsplit = \"dev\"\nchanged = [\n  \"a.rs\",\n  \"b.rs\",\n]\nlabelled = true\n\n[[decision]]\ncategory = \"module\"\nfiles = [\"a.rs\"]\n"
    )
}

fn refused(text: &str) -> Vec<String> {
    parse_case("cases/x.toml", text)
        .expect_err("the file must be refused")
        .iter()
        .map(ToString::to_string)
        .collect()
}

#[test]
fn a_good_file_parses_to_every_field() {
    let c = parse_case("cases/x.toml", &good()).unwrap();
    assert_eq!(
        c,
        Case {
            path: "cases/x.toml".into(),
            id: "x".into(),
            repo: "https://github.com/a/b".into(),
            pr: None,
            title: None,
            base: BASE.into(),
            head: HEAD.into(),
            split: Split::Dev,
            changed: vec!["a.rs".into(), "b.rs".into()],
            labelled: true,
            cosmetic: false,
            decisions: vec![Decision {
                category: Category::Module,
                files: vec!["a.rs".into()],
                summary: None
            }],
            violations: vec![],
        }
    );
}

#[test]
fn labelled_with_nothing_is_refused_at_the_value() {
    let text = good().replace(
        "\n[[decision]]\ncategory = \"module\"\nfiles = [\"a.rs\"]\n",
        "",
    );
    assert_eq!(
        refused(&text),
        [
            "cases/x.toml:11:12: labelled = true but nothing is labelled: add a decision or set cosmetic = true"
        ]
    );
    // cosmetic = true makes the same file valid
    let ok = text.replace("labelled = true\n", "labelled = true\ncosmetic = true\n");
    assert!(parse_case("cases/x.toml", &ok).unwrap().cosmetic);
}

#[test]
fn cosmetic_with_a_decision_is_refused_at_the_decision() {
    let text = good().replace("labelled = true\n", "labelled = true\ncosmetic = true\n");
    assert_eq!(
        refused(&text),
        ["cases/x.toml:14:1: cosmetic = true but the case has a decision"]
    );
}

#[test]
fn a_decision_file_outside_changed_is_refused_at_the_value() {
    let text = good().replace("files = [\"a.rs\"]", "files = [\"a.rs\", \"src/x.rs\"]");
    assert_eq!(
        refused(&text),
        ["cases/x.toml:15:18: decision file \"src/x.rs\" is not in changed"]
    );
    let twice = good().replace("files = [\"a.rs\"]", "files = [\"a.rs\", \"a.rs\"]");
    assert_eq!(
        refused(&twice),
        ["cases/x.toml:15:18: decision file \"a.rs\" is listed twice"]
    );
}

#[test]
fn an_unknown_key_is_refused_at_the_key() {
    let text = good().replace("category =", "categroy =");
    assert_eq!(
        refused(&text),
        [
            "cases/x.toml:13:1: missing key \"category\"",
            "cases/x.toml:14:1: unknown key \"categroy\"",
        ]
    );
}

#[test]
fn each_bad_value_is_refused_with_its_position() {
    let table: [(&str, &str, &str); 11] = [
        (
            "format = 1",
            "format = 2",
            "cases/x.toml:1:10: format must be 1",
        ),
        (
            "id = \"x\"",
            "id = \"y\"",
            "cases/x.toml:2:6: id \"y\" is not the file name \"x\"",
        ),
        (
            "id = \"x\"",
            "id = \"X\"",
            "cases/x.toml:2:6: id \"X\" must match [a-z0-9-]+",
        ),
        (
            "split = \"dev\"",
            "split = \"all\"",
            "cases/x.toml:6:9: split must be \"dev\" or \"test\"",
        ),
        (
            BASE,
            "BBBB",
            "cases/x.toml:4:8: base must be 40 lowercase hex characters",
        ),
        (
            HEAD,
            BASE,
            "cases/x.toml:5:8: base and head are the same commit",
        ),
        (
            "  \"a.rs\",\n  \"b.rs\",",
            "  \"b.rs\",\n  \"a.rs\",",
            "cases/x.toml:9:3: changed is not sorted at \"a.rs\"",
        ),
        (
            "  \"b.rs\",",
            "  \"a.rs\",",
            "cases/x.toml:9:3: changed lists \"a.rs\" twice",
        ),
        (
            "  \"b.rs\",",
            "  \"x/../b.rs\",",
            "cases/x.toml:9:3: changed file \"x/../b.rs\" must be relative, without \"..\"",
        ),
        (
            "category = \"module\"",
            "category = \"deps\"",
            "cases/x.toml:14:12: unknown category \"deps\" (dependency, public_api, migration, module, config, other)",
        ),
        (
            "labelled = true",
            "labelled = \"yes\"",
            "cases/x.toml:11:12: \"labelled\" must be true or false",
        ),
    ];
    for (from, to, expected) in table {
        assert_eq!(
            refused(&good().replace(from, to)),
            [expected],
            "{from} -> {to}"
        );
    }
    assert_eq!(
        refused(&good().replace("a.rs", "/a.rs")),
        ["cases/x.toml:8:3: changed file \"/a.rs\" must be relative, without \"..\""]
    );
    assert_eq!(
        refused(&good().replace("split = \"dev\"\n", "")),
        ["cases/x.toml:1:1: missing key \"split\""]
    );
    let broken = refused("format = 1\nid =\n");
    assert!(
        broken[0].starts_with("cases/x.toml:2:5: invalid TOML: "),
        "{broken:?}"
    );
}

#[test]
fn a_skeleton_parses_back_to_what_it_was_built_from() {
    let changed = vec!["a.rs".to_string(), "b \"q\".rs".to_string()];
    let text = skeleton(&NewCase {
        id: "demo-7",
        repo: "https://github.com/a/demo",
        pr: Some(7),
        title: Some("fix: a \"quoted\" title"),
        base: BASE,
        head: &HEAD.replace('4', "2"),
        changed: &changed,
    });
    let c = parse_case("cases/demo-7.toml", &text).unwrap();
    assert_eq!(
        (
            c.id.as_str(),
            c.pr,
            c.title.as_deref(),
            c.split,
            c.labelled,
            c.cosmetic
        ),
        (
            "demo-7",
            Some(7),
            Some("fix: a \"quoted\" title"),
            Split::Test,
            false,
            false
        )
    );
    assert_eq!(c.changed, changed);
    assert_eq!(c.head, HEAD.replace('4', "2"));
    assert!(c.decisions.is_empty() && c.violations.is_empty());
}

#[test]
fn the_split_follows_the_last_hex_digit_of_head() {
    let of = |d: char| Split::of(&format!("{}{d}", &HEAD[..39]));
    for d in ['0', '1', '2', '3'] {
        assert_eq!(of(d), Split::Test, "{d}");
    }
    for d in ['4', '9', 'a', 'f'] {
        assert_eq!(of(d), Split::Dev, "{d}");
    }
}

#[test]
fn the_synthetic_set_loads_in_file_order() {
    let cases = load_set(&fixtures().join("eval")).unwrap();
    let ids: Vec<&str> = cases.iter().map(|c| c.id.as_str()).collect();
    assert_eq!(ids, ["c1", "c2", "c3", "c4", "c5", "c6"]);
    assert_eq!(
        cases.iter().map(|c| c.split).collect::<Vec<_>>(),
        [
            Split::Dev,
            Split::Dev,
            Split::Dev,
            Split::Test,
            Split::Dev,
            Split::Dev
        ]
    );
    assert_eq!(
        cases.iter().map(|c| c.labelled).collect::<Vec<_>>(),
        [true, true, true, true, false, true]
    );
    assert_eq!(
        cases[0].violations,
        [Violation {
            file: "src/lib.rs".into(),
            line: 3,
            invariant: "no-std".into()
        }]
    );
    assert_eq!(cases[0].pr, Some(11));
}

#[test]
fn every_broken_file_of_a_set_is_listed_and_strays_are_named() {
    let dir = tmp("set");
    let bad_hash = good()
        .replace("id = \"x\"", "id = \"bad-hash\"")
        .replace(BASE, "zz");
    let same = good()
        .replace("id = \"x\"", "id = \"same\"")
        .replace(BASE, HEAD);
    let stem = good().replace("id = \"x\"", "id = \"other\"");
    put(&dir, "cases/bad-hash.toml", &bad_hash);
    put(&dir, "cases/same.toml", &same);
    put(&dir, "cases/stem.toml", &stem);
    put(&dir, "cases/notes.txt", "hello");
    fs::create_dir_all(dir.join("cases/sub")).unwrap();
    let shown: Vec<String> = load_set(&dir)
        .unwrap_err()
        .iter()
        .map(|p| {
            p.to_string()
                .replace(&format!("{}/", dir.join("cases").display()), "cases/")
        })
        .collect();
    assert_eq!(
        shown,
        [
            "cases/bad-hash.toml:4:8: base must be 40 lowercase hex characters",
            "cases/notes.txt: not a case file (expected .toml)",
            "cases/same.toml:5:8: base and head are the same commit",
            "cases/stem.toml:2:6: id \"other\" is not the file name \"stem\"",
            "cases/sub: a directory is not a case file",
        ]
    );
}

#[test]
fn an_empty_or_missing_set_is_one_message() {
    let dir = tmp("empty");
    fs::create_dir_all(dir.join("cases")).unwrap();
    let e = load_set(&dir).unwrap_err();
    assert_eq!(e.len(), 1);
    assert_eq!(e[0].text, "no case file");
    let missing = load_set(&dir.join("nope")).unwrap_err();
    assert_eq!(missing[0].text, "cannot read the directory");
}

fn ids<'a>(all: &[&'a str]) -> BTreeSet<&'a str> {
    all.iter().copied().collect()
}

fn predictions(text: &str, scored: &[&str]) -> Result<usize, Vec<String>> {
    let known = ids(&["c1", "c2", "c3", "c4", "c5", "c6"]);
    parse_predictions("p.toml", text, &known, &ids(scored))
        .map(|m| m.len())
        .map_err(|v| v.iter().map(ToString::to_string).collect())
}

#[test]
fn predictions_are_cross_checked_against_the_set() {
    let p1 = fs::read_to_string(fixtures().join("eval/p1.toml")).unwrap();
    let all = ["c1", "c2", "c3", "c4", "c6"];
    assert_eq!(predictions(&p1, &all), Ok(6));
    // case 13: an id outside the set
    let last = p1.lines().count() + 3;
    let unknown = format!("{p1}\n[[case]]\nid = \"zz\"\n");
    assert_eq!(
        predictions(&unknown, &all),
        Err(vec![format!("p.toml:{last}:6: unknown case id \"zz\"")])
    );
    // case 14: a scored case with no entry; fine when out of the split
    let no_c6 = p1
        .split("\n[[case]]\nid = \"c6\"")
        .next()
        .unwrap()
        .to_string();
    assert_eq!(
        predictions(&no_c6, &all),
        Err(vec![
            "p.toml: scored case \"c6\" has no [[case]] entry".to_string()
        ])
    );
    assert_eq!(predictions(&no_c6, &["c4"]), Ok(5));
    // case 15: `other` is not a prediction
    let other = p1.replace("category = \"module\"", "category = \"other\"");
    assert_eq!(
        predictions(&other, &all),
        Err(vec!["p.toml:40:12: unknown category \"other\" (dependency, public_api, migration, module, config)".to_string()])
    );
    // a case present twice, a no-decision case (valid)
    let twice = format!("{p1}\n[[case]]\nid = \"c1\"\n");
    assert_eq!(
        predictions(&twice, &all),
        Err(vec![format!("p.toml:{last}:6: case \"c1\" appears twice")])
    );
    assert_eq!(
        predictions("format = 1\n[[case]]\nid = \"c1\"\n", &["c1"]),
        Ok(1)
    );
}

fn case_with(id: &str, repo: &str, pr: Option<u32>, labelled: bool, cats: &[Category]) -> Case {
    Case {
        path: format!("cases/{id}.toml"),
        id: id.into(),
        repo: repo.into(),
        pr,
        title: None,
        base: BASE.into(),
        head: HEAD.into(),
        split: Split::Dev,
        changed: vec!["f".into()],
        labelled,
        cosmetic: false,
        decisions: cats
            .iter()
            .map(|c| Decision {
                category: *c,
                files: vec!["f".into()],
                summary: None,
            })
            .collect(),
        violations: vec![],
    }
}

#[test]
fn status_of_the_synthetic_set() {
    let cases = load_set(&fixtures().join("eval")).unwrap();
    let shown =
        status("eval", &cases).replace(&fixtures().join("eval").display().to_string(), "eval");
    assert_eq!(
        shown,
        format!(
            "set eval: 6 cases (5 dev, 1 test); labelled: 5, to label: 1\n\
             gold so far: dependency 2, public_api 3, migration 1, module 2, config 1, other 1 (units)\n\
             verifier violations pre-filled on 1 cases\n\
             next:\n  eval/cases/c5.toml   {}\n",
            "ccccccccccccccccccccccccccccccccccccccc7"
        )
    );
}

#[test]
fn status_links_a_github_pull_request_else_the_head_hash() {
    let cases = [
        case_with("a", "https://github.com/o/r", Some(5), false, &[]),
        case_with("b", "https://github.com/o/r.git", Some(6), false, &[]),
        case_with("c", "https://github.com/o/r", None, false, &[]),
        case_with("d", "/tmp/local", Some(8), false, &[]),
        case_with("e", "https://github.com/o/r", Some(9), false, &[]),
    ];
    let s = status("s", &cases);
    assert!(s.contains("to label: 5"), "{s}");
    assert!(
        s.ends_with(&format!(
            "next:\n  cases/a.toml   https://github.com/o/r/pull/5\n  cases/b.toml   https://github.com/o/r/pull/6\n  cases/c.toml   {HEAD}\n"
        )),
        "{s}"
    );
    let d = status("s", &cases[3..4]);
    assert!(d.ends_with(&format!("  cases/d.toml   {HEAD}\n")), "{d}");
}
