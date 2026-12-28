# Decision: one test program per crate, exceptions named (ST-247)

- Date: 2026-12-28 · Status: **proposed**, waits for the pilot · Mandate of the pilot the same day · Works with `build-dirs.md`

## The defect

Cargo links one program per file of `tests/`. Eight crates held 244 such files: after an edit in `anvil-core`, 233 programs were linked again, each with its own copy of the libraries.

## Decision

1. In `agents`, `cli`, `codegraph`, `core`, `ctdd`, `diff`, `plan` and `sqlite`, the manifest says `autotests = false`, and `tests/all.rs` mounts the test files: `#[path = "x.rs"] mod x;`. No test file moves or changes name.
2. **A file keeps its own program** (`[[test]]` in the manifest) when it needs one:

| Reason | Files |
|---|---|
| starts its own program again by test name, or changes the process | `diff`: `blobs`, `blocks`, `git_floor`, `partial_clone`, `reads`, `spawns_st119`; `agents`: `fixture_atlas`; `cli`: `network`; `ctdd`: `rt`, `rt_off`, `rt_parallel`; `sqlite`: `crash`, `damage`, `interleave` |
| installs the SQLite test VFS, or shares a contract of `core` | `sqlite`: `full`, `kg_text_engine`, `contract` |
| carries a `// CTDD:` tag: the machine seals a red test with `cargo test --test <file>` | `agents`: `agents_law`, `bound`, `card`, `change`, `chantier`, `claude_code`, `gesture`, `lease`, `pilot`, `session_lifecycle`, `transition`, `view`, `work_doc`, `work_task`; `cli`: `agents_card`, `agents_chantier`, `agents_progress`, `agents_session`, `project`; `diff`: `analyzers_misc` |
| named by a rule or a documented command | `cli`: `conformance`, `s1_verdict`, `stack_cost`, the six `*_live` |

3. **A new test file** gets two lines in `tests/all.rs`, or a `[[test]]`. The test `every_test_file_has_exactly_one_program` fails otherwise, and also when a grouped file shows one of the reasons above that can be read in its text. A work item whose sheet adds a test file names `tests/all.rs` or the manifest too.
4. Helpers that name temporary folders put `module_path!()` in the name: each file of a program mounts its own copy of the helper, with its own counter.

264 programs became 74, and their size went from 1.3 to 0.5 GB. Measures: `build-dirs.md`, "Incremental, measured again".

## What does not change

- nextest runs each test in its own process, grouped or not.
- One test: `cargo nextest run -p <crate> --all-features -E 'test(<name>)'`. Its name starts with the file: `account::a_name`.
- Law checks: every file a law names has its own program, so its ids are the same.

## Limits

- Plain `cargo test` runs the tests of a program as threads of one process. The grouped programs pass that way (each run alone, 2026-12-28), but a test with a tight time bound now shares its process with other files.
- The guard reads only the test file, not the helpers it mounts.
- A law that names a test of a grouped file is matched only when no other test of the crate has the same last name; otherwise its check is `MISSING` (never a false `PASS`). Give the file its own program.
- Tagged files stay apart only because `run_sealed` (`crates/cli/src/wiring/agents_chantier.rs`) names the program after the file. Teaching it `--test all <file>::<name>` would group 20 more files; it is business logic of a Full file, so another story.
- Without incremental compilation, an edit of one test file compiles the whole group: 6.6 s instead of 0.5 s in `anvil-diff`. The two settings go together.
