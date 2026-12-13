//! ST-122 red tests: the `anvil.kg.*` actions through the Dispatcher on a real store, and the
//! Questions raised by merged writes. Locked: a coder never edits them.
//! Specs: `.ctdd/cadre/kg-model/kg-model.md` 5 to 7, `kg-traversal.md` 5 to 7; plan T-1, T-2.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Once;

use anvil_core::{
    Author, Change, EdgeIndex, LocalChange, Position, Principal, RecordId, Store, Value, Write,
};
use anvil_memory::kg::fact::triple_id;
use anvil_memory::kg::tbox::Rel;
use anvil_sqlite::SqliteStore;
use sha2::{Digest, Sha256};

use super::*;
use crate::clock::SystemClock;
use crate::dispatch::{DispatchError, Dispatcher};
use crate::modules::{self, Modules};
use crate::store::{self, block_on, wait};

const A_RS: &str = "pub struct Block { pub id: u32 }\npub fn reconcile(b: &Block) -> u32 { helper(b) }\nfn helper(b: &Block) -> u32 { b.id }";
const B_RS: &str = "use crate::a::reconcile;\npub fn run() { reconcile(&todo) }";
const TOKEN: &str = "kg-token";

fn pilot() -> Principal {
    Principal::Pilot
}

fn cli() -> Principal {
    Principal::LocalCli
}

fn agent(session: &str) -> Principal {
    Principal::Agent {
        session: Some(session.into()),
    }
}

fn s(x: &str) -> Value {
    Value::Str(x.into())
}

fn strs(xs: &[&str]) -> Value {
    Value::List(xs.iter().map(|x| s(x)).collect())
}

fn get(v: &Value, k: &str) -> Value {
    let Value::Object(o) = v else {
        panic!("object")
    };
    o.get(k).cloned().unwrap_or_else(|| panic!("no key {k}"))
}

fn text(v: &Value, k: &str) -> String {
    match get(v, k) {
        Value::Str(t) => t,
        other => panic!("{k}: {other:?}"),
    }
}

/// The string fields `keys` of each object of the list `key`.
fn rows(v: &Value, key: &str, keys: &[&str]) -> Vec<Vec<String>> {
    let Value::List(items) = get(v, key) else {
        panic!("{key}: a list")
    };
    items
        .iter()
        .map(|i| keys.iter().map(|k| text(i, k)).collect())
        .collect()
}

fn ids(v: &Value, key: &str) -> Vec<String> {
    let mut out: Vec<String> = rows(v, key, &["id"]).into_iter().flatten().collect();
    out.sort();
    out
}

fn sorted(mut xs: Vec<String>) -> Vec<String> {
    xs.sort();
    xs
}

/// The id of the refusal, whichever door refused.
fn refused(r: Result<Value, DispatchError>) -> String {
    match r {
        Err(DispatchError::Action(e) | DispatchError::Pilot(e)) => e.id().to_string(),
        other => panic!("expected a refusal, got {other:?}"),
    }
}

fn ok(r: Result<Value, DispatchError>) -> Value {
    r.unwrap_or_else(|e| panic!("refused: {e:?}"))
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Agent sessions prove themselves with this token (`ANVIL_SESSION_TOKEN`).
fn use_token() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        // SAFETY: set once, before any session is proven; only the kg tests present a token.
        unsafe { std::env::set_var("ANVIL_SESSION_TOKEN", TOKEN) };
    });
}

fn git(dir: &Path, args: &[&str]) {
    assert!(
        Command::new("git")
            .current_dir(dir)
            .args(args)
            .status()
            .unwrap()
            .success()
    );
}

/// A store, the projects P (repository `p`, crate `fx`) and Q (repository `q`), and the started
/// agent session `sess-p` whose repository is `p`.
struct Fx {
    store: SqliteStore,
    modules: Modules,
    p: PathBuf,
}

