//! Question items of the day: the predicate, the lifecycle against stored items, the pinned set
//! (ST-13 RG-ST13-4 to 6, `.ctdd/stories/ST-13/`). The questions themselves come from `arbitrate`.

use alloc::collections::BTreeSet;
use alloc::string::String;
use alloc::vec::Vec;

use arbitre_core::{Creator, Item, ItemOp, ItemType, Recipient, StoredStatus};

use crate::arbitrate::Question;
use crate::day::valid_date;

const PREFIX: &str = "plan-q-";

/// A question of the day: creator `plan`, `pending_decision`, id `plan-q-…`. Not work (RG-ST13-6).
pub fn is_plan_question(i: &Item) -> bool {
    i.creator == Creator::Module("plan".into())
        && i.kind == ItemType::PendingDecision
        && i.id.starts_with(PREFIX)
}

/// Work for the stack and its actions: not knowledge, not a question of the day (RG-ST13-6).
pub(crate) fn is_work(i: &Item) -> bool {
    arbitre_core::is_work(i) && !is_plan_question(i)
}

/// The day of an option key `plan:<YYYY-MM-DD>`.
pub fn option_day(key: &str) -> Option<&str> {
    key.strip_prefix("plan:").filter(|d| valid_date(d))
}

/// Answered or retired: anything but active with no choice yet.
fn is_open(i: &Item) -> bool {
    i.stored == StoredStatus::Active && i.chosen.is_none()
}

/// Items answered "today anyway" for `today`: they stay on the day, first (RG-ST13-2).
pub(crate) fn pinned(items: &[Item], today: &str) -> BTreeSet<String> {
    let key = format!("plan:{today}");
    (items.iter())
        .filter(|i| is_plan_question(i) && i.stored != StoredStatus::Deleted)
        .filter(|i| i.chosen.as_deref() == Some(key.as_str()))
        .filter_map(|i| i.origin_object.clone())
        .collect()
}

/// What apply stores for the derived questions of a proposal.
pub(crate) struct Derived {
    /// `new`, `open` or `closed` per derived question, in the same order.
    pub states: Vec<&'static str>,
    /// Ids of the open questions of `plan` the situation no longer derives, sorted.
    pub retire: Vec<String>,
}

/// `derived` against every stored item, whatever its status: an id that exists is never created
/// again (a `Create` on a taken id would refuse the whole write). Retiring is allowed only when the
/// capacity is the calendar's or the setting's by design, not a port failure's (RG-ST13-5).
pub(crate) fn derive(items: &[Item], derived: &[Question], may_retire: bool) -> Derived {
    let states = (derived.iter())
        .map(|q| match items.iter().find(|i| i.id == q.id) {
            None => "new",
            Some(i) if is_open(i) => "open",
            Some(_) => "closed",
        })
        .collect();
    let mut retire: Vec<String> = (items.iter())
        .filter(|i| may_retire && is_plan_question(i) && is_open(i))
        .filter(|i| !derived.iter().any(|q| q.id == i.id))
        .map(|i| i.id.clone())
        .collect();
    retire.sort();
    Derived { states, retire }
}

/// The op that stores `q` for the pilot, about its item.
pub(crate) fn create(q: &Question) -> ItemOp {
    ItemOp::Create {
        id: Some(q.id.clone()),
        kind: ItemType::PendingDecision,
        title: q.title.clone(),
        recipient: Recipient::Pilot,
        origin_object: Some(q.item.clone()),
        parent: None,
        due: None,
        on_behalf_of_user: false,
        options: q.options.clone(),
    }
}

