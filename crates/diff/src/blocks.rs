//! Canonical diff, segmentation into blocks and fragments, content hash, anchors (ST-206 T-8,
//! RG-ST206-15 to 24, 47, 48, 50). `CANON_ARGS` is ST-199's `canon-2`; B.1 never edits it alone.

use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Stdio;

use anvil_core::{Anchor, Carried, LineMap, LineMapError};

use sha2::{Digest, Sha256};

use crate::model::{Block, Fragment, Range, Side, Symbols, Unreadable};
use crate::reads::ReadError;

/// Tokens of `canon-2` between `git` and `<old> <new> --` (`docs/contract/ST-199.md`, parity test).
pub const CANON_ARGS: [&str; 37] = [
    "--no-replace-objects",
    "--no-lazy-fetch",
    "--attr-source=4b825dc642cb6eb9a060e54bf8d69288fbee4904",
    "-c",
    "core.quotepath=off",
    "-c",
    "core.attributesFile=/dev/null",
    "-c",
    "core.bigFileThreshold=2g",
    "-c",
    "diff.renames=true",
    "-c",
    "diff.renameLimit=1000",
    "-c",
    "diff.relative=",
    "-c",
    "diff.noprefix=false",
    "-c",
    "diff.external=",
    "-c",
    "diff.mnemonicPrefix=false",
    "diff",
    "-U0",
    "--inter-hunk-context=0",
    "--no-ext-diff",
    "--no-textconv",
    "--no-color",
    "--full-index",
    "--submodule=short",
    "--ignore-submodules=none",
    "-O/dev/null",
    "--diff-algorithm=histogram",
    "--indent-heuristic",
    "--find-renames=50%",
    "--no-relative",
    "--src-prefix=a/",
    "--dst-prefix=b/",
];

/// More sections than this: `change_too_large` (RG-28).
pub const MAX_SECTIONS: usize = 300;
/// More fragments than this, counted from hunk headers: `too_many_fragments` (RG-50).
pub const MAX_FRAGMENTS: usize = 20_000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SegError {
    /// Git failed or could not run (first stderr line).
    Git(String),
    /// Git below 2.45.0 or unparseable (RG-54), with the binary's path and version.
    GitUnsupported(String),
    /// `info/attributes` of the common git dir is non-empty or unreadable (RG-55).
    UnsafeAttributes,
    /// Malformed diff structure (bad hunk header, truncated section).
    Malformed(String),
    TooManyFragments,
    /// Git output or the projected comparison is over its byte cap (id `comparison_too_large`, RG-50).
    TooLarge,
    /// A revision that is not 40 lowercase hex (RG-29).
    InvalidRev,
    /// A partial clone: refused before any diff (RG-49).
    PartialCloneUnsupported,
}

impl SegError {
    pub fn id(&self) -> &'static str {
        match self {
            Self::Git(_) => "segmentation_failed",
            Self::GitUnsupported(_) => "git_unsupported",
            Self::UnsafeAttributes => "unsafe_attributes",
            Self::Malformed(_) => "segmentation_failed",
            Self::TooManyFragments => "too_many_fragments",
            Self::TooLarge => "comparison_too_large",
            Self::InvalidRev => "invalid_rev",
            Self::PartialCloneUnsupported => "partial_clone_unsupported",
        }
    }
}

/// Runs git with stdout cut at `cap` bytes (more is `TooLarge`, child killed); the exit status is left to the caller.
pub(crate) fn run_git_output(
    root: &Path,
    args: &[&str],
    cap: u64,
) -> Result<std::process::Output, SegError> {
    let bin = crate::checkout::git_binary().map_err(|e| match e {
        ReadError::GitUnsupported(d) => SegError::GitUnsupported(d),
        ReadError::Git(d) => SegError::Git(d),
        other => SegError::Git(format!("{other:?}")),
    })?;
    let mut child = crate::repo::git_prog(&bin.path, root, args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| SegError::Git(format!("cannot run git ({e})")))?;
    let mut buf = Vec::new();
    let read = child
        .stdout
        .take()
        .map(|o| o.take(cap.saturating_add(1)).read_to_end(&mut buf));
    if buf.len() as u64 > cap {
        let _ = child.kill();
        let _ = child.wait();
        return Err(SegError::TooLarge);
    }
    let mut out = child
        .wait_with_output()
        .map_err(|e| SegError::Git(format!("cannot run git ({e})")))?;
    if let Some(Err(e)) = read {
        return Err(SegError::Git(format!("cannot read git output ({e})")));
    }
    out.stdout = buf;
    Ok(out)
}

