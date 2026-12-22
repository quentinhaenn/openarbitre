//! Carries a base-side anchor across a base move (ST-199, `.ctdd/stories/ST-199/02_specs.md`).
//! `Unmapped` is never a guess and `Err` never means "unchanged". Canonical git `-U0` diff only,
//! see `docs/contract/ST-199.md`.

use alloc::string::String;
use alloc::vec::Vec;

/// A base-side anchor: inclusive 1-based line range, or the gap after a line (0 = top of file).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Anchor {
    Range { start: u32, end: u32 },
    After { line: u32 },
}

/// Result of a carry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Carried {
    Mapped(Anchor),
    Unmapped,
}

/// `line` is the 1-based diff line of the fault.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LineMapError {
    BadHeader { line: usize },
    BadHunk { line: usize },
    HunkOrder { line: usize },
    BadAnchor,
    Overflow,
}

/// Sections of one parsed diff (git format, `-U0`): parse once, carry many anchors.
///
/// ```text
/// let map = LineMap::parse(&diff)?;          // diff made by CANON
/// map.carry("src/f.rs", Anchor::Range { start: 794, end: 794 })?
/// // -> Mapped(moved anchor) | Unmapped; Err is never "unchanged"
/// ```
///
/// The anchor path is the base (old) path; a rename or a binary change gives `Unmapped`.
/// Command, caller duties and rules: `docs/contract/ST-199.md`.
#[derive(Debug, Clone)]
pub struct LineMap {
    sections: Vec<Section>,
}

/// One old-side hunk: start `a`, count `b`, delta `d` = new count - old count.
#[derive(Debug, Clone, Copy)]
struct Hunk {
    a: u32,
    b: u32,
    d: i64,
}

impl Hunk {
    /// First old line the hunk covers (RG-ST199-2).
    fn pos(&self) -> u64 {
        u64::from(self.a).saturating_add(u64::from(self.b == 0))
    }
}

#[derive(Debug, Clone)]
struct Section {
    old: Option<String>,
    new: Option<String>,
    gone: bool,
    hunks: Vec<Hunk>,
}

/// Header facts of a section being read; `finish` applies the path rules (RG-ST199-2).
#[derive(Default)]
struct Builder {
    fallback: Option<String>,
    minus: Option<Option<String>>,
    plus: Option<Option<String>>,
    rename_from: Option<String>,
    rename_to: Option<String>,
    copy_from: Option<String>,
    copy_to: Option<String>,
    new_file: bool,
    deleted: bool,
    binary: bool,
    hunks: Vec<Hunk>,
}

impl Builder {
    fn finish(self) -> Section {
        let gone = self.rename_from.is_some()
            || self.deleted
            || self.binary
            || matches!(self.plus, Some(None));
        let old = if self.copy_from.is_some() || self.new_file {
            None
        } else {
            self.rename_from
                .or(self.minus.unwrap_or(self.fallback.clone()))
        };
        let new = self
            .plus
            .unwrap_or_else(|| self.rename_to.or(self.copy_to).or(self.fallback));
        Section {
            old,
            new,
            gone,
            hunks: self.hunks,
        }
    }
}

/// C-unquote of a whole `"..."` value (RG-ST199-2).
fn unquote(s: &str) -> Option<String> {
    let inner = s.strip_prefix('"')?.strip_suffix('"')?;
    let mut out = Vec::new();
    let mut it = inner.bytes();
    while let Some(c) = it.next() {
        match c {
            b'"' => return None,
            b'\\' => {
                let e = it.next()?;
                out.push(match e {
                    b'\\' | b'"' => e,
                    b't' => 9,
                    b'n' => 10,
                    b'a' => 7,
                    b'b' => 8,
                    b'f' => 12,
                    b'r' => 13,
                    b'v' => 11,
                    b'0'..=b'3' => {
                        let oct = [e, it.next()?, it.next()?];
                        u8::from_str_radix(core::str::from_utf8(&oct).ok()?, 8).ok()?
                    }
                    _ => return None,
                });
            }
            _ => out.push(c),
        }
    }
    String::from_utf8(out).ok()
}

