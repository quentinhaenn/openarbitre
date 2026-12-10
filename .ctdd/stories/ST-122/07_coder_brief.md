# ST-122 coder brief (T-1 actions, T-2 questions from merges)

Make green without editing any test: `cargo test -p arbitre --all-features --bin arbitre kg::` (14 red, 1 green). If a test looks wrong, stop and report it.

Allowed files: `crates/cli/src/wiring/kg.rs` (bodies, helpers; descriptors only if a schema is wrong for a test), `crates/cli/src/wiring/arbitre.rs` (only the already-added lines), `.ctdd/stories/ST-122/state.json` (tasks T-1, T-2). Not `kg_tests.rs`, nothing under `crates/memory`, `crates/core`, `crates/sqlite`: if the glue needs something there, stop and report it.

Read: `.ctdd/stories/ST-122/06_red.md` (the decisions the tests pin), `01_story.md`, `04_plan.md`, `.ctdd/cadre/kg-model/kg-model.md` sections 5 to 7, `kg-traversal.md` sections 5 to 7, the doc comments of `crates/memory/src/kg/*`, `crates/core/src/edge_index.rs`, and as patterns `crates/cli/src/wiring/arbitre_memory.rs` (`session`, `same_dir`, `seed`, `run`, helpers) and `code.rs` (`cache_db`, `index_tree`, `Project::node_of` for a symbol's `body_hash`).

Rules the tests rely on:
- Every write: `By::of(principal)` (else refuse), reach (`reach::may_write` / `readable`), `validate::validate(batch, &StoreFacts)`, then `fact::write` (one `apply_local`, all or none); `ApplyError` goes through `store::map_apply` (a cycle is `kg_constraint`). Refusal ids are ST-120's (`validate::ids::*`, `reach::*`) plus `kg_not_found`.
- `readable` scopes become `edge_index::scope_key(env, project)` for `search`, `neighbourhood`, `lineage`, `context_for`; a node whose `scope` is not readable is absent (`read`: `kg_not_found`, `search`: not listed).
- Triples of `node.add` / `link`: `scope_s` / `scope_o` from the stored ends (none for a referenced end); `revision` for each `concerns` anchor of the subject = `Anchors::current_hash` at write time (`CodeAnchors`: `sym:` -> codegraph `body_hash` of the symbol, `file:` -> blob hash, in the declared repository; the cache may be private).
- `search`: `TextIndex` per readable scope (partition = scope text), merged by `(score, id)`, 20 per page, opaque `next` token. `read`: `neighbourhood(hops)` through `kg::search::search`; `lineage`: `automata::lineage()`; `context-for`: `context::context_for` (`k` default 10), freshness names `fresh`, `to_recheck`, `unresolved`.
- `supersede`: new node of the old node's class and scope, plus `new supersedes old`; `withdraw` / `restore`: one new `Trace` fact (unique id), `withdrawn` true / false.
- `raise_questions`: for each `EdgeIndex::violations()` entry, id `question_id(sorted triple ids)`; skip if that node exists; else one batch written as `By::System` (Author `System`): a Question node (statement names the relation, the kind and the triples; scope of the involved nodes, project over environment) and one `raises` triple to each stored node among the triples' ends. Return the ids written. Called first in `execute`.
- `question.answer`: Decision in the Question's scope + `answers` triple, written as `By::Pilot`; a second answer is `kg_constraint` from the store.

Checks: `cargo fmt --check`, `cargo clippy -p arbitre --all-targets --all-features -- -D warnings`, `cargo test -p arbitre --all-features --bin arbitre kg::`, then `cargo test -p arbitre --all-features --bin arbitre` and `--test pilot` (the pilot-only list). Remove the `#[allow(dead_code)]` of the skeleton. One commit "ST-122: actions and questions from merges", no `Co-Authored-By` trailer, no push. Never edit a test, never restore a file with an old mtime. Disk is tight: build `-p arbitre` only, never `cargo clean`. Report: files changed, results, any wrong-looking test, any rule you could not honour.

## Amendment by the dispatching session (before coding)
- Call `raise_questions` only at the start of `question.list`, `question.show` and `question.answer`, not on every action: `violations()` scans the graph. If a test needs it elsewhere, stop and report.
