//! ST-244: what the agents module reads and writes in Review, without a dependency between the two
//! crates (RA-B1). Stub: nothing is read or written.

use std::collections::BTreeMap;
use std::path::PathBuf;

use anvil_agents::delivery::{Asked, Reply};
use anvil_core::{ActionError, Author, ModuleStore, Output, Value};
use anvil_diff::request;
use anvil_sqlite::SqliteStore;

use super::diff::diff_review;
use crate::clock::SystemClock;
use crate::store::{block_on, open_existing};

/// What Review holds of one pull request.
#[derive(Debug, Clone)]
pub(crate) struct OfPr {
    /// Open questions that still apply.
    pub asked: Vec<Asked>,
    /// Answers of the pilot.
    pub replies: Vec<Reply>,
    /// Every request id, answered ones included.
    pub known: Vec<String>,
    /// Ids of the rejections owed and the time of the first, or why they are unknown.
    pub rejections: Result<(Vec<String>, Option<u64>), String>,
    /// Decision id to its current review revision.
    pub revisions: BTreeMap<String, String>,
    /// Decision id to what it says now.
    pub summaries: BTreeMap<String, String>,
    /// Head of the current report, empty when none.
    pub head: String,
}

impl Default for OfPr {
    fn default() -> Self {
        Self {
            asked: vec![],
            replies: vec![],
            known: vec![],
            rejections: Ok((vec![], None)),
            revisions: BTreeMap::new(),
            summaries: BTreeMap::new(),
            head: String::new(),
        }
    }
}

pub(crate) enum Body {
    Text(String),
    Head(String),
}

pub(crate) struct Answering<'a> {
    pub pr: &'a str,
    pub request: &'a str,
    pub event: &'a str,
    pub responder: &'a str,
    pub body: Body,
}

pub(crate) struct Answered {
    pub already: bool,
    pub applicable: bool,
}

pub(crate) trait Reviews {
    /// The pull requests Review knows.
    fn prs(&self) -> Result<Vec<String>, String>;
    fn of(&self, pr: &str) -> Result<OfPr, String>;
    fn answer(&self, a: &Answering<'_>) -> Result<Answered, ActionError>;
}

/// The records of module `diff` in the store at `path`. The store is opened once and cached
/// (ST-254 RG-254-6): every read of the run shares this handle, so the integrity check runs
/// once per run, not once per pull request (`all_reviews`, `review_of`, `with`).
pub(crate) struct StoreReviews {
    path: PathBuf,
    /// The opened store, `None` until the first read. `RefCell` because `SqliteStore` is not
    /// `Sync`; `StoreReviews` is used from one thread per reconciliation run.
    store: std::cell::RefCell<Option<SqliteStore>>,
}

impl StoreReviews {
    pub(crate) fn at(path: PathBuf) -> Self {
        Self {
            path,
            store: std::cell::RefCell::new(None),
        }
    }

    /// The store opened once for one reconciliation run (ST-254 RG-254-6): the store is
    /// opened now and every read shares this handle.
    #[allow(dead_code)] // the run wiring passes one instance; `at` is the lazy path
    pub(crate) fn open(path: PathBuf) -> Result<Self, ActionError> {
        let store = open_existing(&path)?;
        Ok(Self {
            path,
            store: std::cell::RefCell::new(store),
        })
    }

    /// `f` over the `diff` records; `None` without a store.
    fn with<T>(
        &self,
        f: impl FnOnce(&ModuleStore<'_, SqliteStore>) -> Result<T, ActionError>,
    ) -> Result<Option<T>, ActionError> {
        // open the store once and cache it; a missing store is cached as `None` too
        if self.store.borrow().is_none() {
            let opened = open_existing(&self.path)?;
            *self.store.borrow_mut() = opened;
        }
        let borrow = self.store.borrow();
        let Some(store) = borrow.as_ref() else {
            return Ok(None);
        };
        let view = ModuleStore::new(store, "diff", Author::System, &SystemClock);
        f(&view).map(Some)
    }

    /// The opened store lent to a read that is not a `diff` record (ST-254 RG-254-6: the
    /// run opens the store once, and this read shares the handle `with` opened); opened on
    /// first use like `with`. `None` without a store.
    pub(crate) fn lend<T>(
        &self,
        f: impl FnOnce(&SqliteStore) -> T,
    ) -> Result<Option<T>, ActionError> {
        if self.store.borrow().is_none() {
            let opened = open_existing(&self.path)?;
            *self.store.borrow_mut() = opened;
        }
        let borrow = self.store.borrow();
        let Some(store) = borrow.as_ref() else {
            return Ok(None);
        };
        Ok(Some(f(store)))
    }
}

fn why(e: ActionError) -> String {
    e.message().to_string()
}

impl Reviews for StoreReviews {
    fn prs(&self) -> Result<Vec<String>, String> {
        let read = self.with(|view| block_on(diff_review::known_prs(view))?);
        read.map(Option::unwrap_or_default).map_err(why)
    }

    fn of(&self, pr: &str) -> Result<OfPr, String> {
        let read = self.with(|view| block_on(diff_review::delivered(view, pr))?);
        read.map(Option::unwrap_or_default).map_err(why)
    }

    fn answer(&self, a: &Answering<'_>) -> Result<Answered, ActionError> {
        let data = self.path.parent().unwrap_or(std::path::Path::new("."));
        let body = match &a.body {
            Body::Text(t) => request::Body::Text(t.clone()),
            Body::Head(h) => request::Body::Head(h.clone()),
        };
        let done: Option<Output> = self.with(|view| {
            let key = (a.pr, a.request, a.event);
            let clock = anvil_core::Clock::now(&SystemClock);
            block_on(diff_review::answer(
                view,
                data,
                key,
                a.responder,
                body,
                clock,
            ))?
        })?;
        let Some(Value::Object(out)) = done else {
            return Err(ActionError::refusal("request_not_found", "no such request"));
        };
        Ok(Answered {
            already: out.get("result") == Some(&Value::Str("already".into())),
            applicable: out.get("applicable") == Some(&Value::Bool(true)),
        })
    }
}