fn fx(tag: &str, declared: bool) -> Fx {
    use_token();
    let dir = std::env::temp_dir().join(format!("anvil-kg-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let (p, q) = (dir.join("p"), dir.join("q"));
    std::fs::create_dir_all(p.join("src")).unwrap();
    std::fs::create_dir_all(&q).unwrap();
    std::fs::write(
        p.join("Cargo.toml"),
        "[package]\nname = \"fx\"\nversion = \"0.1.0\"\n",
    )
    .unwrap();
    std::fs::write(p.join("src/a.rs"), A_RS).unwrap();
    std::fs::write(p.join("src/b.rs"), B_RS).unwrap();
    git(&p, &["init", "-q"]);
    git(&p, &["add", "-A"]);
    let f = Fx {
        store: store::open(&dir.join("s.db")).expect("store"),
        modules: modules::all(),
        p,
    };
    if declared {
        for (name, repo) in [("P", &f.p), ("Q", &q)] {
            let input = obj(&[
                ("name", s(name)),
                ("environment", s("employer")),
                ("repos", strs(&[repo.to_str().unwrap()])),
            ]);
            ok(f.run(&pilot(), "anvil.memory.project.set", input));
        }
        f.session("sess-p");
    }
    f
}

fn obj(pairs: &[(&str, Value)]) -> Value {
    Value::Object(
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.clone()))
            .collect(),
    )
}

impl Fx {
    fn run(&self, who: &Principal, name: &str, input: Value) -> Result<Value, DispatchError> {
        Dispatcher {
            modules: &self.modules,
            store: &self.store,
            clock: &SystemClock,
            author: who.author(),
        }
        .call(who, name, input)
    }

    fn call(
        &self,
        who: &Principal,
        action: &str,
        given: &[(&str, Value)],
    ) -> Result<Value, DispatchError> {
        self.run(who, &format!("anvil.kg.{action}"), obj(given))
    }

    /// A started agent session of repository `p`.
    fn session(&self, id: &str) {
        self.session_of(id, None);
    }

    /// A started session of repository `p`; `orchestrates` is the project it orchestrates
    /// (`orchestrator::MY_AGENT` for my agent).
    fn session_of(&self, id: &str, orchestrates: Option<&str>) {
        let record = RecordId {
            module: "agents".into(),
            category: "session".into(),
            id: id.into(),
        };
        let digest = hex(&Sha256::digest(TOKEN.as_bytes()));
        // a card role: the dispatcher gates every proven session by its card (ST-192)
        let role = if orchestrates.is_some() {
            "orchestrator"
        } else {
            "story-writer"
        };
        let stamp = anvil_agents::card::card_of(role, orchestrates.unwrap_or(""))
            .map(anvil_agents::card::digest)
            .unwrap_or_default();
        let mut fields = vec![
            ("repo", self.p.to_str().unwrap()),
            ("digest", digest.as_str()),
            ("role", role),
            ("card", stamp.as_str()),
        ];
        fields.extend(orchestrates.map(|o| ("orchestrates", o)));
        let changes: Vec<LocalChange> = fields
            .iter()
            .map(|(k, v)| LocalChange {
                record: record.clone(),
                change: Change::field(k, v.as_bytes()),
                author: Author::System,
            })
            .collect();
        block_on(self.store.apply_local(1_000, &changes))
            .expect("poll")
            .expect("session record");
    }

    /// A node of `class` written by the pilot into project `project` (`None`: environment level).
    fn add(&self, class: &str, statement: &str, project: Option<&str>, links: &[&str]) -> String {
        self.add_as(&pilot(), class, statement, project, links)
    }

    fn add_as(
        &self,
        who: &Principal,
        class: &str,
        statement: &str,
        project: Option<&str>,
        links: &[&str],
    ) -> String {
        let mut input = vec![
            ("class", s(class)),
            ("statement", s(statement)),
            ("links", strs(links)),
        ];
        match project {
            Some(p) => input.push(("project", s(p))),
            None => input.push(("environment", s("employer"))),
        }
        if class == "finding" {
            input.push(("polarity", s("negative")));
        }
        text(&ok(self.call(who, "node.add", &input)), "id")
    }

    fn link(&self, a: &str, rel: &str, b: &str) -> Result<Value, DispatchError> {
        self.call(
            &pilot(),
            "link",
            &[("s", s(a)), ("rel", s(rel)), ("o", s(b))],
        )
    }

    /// Every write of the log.
    fn writes(&self) -> Vec<Write> {
        wait(self.store.writes_since(Position::START))
            .expect("log")
            .into_iter()
            .map(|(_, w)| w)
            .collect()
    }

    /// Merges the writes of `from` into this store (what sync does).
    fn receive(&self, from: &Fx) {
        block_on(self.store.apply(&from.writes()))
            .expect("poll")
            .expect("merge");
    }

    fn open_questions(&self) -> Value {
        ok(self.call(&pilot(), "question.list", &[]))
    }
}