fn run_git_capped(root: &Path, args: &[&str], cap: u64) -> Result<Vec<u8>, SegError> {
    let out = run_git_output(root, args, cap)?;
    if out.status.success() {
        return Ok(out.stdout);
    }
    let err = String::from_utf8_lossy(&out.stderr);
    Err(SegError::Git(
        err.lines().next().unwrap_or("git failed").into(),
    ))
}

fn run_git(root: &Path, args: &[&str]) -> Result<Vec<u8>, SegError> {
    run_git_capped(root, args, MAX_GIT_BYTES)
}

/// Cap on bytes read from one git stdout (RG-50): more is `SegError::TooLarge`.
pub const MAX_GIT_BYTES: u64 = 256 * 1024 * 1024;

/// `info/attributes` of the common git dir named by `rev-parse --git-common-dir` output `out` (raw bytes).
pub fn common_dir_attributes(root: &Path, out: &[u8]) -> PathBuf {
    crate::checkout::common_dir_of(root, out).join("info/attributes")
}

/// `checkout::partial_clone_guard` as a segmentation error (RG-49).
pub(crate) fn partial_clone_guard(root: &Path) -> Result<(), SegError> {
    crate::checkout::partial_clone_guard(root).map_err(|e| match e {
        ReadError::PartialCloneUnsupported => SegError::PartialCloneUnsupported,
        ReadError::GitUnsupported(d) => SegError::GitUnsupported(d),
        ReadError::Git(d) => SegError::Git(d),
        other => SegError::Git(format!("{other:?}")),
    })
}

/// Refuses when the common git dir's `info/attributes` is non-empty or cannot be checked; never writes (RG-55).
pub fn attributes_guard(root: &Path) -> Result<(), SegError> {
    let args = [
        "--no-replace-objects",
        "--no-lazy-fetch",
        "rev-parse",
        "--git-common-dir",
    ];
    let out = run_git(root, &args).map_err(|e| match e {
        SegError::Git(_) => SegError::UnsafeAttributes,
        other => other,
    })?;
    let file = common_dir_attributes(root, &out);
    match std::fs::metadata(&file) {
        Ok(m) if m.is_file() && m.len() == 0 => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            // a dangling symlink also reads as NotFound through `metadata`
            match std::fs::symlink_metadata(&file) {
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
                _ => Err(SegError::UnsafeAttributes),
            }
        }
        _ => Err(SegError::UnsafeAttributes),
    }
}

fn canon_run(
    root: &Path,
    extra: &[&str],
    base: &str,
    head: &str,
    cap: u64,
) -> Result<Vec<u8>, SegError> {
    partial_clone_guard(root)?;
    attributes_guard(root)?;
    let mut args: Vec<&str> = CANON_ARGS.to_vec();
    args.extend_from_slice(extra);
    args.extend_from_slice(&[base, head, "--"]);
    run_git_capped(root, &args, cap)
}

/// `canon_diff` reading at most `cap` bytes of git output.
pub fn canon_diff_capped(
    root: &Path,
    base: &str,
    head: &str,
    cap: u64,
) -> Result<Vec<u8>, SegError> {
    canon_run(root, &[], base, head, cap)
}

/// Raw bytes of `CANON` between two 40-hex commits, run from `root` (RG-15, 48, 49, 54, 55).
pub fn canon_diff(root: &Path, base: &str, head: &str) -> Result<Vec<u8>, SegError> {
    canon_diff_capped(root, base, head, MAX_GIT_BYTES)
}

