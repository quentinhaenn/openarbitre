//! The vocabulary (TBox) as a fold of versions over the built-in version 1 (RG-ST42-1.1, 1.5).
//! Pure: stored versions come from the wiring; nothing here is stored or rewrites knowledge.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;
use alloc::vec::Vec;

use arbitre_core::ActionError;

use crate::vocab::{EdgeEnds, Ends, KINDS, RELATIONS};

/// Longest name, in characters, in normal form.
pub const NAME_MAX: usize = 64;

/// Trim, lowercase, inner whitespace collapsed to one space.
pub fn normal_form(name: &str) -> String {
    let mut out = String::new();
    for w in name.split_whitespace() {
        if !out.is_empty() {
            out.push(' ');
        }
        out.extend(w.chars().flat_map(char::to_lowercase));
    }
    out
}

/// The normal form of `name` when it is well formed: 1 to `NAME_MAX` characters, no control character.
pub fn well_formed(name: &str) -> Option<String> {
    if name.chars().any(char::is_control) {
        return None;
    }
    let n = normal_form(name);
    (1..=NAME_MAX).contains(&n.chars().count()).then_some(n)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sort {
    Class,
    Relation,
}

/// A class or a relation. Domain and codomain are class names (relations); empty means any.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub name: String,
    pub sort: Sort,
    pub domain: Vec<String>,
    pub codomain: Vec<String>,
    pub single_valued: bool,
    pub disjoint_with: Vec<String>,
}

impl Entry {
    pub fn class(name: &str) -> Self {
        Self {
            name: name.into(),
            sort: Sort::Class,
            domain: Vec::new(),
            codomain: Vec::new(),
            single_valued: false,
            disjoint_with: Vec::new(),
        }
    }

    pub fn relation(name: &str, domain: &[&str], codomain: &[&str], single_valued: bool) -> Self {
        let own = |xs: &[&str]| xs.iter().map(|x| (*x).into()).collect();
        Self {
            name: name.into(),
            sort: Sort::Relation,
            domain: own(domain),
            codomain: own(codomain),
            single_valued,
            disjoint_with: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Change {
    Add(Entry),
    Modify(Entry),
    Remove(String),
    /// A name the pilot refused without it being an entry.
    Refuse(String),
}

/// A stored version: `n` strictly increases from 2 (version 1 is built in).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Version {
    pub n: u32,
    pub at: u64,
    pub by: String,
    pub change: Change,
}

/// Why a change is refused; ids are add-only (`CONTRIBUTING.md`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    Frozen,
    Exists,
    Unknown,
    UnknownEnd,
    Invalid,
}

impl Refusal {
    pub fn id(self) -> &'static str {
        match self {
            Self::Frozen => "memory_entry_frozen",
            Self::Exists => "memory_entry_exists",
            Self::Unknown => "memory_entry_unknown",
            Self::UnknownEnd => "memory_vocab_unknown_end",
            Self::Invalid => "memory_invalid",
        }
    }
}

impl From<Refusal> for ActionError {
    fn from(r: Refusal) -> Self {
        let why = match r {
            Refusal::Frozen => "the entry belongs to the starting vocabulary",
            Refusal::Exists => "the name is already in the vocabulary",
            Refusal::Unknown => "no such entry",
            Refusal::UnknownEnd => "a domain, codomain or disjoint class is not a class",
            Refusal::Invalid => "the name is not well formed",
        };
        ActionError::refusal(r.id(), why)
    }
}

/// The vocabulary at one version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tbox {
    pub version: u32,
    entries: BTreeMap<String, Entry>,
    refused: BTreeSet<String>,
}

fn ends(e: Ends) -> Vec<String> {
    match e {
        Ends::Any => Vec::new(),
        Ends::Kinds(ks) => ks.iter().map(|k| (*k).into()).collect(),
    }
}

/// An entry of version 1: neither changed nor removed.
pub fn is_frozen(name: &str) -> bool {
    KINDS.contains(&name) || RELATIONS.iter().any(|r| r.name == name)
}

impl Tbox {
    /// Version 1: the built-in classes and relations.
    pub fn base() -> Self {
        let mut entries = BTreeMap::new();
        for k in KINDS {
            entries.insert(k.into(), Entry::class(k));
        }
        for r in RELATIONS {
            let e = Entry {
                name: r.name.into(),
                sort: Sort::Relation,
                domain: ends(r.domain),
                codomain: ends(r.codomain),
                single_valued: r.single_valued,
                disjoint_with: Vec::new(),
            };
            entries.insert(r.name.into(), e);
        }
        Self {
            version: crate::vocab::VERSION,
            entries,
            refused: BTreeSet::new(),
        }
    }

