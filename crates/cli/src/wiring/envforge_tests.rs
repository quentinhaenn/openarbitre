use arbitre_core::{Author, Change, LocalChange, RecordId, ready};
use arbitre_memory::record::Project;
use arbitre_sqlite::{Options, SqliteStore};

use super::*;

fn project(name: &str, env: &str, repos: &[&str]) -> Project {
    Project {
        name: name.into(),
        environment: env.into(),
        repos: repos.iter().map(|r| r.to_string()).collect(),
        names: vec![],
    }
}

fn store(tag: &str) -> SqliteStore {
    let dir = std::env::temp_dir().join(format!("arbitre-envforge-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("temp dir");
    crate::store::open(&dir.join("s.db")).expect("store")
}

fn bind(store: &SqliteStore, env: &str, login: &str) {
    let change = LocalChange {
        record: RecordId {
            module: "prs".into(),
            category: "account".into(),
            id: env.into(),
        },
        change: Change::field("login", login.as_bytes()),
        author: Author::UiUser,
    };
    ready(arbitre_core::Store::apply_local(
        store,
        1_768_485_900_000,
        &[change],
    ))
    .expect("bound");
}

fn tokens(login: &str) -> Option<String> {
    match login {
        "alice" => Some("tok-alice".into()),
        "bob" => Some("tok-bob".into()),
        _ => None,
    }
}

#[test]
fn a_declared_repo_has_the_environment_of_its_project() {
    let ps = [
        project("a", "employer", &["/r/a"]),
        project("b", "personal", &["/r/b"]),
    ];
    assert_eq!(environment_of("/r/a", &ps), Some("employer"));
    assert_eq!(environment_of("/r/b", &ps), Some("personal"));
}

#[test]
fn an_undeclared_or_empty_repo_has_no_environment() {
    let ps = [project("a", "employer", &["/r/a"])];
    assert_eq!(environment_of("/r/z", &ps), None);
    assert_eq!(environment_of("", &ps), None);
}

#[test]
fn a_project_in_another_environment_word_has_none() {
    let ps = [project("a", "dev", &["/r/a"])];
    assert_eq!(environment_of("/r/a", &ps), None);
}

#[test]
fn the_token_is_the_one_of_the_bound_login() {
    let s = store("bound");
    bind(&s, "employer", "alice");
    bind(&s, "personal", "bob");
    assert_eq!(
        account_token(&s, "employer", &tokens).as_deref(),
        Some("tok-alice")
    );
    assert_eq!(
        account_token(&s, "personal", &tokens).as_deref(),
        Some("tok-bob")
    );
}

#[test]
fn no_bound_login_gives_no_token() {
    let s = store("unbound");
    bind(&s, "employer", "alice");
    assert_eq!(account_token(&s, "personal", &tokens), None);
}

#[test]
fn a_port_failure_gives_no_token() {
    let s = store("down");
    bind(&s, "employer", "carol");
    assert_eq!(account_token(&s, "employer", &tokens), None);
}
