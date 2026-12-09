# ST-114: coder brief (Haiku, A5)

Make the red tests green. Read only this brief, `crates/cli/src/wiring/code.rs`, `crates/cli/src/wiring/code_tests.rs`, `crates/codegraph/src/query/locate.rs`, `crates/codegraph/tests/locate.rs`, `02_specs.md`, and (to copy the pattern) `crates/cli/src/wiring/diff.rs` (`descriptor`, `current_dir`, the `Module` impl).

## Rules
- NEVER edit a test file (`crates/cli/src/wiring/code_tests.rs`, `crates/codegraph/tests/*`). A test you think is wrong: stop and report the test and the reason.
- Spec-derived tests are the authority. An OLD test that blocks you (any test not new in this story): classify it, stop, report; do not edit it.
  - (a) a real regression: fix the code (yours).
  - (b) it pins the old contract: it must cite the spec rule it contradicts; the owner rewrites it.
  - (c) it forces a design compromise (a duplicate, an exception, a workaround): decided by the PILOT only. You may PROPOSE one (test, compromise, proposal); never rewrite or delete the test, never bend the code.
  - Never keep code just to satisfy an old test: stop and report.
- Allowed files: `crates/cli/src/wiring/code.rs`, `crates/cli/src/modules.rs` (already wired, touch only if needed), `crates/cli/src/wiring/agents.rs` (the one re-export line of step 4), `crates/codegraph/src/query/locate.rs`, `.ctdd/stories/ST-114/state.json` (tasks status). Nothing else; in particular nothing in `diff`, `prs`, `merge` (another session works there). No new dependency, no `unsafe`, no conformance or principal code (the Dispatcher does it).
- Comments: one line saying what, English; a deliberate ceiling gets `ponytail:` with the ceiling and the upgrade path. Reuse `prop`, `string`, `list`, `object`, `text` of `super::foundation`, and `ActionError::refusal`.

## Changes
1. `locate.rs`: `locate(id)` returns `Location { id, kind, file, line: span.start_line }` from the project's symbol (`self.sym(id)`; `Sym` has `id`, `file`, `node`); `ids_in_file(file)` returns the ids of the symbols whose `file == file`, sorted.
2. `code.rs`, `actions()`: four descriptors (`mutating: false`, `pilot_only: false`, `logged_as: LoggedAs::None`, empty `requires_network`) with the shapes `input_and_output_schemas` and `slice_schema_has_depth_and_cap` assert. Each property needs a non-empty description. Every output has `stats` = object `{parsed: int, hits: int}`. `symbol.matches` = list of object `{id, kind, file, line}`. `depth`: `Integer { minimum: Some(0), maximum: Some(2) }` (the Dispatcher refuses depth 3; the action never range-checks its input), `max_bytes`: `Integer { minimum: Some(1), maximum: None }`; defaults depth 1, max_bytes 20000.
3. `run(action, input, cwd, db)`, in this order:
   a. validate the input, no disk access: a path (`path_prefix`, each entry of `files`) that is absolute or has a `..` segment is `code_path_invalid`; `slice` with both or neither of `symbols`/`files` non-empty is `code_input_invalid` (an omitted list arrives as `[]`). Nothing the schema can express is checked here (ranges, types, required keys): the Dispatcher does it.
   b. repository root = `git rev-parse --show-toplevel` from `cwd` (reuse `arbitre_diff::repo::root` if it is public, but a failure is `code_repo_unreadable`, not diff's ids). Files = `git ls-files -- '*.rs'` at the root. Crates = every tracked `Cargo.toml` with a `[package] name`: (name, its directory relative to the root with a trailing `/`, `""` at the root). Read the name with a small line scan (no TOML dependency; `ponytail:` a `[package]` line scan, a real parser if workspaces need it).
   c. `arbitre_codegraph::index_tree(root, &files, db, EXTRACTOR_VERSION)` gives `(files, stats)`; then `Project::build(files, &crates)`. A cache that cannot open is never an error (`index_tree` already parses everything); `run` does not create `db`'s directory.
   d. the action. `map`: `Project::map(path_prefix or "")`; `text` cut at 40000 bytes on a char boundary with `truncated: true`; `files` = number of lines of the text that do not start with two spaces. `symbol`: `Project::symbol(query)` then `locate` each; `kind` = the lowercase `Debug` name of `Kind` (`fn`, `struct`). `slice`: targets = `symbols`, or the `ids_in_file` of each `files` entry; `Project::slice(targets, depth, max_bytes, read)` with `read` = the file text under the root; `QueryError::Unknown` is `code_symbol_unknown`; output `bodies` = `body`. `impact`: `Project::impact(changed_symbols)`; an unknown id is no refusal (listed in `unknown`).
   Every output carries the `stats` of step c. Lists are `Value::List` of `Value::Str`; integers `Value::Int`.
4. `execute`: `cwd` = `std::env::current_dir()` (failure: `code_repo_unreadable`); `db` = `code-index.sqlite` beside the store file: `store_path()?.parent()` (`store_path` is `pub(crate)` in `agents_exec.rs` but its module `exec` is private: add the single line `pub(crate) use exec::store_path;` to `crates/cli/src/wiring/agents.rs`, the only edit allowed there); then `run(action, &input, &cwd, &db)`. Unknown action: `unreachable!` (the Dispatcher filters). Sync code in the async block is fine (as `diff.check`).
5. `state.json`: T-1, T-2, T-3 `done` as each goes green.

## Checks (quiet outputs, tail failures only)
1. `cargo fmt --check`
2. `cargo clippy -p arbitre-codegraph --all-targets --all-features -- -D warnings`, and `cargo clippy -p arbitre --all-targets --all-features -- -D warnings`
3. `cargo test -q -p arbitre-codegraph --all-features`, and `cargo test -q -p arbitre --all-features --no-fail-fast`
4. `cargo tree -p arbitre-diff | grep -c rusqlite` still prints 0 (diff must not gain the cache feature).
5. `git diff --name-only <start>..HEAD` lists no test file (`code_tests.rs`, `crates/codegraph/tests/`) and nothing outside the allowed files.
