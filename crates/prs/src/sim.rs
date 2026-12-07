//! In-memory `PullForge` for tests: a table of pull requests, accounts by login, scripted
//! failures, and a record of every call with the account that made it.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

use crate::model::{Listing, Pr, PrState, Token};
use crate::port::{AccountError, MergeAnswer, MergeError, PullForge, ReadError};

/// One call the simulator saw. `login` is the account whose token it carried.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Call {
    pub op: &'static str,
    pub login: String,
    pub locator: String,
    pub head: String,
    pub title: String,
    pub message: String,
}

/// What the next `merge` does instead of merging.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Script {
    Fail(MergeError),
    /// Times out after GitHub applied the merge.
    UnknownApplied,
    /// Times out before GitHub saw the request.
    UnknownLost,
}

#[derive(Default)]
struct State {
    signed_in: BTreeSet<String>,
    table: BTreeMap<String, Pr>,
    listings: BTreeMap<String, Listing>,
    list_fail: VecDeque<ReadError>,
    get_fail: VecDeque<ReadError>,
    merge_script: VecDeque<Script>,
    /// After the next successful `get`, the head of that pull request becomes this.
    race: Option<String>,
    calls: Vec<Call>,
}

#[derive(Default)]
pub struct SimPullForge {
    st: RefCell<State>,
}

/// `tok-<login>`: the token the simulator issues, so a call shows whose account acted.
fn login_of(t: &Token) -> String {
    t.expose().strip_prefix("tok-").unwrap_or("?").to_string()
}

impl SimPullForge {
    pub fn sign_in(&self, login: &str) {
        self.st.borrow_mut().signed_in.insert(login.into());
    }

    pub fn put(&self, pr: Pr) {
        self.st.borrow_mut().table.insert(pr.locator.clone(), pr);
    }

    pub fn set_listing(&self, login: &str, l: Listing) {
        self.st.borrow_mut().listings.insert(login.into(), l);
    }

    pub fn fail_list(&self, e: ReadError) {
        self.st.borrow_mut().list_fail.push_back(e);
    }

    pub fn fail_get(&self, e: ReadError) {
        self.st.borrow_mut().get_fail.push_back(e);
    }

    pub fn script_merge(&self, s: Script) {
        self.st.borrow_mut().merge_script.push_back(s);
    }

    pub fn race_after_next_get(&self, new_head: &str) {
        self.st.borrow_mut().race = Some(new_head.into());
    }

    pub fn state_of(&self, locator: &str) -> Option<PrState> {
        self.st.borrow().table.get(locator).map(|p| p.state)
    }

    pub fn calls(&self) -> Vec<Call> {
        self.st.borrow().calls.clone()
    }

    fn record(&self, op: &'static str, t: &Token, locator: &str, head: &str, tm: (&str, &str)) {
        self.st.borrow_mut().calls.push(Call {
            op,
            login: login_of(t),
            locator: locator.into(),
            head: head.into(),
            title: tm.0.into(),
            message: tm.1.into(),
        });
    }
}

impl PullForge for SimPullForge {
    fn token(&self, login: &str) -> Result<Token, AccountError> {
        if self.st.borrow().signed_in.contains(login) {
            Ok(Token::new(format!("tok-{login}")))
        } else {
            Err(AccountError::Unavailable(format!(
                "{login} is not signed in"
            )))
        }
    }

    fn list(&self, token: &Token) -> Result<Listing, ReadError> {
        self.record("list", token, "", "", ("", ""));
        let mut st = self.st.borrow_mut();
        if let Some(e) = st.list_fail.pop_front() {
            return Err(e);
        }
        let login = login_of(token);
        Ok(st.listings.get(&login).cloned().unwrap_or(Listing {
            viewer: login,
            prs: vec![],
            truncated: false,
        }))
    }

    fn get(&self, token: &Token, locator: &str) -> Result<Pr, ReadError> {
        self.record("get", token, locator, "", ("", ""));
        let mut st = self.st.borrow_mut();
        if let Some(e) = st.get_fail.pop_front() {
            return Err(e);
        }
        let pr = st.table.get(locator).cloned().ok_or(ReadError::NotFound)?;
        if let Some(h) = st.race.take()
            && let Some(p) = st.table.get_mut(locator)
        {
            p.head = h;
        }
        Ok(pr)
    }

    fn merge(
        &self,
        token: &Token,
        locator: &str,
        head: &str,
        title: &str,
        message: &str,
    ) -> Result<MergeAnswer, MergeError> {
        self.record("merge", token, locator, head, (title, message));
        let mut st = self.st.borrow_mut();
        let script = st.merge_script.pop_front();
        if let Some(Script::Fail(e)) = script {
            return Err(e);
        }
        if script == Some(Script::UnknownLost) {
            return Err(MergeError::Unknown);
        }
        let pr = st.table.get_mut(locator).ok_or(MergeError::NotFound)?;
        if pr.head != head {
            return Err(MergeError::HeadMoved);
        }
        pr.state = PrState::Merged;
        let sha = format!("m{head}");
        pr.merge_sha = Some(sha.clone());
        if script == Some(Script::UnknownApplied) {
            return Err(MergeError::Unknown);
        }
        Ok(MergeAnswer { merge_sha: sha })
    }
}
