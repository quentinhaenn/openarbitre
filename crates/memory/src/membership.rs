//! Project of a repository text, a request and a session (ST-49 RG-ST49-1.1 to 1.4). Pure:
//! the identity of two repository texts is injected as `same`.

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use crate::record::Project;

/// The one project with an entry that is the same repository as `text`; none for an empty text,
/// for no match and for two matching projects (never guessed).
pub fn owner<'a>(
    projects: &'a [Project],
    text: &str,
    same: &impl Fn(&str, &str) -> bool,
) -> Option<&'a Project> {
    if text.is_empty() {
        return None;
    }
    let mut hits = projects
        .iter()
        .filter(|p| p.repos.iter().any(|e| same(e, text)));
    let first = hits.next()?;
    hits.next().is_none().then_some(first)
}

/// How a request got its project.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Basis {
    Proven,
    Declared,
}

/// A waiting request, as the placement needs it.
#[derive(Debug, Clone)]
pub struct Request {
    pub id: String,
    pub verified: bool,
    /// Repository of the session record the request names, when that record exists.
    pub session_repo: Option<String>,
    pub declared_repo: String,
}

#[derive(Debug, Clone)]
pub struct Session {
    pub id: String,
    pub repo: String,
}

/// What one bucket holds, each list sorted by id.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Bucket {
    pub requests: Vec<(String, Basis)>,
    pub sessions: Vec<String>,
}

/// Every project (empty ones included) and the subjects that have none.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Buckets {
    pub by_project: BTreeMap<String, Bucket>,
    pub unassigned: Bucket,
}

impl Buckets {
    fn slot(&mut self, owner: Option<&Project>) -> &mut Bucket {
        match owner {
            Some(p) => self.by_project.entry(p.name.clone()).or_default(),
            None => &mut self.unassigned,
        }
    }
}

/// Project of a request: the first rule that matches wins, even when it finds no owner
/// (RG-ST49-1.3).
pub fn request_owner<'a>(
    projects: &'a [Project],
    r: &Request,
    same: &impl Fn(&str, &str) -> bool,
) -> (Option<&'a Project>, Basis) {
    match (&r.session_repo, r.verified) {
        (Some(s), true) => (owner(projects, s, same), Basis::Proven),
        (Some(s), false) => (owner(projects, s, same), Basis::Declared),
        (None, _) => (owner(projects, &r.declared_repo, same), Basis::Declared),
    }
}

/// Puts every request and session in exactly one bucket.
pub fn partition(
    projects: &[Project],
    requests: &[Request],
    sessions: &[Session],
    same: &impl Fn(&str, &str) -> bool,
) -> Buckets {
    let mut b = Buckets::default();
    for p in projects {
        b.slot(Some(p));
    }
    for r in requests {
        let (o, basis) = request_owner(projects, r, same);
        b.slot(o).requests.push((r.id.clone(), basis));
    }
    for s in sessions {
        let o = owner(projects, &s.repo, same);
        b.slot(o).sessions.push(s.id.clone());
    }
    for bucket in b.by_project.values_mut().chain([&mut b.unassigned]) {
        bucket.requests.sort_by(|x, y| x.0.cmp(&y.0));
        bucket.sessions.sort();
    }
    b
}

#[cfg(test)]
mod tests {
    use alloc::vec;

    use proptest::prelude::*;

    use super::*;

    /// Test identity: the same text once a trailing slash is dropped.
    fn same(a: &str, b: &str) -> bool {
        a.trim_end_matches('/') == b.trim_end_matches('/')
    }

    fn proj(name: &str, repos: &[&str]) -> Project {
        Project {
            name: name.into(),
            environment: "dev".into(),
            repos: repos.iter().map(|r| (*r).into()).collect(),
            names: vec![],
        }
    }

    fn req(id: &str, verified: bool, session: Option<&str>, repo: &str) -> Request {
        Request {
            id: id.into(),
            verified,
            session_repo: session.map(Into::into),
            declared_repo: repo.into(),
        }
    }

    fn ses(id: &str, repo: &str) -> Session {
        Session {
            id: id.into(),
            repo: repo.into(),
        }
    }

    fn name(p: Option<&Project>) -> Option<&str> {
        p.map(|p| p.name.as_str())
    }

    #[test]
    fn owner_matches_one_project_by_identity() {
        // Rows 1, 7: spellings of one repository give one owner.
        let ps = [proj("A", &["/w/a"]), proj("B", &["/w/b"])];
        assert_eq!(name(owner(&ps, "/w/a", &same)), Some("A"));
        assert_eq!(name(owner(&ps, "/w/a/", &same)), Some("A"));
        assert_eq!(name(owner(&ps, "/w/b", &same)), Some("B"));
    }

