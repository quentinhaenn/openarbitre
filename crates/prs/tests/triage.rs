//! ST-181, R-TRI-1 to 3: the pure triage rules.

use std::cmp::Ordering;

use arbitre_prs::triage::{
    Difficulty, Key, Zone, compare, crates_touched, difficulty, group, strictest,
};

#[test]
fn groups_and_their_precedence() {
    // (open, draft, review_requested, mine)
    assert_eq!(group(true, false, true, false), 1);
    assert_eq!(group(true, false, true, true), 1);
    assert_eq!(group(true, false, false, true), 2);
    assert_eq!(group(true, true, false, true), 3);
    assert_eq!(group(true, true, true, false), 4);
    assert_eq!(group(true, false, false, false), 4);
    assert_eq!(group(false, false, true, false), 4);
    assert_eq!(group(false, false, false, true), 4);
}

#[test]
fn the_strictest_path_wins_with_unknown_between_std_and_gen() {
    assert_eq!(
        strictest(&[Some("Gen"), Some("Full"), Some("Std")]),
        Zone::Full
    );
    assert_eq!(strictest(&[Some("Gen"), None, Some("Std")]), Zone::Std);
    assert_eq!(strictest(&[Some("Gen"), None]), Zone::Unknown);
    assert_eq!(strictest(&[Some("Gen"), Some("Gen")]), Zone::Gen);
    assert_eq!(strictest(&[None]), Zone::Unknown);
    assert_eq!(strictest(&[]), Zone::Unknown);
}

#[test]
fn zone_words() {
    let all = [Zone::Full, Zone::Std, Zone::Unknown, Zone::Gen];
    assert_eq!(all.map(Zone::word), ["full", "std", "unknown", "gen"]);
    assert_eq!(all.map(Zone::impact), ["high", "medium", "unknown", "low"]);
}

#[test]
fn difficulty_boundaries() {
    use Difficulty::{L, M, S, Xl};
    for (lines, want) in [(50, S), (51, M), (250, M), (251, L), (1000, L), (1001, Xl)] {
        assert_eq!(difficulty(lines, 0, 0), want, "{lines} lines");
    }
    for (files, want) in [(3, S), (4, M), (10, M), (11, L), (30, L), (31, Xl)] {
        assert_eq!(difficulty(0, files, 0), want, "{files} files");
    }
    for (crates, want) in [(1, S), (2, M), (3, L), (4, L), (5, Xl)] {
        assert_eq!(difficulty(0, 0, crates), want, "{crates} crates");
    }
    assert_eq!(difficulty(51, 11, 1), L);
    let words = [S, M, L, Xl].map(Difficulty::word);
    assert_eq!(words, ["S", "M", "L", "XL"]);
}

#[test]
fn crates_are_counted_once_from_their_directory() {
    let paths = [
        "crates/core/src/a.rs",
        "crates/core/src/b.rs",
        "crates/cli/Cargo.toml",
        "crates/README.md",
        "docs/crates/x/y.md",
    ];
    assert_eq!(crates_touched(&paths), 2);
    assert_eq!(crates_touched(&[]), 0);
}

fn key() -> Key<'static> {
    Key {
        group: 2,
        red_ci: false,
        zone: Zone::Std,
        decisions: Some(2),
        difficulty: Difficulty::M,
        updated_at: "2026-12-10T00:00:00Z",
        locator: "acme/app#5",
    }
}

/// `first` must sort before `second`, both ways round.
fn before(first: Key, second: Key) {
    assert_eq!(
        compare(&first, &second),
        Ordering::Less,
        "{first:?} {second:?}"
    );
    assert_eq!(
        compare(&second, &first),
        Ordering::Greater,
        "{second:?} {first:?}"
    );
}

#[test]
fn each_criterion_outranks_all_the_later_ones() {
    let k = key;
    // group beats red CI, zone and the rest
    before(
        Key {
            group: 1,
            zone: Zone::Gen,
            ..k()
        },
        Key {
            red_ci: true,
            zone: Zone::Full,
            ..k()
        },
    );
    // red CI beats zone, in group 2 only
    before(
        Key {
            red_ci: true,
            zone: Zone::Gen,
            ..k()
        },
        Key {
            zone: Zone::Full,
            ..k()
        },
    );
    before(
        Key {
            group: 1,
            zone: Zone::Full,
            ..k()
        },
        Key {
            group: 1,
            red_ci: true,
            zone: Zone::Gen,
            ..k()
        },
    );
    // zone beats decisions
    before(
        Key {
            zone: Zone::Full,
            decisions: None,
            ..k()
        },
        Key {
            decisions: Some(9),
            ..k()
        },
    );
    // decisions beat difficulty; unknown count last
    before(
        Key {
            decisions: Some(3),
            difficulty: Difficulty::S,
            ..k()
        },
        Key {
            difficulty: Difficulty::Xl,
            ..k()
        },
    );
    before(
        Key {
            decisions: Some(0),
            ..k()
        },
        Key {
            decisions: None,
            ..k()
        },
    );
    // harder first, over recency
    before(
        Key {
            difficulty: Difficulty::L,
            updated_at: "2026-12-01T00:00:00Z",
            ..k()
        },
        k(),
    );
}

#[test]
fn ties_go_to_the_newest_then_the_locator() {
    before(
        Key {
            updated_at: "2026-12-11T00:00:00Z",
            locator: "acme/app#9",
            ..key()
        },
        key(),
    );
    before(
        Key {
            locator: "acme/app#4",
            ..key()
        },
        key(),
    );
    assert_eq!(compare(&key(), &key()), Ordering::Equal);
}
