//! Promotion of a name to the vocabulary: who counts, when it is a candidate, what is proposed
//! (RG-ST42-1.2). Pure; the questions themselves are written by the operations.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;
use alloc::vec::Vec;

use crate::tbox::{Entry, Sort, Tbox, normal_form, well_formed};

/// Default and lowest value of the threshold `N` (setting `arbitre.memory_n_promo`, D-2).
pub const N_DEFAULT: usize = 3;
pub const N_MIN: usize = 2;

/// `N` from a stored setting: a missing, invalid or too small value gives the default.
pub fn n_promo(setting: Option<i64>) -> usize {
    setting
        .and_then(|n| usize::try_from(n).ok())
        .filter(|n| *n >= N_MIN)
        .unwrap_or(N_DEFAULT)
}

/// One active attestation of an active knowledge or edge that uses a name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Usage {
    pub name: String,
    pub author: String,
    /// The pilot or a session proven by its token (A-1); only these count.
    pub trusted: bool,
}

/// Distinct trusted authors of the usages of `name` in one scope.
pub fn counting_authors(name: &str, usages: &[Usage]) -> BTreeSet<String> {
    let n = normal_form(name);
    usages
        .iter()
        .filter(|u| u.trusted && normal_form(&u.name) == n)
        .map(|u| u.author.clone())
        .collect()
}

/// `name` outside the vocabulary and not refused, well formed, reaching `n` counting authors in
/// some scope. After a moot, only when a counting author is new (`moot`: the set at that moment).
pub fn candidate(
    name: &str,
    tbox: &Tbox,
    scopes: &[&[Usage]],
    n: usize,
    moot: Option<&BTreeSet<String>>,
) -> bool {
    if well_formed(name).is_none() || tbox.entry(name).is_some() || tbox.is_refused(name) {
        return false;
    }
    scopes
        .iter()
        .map(|u| counting_authors(name, u))
        .filter(|a| a.len() >= n)
        .any(|a| moot.is_none_or(|m| a.iter().any(|x| !m.contains(x))))
}

/// `relation` when an active edge uses the name, otherwise `class` (D-3).
pub fn sort_of(used_as_edge: bool) -> Sort {
    if used_as_edge {
        Sort::Relation
    } else {
        Sort::Class
    }
}

/// The most frequent name, ties by smallest name.
pub fn most_frequent<'a>(names: impl IntoIterator<Item = &'a str>) -> Option<String> {
    let mut count: BTreeMap<String, usize> = BTreeMap::new();
    for n in names {
        *count.entry(normal_form(n)).or_default() += 1;
    }
    let top = count.values().copied().max()?;
    count.into_iter().find(|(_, c)| *c == top).map(|(n, _)| n)
}

/// `single_valued` only when some subject exists and none ever had two distinct values; each
/// slice holds the values (in normal form) of one subject.
pub fn single_valued(values_per_subject: &[Vec<String>]) -> bool {
    !values_per_subject.is_empty()
        && values_per_subject
            .iter()
            .all(|vs| vs.iter().collect::<BTreeSet<_>>().len() <= 1)
}

/// The definition stored with a promotion question. Domain and codomain are the most frequent
/// observed classes that exist in `tbox` (empty when none).
pub fn proposal(
    name: &str,
    sort: Sort,
    from_classes: &[&str],
    to_classes: &[&str],
    values_per_subject: &[Vec<String>],
    tbox: &Tbox,
) -> Entry {
    let known = |cs: &[&str]| most_frequent(cs.iter().copied().filter(|c| tbox.has_class(c)));
    let mut e = Entry::class(&normal_form(name));
    if sort == Sort::Relation {
        e.sort = Sort::Relation;
        e.domain = known(from_classes).into_iter().collect();
        e.codomain = known(to_classes).into_iter().collect();
        e.single_valued = single_valued(values_per_subject);
    }
    e
}

#[cfg(test)]
mod tests {
    use alloc::string::ToString;
    use alloc::vec;

    use super::*;
    use crate::tbox::Change;

