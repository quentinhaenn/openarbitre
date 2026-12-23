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

    pub fn declared(&self) -> bool {
        self.sides.iter().any(|s| s.declared)
    }
}

/// The paths of `files` whose zone under `head` is less strict than under `base`; sorted (ST-115 AC-6).
pub fn lowered(base: &Zones, head: &Zones, files: &[String]) -> Vec<String> {
    // Same sides: only a path `Full` by the base's list can differ (skips the pattern scan).
    let same_sides = base.sides == head.sides;
    let set: BTreeSet<&String> = files
        .iter()
        .filter(|f| !same_sides || in_full_list(f, base))
        .filter(|f| zone_of(f, head) > zone_of(f, base))
        .collect();
    set.into_iter().cloned().collect()
}

fn in_full_list(path: &str, zones: &Zones) -> bool {
    zones.all_full || zones.full.iter().any(|p| glob(p, path))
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
    zones.sides.iter().filter_map(|s| side_zone(path, s)).min()
}

fn side_zone(path: &str, side: &Side) -> Option<Zone> {
    side.patterns
        .iter()
        .filter(|(_, p)| glob(p, path))
        .map(|(z, _)| *z)
        .min()
}

/// As `zone_of`, but `None` for a path nothing covers (triage sort, ST-181).
pub fn declared_zone(path: &str, zones: &Zones) -> Option<Zone> {
    if in_full_list(path, zones) {
        return Some(Zone::Full);
    }
    covered_zone(path, zones)
}

/// Full-paths list first, else the strictest over the sides; an uncovered path or side is `Full`.
pub fn zone_of(path: &str, zones: &Zones) -> Zone {
    if in_full_list(path, zones) {
        return Zone::Full;
    }
    zones
        .sides
        .iter()
        .map(|s| side_zone(path, s).unwrap_or(Zone::Full))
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
    // ST-115 T-3: a trailing `/` means the files under that directory (`dir/**`)
    // The literal text before the first wildcard must open the path: cheap reject.
    if !path.starts_with(&pattern[..pattern.find(['*', '?']).unwrap_or(pattern.len())]) {
        return false;
    }
    let mut p: Vec<&str> = pattern.split('/').collect();
    if p.last() == Some(&"") {
        *p.last_mut().unwrap() = "**";
    }
    let s: Vec<&str> = path.split('/').collect();
    segments(&p, &s)
}

/// DP over (pattern segment i, path segment j), rolled over i: O(|p| x |s|). ST-115 T-3.
fn segments(p: &[&str], s: &[&str]) -> bool {
    let (m, n) = (p.len(), s.len());
    // `next[j]`: p[i+1..] matches s[j..]; starts as the empty pattern.
    let mut next = vec![false; n + 1];
    next[n] = true;
    for i in (0..m).rev() {
        let mut cur = vec![false; n + 1];
        if p[i] == "**" {
            if i + 1 == m {
                // A trailing `**` needs at least one segment.
                cur[..n].fill(true);
            } else {
                cur[n] = next[n];
                for j in (0..n).rev() {
                    cur[j] = next[j] || cur[j + 1];
                }
            }
        } else {
            for j in 0..n {
                cur[j] = next[j + 1] && seg_match(p[i], s[j]);
            }
        }
        next = cur;
    }
    next[0]
}

/// Literal segments compare as text (hot path); wildcards go through `segment`.
fn seg_match(p: &str, s: &str) -> bool {
    if p.contains(['*', '?']) {
        segment(&chars(p), &chars(s))
    } else {
        p == s
    }
}

fn chars(s: &str) -> Vec<char> {
    s.chars().collect()
}

/// Two-pointer wildcard match of one segment (`*`, `?`, literal). ST-115 T-3.
fn segment(p: &[char], s: &[char]) -> bool {
    let (mut i, mut j) = (0, 0);
    // Last `*` seen in `p` and the `s` position it currently absorbs up to.
    let (mut star, mut mark) = (None, 0);
    while j < s.len() {
        if i < p.len() && p[i] == '*' {
            star = Some(i);
            mark = j;
            i += 1;
        } else if i < p.len() && (p[i] == '?' || p[i] == s[j]) {
            i += 1;
            j += 1;
        } else if let Some(si) = star {
            i = si + 1;
            mark += 1;
            j = mark;
        } else {
            return false;
        }
    }
    p[i..].iter().all(|&c| c == '*')
}
