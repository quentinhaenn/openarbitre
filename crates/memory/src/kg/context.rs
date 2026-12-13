//! `context_for` (`kg-traversal.md` 5): what an agent should know before touching code anchors.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use anvil_core::{Bucket, Dir, EdgeIndex, Store, StoreError};

use super::automata::{SEED_FILE, SEED_PROJECT, SEED_SYMBOL, State, context};
use super::fact::{TRIPLE, decode_triple, record};
use super::search::search;
use super::tbox::{Class, Rel};

/// Current hash of a code anchor (`sym:` or `file:` id), from codegraph; `None` if it no longer
/// exists. Implemented by the CLI (ST-122).
pub trait Anchors {
    fn current_hash(&self, anchor: &str) -> Option<String>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Freshness {
    Fresh,
    /// An anchor's current hash differs from the triple's revision.
    ToRecheck,
    /// An anchor no longer exists.
    Unresolved,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContextPick {
    pub node: String,
    pub reason: &'static str,
    pub freshness: Freshness,
}

/// RG-196-15: the paths of repository `repo` that an active node anchors: `file:<repo>:<path>`
/// reached by a `concerns` (decision, hypothesis, finding) or `applies_to` (convention) edge from
/// a stored node of a `readable` scope that is not withdrawn and is the head of its `supersedes`
/// chain. A symbol, another repository's file or a withdrawn or superseded node anchors nothing.
pub async fn anchored_files<S: Store + EdgeIndex>(
    store: &S,
    readable: &[String],
    repo: &str,
) -> Result<alloc::collections::BTreeSet<String>, StoreError> {
    let prefix = format!("file:{repo}:");
    let anchors: [(Rel, &[Class]); 2] = [
        (
            Rel::Concerns,
            &[Class::Decision, Class::Hypothesis, Class::Finding],
        ),
        (Rel::AppliesTo, &[Class::Convention]),
    ];
    let mut out = alloc::collections::BTreeSet::new();
    for file in store.refs_with_prefix(&prefix).await? {
        for scope in readable {
            for (rel, classes) in anchors {
                for class in classes {
                    let bucket = Bucket {
                        node: &file,
                        scope,
                        rel: rel.name(),
                        dir: Dir::In,
                        class: class.name(),
                    };
                    let mut after = None;
                    while let Some(row) = store.next(&bucket, after.as_ref()).await? {
                        if let Some(info) = store.node_info(&row.other).await?
                            && !info.withdrawn
                            && info.head == row.other
                        {
                            out.insert(String::from(&file[prefix.len()..]));
                        }
                        after = Some(row);
                    }
                }
            }
        }
    }
    Ok(out)
}

/// Seeds: `symbols` (`sym:` ids), `files` (`file:` ids), `dirs` (`file:<repo>:<dir>`: every indexed
/// file under it, component-wise), `project` (a `project:` id). Freshness of a pick: over its
/// `concerns` anchors, `Unresolved` if one is gone, else `ToRecheck` if one changed, else `Fresh`.
#[allow(clippy::too_many_arguments)]
pub async fn context_for<S: Store + EdgeIndex>(
    store: &S,
    readable: &[String],
    anchors: &dyn Anchors,
    symbols: &[String],
    files: &[String],
    dirs: &[String],
    project: Option<&str>,
    k: usize,
) -> Result<Vec<ContextPick>, StoreError> {
    let mut seeds: Vec<(String, State)> = Vec::new();
    seeds.extend(symbols.iter().map(|x| (x.clone(), SEED_SYMBOL)));
    seeds.extend(files.iter().map(|x| (x.clone(), SEED_FILE)));
    for d in dirs {
        seeds.push((d.clone(), SEED_FILE));
        for f in store.refs_with_prefix(&format!("{d}/")).await? {
            seeds.push((f, SEED_FILE));
        }
    }
    seeds.extend(project.map(|p| (p.into(), SEED_PROJECT)));
    let found = search(store, readable, &context(), &seeds, k).await?;
    let mut out = Vec::with_capacity(found.len());
    for pick in found {
        let freshness = freshness(store, readable, anchors, &pick.node).await?;
        out.push(ContextPick {
            node: pick.node,
            reason: pick.reason,
            freshness,
        });
    }
    Ok(out)
}

/// `concerns` anchors of `node` against their current hash; the revision is read from the triple
/// each row comes from, whatever version of the chain it was written on.
async fn freshness<S: Store + EdgeIndex>(
    store: &S,
    readable: &[String],
    anchors: &dyn Anchors,
    node: &str,
) -> Result<Freshness, StoreError> {
    let mut changed = false;
    for scope in readable {
        for class in [Class::Symbol, Class::File] {
            let bucket = Bucket {
                node,
                scope,
                rel: Rel::Concerns.name(),
                dir: Dir::Out,
                class: class.name(),
            };
            let mut after = None;
            while let Some(row) = store.next(&bucket, after.as_ref()).await? {
                let Some(now) = anchors.current_hash(&row.other) else {
                    return Ok(Freshness::Unresolved);
                };
                let state = store.state(&record(TRIPLE, &row.record)).await?;
                let written = state
                    .as_ref()
                    .and_then(decode_triple)
                    .and_then(|t| t.revision.get(&row.other).cloned());
                changed |= written.is_some_and(|h| h != now);
                after = Some(row);
            }
        }
    }
    Ok(if changed {
        Freshness::ToRecheck
    } else {
        Freshness::Fresh
    })
}
