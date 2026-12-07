//! The pilot's side of the vocabulary and the questions: edits, answers, listing, examples
//! (RG-ST42-1.3, 1.4, 2.3, D-7). The actions are `pilot_only`; the author text is `user`.

use alloc::collections::BTreeSet;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use arbitre_core::{ActionError, RecordIndex, Store, StoreError};

use crate::contradict::Motif;
use crate::ops::{Ctx, Failure};
use crate::reconcile::{Snap, commit};
use crate::record::{
    GROUP, MODULE, Out, QKind, QState, QUESTION, Question, Scope, TBOX_VERSION, Trace,
    decode_group, decode_question, decode_version, record,
};
use crate::tbox::{Change, Entry, Tbox, Version};

/// The author text of the pilot's acts.
const PILOT: &str = "user";

fn refuse(id: &str, message: impl Into<String>) -> Failure {
    ActionError::refusal(id, message).into()
}

/// The stored versions, in order (version 1 is built in).
pub async fn versions<S: Store>(store: &S) -> Result<Vec<Version>, StoreError> {
    let mut all: Vec<Version> = store
        .records(MODULE, TBOX_VERSION)
        .await?
        .iter()
        .filter_map(|(r, s)| decode_version(&r.id, s).ok())
        .collect();
    all.sort_by_key(|v| v.n);
    Ok(all)
}

/// The vocabulary at version `n`, or the current one.
pub async fn vocabulary<S: Store>(store: &S, n: Option<u32>) -> Result<Tbox, Failure> {
    let all = versions(store).await?;
    let latest = all.last().map_or(1, |v| v.n);
    match n {
        Some(n) if n == 0 || n > latest => Err(refuse(
            "memory_invalid",
            format!("no version {n}; the latest is {latest}"),
        )),
        Some(n) => Ok(Tbox::at(&all, n)),
        None => Ok(Tbox::fold(&all)),
    }
}

/// Writes `change` as the next version, refused whole if it does not apply; returns its number.
async fn write_version<S: Store + RecordIndex>(
    store: &S,
    ctx: &Ctx<'_>,
    change: impl FnOnce(&Tbox) -> Change,
) -> Result<u32, Failure> {
    let all = versions(store).await?;
    let tbox = Tbox::fold(&all);
    let n = all.last().map_or(1, |v| v.n) + 1;
    let change = change(&tbox);
    tbox.apply(n, &change).map_err(ActionError::from)?;
    let mut out = Out::new(ctx.author);
    out.tbox_version(&Version {
        n,
        at: ctx.clock.now(),
        by: PILOT.into(),
        change,
    });
    commit(store, ctx, PILOT, out, Vec::new()).await?;
    Ok(n)
}

// ponytail: two concurrent edits of one pilot would both take the next number; one pilot, so no
// lock until the interface runs on several devices.

/// Adds an entry, or modifies one that exists (RG-ST42-1.4); returns the new version.
pub async fn set_entry<S: Store + RecordIndex>(
    store: &S,
    ctx: &Ctx<'_>,
    entry: Entry,
) -> Result<u32, Failure> {
    write_version(store, ctx, |t| {
        if t.entry(&entry.name).is_some() {
            Change::Modify(entry)
        } else {
            Change::Add(entry)
        }
    })
    .await
}

/// Removes an entry; its name becomes refused. Questions it was part of lift in the same batch.
pub async fn remove_entry<S: Store + RecordIndex>(
    store: &S,
    ctx: &Ctx<'_>,
    name: &str,
) -> Result<u32, Failure> {
    write_version(store, ctx, |_| Change::Remove(name.into())).await
}

/// Pilot adjustments of an accepted proposal.
#[derive(Debug, Clone, Default)]
pub struct Adjust {
    pub domain: Option<Vec<String>>,
    pub codomain: Option<Vec<String>>,
    pub single_valued: Option<bool>,
}

/// `id` names an item of the grouped stack item of the memory (`mg-<generation>`): only
/// reconcile closes it, the pilot answers the questions (RG-ST42-2.6).
pub async fn is_group_item<S: Store>(store: &S, id: &str) -> Result<bool, StoreError> {
    if !id.starts_with("mg-") {
        return Ok(false);
    }
    let st = store.state(&record(QUESTION, GROUP)).await?;
    Ok(st.is_some_and(|s| decode_group(&s).is_some()))
}

pub async fn questions<S: Store>(store: &S) -> Result<Vec<Question>, StoreError> {
    Ok(store
        .records(MODULE, QUESTION)
        .await?
        .iter()
        .filter_map(|(r, s)| decode_question(&r.id, s).ok())
        .collect())
}

pub async fn question<S: Store>(store: &S, id: &str) -> Result<Question, Failure> {
    questions(store)
        .await?
        .into_iter()
        .find(|q| q.id == id)
        .ok_or_else(|| refuse("memory_question_unknown", format!("no question {id}")))
}

