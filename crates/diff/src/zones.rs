//! The zones convention of `.ctdd/stories/*/zones.toml` (CONTRIBUTING.md "Zones"), pure (ST-64 RG-ST64-3).

use std::collections::BTreeSet;

use toml_edit::Document;

/// Strictest first: the derived order is the order of `summarize` and of "strictest wins".
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Zone {
    Full,
    Std,
    Gen,
}

impl Zone {
    pub fn as_str(self) -> &'static str {
        match self {
            Zone::Full => "Full",
            Zone::Std => "Std",
            Zone::Gen => "Gen",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        [Zone::Full, Zone::Std, Zone::Gen]
            .into_iter()
            .find(|z| z.as_str() == s)
    }
}

/// Why a zones file is unreadable; the message names the file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ZonesError(pub String);

/// Every pattern of every zones file; `declared` is false when there was no file.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Zones {
    declared: bool,
    patterns: Vec<(Zone, String)>,
}

impl Zones {
    /// Strictest of the sides: a path's zone is the strictest of `self` and `other`, each side
    /// defaulting to `Full` (ST-115 AC-1). Chainable for the third side (base, head, tip).
    // STUB (ST-115 T-1): still the old concatenation.
    pub fn strictest(&self, other: &Zones) -> Zones {
        Zones {
            declared: self.declared || other.declared,
            patterns: [self.patterns.clone(), other.patterns.clone()].concat(),
        }
    }

    /// Adds the `Full` list of a `scripts/full-paths.toml` text (`None` when absent): those paths
    /// are `Full` whatever the zones say; a malformed text makes every path `Full` (ST-115 AC-2).
    // STUB (ST-115 T-2): ignores the list.
    pub fn with_full_paths(self, _text: Option<&str>) -> Zones {
        self
    }
}

/// The paths of `files` whose zone under `head` is less strict than under `base`; sorted (ST-115 AC-6).
// STUB (ST-115 T-1): lowers nothing.
pub fn lowered(_base: &Zones, _head: &Zones, _files: &[String]) -> Vec<String> {
    Vec::new()
}

/// Reads `(path, text)` zones files; any bad file fails the whole read.
pub fn parse<P: AsRef<str>, T: AsRef<str>>(files: &[(P, T)]) -> Result<Zones, ZonesError> {
    let mut zones = Zones {
        declared: !files.is_empty(),
        patterns: Vec::new(),
    };
    for (path, text) in files {
        let path = path.as_ref();
        let bad = |why: String| ZonesError(format!("{path}: {why}"));
        let doc = Document::parse(text.as_ref())
            .map_err(|e| bad(format!("unreadable TOML ({})", e.message())))?;
        for (key, item) in doc.as_table() {
            let zone = Zone::parse(key)
                .ok_or_else(|| bad(format!("unknown key {key:?} (expected: Full, Std, Gen)")))?;
            let list = item
                .as_array()
                .and_then(|a| a.iter().map(|v| v.as_str()).collect::<Option<Vec<_>>>())
                .ok_or_else(|| bad(format!("{key} must be a list of patterns")))?;
            for p in list {
                if p.contains('[') {
                    return Err(bad(format!(
                        "pattern {p:?}: bracket sets are not supported"
                    )));
                }
                zones.patterns.push((zone, p.to_string()));
            }
        }
    }
    Ok(zones)
}

/// The strictest zone of a pattern covering `path`; `None` when no pattern covers it.
pub fn covered_zone(path: &str, zones: &Zones) -> Option<Zone> {
    zones
        .patterns
        .iter()
        .filter(|(_, p)| glob(p, path))
        .map(|(z, _)| *z)
        .min()
}

/// The strictest zone of a pattern covering `path`; uncovered is `Full`.
pub fn zone_of(path: &str, zones: &Zones) -> Zone {
    covered_zone(path, zones).unwrap_or(Zone::Full)
}

/// The distinct zones of `changed`, `Full` first; no zones file gives `[]`.
pub fn summarize(zones: &Zones, changed: &[String]) -> Vec<Zone> {
    if !zones.declared {
        return Vec::new();
    }
    let set: BTreeSet<Zone> = changed.iter().map(|p| zone_of(p, zones)).collect();
    set.into_iter().collect()
}

/// `PurePosixPath.full_match`: `*` and `?` stay in a segment, a `**` segment covers
/// zero or more segments (at least one when last); every other character is literal.
pub fn glob(pattern: &str, path: &str) -> bool {
    let p: Vec<&str> = pattern.split('/').collect();
    let s: Vec<&str> = path.split('/').collect();
    segments(&p, &s)
}

fn segments(p: &[&str], s: &[&str]) -> bool {
    match p.split_first() {
        None => s.is_empty(),
        Some((&"**", [])) => !s.is_empty(),
        Some((&"**", rest)) => (0..=s.len()).any(|i| segments(rest, &s[i..])),
        Some((seg, rest)) => s.split_first().is_some_and(|(first, tail)| {
            segment(&chars(seg), &chars(first)) && segments(rest, tail)
        }),
    }
}

fn chars(s: &str) -> Vec<char> {
    s.chars().collect()
}

fn segment(p: &[char], s: &[char]) -> bool {
    match p.split_first() {
        None => s.is_empty(),
        Some(('*', rest)) => (0..=s.len()).any(|i| segment(rest, &s[i..])),
        Some(('?', rest)) => s.split_first().is_some_and(|(_, tail)| segment(rest, tail)),
        Some((c, rest)) => s
            .split_first()
            .is_some_and(|(d, tail)| c == d && segment(rest, tail)),
    }
}