/// A plain or quoted path (`rename from`, `copy to`, ...).
fn bare_path(v: &str) -> Option<String> {
    if v.starts_with('"') {
        unquote(v)
    } else {
        Some(v.into())
    }
}

/// `---` / `+++` value: `None` inside is `/dev/null`; outer `None` is malformed.
fn side(v: &str, prefix: &str) -> Option<Option<String>> {
    if v.starts_with('"') {
        return Some(Some(unquote(v)?.strip_prefix(prefix)?.into()));
    }
    let v = v.split_once('\t').map_or(v, |(p, _)| p);
    if v == "/dev/null" {
        return Some(None);
    }
    Some(Some(v.strip_prefix(prefix)?.into()))
}

/// RG-ST199-2.a: path of a `diff --git a/X b/X` line, if both halves agree.
fn fallback_path(rest: &str) -> Option<String> {
    if rest.starts_with('"') {
        let (l, r) = rest.split_at_checked(rest.find("\" \"")?.saturating_add(1))?;
        let l = unquote(l)?;
        let r = unquote(r.strip_prefix(' ')?)?;
        let (l, r) = (l.strip_prefix("a/")?, r.strip_prefix("b/")?);
        return (l == r).then(|| l.into());
    }
    rest.match_indices(" b/").find_map(|(i, _)| {
        let x = rest.get(..i)?.strip_prefix("a/")?;
        (rest.get(i..)?.strip_prefix(" b/")? == x).then(|| x.into())
    })
}

fn digits(s: &str) -> Option<u32> {
    if s.is_empty() || !s.bytes().all(|c| c.is_ascii_digit()) {
        return None;
    }
    s.parse().ok()
}

/// `A[,B]`: count omitted means 1.
fn span(s: &str) -> Option<(u32, u32)> {
    match s.split_once(',') {
        Some((a, b)) => Some((digits(a)?, digits(b)?)),
        None => Some((digits(s)?, 1)),
    }
}

/// `@@ -A[,B] +C[,D] @@ ...` (RG-ST199-3).
fn hunk(l: &str) -> Option<Hunk> {
    let mut it = l.strip_prefix("@@ -")?.splitn(3, ' ');
    let (a, b) = span(it.next()?)?;
    // ponytail: `+C` syntax-checked only; ceiling: an inconsistent `+C`; upgrade: check it against the running delta.
    let (_, d) = span(it.next()?.strip_prefix('+')?)?;
    let tail = it.next()?;
    if tail != "@@" && !tail.starts_with("@@ ") {
        return None;
    }
    if (a == 0 && b > 0) || (b == 0 && d == 0) {
        return None;
    }
    Some(Hunk {
        a,
        b,
        d: i64::from(d).checked_sub(i64::from(b))?,
    })
}

/// Reads one header line of a section (RG-ST199-2).
fn header(b: &mut Builder, l: &str, line: usize) -> Result<(), LineMapError> {
    let bad = LineMapError::BadHeader { line };
    if let Some(v) = l.strip_prefix("--- ") {
        b.minus = Some(side(v, "a/").ok_or(bad)?);
    } else if let Some(v) = l.strip_prefix("+++ ") {
        b.plus = Some(side(v, "b/").ok_or(bad)?);
    } else if let Some(v) = l.strip_prefix("rename from ") {
        b.rename_from = Some(bare_path(v).ok_or(bad)?);
    } else if let Some(v) = l.strip_prefix("rename to ") {
        b.rename_to = Some(bare_path(v).ok_or(bad)?);
    } else if let Some(v) = l.strip_prefix("copy from ") {
        b.copy_from = Some(bare_path(v).ok_or(bad)?);
    } else if let Some(v) = l.strip_prefix("copy to ") {
        b.copy_to = Some(bare_path(v).ok_or(bad)?);
    } else if l.starts_with("deleted file mode") {
        b.deleted = true;
    } else if l.starts_with("new file mode") {
        b.new_file = true;
    } else if l.starts_with("Binary files ") || l.starts_with("GIT binary patch") {
        b.binary = true;
    }
    Ok(())
}