/// `CANON` with rename detection off and `extra` (ST-208 RG-208-38): a renamed file reads as deleted
/// and created, so its new path and all its lines are seen.
pub fn canon_diff_no_renames(
    root: &Path,
    extra: &[&str],
    base: &str,
    head: &str,
) -> Result<Vec<u8>, SegError> {
    let extra = [&["--no-renames"], extra].concat();
    canon_run(root, &extra, base, head, MAX_GIT_BYTES)
}

/// Sections of `CANON` between the commits, from `--raw -z`, before the text is read (RG-28).
pub fn section_count(root: &Path, base: &str, head: &str) -> Result<usize, SegError> {
    let out = canon_run(root, &["--raw", "-z"], base, head, MAX_GIT_BYTES)?;
    let mut toks = out.split(|b| *b == 0).filter(|t| !t.is_empty());
    let mut n = 0;
    while let Some(t) = toks.next() {
        if t.first() != Some(&b':') {
            break; // -U0 appends the patch after the raw entries
        }
        n += 1;
        let paths = match t.split(|b| *b == b' ').next_back().and_then(|s| s.first()) {
            Some(b'R' | b'C') => 2,
            _ => 1,
        };
        for _ in 0..paths {
            toks.next();
        }
    }
    Ok(n)
}

fn bad<T>(what: &str) -> Result<T, SegError> {
    Err(SegError::Malformed(what.into()))
}

/// C-style unquote of a git path; returns the bytes and the rest after the closing quote.
fn unquote(s: &[u8]) -> Result<(Vec<u8>, &[u8]), SegError> {
    let mut out = Vec::new();
    let mut i = 1;
    while i < s.len() {
        match s[i] {
            b'"' => return Ok((out, &s[i + 1..])),
            b'\\' => {
                i += 1;
                let c = *s.get(i).ok_or(SegError::Malformed("quote".into()))?;
                match c {
                    b'0'..=b'3' => {
                        let o = s.get(i..i + 3).ok_or(SegError::Malformed("octal".into()))?;
                        if !o.iter().all(|d| (b'0'..=b'7').contains(d)) {
                            return bad("octal");
                        }
                        out.push(o.iter().fold(0u8, |a, d| (a << 3) | (d - b'0')));
                        i += 2;
                    }
                    b'a' => out.push(7),
                    b'b' => out.push(8),
                    b'f' => out.push(12),
                    b'n' => out.push(b'\n'),
                    b'r' => out.push(b'\r'),
                    b't' => out.push(b'\t'),
                    b'v' => out.push(11),
                    b'\\' | b'"' => out.push(c),
                    _ => return bad("escape"),
                }
            }
            c => out.push(c),
        }
        i += 1;
    }
    bad("unterminated quote")
}

/// A path field: quoted or raw (a single trailing TAB dropped).
fn path_field(s: &[u8]) -> Result<Vec<u8>, SegError> {
    if s.first() == Some(&b'"') {
        return Ok(unquote(s)?.0);
    }
    Ok(s.strip_suffix(b"\t").unwrap_or(s).to_vec())
}

fn strip_prefix(p: Vec<u8>, pre: &[u8]) -> Vec<u8> {
    p.strip_prefix(pre).map(<[u8]>::to_vec).unwrap_or(p)
}

/// `(old, new)` paths of a `diff --git` line, prefixes removed.
fn git_line_paths(rest: &[u8]) -> Result<(Vec<u8>, Vec<u8>), SegError> {
    let (a, b) = if rest.first() == Some(&b'"') {
        let (a, r) = unquote(rest)?;
        (a, path_field(r.strip_prefix(b" ").unwrap_or(r))?)
    } else if rest.last() == Some(&b'"') {
        let at = rest
            .windows(4)
            .rposition(|w| w == b" \"b/")
            .ok_or(SegError::Malformed("diff line".into()))?;
        (rest[..at].to_vec(), path_field(&rest[at + 1..])?)
    } else if rest.len() % 2 == 1 && rest.len() > 5 {
        let n = (rest.len() - 5) / 2;
        (rest[..n + 2].to_vec(), rest[n + 3..].to_vec())
    } else {
        return bad("diff line");
    };
    Ok((strip_prefix(a, b"a/"), strip_prefix(b, b"b/")))
}

