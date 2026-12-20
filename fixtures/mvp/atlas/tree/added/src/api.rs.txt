use crate::share::{can_share, Doc, User};

/// HTTP-ish entry point: may this user share this document?
pub fn share_endpoint(user: &User, doc: &Doc) -> bool {
    can_share(user, doc)
}
