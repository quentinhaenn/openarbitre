//! Learned duration proposals: similar titles, proposal from corrections (ST-08 specs
//! RG-ST08-1 to 5, `.ctdd/stories/ST-08/`).

use alloc::collections::BTreeSet;
use alloc::string::String;

use arbitre_core::ItemType;

use crate::default_duration;

/// A duration the pilot fixed: the type and title it was fixed on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Correction {
    pub kind: ItemType,
    pub title: String,
    pub minutes: u32,
}

fn fold(c: char) -> Option<&'static str> {
    match c {
        'à' | 'â' | 'ä' => Some("a"),
        'ç' => Some("c"),
        'é' | 'è' | 'ê' | 'ë' => Some("e"),
        'î' | 'ï' => Some("i"),
        'ñ' => Some("n"),
        'ô' | 'ö' => Some("o"),
        'ù' | 'û' | 'ü' => Some("u"),
        'ÿ' => Some("y"),
        'œ' => Some("oe"),
        'æ' => Some("ae"),
        _ => None,
    }
}

/// Lowercase alphanumeric runs of `title`, accents folded.
fn tokens(title: &str) -> BTreeSet<String> {
    let (mut set, mut cur) = (BTreeSet::new(), String::new());
    for c in title.chars().flat_map(char::to_lowercase) {
        if c.is_alphanumeric() {
            cur.push_str(fold(c).unwrap_or(c.encode_utf8(&mut [0; 4])));
        } else if !cur.is_empty() {
            set.insert(core::mem::take(&mut cur));
        }
    }
    if !cur.is_empty() {
        set.insert(cur);
    }
    set
}

/// Same type and token overlap (Jaccard) of at least 1/2; never for an empty token set.
pub fn similar(k1: ItemType, t1: &str, k2: ItemType, t2: &str) -> bool {
    let (a, b) = (tokens(t1), tokens(t2));
    let inter = a.intersection(&b).count();
    k1 == k2 && inter > 0 && 2 * inter >= a.len() + b.len() - inter
}

/// Proposed minutes for a new item: mean of the type default and the similar corrections,
/// rounded half up. Without a similar correction, the default.
// ponytail: linear scan of the history per call; index by token if a history reaches thousands.
pub fn propose(kind: ItemType, title: &str, history: &[Correction]) -> u32 {
    let (mut sum, mut n) = (u64::from(default_duration(kind)), 1u64);
    for c in history {
        if similar(kind, title, c.kind, &c.title) {
            sum += u64::from(c.minutes);
            n += 1;
        }
    }
    u32::try_from((2 * sum + n) / (2 * n)).unwrap_or(u32::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec::Vec;

    const G: ItemType = ItemType::Gesture;

    fn c(kind: ItemType, title: &str, minutes: u32) -> Correction {
        Correction {
            kind,
            title: title.into(),
            minutes,
        }
    }

    #[test]
    fn similar_matches_close_titles_of_the_same_type() {
        assert!(similar(G, "relire le contrat", G, "relire le contrat de Y"));
        assert!(similar(G, "relire le contrat", G, "relire le brief")); // 2 of 4: boundary
        assert!(!similar(
            G,
            "relire le contrat",
            G,
            "relire un brief de plus"
        )); // 1 of 7
        assert!(!similar(G, "envoyer le devis", G, "relire le contrat"));
        assert!(!similar(
            G,
            "relire le contrat",
            ItemType::PendingDecision,
            "relire le contrat"
        ));
    }

    #[test]
    fn similar_ignores_case_accents_and_punctuation() {
        assert!(similar(G, "Relire LE contrât", G, "relire, le contrat!"));
        assert!(similar(G, "Œuvre ÉCRITE", G, "oeuvre ecrite"));
        assert!(!similar(G, "relire", G, "relise"));
        for (accented, plain) in [
            ("çà", "ca"),
            ("ñ", "n"),
            ("î", "i"),
            ("ô", "o"),
            ("ü", "u"),
            ("ÿ", "y"),
            ("æ", "ae"),
        ] {
            assert!(similar(G, accented, G, plain), "{accented}");
        }
    }

    #[test]
    fn similar_is_symmetric_and_never_for_empty_titles() {
        let t = [
            "relire le contrat",
            "relire le contrat de Y",
            "le brief",
            "",
            "!!",
        ];
        for a in t {
            for b in t {
                assert_eq!(similar(G, a, G, b), similar(G, b, G, a), "{a} / {b}");
            }
        }
        assert!(!similar(G, "", G, ""));
        assert!(!similar(G, "!!", G, "!!"));
    }

    #[test]
    fn propose_without_similar_correction_is_the_default() {
        assert_eq!(propose(G, "relire le contrat", &[]), 30);
        assert_eq!(
            propose(ItemType::DatedCommitment, "x", &[c(G, "x", 500)]),
            60
        );
        assert_eq!(
            propose(G, "relire le contrat", &[c(G, "envoyer le devis", 500)]),
            30
        );
    }

    #[test]
    fn propose_moves_halfway_then_converges() {
        let mut h = vec![c(G, "relire le contrat", 120)];
        assert_eq!(propose(G, "relire le contrat de Y", &h), 75); // (30+120)/2
        h.push(c(G, "relire le contrat de Z", 120));
        assert_eq!(propose(G, "relire le contrat", &h), 90); // 270/3
        h.extend((0..97).map(|_| c(G, "relire le contrat", 120)));
        assert_eq!(propose(G, "relire le contrat", &h), 119); // 11910/100
    }

    #[test]
    fn propose_rounds_half_up_and_stays_in_bounds() {
        assert_eq!(propose(G, "a", &[c(G, "a", 31)]), 31); // 30.5 up
        assert_eq!(propose(G, "a", &[c(G, "a", 30)]), 30);
        let big: Vec<_> = (0..70_000).map(|_| c(G, "a", 2400)).collect();
        assert_eq!(propose(G, "a", &big), 2400);
        let small: Vec<_> = (0..70_000).map(|_| c(G, "a", 1)).collect();
        assert_eq!(propose(G, "a", &small), 1);
    }

    #[test]
    fn propose_does_not_depend_on_history_order() {
        let h = [
            c(G, "a b", 10),
            c(G, "a b c", 100),
            c(G, "z", 999),
            c(G, "a b", 55),
        ];
        let mut r = h.clone();
        r.reverse();
        assert_eq!(propose(G, "a b", &h), propose(G, "a b", &r));
    }
}
