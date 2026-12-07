//! The line of heads (ST-28 RG-ST28-6, cases 28, 36, 37).

use arbitre_core::{Author, Change, DeviceId, ModuleStore, SimClock, SimStore, ready};
use arbitre_diff::line::{LINE_MAX, Line, branch_key, pr_key};

fn sha(n: usize) -> String {
    format!("{n:040x}")
}

fn line_of(ns: &[usize]) -> Line {
    let mut l = Line::default();
    for n in ns {
        l.append(&sha(*n));
    }
    l
}

fn heads(l: &Line) -> Vec<String> {
    l.heads().to_vec()
}

#[test]
fn case_36_the_last_head_again_changes_nothing() {
    let mut l = line_of(&[1, 2]);
    assert!(!l.append(&sha(2)));
    assert_eq!(heads(&l), [sha(1), sha(2)]);
    assert!(l.append(&sha(3)));
    assert_eq!(heads(&l), [sha(1), sha(2), sha(3)]);
}

#[test]
fn an_old_head_summarized_again_moves_to_the_end() {
    let mut l = line_of(&[1, 2, 3]);
    assert!(l.append(&sha(1)));
    assert_eq!(heads(&l), [sha(2), sha(3), sha(1)]);
}

#[test]
fn case_28_fifty_one_distinct_heads_drop_the_oldest() {
    let l = line_of(&(1..=LINE_MAX + 1).collect::<Vec<_>>());
    assert_eq!(l.heads().len(), 50);
    assert_eq!(l.heads()[0], sha(2));
    assert_eq!(l.heads()[49], sha(51));
}

#[test]
fn moving_a_head_to_the_end_at_the_bound_drops_nothing() {
    let mut l = line_of(&(1..=LINE_MAX).collect::<Vec<_>>());
    l.append(&sha(1));
    assert_eq!(l.heads().len(), 50);
    assert_eq!(l.heads()[0], sha(2));
    assert_eq!(l.heads()[49], sha(1));
}

#[test]
fn the_body_is_canonical_json_and_round_trips() {
    let l = line_of(&[1, 2]);
    let want = format!("[\"{}\",\"{}\"]", sha(1), sha(2));
    assert_eq!(l.to_body(), want.as_bytes());
    assert_eq!(Line::from_body(want.as_bytes()), Some(l));
    assert_eq!(Line::from_body(b"[]"), Some(Line::default()));
}

#[test]
fn case_37_a_damaged_body_is_absent() {
    let one = sha(1);
    let long = format!(
        "[{}]",
        (0..=LINE_MAX)
            .map(|n| format!("\"{}\"", sha(n)))
            .collect::<Vec<_>>()
            .join(",")
    );
    for bad in [
        "not json".to_string(),
        "{}".into(),
        "[1]".into(),
        format!("[\"{}\"]", &one[1..]),
        format!("[\"{}\"]", one.to_uppercase().replace('0', "A")),
        format!("[\"{one}\",\"{one}\"]"),
        long,
    ] {
        assert_eq!(Line::from_body(bad.as_bytes()), None, "{bad}");
    }
    assert_eq!(Line::from_body(&[0xff, 0xfe]), None);
}

#[test]
fn keys_name_the_branch_or_the_pr() {
    assert_eq!(branch_key("x/y"), "branch:x/y");
    assert_eq!(pr_key("o/r#7"), "pr:o/r#7");
}

#[test]
fn the_store_keeps_a_line_under_keys_with_slash_colon_and_hash() {
    let store = SimStore::new(DeviceId::from_u128(1));
    let clock = SimClock::new(1_800_000_000_000);
    let view = ModuleStore::new(&store, "diff", Author::CliUser, &clock);
    let (a, b) = (branch_key("feat/x:y#1"), pr_key("o/r#7"));
    for (key, ns) in [(&a, [1, 2]), (&b, [3, 4])] {
        let body = line_of(&ns).to_body();
        ready(view.apply(&[("line".into(), key.clone(), Change::field("heads", &body))])).unwrap();
    }
    for (key, ns) in [(&a, [1, 2]), (&b, [3, 4])] {
        let st = ready(view.state("line", key)).unwrap().unwrap();
        let body = st.text("heads").unwrap();
        assert_eq!(
            Line::from_body(body.as_bytes()),
            Some(line_of(&ns)),
            "{key}"
        );
    }
}