    /// `current`: the base plus every stored version in order. A stored version that no longer
    /// applies (it was validated when written) is skipped.
    pub fn fold<'a>(versions: impl IntoIterator<Item = &'a Version>) -> Self {
        versions.into_iter().fold(Self::base(), |t, v| {
            t.apply(v.n, &v.change)
                .unwrap_or(Self { version: v.n, ..t })
        })
    }

    /// The vocabulary as it was at version `n`.
    pub fn at(versions: &[Version], n: u32) -> Self {
        Self::fold(versions.iter().filter(|v| v.n <= n))
    }

    pub fn entry(&self, name: &str) -> Option<&Entry> {
        self.entries.get(&normal_form(name))
    }

    pub fn entries(&self) -> impl Iterator<Item = &Entry> {
        self.entries.values()
    }

    pub fn is_refused(&self, name: &str) -> bool {
        self.refused.contains(&normal_form(name))
    }

    pub fn refused(&self) -> impl Iterator<Item = &String> {
        self.refused.iter()
    }

    pub fn has_class(&self, name: &str) -> bool {
        self.entry(name).is_some_and(|e| e.sort == Sort::Class)
    }

    /// The vocabulary after `change`, labelled version `n`; the typed refusal otherwise.
    pub fn apply(&self, n: u32, change: &Change) -> Result<Self, Refusal> {
        let mut next = Self {
            version: n,
            ..self.clone()
        };
        match change {
            Change::Add(e) => {
                let e = self.checked(e)?;
                if self.entries.contains_key(&e.name) {
                    return Err(Refusal::Exists);
                }
                next.refused.remove(&e.name);
                next.entries.insert(e.name.clone(), e);
            }
            Change::Modify(e) => {
                let e = self.checked(e)?;
                let Some(old) = self.entries.get(&e.name) else {
                    return Err(Refusal::Unknown);
                };
                if is_frozen(&e.name) {
                    return Err(Refusal::Frozen);
                }
                if old.sort != e.sort {
                    return Err(Refusal::Invalid);
                }
                next.entries.insert(e.name.clone(), e);
            }
            Change::Remove(name) => {
                let name = normal_form(name);
                if !self.entries.contains_key(&name) {
                    return Err(Refusal::Unknown);
                }
                if is_frozen(&name) {
                    return Err(Refusal::Frozen);
                }
                next.entries.remove(&name);
                next.refused.insert(name);
            }
            Change::Refuse(name) => {
                let name = well_formed(name).ok_or(Refusal::Invalid)?;
                if self.entries.contains_key(&name) {
                    return Err(Refusal::Exists);
                }
                next.refused.insert(name);
            }
        }
        Ok(next)
    }

    /// `e` in normal form, its ends checked against this vocabulary.
    fn checked(&self, e: &Entry) -> Result<Entry, Refusal> {
        let name = well_formed(&e.name).ok_or(Refusal::Invalid)?;
        let own = |xs: &[String]| -> Vec<String> { xs.iter().map(|x| normal_form(x)).collect() };
        let (domain, codomain, disjoint_with) =
            (own(&e.domain), own(&e.codomain), own(&e.disjoint_with));
        let classes = domain.iter().chain(&codomain).chain(&disjoint_with);
        if classes.into_iter().any(|c| !self.has_class(c)) {
            return Err(Refusal::UnknownEnd);
        }
        Ok(Entry {
            name,
            sort: e.sort,
            domain,
            codomain,
            single_valued: e.single_valued && e.sort == Sort::Relation,
            disjoint_with: if e.sort == Sort::Class {
                disjoint_with
            } else {
                Vec::new()
            },
        })
    }

    fn admits(ends: &[String], kinds: &[String]) -> bool {
        ends.is_empty() || kinds.iter().any(|k| ends.contains(&normal_form(k)))
    }

    /// A class or a relation is outside the vocabulary, or an edge outside its domain or codomain.
    pub fn untyped(&self, kinds: &[String], edges: &[EdgeEnds<'_>]) -> bool {
        kinds.iter().any(|k| !self.has_class(k))
            || edges.iter().any(|e| {
                !self
                    .entry(e.name)
                    .filter(|r| r.sort == Sort::Relation)
                    .is_some_and(|r| {
                        Self::admits(&r.domain, e.from) && Self::admits(&r.codomain, e.to)
                    })
            })
    }
}

#[cfg(test)]
mod tests {
    use alloc::string::ToString;
    use alloc::vec;

    use super::*;

    fn v(n: u32, change: Change) -> Version {
        Version {
            n,
            at: 0,
            by: "user".into(),
            change,
        }
    }

    fn s(xs: &[&str]) -> Vec<String> {
        xs.iter().map(ToString::to_string).collect()
    }