// ---- T-1: the catalogue

#[test]
fn the_catalogue_names_the_thirteen_actions_and_only_one_is_pilot_only() {
    let all = descriptors();
    let names: Vec<&str> = all.iter().map(|a| a.name.as_str()).collect();
    assert_eq!(names, NAMES);
    let pilot_only: Vec<&str> = all
        .iter()
        .filter(|a| a.pilot_only)
        .map(|a| a.name.as_str())
        .collect();
    assert_eq!(pilot_only, ["anvil.kg.question.answer"]);
    let writes: Vec<&str> = all
        .iter()
        .filter(|a| a.mutating)
        .map(|a| a.name.as_str())
        .collect();
    assert_eq!(
        writes,
        [
            "anvil.kg.node.add",
            "anvil.kg.link",
            "anvil.kg.unlink",
            "anvil.kg.supersede",
            "anvil.kg.withdraw",
            "anvil.kg.restore",
            "anvil.kg.question.answer",
        ]
    );
    // Wrong case: mark `read` mutating, or `question.answer` open to every caller.
}

// ---- T-1: every action runs with its optional keys omitted

#[test]
fn the_write_actions_run_with_optional_keys_omitted() {
    let f = fx("writes", true);
    let d1 = f.add("decision", "Keep the ledger append-only", Some("P"), &[]);
    let d2 = text(
        &ok(f.call(
            &pilot(),
            "node.add",
            &[
                ("class", s("decision")),
                ("statement", s("Reconcile nightly")),
                ("project", s("P")),
                ("links", strs(&[&format!("derives_from:{d1}")])),
            ],
        )),
        "id",
    );
    let read = ok(f.call(&pilot(), "read", &[("id", s(&d2))]));
    assert_eq!(
        (
            text(&read, "class").as_str(),
            text(&read, "statement").as_str(),
            text(&read, "environment").as_str(),
            text(&read, "project").as_str(),
            text(&read, "by").as_str()
        ),
        ("decision", "Reconcile nightly", "employer", "P", "pilot")
    );
    assert_eq!(get(&read, "withdrawn"), Value::Bool(false));
    // `node.add` wrote its triple in the same batch.
    let unlinked = ok(f.call(
        &pilot(),
        "unlink",
        &[("s", s(&d2)), ("rel", s("derives_from")), ("o", s(&d1))],
    ));
    assert_eq!(
        (
            text(&unlinked, "s"),
            text(&unlinked, "rel"),
            text(&unlinked, "o")
        ),
        (d2.clone(), "derives_from".into(), d1.clone())
    );
    let d3 = f.add("decision", "Archive after a year", Some("P"), &[]);
    let linked = ok(f.link(&d3, "derives_from", &d1));
    assert_eq!(text(&linked, "rel"), "derives_from");
    let next = ok(f.call(
        &pilot(),
        "supersede",
        &[
            ("id", s(&d1)),
            ("statement", s("Keep the ledger append-only, always")),
        ],
    ));
    let d1b = text(&next, "id");
    assert_ne!(d1b, d1);
    let read = ok(f.call(&pilot(), "read", &[("id", s(&d1b))]));
    assert_eq!(
        (text(&read, "class"), text(&read, "project")),
        ("decision".into(), "P".into())
    );
    let w = ok(f.call(&pilot(), "withdraw", &[("id", s(&d2))]));
    assert_eq!(get(&w, "withdrawn"), Value::Bool(true));
    let r = ok(f.call(&pilot(), "restore", &[("id", s(&d2))]));
    assert_eq!(get(&r, "withdrawn"), Value::Bool(false));
    // Wrong case: a write action that ignores its input, or restore that leaves the node withdrawn.
}