    fn u(name: &str, author: &str, trusted: bool) -> Usage {
        Usage {
            name: name.into(),
            author: author.into(),
            trusted,
        }
    }

    fn three() -> Vec<Usage> {
        vec![
            u("debt", "s1", true),
            u("Debt", "s2", true),
            u("DEBT ", "s3", true),
        ]
    }

    #[test]
    fn n_comes_from_the_setting_with_floor_two_default_three() {
        assert_eq!(n_promo(None), 3);
        assert_eq!(n_promo(Some(2)), 2);
        assert_eq!(n_promo(Some(1)), 3);
        assert_eq!(n_promo(Some(-5)), 3);
        assert_eq!(n_promo(Some(7)), 7);
    }

    #[test]
    fn a_candidate_needs_n_distinct_trusted_authors_in_one_scope() {
        let t = Tbox::base();
        let us = three();
        assert!(candidate("debt", &t, &[&us], 3, None));
        assert!(!candidate("debt", &t, &[&us[..2]], 3, None), "two authors");
        let twice = [
            u("debt", "s1", true),
            u("debt", "s1", true),
            u("debt", "s2", true),
        ];
        assert!(
            !candidate("debt", &t, &[&twice], 3, None),
            "same author twice"
        );
        let split = [&us[..2], &us[2..]];
        assert!(
            !candidate("debt", &t, &split, 3, None),
            "authors spread over scopes"
        );
    }

    #[test]
    fn unverified_authors_do_not_count() {
        let mut us = three();
        us[2].trusted = false;
        assert!(!candidate("debt", &Tbox::base(), &[&us], 3, None));
        assert_eq!(counting_authors("debt", &us).len(), 2);
    }

    #[test]
    fn a_known_refused_or_malformed_name_is_never_a_candidate() {
        let us: Vec<Usage> = (1..=3).map(|i| u("trap", &i.to_string(), true)).collect();
        assert!(
            !candidate("trap", &Tbox::base(), &[&us], 3, None),
            "in the vocabulary"
        );
        let refused = Tbox::base()
            .apply(2, &Change::Refuse("debt".into()))
            .unwrap();
        assert!(!candidate("Debt", &refused, &[&three()], 3, None));
        let bad: Vec<Usage> = (1..=3).map(|i| u("a\nb", &i.to_string(), true)).collect();
        assert!(!candidate("a\nb", &Tbox::base(), &[&bad], 3, None));
    }

    #[test]
    fn after_a_moot_only_a_new_author_reopens() {
        let t = Tbox::base();
        let us = three();
        let moot: BTreeSet<String> = ["s1", "s2", "s3"].iter().map(ToString::to_string).collect();
        assert!(!candidate("debt", &t, &[&us], 3, Some(&moot)));
        let mut more = us.clone();
        more.push(u("debt", "s4", true));
        assert!(candidate("debt", &t, &[&more], 3, Some(&moot)));
    }

    #[test]
    fn the_proposal_takes_frequent_known_classes_and_single_value_rule() {
        let t = Tbox::base();
        assert_eq!(sort_of(true), Sort::Relation);
        assert_eq!(sort_of(false), Sort::Class);
        let one = |v: &str| vec![v.to_string()];
        let p = proposal(
            "Depends_On",
            Sort::Relation,
            &["trap", "finding", "finding", "widget", "widget", "widget"],
            &["trap", "finding"],
            &[one("a"), one("b")],
            &t,
        );
        assert_eq!(p.name, "depends_on");
        assert_eq!(
            (p.domain, p.codomain),
            (vec!["finding".to_string()], vec!["finding".to_string()])
        );
        assert!(p.single_valued);
        let two = vec![vec!["a".to_string(), "b".to_string()]];
        assert!(!single_valued(&two));
        assert!(!single_valued(&[]));
        assert_eq!(
            most_frequent(["b", "a"]).as_deref(),
            Some("a"),
            "tie by name"
        );
        assert!(
            proposal("debt", Sort::Class, &[], &[], &[], &t)
                .domain
                .is_empty()
        );
    }
}
