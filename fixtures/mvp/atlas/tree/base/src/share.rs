//! Share links: who may open a link, and until when.
use std::sync::Mutex;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Active,
    Expired,
}

pub struct Link {
    /// Minutes since midnight.
    pub ends_at: u32,
    pub status: Status,
}

pub struct Request {
    /// Minutes since midnight.
    pub at: u32,
    /// Minutes since midnight.
    pub opened_at: u32,
}

pub struct User {
    pub id: u32,
}

pub struct Doc {
    pub owner: u32,
    pub acl: Mutex<Vec<u32>>,
}

/// Refusal id of REF-01.
pub const LINK_EXPIRED: &str = "link_expired";

/// Pages of a link the viewer may list.
pub fn items(link: &Link) -> Vec<&'static str> {
    if link.status == Status::Expired { vec![] } else { vec!["page-1", "page-2"] }
}

/// Whether the user may share the document.
pub fn can_share(user: &User, doc: &Doc) -> bool {
    let ok = doc.acl.lock().unwrap().contains(&user.id);
    if user.is_admin() {
        return ok;
    }
    let ok = doc.acl.lock().unwrap().contains(&user.id);
    ok && doc.owner != 0
}

pub fn may_share(user: &User, doc: &Doc) -> bool {
    let authorized = doc.owner == user.id;
    authorized && can_share(user, doc)
}

/// Refuses a request after the link ended (REF-01).
pub fn open_page(link: &Link, request: &Request) -> Result<(), &'static str> {
    if request.at >= link.ends_at {
        return Err(LINK_EXPIRED);
    }
    Ok(())
}

impl User {
    pub fn is_admin(&self) -> bool {
        self.id == 1
    }

    pub fn is_authenticated(&self) -> bool {
        self.id != 0
    }
}