#[test]
fn the_read_actions_run_with_optional_keys_omitted() {
    let f = fx("reads", true);
    let d1 = f.add("decision", "Prefer cursors over offsets", Some("P"), &[]);
    let q = f.add(
        "question",
        "Which order wins?",
        Some("P"),
        &[&format!("raises:{d1}")],
    );
    let found = ok(f.call(&pilot(), "search", &[("words", s("cursors"))]));
    assert_eq!(ids(&found, "results"), std::slice::from_ref(&d1));
    assert_eq!(
        rows(&found, "results", &["class", "statement"]),
        [["decision", "Prefer cursors over offsets"]]
    );
    let none = ok(f.call(&pilot(), "context-for", &[]));
    assert_eq!(get(&none, "picks"), Value::List(vec![]));
    let lineage = ok(f.call(&pilot(), "lineage", &[("id", s(&d1))]));
    assert_eq!(
        rows(&lineage, "nodes", &["id", "reason"]),
        Vec::<Vec<String>>::new()
    );
    let list = ok(f.call(&pilot(), "question.list", &[]));
    assert_eq!(
        rows(&list, "questions", &["id", "state"]),
        [[q.clone(), "open".to_string()]]
    );
    let shown = ok(f.call(&pilot(), "question.show", &[("id", s(&q))]));
    assert_eq!(text(&shown, "state"), "open");
    assert_eq!(get(&shown, "raises"), strs(&[&d1]));
    assert_eq!(get(&shown, "answers"), Value::List(vec![]));
    let answered = ok(f.call(
        &pilot(),
        "question.answer",
        &[("id", s(&q)), ("statement", s("Order by rank, then id"))],
    ));
    let shown = ok(f.call(&pilot(), "question.show", &[("id", s(&q))]));
    assert_eq!(text(&shown, "state"), "answered");
    assert_eq!(
        get(&shown, "answers"),
        strs(&[&text(&answered, "decision")])
    );
    // Wrong case: `question.show` that never looks at the `answers` triples.
}

// ---- T-1: refusals keep their ids

#[test]
fn a_finding_without_concerns_is_refused_and_nothing_is_written() {
    let f = fx("finding", true);
    let anchor = format!(
        "concerns:file:{}:src/a.rs",
        f.p.file_name().unwrap().to_str().unwrap()
    );
    let r = f.call(
        &pilot(),
        "node.add",
        &[
            ("class", s("finding")),
            ("polarity", s("negative")),
            ("statement", s("orphan finding")),
            ("project", s("P")),
            ("links", strs(&[])),
        ],
    );
    assert_eq!(refused(r), "kg_finding_without_concerns");
    let found = ok(f.call(&pilot(), "search", &[("words", s("orphan"))]));
    assert_eq!(ids(&found, "results"), Vec::<String>::new());
    // Boundary: the same finding with one `concerns` is accepted.
    let id = f.add("finding", "anchored finding", Some("P"), &[&anchor]);
    assert!(!id.is_empty());
    // Wrong case: skip the single-fact validation before the write.
}

#[test]
fn a_file_link_to_a_repository_the_registry_does_not_name_is_refused() {
    let f = fx("unresolved", true);
    let name = f.p.file_name().unwrap().to_str().unwrap();
    // The absolute path is not a registry name: context_for could never reach this edge.
    let by_path = format!("concerns:file:{}:src/a.rs", f.p.display());
    let r = f.call(
        &pilot(),
        "node.add",
        &[
            ("class", s("finding")),
            ("polarity", s("negative")),
            ("statement", s("anchored by path")),
            ("project", s("P")),
            ("links", strs(&[&by_path])),
        ],
    );
    assert_eq!(refused(r), "kg_link_unresolved");
    let found = ok(f.call(&pilot(), "search", &[("words", s("anchored"))]));
    assert_eq!(ids(&found, "results"), Vec::<String>::new());
    // Boundary: the registry name resolves.
    let by_name = format!("concerns:file:{name}:src/a.rs");
    assert!(
        !f.add("finding", "anchored by name", Some("P"), &[&by_name])
            .is_empty()
    );
}

#[test]
fn a_cycle_is_refused_with_the_constraint_id() {
    let f = fx("cycle", true);
    let (d1, d2, d3) = (
        f.add("decision", "first", Some("P"), &[]),
        f.add("decision", "second", Some("P"), &[]),
        f.add("decision", "third", Some("P"), &[]),
    );
    ok(f.link(&d2, "derives_from", &d1));
    assert_eq!(refused(f.link(&d1, "derives_from", &d2)), "kg_constraint");
    // Boundary: a link that closes no cycle goes through.
    ok(f.link(&d1, "derives_from", &d3));
    // Wrong case: a store that does not check acyclicity in the write's transaction.
}

// ---- T-1: read and neighbourhood

