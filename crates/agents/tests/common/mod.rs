//! Fixtures of the pilot and reply tests: an item and an extension built from literals.
#![allow(dead_code)]

use anvil_agents::pilot::{Authorized, Extension, Facts, Outcome, SentBack, Stale};
use anvil_core::{Creator, DeviceId, Item, ItemType, Recipient, Stamp, StoredStatus};

pub fn item(stored: StoredStatus, to: Recipient) -> Item {
    Item {
        id: "g-1".into(),
        created: Stamp {
            l: 1,
            c: 0,
            a: DeviceId::from_u128(1),
        },
        via: None,
        title: "Merge PR 33".into(),
        kind: ItemType::Gesture,
        stored,
        creator: Creator::Module("agents".into()),
        origin_object: None,
        recipient: to,
        parent: None,
        due: None,
        options: vec![],
        chosen: None,
    }
}

/// An authorize gesture with fingerprint `F1` and revision `r1`, nothing else.
pub fn ext() -> Extension {
    Extension {
        form: "authorize".into(),
        fingerprint: "F1".into(),
        revision: "r1".into(),
        ..Extension::default()
    }
}

pub fn authorized(fp: &str) -> Option<Authorized> {
    Some(Authorized {
        fingerprint: fp.into(),
        at: 5,
        target_branch: String::new(),
        head: String::new(),
    })
}

pub fn stale(reason: &str) -> Option<Stale> {
    Some(Stale {
        reason: reason.into(),
        seen_head: "h2".into(),
        at: 6,
    })
}

pub fn sent_back(note: &str) -> Option<SentBack> {
    Some(SentBack {
        note: note.into(),
        at: 7,
    })
}

pub fn outcome(result: &str, copy_changed: bool) -> Option<Outcome> {
    Some(Outcome {
        result: result.into(),
        at: 9,
        copy_changed,
        cause: None,
        code: None,
    })
}

pub fn facts<'a>(item: &'a Item, ext: &'a Extension, playable: bool) -> Facts<'a> {
    Facts {
        item,
        ext,
        playable,
        blockers: if playable { vec![] } else { vec!["b-1".into()] },
    }
}
