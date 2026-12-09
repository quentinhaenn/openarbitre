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

/// One side (a tree's zones files): `declared` is false when it had none.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Side {
    declared: bool,
    patterns: Vec<(Zone, String)>,
}

/// The sides compared (ST-115) and the always-`Full` list; a side without a zones file makes every path `Full`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Zones {
    sides: Vec<Side>,
    full: Vec<String>,
    all_full: bool,
}

impl Default for Zones {
    /// One undeclared side: every path `Full`.
    fn default() -> Self {
        Zones {
            sides: vec![Side::default()],
            full: Vec::new(),
            all_full: false,
        }
    }
}

impl Zones {
    /// Strictest of the sides: a path's zone is the strictest of `self` and `other`, each side
    /// defaulting to `Full` (ST-115 AC-1). Chainable for the third side (base, head, tip).
    pub fn strictest(&self, other: &Zones) -> Zones {
        Zones {
            sides: [self.sides.clone(), other.sides.clone()].concat(),
            full: [self.full.clone(), other.full.clone()].concat(),
            all_full: self.all_full || other.all_full,
        }
    }

    /// Adds the `Full` list of a `scripts/full-paths.toml` text (`None` when absent): those paths
    /// are `Full` whatever the zones say; a malformed text makes every path `Full` (ST-115 AC-2).
    pub fn with_full_paths(mut self, text: Option<&str>) -> Zones {
        let Some(text) = text else { return self };
        match parse(&[("full-paths", text)]) {
            Ok(list) if list.sides[0].patterns.iter().all(|(z, _)| *z == Zone::Full) => {
                self.full
                    .extend(list.sides[0].patterns.iter().map(|(_, p)| p.clone()));
            }
            _ => self.all_full = true,
        }
        self
    }

    /// Every path `Full` (an unreadable full-paths list).
    pub fn all_full(mut self) -> Zones {
        self.all_full = true;
        self
    }

    fn declared(&self) -> bool {
        self.sides.iter().any(|s| s.declared)
    }
}

/// The paths of `files` whose zone under `head` is less strict than under `base`; sorted (ST-115 AC-6).
pub fn lowered(base: &Zones, head: &Zones, files: &[String]) -> Vec<String> {
    let set: BTreeSet<&String> = files
        .iter()
        .filter(|f| zone_of(f, head) > zone_of(f, base))
        .collect();
    set.into_iter().cloned().collect()
}

/// Reads `(path, text)` zones files; any bad file fails the whole read.
pub fn parse<P: AsRef<str>, T: AsRef<str>>(files: &[(P, T)]) -> Result<Zones, ZonesError> {
    let mut zones = Zones {
        sides: vec![Side {
            declared: !files.is_empty(),
            patterns: Vec::new(),
        }],
        ..Zones::default()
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
                zones.sides[0].patterns.push((zone, p.to_string()));
            }
        }
    }
    Ok(zones)
}

/// The strictest zone of a pattern covering `path` on a single side; `None` when none covers it.
pub fn covered_zone(path: &str, zones: &Zones) -> Option<Zone> {
    zones
        .sides
        .iter()
        .flat_map(|s| &s.patterns)
        .filter(|(_, p)| glob(p, path))
        .map(|(z, _)| *z)
        .min()
}

/// Full-paths list first, else the strictest over the sides; an uncovered path or side is `Full`.
pub fn zone_of(path: &str, zones: &Zones) -> Zone {
    if zones.all_full || zones.full.iter().any(|p| glob(p, path)) {
        return Zone::Full;
    }
    zones
        .sides
        .iter()
        .map(|s| {
            let side = Zones {
                sides: vec![s.clone()],
                ..Zones::default()
            };
            covered_zone(path, &side).unwrap_or(Zone::Full)
        })
        .min()
        .unwrap_or(Zone::Full)
}

/// The distinct zones of `changed`, `Full` first; no zones file gives `[]`.
pub fn summarize(zones: &Zones, changed: &[String]) -> Vec<Zone> {
    if !zones.declared() {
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