#[test]
fn read_with_hops_lists_the_neighbours_by_distance() {
    let f = fx("hops", true);
    let d1 = f.add("decision", "root", Some("P"), &[]);
    let d2 = f.add(
        "decision",
        "middle",
        Some("P"),
        &[&format!("derives_from:{d1}")],
    );
    let d3 = f.add(
        "decision",
        "leaf",
        Some("P"),
        &[&format!("derives_from:{d2}")],
    );
    let one = ok(f.call(&pilot(), "read", &[("id", s(&d3)), ("hops", Value::Int(1))]));
    assert_eq!(
        rows(&one, "neighbours", &["id", "class", "reason"]),
        [[d2.clone(), "decision".into(), "hop1".into()]]
    );
    let two = ok(f.call(&pilot(), "read", &[("id", s(&d3)), ("hops", Value::Int(2))]));
    assert_eq!(
        rows(&two, "neighbours", &["id", "reason"]),
        [[d2, "hop1".to_string()], [d1, "hop2".to_string()]]
    );
    let zero = ok(f.call(&pilot(), "read", &[("id", s(&d3))]));
    assert_eq!(get(&zero, "neighbours"), Value::List(vec![]));
    // Boundary: the schema stops at 3 hops.
    let r = f.call(&pilot(), "read", &[("id", s(&d3)), ("hops", Value::Int(4))]);
    assert!(matches!(r, Err(DispatchError::Input(_))), "{r:?}");
    // Wrong case: ignore `hops`, or count the node itself as its neighbour.
}

// ---- T-1: reach

#[test]
fn an_agent_bound_to_p_never_sees_a_node_of_q() {
    let f = fx("reach", true);
    let in_p = f.add("decision", "needle of project p", Some("P"), &[]);
    let in_q = f.add("decision", "needle of project q", Some("Q"), &[]);
    let in_env = f.add("decision", "needle of the environment", None, &[]);
    let me = agent("sess-p");
    let found = ok(f.call(&me, "search", &[("words", s("needle"))]));
    assert_eq!(
        ids(&found, "results"),
        sorted(vec![in_p.clone(), in_env.clone()])
    );
    assert_eq!(
        refused(f.call(&me, "read", &[("id", s(&in_q))])),
        "kg_not_found"
    );
    let own = ok(f.call(&me, "read", &[("id", s(&in_p))]));
    assert_eq!(text(&own, "project"), "P");
    // Boundary: the pilot and the CLI read both projects.
    let all = sorted(vec![in_p.clone(), in_q.clone(), in_env.clone()]);
    for who in [pilot(), cli()] {
        let found = ok(f.call(&who, "search", &[("words", s("needle"))]));
        assert_eq!(ids(&found, "results"), all);
    }
    // Wrong case: a search that filters by scope after paging, or `read` that skips the reach check.
}

#[test]
fn an_agent_writes_only_into_its_project() {
    let f = fx("agent-write", true);
    let me = agent("sess-p");
    let input = |extra: (&'static str, Value)| {
        vec![
            ("class", s("decision")),
            ("statement", s("by the agent")),
            ("links", strs(&[])),
            extra,
        ]
    };
    assert_eq!(
        refused(f.call(&me, "node.add", &input(("project", s("Q"))))),
        "kg_scope_forbidden"
    );
    let ok_id = text(
        &ok(f.call(&me, "node.add", &input(("project", s("P"))))),
        "id",
    );
    let read = ok(f.call(&pilot(), "read", &[("id", s(&ok_id))]));
    assert_eq!(
        (text(&read, "project"), text(&read, "by")),
        ("P".into(), "agent:sess-p".into())
    );
    // Wrong case: let the agent name any project.
}

#[test]
fn the_cli_and_the_pilot_write_only_into_a_named_scope() {
    let f = fx("named-scope", true);
    let bare = [
        ("class", s("decision")),
        ("statement", s("no scope named")),
        ("links", strs(&[])),
    ];
    for who in [cli(), pilot()] {
        assert_eq!(
            refused(f.call(&who, "node.add", &bare)),
            "kg_scope_required"
        );
    }
    let named = [
        ("class", s("decision")),
        ("statement", s("scope named")),
        ("links", strs(&[])),
        ("project", s("P")),
    ];
    let id = text(&ok(f.call(&cli(), "node.add", &named)), "id");
    let read = ok(f.call(&cli(), "read", &[("id", s(&id))]));
    assert_eq!(text(&read, "by"), "cli");
    // Wrong case: default an unnamed scope for the CLI.
}

