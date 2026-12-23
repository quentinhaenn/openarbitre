//! ST-244: what the agents module reads and writes in Review, without a dependency between the two
//! crates (RA-B1). Stub: nothing is read or written.

use std::collections::BTreeMap;
use std::path::PathBuf;

use anvil_agents::delivery::{Asked, Reply};
use anvil_core::ActionError;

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
}

impl Default for OfPr {
    fn default() -> Self {
        Self {
            asked: vec![],
            replies: vec![],
            known: vec![],
            rejections: Ok((vec![], None)),
            revisions: BTreeMap::new(),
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

/// The records of module `diff` in the store at `path`.
pub(crate) struct StoreReviews {
    #[allow(dead_code)]
    path: PathBuf,
}

impl StoreReviews {
    #[allow(dead_code)]
    pub(crate) fn at(path: PathBuf) -> Self {
        Self { path }
    }
}

impl Reviews for StoreReviews {
    fn prs(&self) -> Result<Vec<String>, String> {
        Ok(vec![])
    }

    fn of(&self, _pr: &str) -> Result<OfPr, String> {
        Ok(OfPr::default())
    }

    fn answer(&self, _a: &Answering<'_>) -> Result<Answered, ActionError> {
        Err(ActionError::tool_error("internal_error", "not served yet"))
    }
}