    #[test]
    fn version_one_is_the_built_in_vocabulary() {
        let t = Tbox::base();
        assert_eq!(t.version, 1);
        assert_eq!(t.entries().count(), 12);
        assert!(t.has_class("trap") && !t.has_class("debt"));
        let p = t.entry("provenance").unwrap();
        assert!(p.single_valued && p.domain == s(&["attestation"]));
        assert!(t.entry("concerns").unwrap().codomain == s(&["file/component"]));
    }

    #[test]
    fn names_compare_in_normal_form() {
        assert_eq!(normal_form("  De  BT\t x "), "de bt x");
        assert_eq!(well_formed(" Debt ").as_deref(), Some("debt"));
        assert_eq!(well_formed("a\nb"), None, "line break");
        assert_eq!(well_formed("   "), None);
        assert_eq!(well_formed(&"x".repeat(64)).map(|n| n.len()), Some(64));
        assert_eq!(well_formed(&"x".repeat(65)), None);
    }

    #[test]
    fn add_modify_remove_make_versions_2_3_4_and_old_versions_read_back() {
        let debt = Entry::class("Debt");
        let mut dep = Entry::relation(
            "depends_on",
            &["file/component"],
            &["file/component"],
            false,
        );
        let vs = vec![
            v(2, Change::Add(debt)),
            v(3, Change::Add(dep.clone())),
            {
                dep.single_valued = true;
                v(4, Change::Modify(dep))
            },
            v(5, Change::Remove("depends_on".into())),
        ];
        let at = |n| Tbox::at(&vs, n);
        assert_eq!((at(1).version, at(2).version, at(5).version), (1, 2, 5));
        assert!(!at(1).has_class("debt") && at(2).has_class("debt"));
        assert!(!at(3).entry("depends_on").unwrap().single_valued);
        assert!(at(4).entry("depends_on").unwrap().single_valued);
        assert!(at(5).entry("depends_on").is_none() && at(5).is_refused("Depends_On"));
        assert_eq!(Tbox::fold(&vs), at(5));
        let stale = [vs[0].clone(), vs[0].clone()];
        assert_eq!(
            Tbox::fold(&stale).version,
            2,
            "a version that no longer applies is skipped"
        );
    }

    #[test]
    fn adding_a_refused_name_again_unrefuses_it() {
        let t = Tbox::base()
            .apply(2, &Change::Refuse("Debt".into()))
            .unwrap();
        assert!(t.is_refused("debt"));
        let t = t.apply(3, &Change::Add(Entry::class("debt"))).unwrap();
        assert!(!t.is_refused("debt") && t.has_class("debt"));
    }

    #[test]
    fn frozen_entries_refuse_modify_and_remove() {
        let t = Tbox::base();
        let e = Entry::class("trap");
        assert_eq!(t.apply(2, &Change::Modify(e)), Err(Refusal::Frozen));
        assert_eq!(
            t.apply(2, &Change::Remove("concerns".into())),
            Err(Refusal::Frozen)
        );
        assert_eq!(
            t.apply(2, &Change::Add(Entry::class("TRAP"))),
            Err(Refusal::Exists)
        );
        assert_eq!(
            t.apply(2, &Change::Remove("nope".into())),
            Err(Refusal::Unknown)
        );
    }

    #[test]
    fn an_unknown_end_or_a_bad_name_refuses() {
        let t = Tbox::base();
        let r = Entry::relation("uses", &["widget"], &[], false);
        assert_eq!(t.apply(2, &Change::Add(r)), Err(Refusal::UnknownEnd));
        let mut c = Entry::class("debt");
        c.disjoint_with = s(&["widget"]);
        assert_eq!(t.apply(2, &Change::Add(c)), Err(Refusal::UnknownEnd));
        assert_eq!(
            t.apply(2, &Change::Add(Entry::class("a\nb"))),
            Err(Refusal::Invalid)
        );
        assert_eq!(Refusal::UnknownEnd.id(), "memory_vocab_unknown_end");
    }

    #[test]
    fn untyped_flips_with_the_vocabulary_without_touching_knowledge() {
        let kinds = s(&["Debt"]);
        assert!(Tbox::base().untyped(&kinds, &[]));
        let t = Tbox::base()
            .apply(2, &Change::Add(Entry::class("debt")))
            .unwrap();
        assert!(!t.untyped(&kinds, &[]));
        let t = t.apply(3, &Change::Remove("debt".into())).unwrap();
        assert!(t.untyped(&kinds, &[]));
    }

    #[test]
    fn untyped_edges_follow_stored_relations() {
        let k = s(&["finding"]);
        let dep = Entry::relation("depends_on", &[], &[], false);
        let t = Tbox::base().apply(2, &Change::Add(dep)).unwrap();
        let e = [EdgeEnds {
            name: "depends_on",
            from: &k,
            to: &k,
        }];
        assert!(!t.untyped(&k, &e));
        assert!(Tbox::base().untyped(&k, &e));
    }
}