    #[test]
    fn owner_is_none_for_empty_unknown_and_ambiguous() {
        // Rows 5, 6, 8, 9.
        let ps = [
            proj("A", &["/w/a"]),
            proj("B", &["/w/a/"]),
            proj("C", &["/w/c"]),
        ];
        assert_eq!(owner(&ps, "", &same), None);
        assert_eq!(owner(&ps, "/w/zzz", &same), None);
        assert_eq!(owner(&ps, "a", &same), None, "no folder-name matching");
        assert_eq!(owner(&ps, "/w/a", &same), None, "two projects match");
        assert_eq!(name(owner(&ps, "/w/c", &same)), Some("C"));
    }

    #[test]
    fn a_project_with_two_matching_entries_still_owns() {
        let ps = [proj("A", &["/w/a", "/w/a/"])];
        assert_eq!(name(owner(&ps, "/w/a", &same)), Some("A"));
    }

    #[test]
    fn a_request_follows_the_first_rule_that_matches() {
        let ps = [proj("A", &["/w/a"]), proj("B", &["/w/b"])];
        let rs = [
            req("r1", true, Some("/w/a"), ""),
            req("r2", false, None, "/w/a"),
            req("r3", true, None, "/w/a"),
            req("r4", false, Some("/w/a"), "/w/b"),
            req("r5", false, None, "/w/zzz"),
            req("r6", false, None, ""),
            req("r7", true, Some("/w/zzz"), "/w/a"),
        ];
        let b = partition(&ps, &rs, &[], &same);
        let a = &b.by_project["A"].requests;
        assert_eq!(
            a,
            &vec![
                ("r1".into(), Basis::Proven),
                ("r2".into(), Basis::Declared),
                ("r3".into(), Basis::Declared),
                ("r4".into(), Basis::Declared),
            ]
        );
        assert!(b.by_project["B"].requests.is_empty());
        let ids: Vec<_> = b.unassigned.requests.iter().map(|r| r.0.as_str()).collect();
        assert_eq!(
            ids,
            ["r5", "r6", "r7"],
            "a rule with no owner does not fall through"
        );
    }

    #[test]
    fn sessions_go_to_their_project_and_empty_projects_keep_a_row() {
        let ps = [proj("A", &["/w/a"]), proj("B", &["/w/b"])];
        let b = partition(
            &ps,
            &[],
            &[ses("s2", "/w/a"), ses("s1", "/w/a/"), ses("s3", "/x")],
            &same,
        );
        assert_eq!(b.by_project["A"].sessions, ["s1", "s2"]);
        assert_eq!(b.by_project["B"], Bucket::default());
        assert_eq!(b.unassigned.sessions, ["s3"]);
    }

    fn pool() -> (Vec<Project>, Vec<Request>, Vec<Session>) {
        let ps = vec![
            proj("A", &["/w/a"]),
            proj("B", &["/w/b", "/w/c"]),
            proj("C", &["/w/a/"]),
        ];
        let rs = vec![
            req("r1", true, Some("/w/b"), ""),
            req("r2", false, None, "/w/c/"),
            req("r3", false, None, "/w/a"),
            req("r4", false, Some("/w/zzz"), "/w/b"),
            req("r5", true, None, "/w/b"),
        ];
        let ss = vec![
            ses("s1", "/w/b"),
            ses("s2", "/w/a"),
            ses("s3", "/w/c/"),
            ses("s4", ""),
        ];
        (ps, rs, ss)
    }

    proptest! {
        #[test]
        fn buckets_do_not_depend_on_order_and_partition_the_subjects(seed in 0usize..1000) {
            let (mut ps, mut rs, mut ss) = pool();
            let want = partition(&ps, &rs, &ss, &same);
            let k = seed % ps.len();
            ps.rotate_left(k);
            let k = seed % rs.len();
            rs.rotate_left(k);
            let k = seed % ss.len();
            ss.rotate_left(k);
            if seed % 2 == 0 { ps.reverse(); rs.reverse(); ss.reverse(); }
            let got = partition(&ps, &rs, &ss, &same);
            prop_assert_eq!(&got, &want);
            let n = |f: fn(&Bucket) -> usize| {
                got.by_project.values().map(f).sum::<usize>() + f(&got.unassigned)
            };
            prop_assert_eq!(n(|b| b.requests.len()), rs.len());
            prop_assert_eq!(n(|b| b.sessions.len()), ss.len());
        }
    }
}
