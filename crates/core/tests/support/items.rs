//! Builders of ST-A1 tests: items, edges, stored records.

use std::collections::BTreeMap;

use arbitre_core::*;

use super::{dev, stamp};

pub fn it(id: &str, creator: Creator) -> Item {
    Item {
        id: id.into(),
        created: stamp(1, 0, 1),
        via: None,
        title: "t".into(),
        kind: ItemType::Gesture,
        stored: StoredStatus::Active,
        creator,
        origin_object: None,
        recipient: Recipient::Pilot,
        parent: None,
        due: None,
        options: vec![],
        chosen: None,
    }
}

/// Active gesture created by module `plan`.
pub fn plan(id: &str) -> Item {
    it(id, Creator::Module("plan".into()))
}

pub fn with(mut i: Item, f: impl FnOnce(&mut Item)) -> Item {
    f(&mut i);
    i
}

pub fn done(id: &str) -> Item {
    with(plan(id), |i| i.stored = StoredStatus::Done)
}

pub fn edge(from: &str, to: &str) -> Edge {
    Edge {
        id: edge_id("blocks", from, to),
        name: "blocks".into(),
        from: from.into(),
        to: to.into(),
        retired: false,
        retired_by: None,
    }
}

pub fn retired(from: &str, to: &str) -> Edge {
    Edge {
        retired: true,
        retired_by: Some("pilot".into()),
        ..edge(from, to)
    }
}

pub fn rec(category: &str, id: &str) -> RecordId {
    RecordId {
        module: "arbitre".into(),
        category: category.into(),
        id: id.into(),
    }
}

/// Stored record with these `(field, raw value)` pairs, all stamped `(l, 0, 1)`.
pub fn stored(
    category: &str,
    id: &str,
    l: u64,
    fields: &[(&str, &str)],
) -> (RecordId, RecordState) {
    let r = rec(category, id);
    let fields: BTreeMap<Field, Write> = fields
        .iter()
        .map(|(n, v)| {
            let w = Write {
                record: r.clone(),
                change: Change::field(n, v.as_bytes()),
                stamp: Stamp { l, c: 0, a: dev(1) },
                seen: Seen::new(),
                author: Author::CliUser,
            };
            (Field((*n).into()), w)
        })
        .collect();
    (
        r,
        RecordState {
            status: Status::Present,
            fields,
        },
    )
}

/// The fields of a well-formed item record.
pub const GOOD: [(&str, &str); 5] = [
    ("title", "\"T\""),
    ("type", "\"gesture\""),
    ("status", "\"active\""),
    ("creator", "\"plan\""),
    ("recipient", "\"pilot\""),
];

/// `GOOD` with `field` replaced, or added.
pub fn good_with<'a>(field: &'a str, value: &'a str) -> Vec<(&'a str, &'a str)> {
    let mut v: Vec<_> = GOOD.iter().copied().filter(|(n, _)| *n != field).collect();
    v.push((field, value));
    v
}

pub fn err_id<T: std::fmt::Debug>(r: Result<T, ActionError>) -> String {
    r.expect_err("refusal").id().to_string()
}