pub(crate) fn retire_op(id: &str) -> ItemOp {
    ItemOp::SetStatus {
        id: id.into(),
        to: StoredStatus::Deleted,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use arbitre_core::{DeviceId, Stamp};

    const T: &str = "2026-01-15";

    fn item(id: &str, creator: Creator, stored: StoredStatus, chosen: Option<&str>) -> Item {
        Item {
            id: id.into(),
            created: Stamp {
                l: 0,
                c: 0,
                a: DeviceId([0; 16]),
            },
            via: None,
            title: "t".into(),
            kind: ItemType::PendingDecision,
            stored,
            creator,
            origin_object: Some("x1".into()),
            recipient: Recipient::Pilot,
            parent: None,
            due: None,
            options: vec![],
            chosen: chosen.map(Into::into),
        }
    }

    fn plan_q(id: &str, stored: StoredStatus, chosen: Option<&str>) -> Item {
        item(id, Creator::Module("plan".into()), stored, chosen)
    }

    fn q(id: &str) -> Question {
        Question {
            id: id.into(),
            kind: "urgent",
            item: "x1".into(),
            title: "t".into(),
            options: vec![("plan:2026-01-15".into(), "a".into())],
        }
    }

    #[test]
    fn the_predicate_needs_creator_type_and_prefix() {
        let a = StoredStatus::Active;
        assert!(is_plan_question(&plan_q("plan-q-urgent-d-x", a, None)));
        assert!(!is_plan_question(&plan_q("q-urgent", a, None)));
        let other = item("plan-q-x", Creator::Module("agents".into()), a, None);
        assert!(!is_plan_question(&other));
        let mut gesture = plan_q("plan-q-x", a, None);
        gesture.kind = ItemType::Gesture;
        assert!(!is_plan_question(&gesture));
    }

    #[test]
    fn an_option_key_is_a_plan_and_a_valid_date() {
        assert_eq!(option_day("plan:2026-01-15"), Some("2026-01-15"));
        for bad in [
            "plan:",
            "plan:soon",
            "plan:2026-13-01",
            "day:2026-01-15",
            "",
        ] {
            assert_eq!(option_day(bad), None, "{bad}");
        }
    }

    #[test]
    fn a_derived_question_is_new_open_or_closed_by_any_stored_status() {
        use StoredStatus::*;
        let items = [
            plan_q("open", Active, None),
            plan_q("answered", Done, Some("plan:2026-01-16")),
            plan_q("retired", Deleted, None),
            plan_q("reopened", Active, Some("plan:2026-01-16")),
        ];
        let d = derive(
            &items,
            &[
                q("fresh"),
                q("open"),
                q("answered"),
                q("retired"),
                q("reopened"),
            ],
            true,
        );
        assert_eq!(d.states, ["new", "open", "closed", "closed", "closed"]);
        assert!(d.retire.is_empty());
    }

    #[test]
    fn open_questions_not_derived_are_retired_only_when_allowed() {
        use StoredStatus::*;
        let items = [
            plan_q("plan-q-b", Active, None),
            plan_q("plan-q-a", Active, None),
            plan_q("plan-q-kept", Active, None),
            plan_q("plan-q-done", Done, Some("plan:2026-01-16")),
            item("plan-q-foreign", Creator::User, Active, None),
        ];
        let derived = [q("plan-q-kept")];
        assert_eq!(
            derive(&items, &derived, true).retire,
            ["plan-q-a", "plan-q-b"]
        );
        assert!(derive(&items, &derived, false).retire.is_empty());
    }

    #[test]
    fn pinned_is_the_item_of_a_question_answered_today_anyway() {
        use StoredStatus::*;
        let today = format!("plan:{T}");
        let mut other = plan_q("plan-q-2", Done, Some(&today));
        other.origin_object = Some("x2".into());
        let items = [
            plan_q("plan-q-1", Done, Some(&today)),
            other,
            plan_q("plan-q-3", Done, Some("plan:2026-01-16")),
            plan_q("plan-q-4", Active, None),
            plan_q("plan-q-5", Deleted, Some(&today)),
            item("plan-q-6", Creator::User, Done, Some(&today)),
        ];
        let got: Vec<String> = pinned(&items, T).into_iter().collect();
        assert_eq!(got, ["x1", "x2"]);
        assert!(
            pinned(&items, "2026-01-16").contains("x1"),
            "answered for the 16th"
        );
    }

    #[test]
    fn the_stored_question_is_for_the_pilot_about_its_item() {
        let ItemOp::Create {
            id,
            kind,
            recipient,
            origin_object,
            options,
            on_behalf_of_user,
            ..
        } = create(&q("plan-q-x"))
        else {
            panic!("a Create")
        };
        assert_eq!(id.as_deref(), Some("plan-q-x"));
        assert_eq!(
            (kind, recipient),
            (ItemType::PendingDecision, Recipient::Pilot)
        );
        assert_eq!(origin_object.as_deref(), Some("x1"));
        assert_eq!(options.len(), 1);
        assert!(!on_behalf_of_user);
    }
}