/// `(start, count)` of `-A[,B]` / `+C[,D]`.
fn range_spec(s: &[u8], sign: u8) -> Result<(u64, u64), SegError> {
    let s = s
        .strip_prefix(&[sign])
        .ok_or(SegError::Malformed("hunk".into()))?;
    let num = |t: &[u8]| -> Result<u64, SegError> {
        if t.is_empty() || t.len() > 10 || !t.iter().all(u8::is_ascii_digit) {
            return bad("hunk number");
        }
        Ok(t.iter().fold(0u64, |a, d| a * 10 + u64::from(d - b'0')))
    };
    match s.iter().position(|b| *b == b',') {
        Some(i) => Ok((num(&s[..i])?, num(&s[i + 1..])?)),
        None => Ok((num(s)?, 1)),
    }
}

type Span = (u64, u64);

/// `@@ -A[,B] +C[,D] @@` as `((A, B), (C, D))`.
fn hunk_header(line: &[u8]) -> Result<(Span, Span), SegError> {
    let r = line
        .strip_prefix(b"@@ ")
        .ok_or(SegError::Malformed("hunk".into()))?;
    let mut it = r.split(|b| *b == b' ');
    let (o, n, e) = (it.next(), it.next(), it.next());
    match (o, n, e) {
        (Some(o), Some(n), Some(b"@@")) => Ok((range_spec(o, b'-')?, range_spec(n, b'+')?)),
        _ => bad("hunk header"),
    }
}

struct Raw {
    block: Block,
    path_raw: Vec<u8>,
    frags: Vec<(Side, u32)>,
}

