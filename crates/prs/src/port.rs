//! The forge as this story needs it: list, read, merge, and the token of an account.

use crate::model::{Listing, Pr, Token};

/// Why no token: `gh` missing, or the login is not signed in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AccountError {
    Unavailable(String),
}

/// Why a read failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReadError {
    Unreachable,
    NotFound,
    /// GitHub's words (rate limit, timeout, unparsable answer).
    Failed(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MergeAnswer {
    pub merge_sha: String,
}

/// What a merge call can end with; `Unknown` = the request may have reached GitHub.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MergeError {
    /// 409: the head is no longer the one sent.
    HeadMoved,
    /// 405 or 422, with GitHub's words.
    Refused(String),
    /// 403.
    Forbidden,
    NotFound,
    Unreachable,
    Unknown,
}

/// A code forge, with merge. Every call carries one account's token.
pub trait PullForge {
    /// Token of `login` (never the ambient account).
    fn token(&self, login: &str) -> Result<Token, AccountError>;
    /// Open PRs assigned to the token's account or waiting for its review.
    fn list(&self, token: &Token) -> Result<Listing, ReadError>;
    fn get(&self, token: &Token, locator: &str) -> Result<Pr, ReadError>;
    /// Merge commit (the only method), `sha` = `head`, title and message always explicit.
    fn merge(
        &self,
        token: &Token,
        locator: &str,
        head: &str,
        title: &str,
        message: &str,
    ) -> Result<MergeAnswer, MergeError>;
}