#[test]
fn only_the_pilot_answers_a_question() {
    let f = fx("pilot-only", true);
    let d1 = f.add("decision", "context", Some("P"), &[]);
    let q = f.add(
        "question",
        "Who answers?",
        Some("P"),
        &[&format!("raises:{d1}")],
    );
    let input = [("id", s(&q)), ("statement", s("The pilot does"))];
    for who in [cli(), agent("sess-p")] {
        assert_eq!(
            refused(f.call(&who, "question.answer", &input)),
            "pilot_only"
        );
    }
    let shown = ok(f.call(&pilot(), "question.show", &[("id", s(&q))]));
    assert_eq!(text(&shown, "state"), "open", "refused calls wrote nothing");
    ok(f.call(&pilot(), "question.answer", &input));
    // Wrong case: leave `pilot_only` off the descriptor.
}

// ---- T-1: context_for on the worked example (`kg-traversal.md` 3.4) and AC-4

#[test]
fn context_for_the_worked_example_reports_reasons_and_real_freshness() {
    let f = fx("context", true);
    let symbol = "sym:p:rust:fx::a::reconcile".to_string(); // repository `p`: the folder name
    let d1 = f.add("decision", "Ids are never reused", Some("P"), &[]);
    let d2 = f.add(
        "decision",
        "Reconcile must keep ids",
        Some("P"),
        &[&format!("derives_from:{d1}")],
    );
    let f1 = f.add(
        "finding",
        "reconcile drops the id",
        Some("P"),
        &[&format!("concerns:{symbol}"), &format!("motivates:{d2}")],
    );
    let picks = |f: &Fx| {
        let v = ok(f.call(&pilot(), "context-for", &[("symbols", strs(&[&symbol]))]));
        rows(&v, "picks", &["id", "reason", "freshness"])
    };
    let row =
        |id: &String, reason: &str, fresh: &str| vec![id.clone(), reason.into(), fresh.into()];
    assert_eq!(
        picks(&f),
        [
            row(&f1, "symbol", "fresh"),
            row(&d2, "motivated", "fresh"),
            row(&d1, "ancestor", "fresh"),
        ]
    );
    // The body of the symbol changes: its finding is to recheck, the decisions have no anchor.
    let body = A_RS.replace("{ helper(b) }", "{ helper(b) + 1 }");
    std::fs::write(f.p.join("src/a.rs"), body).unwrap();
    git(&f.p, &["add", "-A"]);
    assert_eq!(
        picks(&f),
        [
            row(&f1, "symbol", "to_recheck"),
            row(&d2, "motivated", "fresh"),
            row(&d1, "ancestor", "fresh"),
        ]
    );
    // The symbol is renamed: its anchor no longer resolves.
    let renamed = A_RS.replace("reconcile", "settle");
    std::fs::write(f.p.join("src/a.rs"), renamed).unwrap();
    git(&f.p, &["add", "-A"]);
    assert_eq!(picks(&f)[0], row(&f1, "symbol", "unresolved"));
    // Wrong case: report `fresh` without reading codegraph, or compare against the file instead of the symbol.
}

/// Chantier 3 follow-up 1: anchors carry the repository name of the registry, never its path.
#[test]
fn anchors_are_named_by_the_registry_name_never_the_path() {
    let f = fx("names", true);
    let declare = |names: Value| {
        let input = obj(&[
            ("name", s("P")),
            ("environment", s("employer")),
            ("repos", strs(&[f.p.to_str().unwrap()])),
            ("names", names),
        ]);
        ok(f.run(&pilot(), "anvil.memory.project.set", input))
    };
    declare(strs(&["core"]));
    let listed = ok(f.run(&pilot(), "anvil.memory.project.list", obj(&[])));
    let Value::List(all) = get(&listed, "projects") else {
        panic!("a list")
    };
    let p = all.iter().find(|p| text(p, "name") == "P").expect("P");
    assert_eq!(get(p, "names"), strs(&["core"]));

    let symbol = "sym:core:rust:fx::a::reconcile";
    let file = "file:core:src/a.rs";
    let by_symbol = f.add(
        "finding",
        "reconcile drops the id",
        Some("P"),
        &[&format!("concerns:{symbol}")],
    );
    let by_file = f.add(
        "finding",
        "a.rs has no tests",
        Some("P"),
        &[&format!("concerns:{file}")],
    );
    let state = |seed: (&str, &str)| {
        let v = ok(f.call(&pilot(), "context-for", &[(seed.0, strs(&[seed.1]))]));
        rows(&v, "picks", &["id", "freshness"])
    };
    assert_eq!(
        state(("symbols", symbol)),
        [[by_symbol.clone(), "fresh".into()]]
    );
    assert_eq!(state(("files", file)), [[by_file.clone(), "fresh".into()]]);
    // The file changes: both anchors are checked against it by name.
    std::fs::write(
        f.p.join("src/a.rs"),
        A_RS.replace("{ helper(b) }", "{ helper(b) + 1 }"),
    )
    .unwrap();
    git(&f.p, &["add", "-A"]);
    assert_eq!(state(("files", file)), [[by_file, "to_recheck".into()]]);
    assert_eq!(
        state(("symbols", symbol)),
        [[by_symbol.clone(), "to_recheck".into()]]
    );
    // An id built on the absolute path is refused (ST-193).
    let by_path = format!("sym:{}:rust:fx::a::reconcile", f.p.display());
    let r = f.call(
        &pilot(),
        "node.add",
        &[
            ("class", s("finding")),
            ("polarity", s("negative")),
            ("statement", s("named by path")),
            ("project", s("P")),
            ("links", strs(&[&format!("concerns:{by_path}")])),
        ],
    );
    assert_eq!(refused(r), "kg_link_unresolved");
}

