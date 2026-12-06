//! Base vocabulary, version 1 (RG-35.8): built in, frozen; `untyped` is derived, never stored
//! (RG-35.9, INV-ST41-8). Stored versions and edits arrive with ST-42.

use alloc::string::String;

pub const VERSION: u32 = 1;

/// Classes of the starting vocabulary (stored names, English; D-1).
pub const KINDS: [&str; 6] = [
    "finding",
    "decision",
    "trap",
    "convention",
    "file/component",
    "session",
];

/// Which classes an end of a relation takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ends {
    Any,
    Kinds(&'static [&'static str]),
}

impl Ends {
    fn admits(self, kinds: &[String]) -> bool {
        match self {
            Self::Any => true,
            Self::Kinds(ks) => kinds.iter().any(|k| ks.contains(&k.as_str())),
        }
    }

    /// Text shown by `vocabulary`.
    pub fn text(self) -> String {
        match self {
            Self::Any => "any".into(),
            Self::Kinds(ks) => ks.join("|"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Relation {
    pub name: &'static str,
    pub domain: Ends,
    pub codomain: Ends,
    pub single_valued: bool,
}

const FILE_OR_SESSION: Ends = Ends::Kinds(&["file/component", "session"]);

pub const RELATIONS: [Relation; 6] = [
    rel("kind_of", FILE_OR_SESSION, Ends::Any, false),
    rel(
        "concerns",
        Ends::Any,
        Ends::Kinds(&["file/component"]),
        false,
    ),
    rel("contradicts", Ends::Any, Ends::Any, false),
    rel("confirms", Ends::Any, Ends::Any, false),
    rel("derived_from", Ends::Any, Ends::Any, false),
    rel(
        "provenance",
        Ends::Kinds(&["attestation"]),
        Ends::Kinds(&["session"]),
        true,
    ),
];

const fn rel(name: &'static str, domain: Ends, codomain: Ends, single_valued: bool) -> Relation {
    Relation {
        name,
        domain,
        codomain,
        single_valued,
    }
}

/// An active edge seen from the knowledge it leaves: its name and the classes of both ends.
#[derive(Debug, Clone, Copy)]
pub struct EdgeEnds<'a> {
    pub name: &'a str,
    pub from: &'a [String],
    pub to: &'a [String],
}

/// A class or a relation is outside the vocabulary, or an edge outside its domain or codomain.
pub fn untyped(kinds: &[String], edges: &[EdgeEnds<'_>]) -> bool {
    kinds.iter().any(|k| !KINDS.contains(&k.as_str()))
        || edges.iter().any(|e| {
            !RELATIONS
                .iter()
                .find(|r| r.name == e.name)
                .is_some_and(|r| r.domain.admits(e.from) && r.codomain.admits(e.to))
        })
}

#[cfg(test)]
mod tests {
    use alloc::vec;
    use alloc::vec::Vec;

    use super::*;

    fn s(xs: &[&str]) -> Vec<String> {
        xs.iter().map(|x| (*x).into()).collect()
    }

    #[test]
    fn a_kind_outside_the_vocabulary_is_untyped() {
        assert!(!untyped(&s(&["finding", "trap"]), &[]));
        assert!(untyped(&s(&["debt"]), &[]));
        assert!(untyped(&s(&["finding", "debt"]), &[]));
        assert!(!untyped(&[], &[]));
    }

    #[test]
    fn an_edge_is_typed_by_name_domain_and_codomain() {
        let k = s(&["finding"]);
        let file = s(&["file/component"]);
        let e = |name, from, to| vec![EdgeEnds { name, from, to }];
        assert!(!untyped(&k, &e("concerns", &k, &file)));
        assert!(untyped(&k, &e("concerns", &k, &k)), "codomain");
        assert!(untyped(&k, &e("depends_on", &k, &k)), "name");
        assert!(!untyped(&file, &e("kind_of", &file, &[])));
        assert!(untyped(&k, &e("kind_of", &k, &[])), "domain");
        assert!(!untyped(&k, &e("contradicts", &k, &k)));
        assert!(untyped(&k, &e("provenance", &k, &k)));
    }
}