impl LineMap {
    /// Parses a git `-U0` diff; see `docs/contract/ST-199.md`.
    pub fn parse(diff: &str) -> Result<LineMap, LineMapError> {
        let mut sections = Vec::new();
        let mut cur: Option<Builder> = None;
        for (i, raw) in diff.split('\n').enumerate() {
            let line = i.saturating_add(1);
            let l = raw.strip_suffix('\r').unwrap_or(raw);
            if let Some(rest) = l.strip_prefix("diff --git ") {
                sections.extend(cur.take().map(Builder::finish));
                cur = Some(Builder {
                    fallback: fallback_path(rest),
                    ..Builder::default()
                });
                continue;
            }
            let Some(b) = cur.as_mut() else {
                if l.trim().is_empty() {
                    continue;
                }
                return Err(LineMapError::BadHeader { line });
            };
            // ponytail: hunk body lines are not checked; ceiling: a short body; upgrade: count `-`/`+` lines.
            if l.starts_with("@@") {
                let h = hunk(l).ok_or(LineMapError::BadHunk { line })?;
                if let Some(p) = b.hunks.last() {
                    let end = p.pos().saturating_add(u64::from(p.b));
                    if h.pos() <= p.pos() || h.pos() < end {
                        return Err(LineMapError::HunkOrder { line });
                    }
                }
                b.hunks.push(h);
            } else if b.hunks.is_empty() {
                header(b, l, line)?;
            }
        }
        sections.extend(cur.map(Builder::finish));
        Ok(LineMap { sections })
    }

    /// Base-side anchor of every hunk, with its base path, in diff order. Created files, binary
    /// and mode-only sections have none. A range whose end does not fit gets `end: 0`, which
    /// `carry` refuses (`BadAnchor`).
    pub fn anchors(&self) -> impl Iterator<Item = (&str, Anchor)> {
        self.sections.iter().flat_map(|s| {
            s.old.iter().flat_map(|path| {
                s.hunks.iter().map(move |h| {
                    let anchor = if h.b == 0 {
                        Anchor::After { line: h.a }
                    } else {
                        Anchor::Range {
                            start: h.a,
                            end: h.a.checked_add(h.b.saturating_sub(1)).unwrap_or(0),
                        }
                    };
                    (path.as_str(), anchor)
                })
            })
        })
    }

    /// Carries a base-side anchor of `path` through the diff; `Unmapped` is never a guess.
    pub fn carry(&self, path: &str, anchor: Anchor) -> Result<Carried, LineMapError> {
        if let Anchor::Range { start, end } = anchor
            && (start == 0 || end < start)
        {
            return Err(LineMapError::BadAnchor);
        }
        let is = |p: &Option<String>| p.as_deref() == Some(path);
        if self.sections.iter().any(|s| is(&s.new) && !is(&s.old)) {
            return Ok(Carried::Unmapped);
        }
        let mut own = self.sections.iter().filter(|s| is(&s.old));
        let Some(sec) = own.next() else {
            return Ok(Carried::Mapped(anchor));
        };
        if own.next().is_some() || sec.gone {
            return Ok(Carried::Unmapped);
        }
        let (lo, hi) = match anchor {
            Anchor::Range { start, end } => (start, end),
            Anchor::After { line } => (line, line),
        };
        let range = matches!(anchor, Anchor::Range { .. });
        let mut shift = 0i64;
        for h in &sec.hunks {
            let first = u64::from(h.a);
            let last = first.saturating_add(u64::from(h.b)).saturating_sub(1);
            let ins = h.b == 0;
            let (before, after) = match (range, ins) {
                (_, false) => (last < u64::from(lo), first > u64::from(hi)),
                (true, true) => (first < u64::from(lo), first >= u64::from(hi)),
                (false, true) => (first < u64::from(lo), first > u64::from(lo)),
            };
            if before {
                shift = shift.checked_add(h.d).ok_or(LineMapError::Overflow)?;
            } else if !after {
                return Ok(Carried::Unmapped);
            }
        }
        let mv = |n: u32| {
            i64::from(n)
                .checked_add(shift)
                .and_then(|v| u32::try_from(v).ok())
                .ok_or(LineMapError::Overflow)
        };
        let (s, e) = (mv(lo)?, mv(hi)?);
        Ok(Carried::Mapped(if range {
            Anchor::Range { start: s, end: e }
        } else {
            Anchor::After { line: s }
        }))
    }
}