// ---- Chantier 3 follow-up 2: my agent reads everything and writes nothing

#[test]
fn my_agent_reads_every_scope_of_every_environment_and_writes_none() {
    let f = fx("my-agent", true);
    let home = f.p.parent().unwrap().join("home");
    std::fs::create_dir_all(&home).unwrap();
    ok(f.run(
        &pilot(),
        "anvil.memory.project.set",
        obj(&[
            ("name", s("H")),
            ("environment", s("personal")),
            ("repos", strs(&[home.to_str().unwrap()])),
        ]),
    ));
    f.session_of("sess-my", Some(anvil_agents::orchestrator::MY_AGENT));
    let in_p = f.add("decision", "needle of project p", Some("P"), &[]);
    let in_q = f.add("decision", "needle of project q", Some("Q"), &[]);
    let in_h = f.add("decision", "needle of project h", Some("H"), &[]);
    let in_env = f.add("decision", "needle of the environment", None, &[]);
    let me = agent("sess-my");
    let found = ok(f.call(&me, "search", &[("words", s("needle"))]));
    assert_eq!(
        ids(&found, "results"),
        sorted(vec![
            in_p.clone(),
            in_q.clone(),
            in_h.clone(),
            in_env.clone()
        ])
    );
    for id in [&in_p, &in_q, &in_h, &in_env] {
        assert_eq!(text(&ok(f.call(&me, "read", &[("id", s(id))])), "id"), *id);
    }
    // Every write is refused, whatever the scope named: the my-agent card lists no write
    // action (ST-192), so the dispatcher refuses before the memory scope rule.
    for scope in [
        ("project", "P"),
        ("project", "Q"),
        ("project", "H"),
        ("environment", "employer"),
    ] {
        let input = [
            ("class", s("decision")),
            ("statement", s("by my agent")),
            ("links", strs(&[])),
            (scope.0, s(scope.1)),
        ];
        assert_eq!(
            refused(f.call(&me, "node.add", &input)),
            "role_forbidden",
            "{scope:?}"
        );
    }
    assert_eq!(
        refused(f.call(&me, "withdraw", &[("id", s(&in_q))])),
        "role_forbidden"
    );
    // Boundary: a plain session of `p` still sees its own project only.
    let plain = ok(f.call(&agent("sess-p"), "search", &[("words", s("needle"))]));
    assert_eq!(ids(&plain, "results"), sorted(vec![in_p, in_env]));
}

// ---- T-2: Questions from merged writes

#[test]
fn the_question_id_is_the_hash_of_the_sorted_triple_ids() {
    assert_eq!(
        question_id(&["x".to_string(), "y".to_string()]),
        "q-9ab9de25768ac172"
    );
    let ids = [
        r#"["a","derives_from","b"]"#.to_string(),
        r#"["b","derives_from","a"]"#.to_string(),
    ];
    assert_eq!(question_id(&ids), "q-d6de39446e0c2e78");
    // Boundary: the order of the input does not matter.
    assert_eq!(
        question_id(&[ids[1].clone(), ids[0].clone()]),
        "q-d6de39446e0c2e78"
    );
    // Wrong case: hash the unsorted ids, or the node ids.
}