/// Answers an open question in one batch: the effect, the closing, and the questions it lifts
/// or raises (RG-ST42-1.3, 2.3). Promotion: `accept` (with `adjust`), `refuse`. Contradiction:
/// `keep_first`, `keep_second` (the other side is withdrawn or retired), `both`.
pub async fn answer<S: Store + RecordIndex>(
    store: &S,
    ctx: &Ctx<'_>,
    id: &str,
    option: &str,
    adjust: &Adjust,
) -> Result<(), Failure> {
    let q = question(store, id).await?;
    if !q.is_open() {
        return Err(refuse(
            "memory_question_closed",
            format!("{id} is {}", q.state.as_str()),
        ));
    }
    let bad = || {
        refuse(
            "memory_option_invalid",
            format!("{option:?} is not an option of this question"),
        )
    };
    let mut out = Out::new(ctx.author);
    match (q.kind, option) {
        (QKind::Promotion, "accept" | "refuse") => {
            let all = versions(store).await?;
            let tbox = Tbox::fold(&all);
            let n = all.last().map_or(1, |v| v.n) + 1;
            let change = if option == "accept" {
                let mut e = q.proposal.clone().ok_or_else(bad)?;
                e.domain = adjust.domain.clone().unwrap_or(e.domain);
                e.codomain = adjust.codomain.clone().unwrap_or(e.codomain);
                e.single_valued = adjust.single_valued.unwrap_or(e.single_valued);
                Change::Add(e)
            } else {
                Change::Refuse(q.key.clone())
            };
            tbox.apply(n, &change).map_err(ActionError::from)?;
            out.tbox_version(&Version {
                n,
                at: ctx.clock.now(),
                by: PILOT.into(),
                change,
            });
        }
        (QKind::Contradiction, "keep_first" | "keep_second" | "both") => {
            let pair = q.pair.clone().ok_or_else(bad)?;
            if option == "both" {
                out.compatible(&pair);
            } else {
                let dropped = if option == "keep_first" {
                    &pair.b
                } else {
                    &pair.a
                };
                if pair.motif == Motif::Explicit {
                    let gone = Trace {
                        withdrawn: true,
                        by: PILOT.into(),
                        at: ctx.clock.now(),
                    };
                    out.trace(dropped, &gone);
                } else {
                    out.retire_edge(dropped, PILOT);
                }
            }
        }
        _ => return Err(bad()),
    }
    let closed = Question {
        state: QState::Answered,
        by: PILOT.into(),
        answer: Some(option.into()),
        ..q
    };
    out.question(&closed, true);
    commit(store, ctx, PILOT, out, Vec::new()).await
}

/// Knowledge ids a side of a pair stands for: the id itself, or the two ends of an edge.
fn side_ids(snap: &Snap, id: &str) -> Vec<String> {
    match snap.pile.edges.iter().find(|e| e.id == id) {
        Some(e) => alloc::vec![e.from.clone(), e.to.clone()],
        None => alloc::vec![id.into()],
    }
}

/// Up to three statements per scope of `environment` among `ids`.
fn by_scope(
    snap: &Snap,
    ids: impl IntoIterator<Item = String>,
    environment: &str,
) -> Vec<(Scope, Vec<String>)> {
    let mut by_scope: alloc::collections::BTreeMap<String, (Scope, Vec<String>)> =
        alloc::collections::BTreeMap::new();
    for id in ids.into_iter().collect::<BTreeSet<_>>() {
        let Some((scope, statement)) = snap.shown(&id) else {
            continue;
        };
        if scope.environment != environment {
            continue;
        }
        let slot = by_scope
            .entry(scope.partition())
            .or_insert_with(|| (scope, Vec::new()));
        if slot.1.len() < 3 {
            slot.1.push(statement);
        }
    }
    by_scope.into_values().collect()
}

/// Up to three statements per scope of `environment` that show the question, none for a scope of
/// another environment (Q-M1, D-10). Read at display, never stored.
pub async fn examples<S: Store>(
    store: &S,
    q: &Question,
    environment: &str,
) -> Result<Vec<(Scope, Vec<String>)>, Failure> {
    let snap = Snap::load(store).await?;
    let ids: Vec<String> = match &q.pair {
        Some(p) => [&p.a, &p.b]
            .into_iter()
            .flat_map(|id| side_ids(&snap, id))
            .collect(),
        None => snap.using(&q.key).into_iter().collect(),
    };
    Ok(by_scope(&snap, ids, environment))
}

/// A contradiction's statements per scope, split by side: `first` is `pair.a` (what
/// `keep_first` keeps), `second` is `pair.b`. Empty for a question without a pair.
pub async fn sides<S: Store>(
    store: &S,
    q: &Question,
    environment: &str,
) -> Result<Vec<(Scope, Vec<String>, Vec<String>)>, Failure> {
    let Some(p) = &q.pair else {
        return Ok(Vec::new());
    };
    let snap = Snap::load(store).await?;
    let first = by_scope(&snap, side_ids(&snap, &p.a), environment);
    let mut second = by_scope(&snap, side_ids(&snap, &p.b), environment);
    let mut out = Vec::new();
    for (scope, a) in first {
        let at = second
            .iter()
            .position(|(s, _)| s.partition() == scope.partition());
        let b = at.map(|i| second.remove(i).1).unwrap_or_default();
        out.push((scope, a, b));
    }
    out.extend(second.into_iter().map(|(s, b)| (s, Vec::new(), b)));
    Ok(out)
}
