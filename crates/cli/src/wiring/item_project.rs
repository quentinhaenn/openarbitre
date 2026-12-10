//! Project of an item, derived at reading (ST-101 RG-ST101-3): the stored name, else the
//! ST-49 rule over the item's gesture. Pure; `arbitre_item.rs` reads the facts.

use arbitre_memory::membership::{Basis, Request, request_owner};
use arbitre_memory::record::Project;

/// What is known of one item.
pub struct Fact {
    pub id: String,
    /// Name stored in `plan/item/<id>`.
    pub stored: Option<String>,
    /// Facts of its gesture record, for an item an agent deposited.
    pub gesture: Option<Request>,
}

/// `basis`: `set`, `proven`, `declared` or `none`.
#[derive(Debug, PartialEq, Eq)]
pub struct Row {
    pub id: String,
    pub project: String,
    pub environment: String,
    pub basis: &'static str,
    /// A stored name that no project carries.
    pub unknown: bool,
}

/// One row per fact, sorted by id; names are matched exactly.
pub fn resolve(
    facts: &[Fact],
    projects: &[Project],
    same: &impl Fn(&str, &str) -> bool,
) -> Vec<Row> {
    let mut rows: Vec<Row> = facts
        .iter()
        .map(|f| {
            let row = |p: &str, e: &str, basis, unknown| Row {
                id: f.id.clone(),
                project: p.into(),
                environment: e.into(),
                basis,
                unknown,
            };
            if let Some(name) = &f.stored {
                return match projects.iter().find(|p| &p.name == name) {
                    Some(p) => row(name, &p.environment, "set", false),
                    None => row(name, "", "set", true),
                };
            }
            match f.gesture.as_ref().map(|g| request_owner(projects, g, same)) {
                Some((Some(p), b)) => {
                    let basis = if b == Basis::Proven {
                        "proven"
                    } else {
                        "declared"
                    };
                    row(&p.name, &p.environment, basis, false)
                }
                _ => row("", "", "none", false),
            }
        })
        .collect();
    rows.sort_by(|a, b| a.id.cmp(&b.id));
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    fn same(a: &str, b: &str) -> bool {
        a == b
    }

    fn proj(name: &str, env: &str, repos: &[&str]) -> Project {
        Project {
            name: name.into(),
            environment: env.into(),
            repos: repos.iter().map(|r| (*r).into()).collect(),
            names: vec![],
        }
    }

    fn fact(id: &str, stored: Option<&str>, g: Option<(bool, Option<&str>, &str)>) -> Fact {
        Fact {
            id: id.into(),
            stored: stored.map(Into::into),
            gesture: g.map(|(verified, session_repo, declared)| Request {
                id: id.into(),
                verified,
                session_repo: session_repo.map(Into::into),
                declared_repo: declared.into(),
            }),
        }
    }

    fn one(f: Fact, projects: &[Project]) -> (String, String, &'static str, bool) {
        let r = resolve(&[f], projects, &same).remove(0);
        (r.project, r.environment, r.basis, r.unknown)
    }

    #[test]
    fn stored_beats_derived_and_reads_the_environment_of_the_project() {
        let ps = [
            proj("A", "employer", &["/a"]),
            proj("B", "personal", &["/b"]),
        ];
        let f = fact("i", Some("B"), Some((true, Some("/a"), "/a")));
        assert_eq!(one(f, &ps), ("B".into(), "personal".into(), "set", false));
        // the environment is read now: an edited project moves the answer, no item write
        let ps = [
            proj("A", "employer", &["/a"]),
            proj("B", "employer", &["/b"]),
        ];
        let f = fact("i", Some("B"), None);
        assert_eq!(one(f, &ps).1, "employer");
    }

    #[test]
    fn a_stored_name_no_project_carries_is_unknown_and_case_matters() {
        let ps = [proj("Acme", "employer", &[])];
        let f = fact("i", Some("acme"), None);
        assert_eq!(one(f, &ps), ("acme".into(), "".into(), "set", true));
    }

    #[test]
    fn derived_follows_the_verified_session_before_the_declared_repo() {
        let ps = [
            proj("A", "employer", &["/a"]),
            proj("B", "personal", &["/b"]),
        ];
        let f = fact("i", None, Some((true, Some("/b"), "/a")));
        assert_eq!(
            one(f, &ps),
            ("B".into(), "personal".into(), "proven", false)
        );
        let f = fact("i", None, Some((false, None, "/a")));
        assert_eq!(
            one(f, &ps),
            ("A".into(), "employer".into(), "declared", false)
        );
    }

    #[test]
    fn two_matching_projects_an_empty_repo_or_a_removed_repo_give_none() {
        let two = [
            proj("A", "employer", &["/x"]),
            proj("B", "employer", &["/x"]),
        ];
        let f = |repo| fact("i", None, Some((false, None, repo)));
        assert_eq!(one(f("/x"), &two).2, "none");
        let one_p = [proj("A", "employer", &["/a"])];
        assert_eq!(one(f(""), &one_p).2, "none");
        // the repo left its project: nothing owns it any more
        let gone = [proj("A", "employer", &[])];
        assert_eq!(one(f("/a"), &gone), ("".into(), "".into(), "none", false));
        assert_eq!(one(fact("i", None, None), &one_p).2, "none");
    }

    #[test]
    fn rows_are_sorted_by_id() {
        let ids: Vec<String> = resolve(&[fact("b", None, None), fact("a", None, None)], &[], &same)
            .into_iter()
            .map(|r| r.id)
            .collect();
        assert_eq!(ids, ["a", "b"]);
    }
}