/// Two stores share d1 and d2, each writes one half of a `derives_from` cycle, both merge.
fn merged_cycle(tag: &str) -> (Fx, Fx, String, String) {
    let a = fx(&format!("{tag}-a"), true);
    let b = fx(&format!("{tag}-b"), false);
    let d1 = a.add("decision", "alpha", Some("P"), &[]);
    let d2 = a.add("decision", "beta", Some("P"), &[]);
    b.receive(&a);
    ok(a.link(&d1, "derives_from", &d2));
    ok(b.link(&d2, "derives_from", &d1));
    a.receive(&b);
    b.receive(&a);
    (a, b, d1, d2)
}

#[test]
fn a_merged_cycle_becomes_one_question_with_the_same_id_on_both_stores() {
    let (a, b, d1, d2) = merged_cycle("merge");
    let (qa, qb) = (a.open_questions(), b.open_questions());
    for q in [&qa, &qb] {
        assert_eq!(rows(q, "questions", &["state"]), [["open"]]);
    }
    let id = ids(&qa, "questions").remove(0);
    assert_eq!(ids(&qb, "questions"), std::slice::from_ref(&id));
    let want = question_id(&sorted(vec![
        triple_id(&d1, Rel::DerivesFrom, &d2),
        triple_id(&d2, Rel::DerivesFrom, &d1),
    ]));
    assert_eq!(id, want);
    for f in [&a, &b] {
        let shown = ok(f.call(&pilot(), "question.show", &[("id", s(&id))]));
        let Value::List(raises) = get(&shown, "raises") else {
            panic!("raises: a list")
        };
        let raised = raises.iter().map(|v| text(&obj(&[("v", v.clone())]), "v"));
        assert_eq!(
            sorted(raised.collect()),
            sorted(vec![d1.clone(), d2.clone()])
        );
    }
    // The Question was written by `system`.
    let q = ok(a.call(&pilot(), "read", &[("id", s(&id))]));
    assert_eq!(
        (text(&q, "class"), text(&q, "by")),
        ("question".into(), "system".into())
    );
    // Boundary: a store with no merged violation raises nothing.
    let clean = fx("merge-clean", true);
    assert_eq!(
        raise_questions(&clean.store, 5_000).unwrap(),
        Vec::<String>::new()
    );
    // Wrong case: one Question per triple, or an id drawn at random.
}

#[test]
fn merging_again_adds_no_second_question() {
    let (a, b, ..) = merged_cycle("again");
    let first = ids(&a.open_questions(), "questions");
    b.open_questions();
    a.receive(&b);
    b.receive(&a);
    for f in [&a, &b] {
        assert_eq!(ids(&f.open_questions(), "questions"), first);
        assert_eq!(
            raise_questions(&f.store, 9_000).unwrap(),
            Vec::<String>::new()
        );
    }
    // Wrong case: raise without checking that the Question already exists.
}

#[test]
fn answering_and_unlinking_one_triple_closes_the_question() {
    let (a, _b, d1, d2) = merged_cycle("close");
    let id = ids(&a.open_questions(), "questions").remove(0);
    let answer = [("id", s(&id)), ("statement", s("alpha stays above beta"))];
    let decision = text(
        &ok(a.call(&pilot(), "question.answer", &answer)),
        "decision",
    );
    let none = a.open_questions();
    assert_eq!(get(&none, "questions"), Value::List(vec![]));
    let shown = ok(a.call(&pilot(), "question.show", &[("id", s(&id))]));
    assert_eq!(
        (text(&shown, "state"), get(&shown, "answers")),
        ("answered".into(), strs(&[&decision]))
    );
    // One active `answers` per Question: a second answer is refused.
    assert_eq!(
        refused(a.call(&pilot(), "question.answer", &answer)),
        "kg_constraint"
    );
    // Unlinking one triple of the cycle removes the violation; nothing is raised again.
    ok(a.call(
        &pilot(),
        "unlink",
        &[("s", s(&d1)), ("rel", s("derives_from")), ("o", s(&d2))],
    ));
    assert!(
        block_on(EdgeIndex::violations(&a.store))
            .unwrap()
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        raise_questions(&a.store, 9_000).unwrap(),
        Vec::<String>::new()
    );
    let all = ok(a.call(&pilot(), "question.list", &[("state", s("all"))]));
    assert_eq!(
        rows(&all, "questions", &["id", "state"]),
        [[id, "answered".to_string()]]
    );
    // Wrong case: reopen an answered Question, or leave the violation in the index.
}