/// Injective text form of a raw path for ids: invalid UTF-8 bytes and `%` as `%XX` (uppercase hex).
pub fn encode_path(raw: &[u8]) -> String {
    let mut out = String::new();
    for c in raw.utf8_chunks() {
        out.push_str(&c.valid().replace('%', "%25"));
        for b in c.invalid() {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

fn u32_of(n: u64) -> Result<u32, SegError> {
    u32::try_from(n).or(bad("line number out of range"))
}

fn digest(parts: [&[u8]; 4]) -> String {
    let mut h = Sha256::new();
    for p in parts {
        h.update((p.len() as u64).to_be_bytes());
        h.update(p);
    }
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

#[derive(Default)]
struct Sec {
    minus: Option<Option<Vec<u8>>>,
    plus: Option<Option<Vec<u8>>>,
    rename: Option<(Vec<u8>, Vec<u8>)>,
    from: Option<Vec<u8>>,
    created: bool,
    deleted: bool,
    binary: bool,
}

fn dev_null(s: &[u8], pre: &[u8]) -> Result<Option<Vec<u8>>, SegError> {
    let p = path_field(s)?;
    Ok(if p == b"/dev/null" {
        None
    } else {
        Some(strip_prefix(p, pre))
    })
}

/// Blocks of a canonical diff: sorted by raw path bytes, occurrences numbered after the sort, fragments counted
/// from hunk headers first (RG-16 to 21, 24, 48, 50). Symbols are added by a later step (RG-22).
pub fn segment(diff: &[u8]) -> Result<Vec<Block>, SegError> {
    let mut lines: Vec<&[u8]> = diff.split(|b| *b == b'\n').collect();
    if lines.last().is_some_and(|l| l.is_empty()) {
        lines.pop();
    }
    let mut total: u64 = 0;
    for l in lines.iter().filter(|l| l.starts_with(b"@@ ")) {
        let ((_, b), (_, d)) = hunk_header(l)?;
        total = total.saturating_add(b).saturating_add(d);
        if total > MAX_FRAGMENTS as u64 {
            return Err(SegError::TooManyFragments);
        }
    }
    let mut raws: Vec<Raw> = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let Some(rest) = lines[i].strip_prefix(b"diff --git ") else {
            return bad("expected a diff section");
        };
        let git_paths = git_line_paths(rest);
        i += 1;
        let mut s = Sec::default();
        while i < lines.len()
            && !lines[i].starts_with(b"diff --git ")
            && !lines[i].starts_with(b"@@ ")
        {
            let l = lines[i];
            if l.starts_with(b"new file mode") {
                s.created = true;
            } else if l.starts_with(b"deleted file mode") {
                s.deleted = true;
            } else if let Some(r) = l.strip_prefix(b"rename from ") {
                s.from = Some(path_field(r)?);
            } else if let Some(r) = l.strip_prefix(b"rename to ") {
                s.rename = Some((s.from.take().unwrap_or_default(), path_field(r)?));
            } else if l.starts_with(b"Binary files ") || l.starts_with(b"GIT binary patch") {
                s.binary = true;
            } else if let Some(r) = l.strip_prefix(b"--- ") {
                s.minus = Some(dev_null(r, b"a/")?);
            } else if let Some(r) = l.strip_prefix(b"+++ ") {
                s.plus = Some(dev_null(r, b"b/")?);
            }
            i += 1;
        }
        let (mut old, mut new) = match (&s.minus, &s.plus, &s.rename) {
            (Some(m), Some(p), _) => (m.clone(), p.clone()),
            (_, _, Some((f, t))) => (Some(f.clone()), Some(t.clone())),
            _ => {
                let (a, b) = git_paths?;
                (Some(a), Some(b))
            }
        };
        if s.created {
            old = None;
        }
        if s.deleted {
            new = None;
        }
        let Some(path_raw) = new.clone().or_else(|| old.clone()) else {
            return bad("section without a path");
        };
        let rename_from = s
            .rename
            .as_ref()
            .map(|(f, _)| f.clone())
            .filter(|f| Some(f) != new.as_ref());
        let utf8 = |p: &Option<Vec<u8>>| p.as_ref().is_none_or(|p| std::str::from_utf8(p).is_ok());
        let lossy = |p: &[u8]| String::from_utf8_lossy(p).into_owned();
        let unreadable = if s.binary {
            Some(Unreadable::Binary)
        } else if !(utf8(&old) && utf8(&new)) {
            Some(Unreadable::NotUtf8)
        } else {
            None
        };
        let mk = |old_r: Option<Range>, new_r: Option<Range>, after: u32, content: String| Block {
            occurrence: String::new(),
            content,
            path: lossy(&path_raw),
            old_path: rename_from.as_deref().map(lossy),
            old: old_r,
            new: new_r,
            after,
            symbols: Symbols::default(),
            fragments: Vec::new(),
            mechanical: None,
            unreadable,
        };
        let (po, pn) = (old.as_deref().unwrap_or(b""), new.as_deref().unwrap_or(b""));
        if i >= lines.len() || lines[i].starts_with(b"diff --git ") {
            raws.push(Raw {
                block: mk(None, None, 0, digest([po, pn, b"", b""])),
                path_raw: path_raw.clone(),
                frags: Vec::new(),
            });
            continue;
        }
        while i < lines.len() && lines[i].starts_with(b"@@ ") {
            let ((a, b), (c, d)) = hunk_header(lines[i])?;
            i += 1;
            let (mut ot, mut nt): (Vec<u8>, Vec<u8>) = (Vec::new(), Vec::new());
            let (mut ro, mut rn) = (b, d);
            let mut frags = Vec::new();
            let mut last: Option<Side> = None;
            while ro > 0 || rn > 0 || lines.get(i).is_some_and(|l| l.starts_with(b"\\")) {
                let Some(l) = lines.get(i) else {
                    return bad("truncated hunk");
                };
                i += 1;
                match l.first() {
                    Some(b'-') if ro > 0 => {
                        frags.push((Side::Old, u32_of(a + (b - ro))?));
                        ro -= 1;
                        ot.extend_from_slice(&l[1..]);
                        ot.push(b'\n');
                        last = Some(Side::Old);
                    }
                    Some(b'+') if rn > 0 => {
                        frags.push((Side::New, u32_of(c + (d - rn))?));
                        rn -= 1;
                        nt.extend_from_slice(&l[1..]);
                        nt.push(b'\n');
                        last = Some(Side::New);
                    }
                    Some(b'\\') => match last {
                        Some(Side::Old) => drop(ot.pop()),
                        Some(Side::New) => drop(nt.pop()),
                        None => return bad("stray marker"),
                    },
                    _ => return bad("hunk body"),
                }
            }
            let old_r = if b > 0 {
                Some(Range {
                    start: u32_of(a)?,
                    end: u32_of(a + b - 1)?,
                })
            } else {
                None
            };
            let new_r = if d > 0 {
                Some(Range {
                    start: u32_of(c)?,
                    end: u32_of(c + d - 1)?,
                })
            } else {
                None
            };
            raws.push(Raw {
                block: mk(old_r, new_r, u32_of(a)?, digest([po, pn, &ot, &nt])),
                path_raw: path_raw.clone(),
                frags,
            });
        }
    }
    raws.sort_by(|x, y| x.path_raw.cmp(&y.path_raw));
    // lower bound of the encoded size, checked before any fragment id is built (RG-50)
    let floor = raws.iter().fold(0usize, |t, r| {
        t.saturating_add(r.path_raw.len().saturating_mul(r.frags.len() + 2))
    });
    if floor > crate::comparison::MAX_COMPARISON_BYTES {
        return Err(SegError::TooLarge);
    }
    let mut seen = std::collections::HashMap::<Vec<u8>, usize>::new();
    Ok(raws
        .into_iter()
        .map(
            |Raw {
                 mut block,
                 frags,
                 path_raw,
             }| {
                let n = seen.entry(path_raw.clone()).or_insert(0);
                *n += 1;
                block.occurrence = format!("{}#{n}", encode_path(&path_raw));
                let (olds, news): (Vec<_>, Vec<_>) =
                    frags.into_iter().partition(|(s, _)| *s == Side::Old);
                block.fragments = olds
                    .into_iter()
                    .chain(news)
                    .map(|(side, line)| Fragment {
                        id: format!(
                            "{}:{}:{line}",
                            block.occurrence,
                            if side == Side::Old { "old" } else { "new" }
                        ),
                        side,
                        line,
                        symbol: None,
                    })
                    .collect();
                block
            },
        )
        .collect())
}

impl Block {
    /// `Range{old}` when the block has an old side, else `After{A}` (RG-18; a created file is `After{0}`).
    pub fn anchor(&self) -> Anchor {
        match self.old {
            Some(r) => Anchor::Range {
                start: r.start,
                end: r.end,
            },
            None => Anchor::After { line: self.after },
        }
    }
}

/// Carries a block's anchor over `map` (path = `old_path.unwrap_or(path)`); a `not_utf8` block is `Unmapped`.
pub fn carry(map: &LineMap, b: &Block) -> Result<Carried, LineMapError> {
    if b.unreadable == Some(Unreadable::NotUtf8) {
        return Ok(Carried::Unmapped);
    }
    map.carry(b.old_path.as_deref().unwrap_or(&b.path), b.anchor())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg(unix)]
    fn a_non_utf8_common_dir_is_kept_as_raw_bytes() {
        use std::os::unix::ffi::OsStrExt;
        let p = common_dir_attributes(Path::new("/r"), b"/x\xff/.git\n");
        assert_eq!(p.as_os_str().as_bytes(), b"/x\xff/.git/info/attributes");
    }

    #[test]
    fn a_relative_common_dir_joins_the_root() {
        let p = common_dir_attributes(Path::new("/r"), b".git\n");
        assert_eq!(p, PathBuf::from("/r/.git/info/attributes"));
    }
}
