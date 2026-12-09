# ST-121: plan

Same method as ST-120 (red tests by the owner, one coder for epic 3A). Existing real-git helpers `sh`, `clone`, `knowledge_about` live in `arbitre_memory.rs` tests (`:977-1035`): reuse them.

### T-1 `evidence` per cited repository (Std)
- Rules: AC-1, AC-2. Files: `crates/cli/src/wiring/arbitre_memory.rs` (`evidence` `:485`, `here` `:524`). Reuse: `Git.fingerprints`, `Place::{Copy, Default}`, `freshness()` (`:563`) which already reads each repo at its place.
- RED (`arbitre_memory.rs` tests, two clones `r1` (file `src/a` = "A") and `r2` (file `src/b` = "B") declared as one project):
  - `evidence_covers_every_cited_repository`: cwd in `r1`, locators `r1:src/a` and `r2:src/b` -> fingerprints has exactly the keys `r1:src/a` and `r2:src/b`, both `Some(<non-empty hash>)`.
  - `evidence_is_none_when_a_cited_repository_is_unreadable`: `r2` directory deleted, same locators -> `fingerprints == None`.
  - `confirm_from_outside_every_repo_reads_the_default_branches`: cwd = a temp dir, same locators -> fingerprints has both keys.
  - `confirm_then_search_is_up_to_date_in_multi_repo`: assert a note on `r1:src/a` and `r2:src/b`, confirm from cwd `r1`, `memory.search` -> `freshness == "up_to_date"` (before the fix: `to_recheck`, reason `missing`).
  - `a_session_copy_wins_for_its_own_repo`: proven session with copy of `r1` where `src/a` = "A2" -> key `r1:src/a` holds the hash of "A2", `r2:src/b` the default-branch hash.

### T-2 `set_project` identity (Full for `ops.rs`, Std for the wiring)
- Rules: AC-3. Files: `crates/memory/src/ops.rs` (`set_project` `:107`), `crates/cli/src/wiring/arbitre_memory.rs` (`project_set` `:884`), call sites in `crates/cli/src/wiring/agents_setup_tests.rs:1008` and `crates/memory/tests/*` (the owner updates the signature in the red commit). Reuse: `membership::owner`'s injected `same`; `same_dir`.
- RED:
  - `memory/tests/ops.rs::a_repository_is_taken_by_identity_not_text`: project `P1` repos `["/a/x"]`; `set_project("P2", .., ["/a/x/"], same = trim trailing '/')` -> `Err` id `memory_repo_taken` (message names `P1`).
  - `memory/tests/ops.rs::the_same_project_may_redeclare_its_repository`: `set_project("P1", .., ["/a/x/"])` after `["/a/x"]` -> `Ok`.
  - `memory/tests/ops.rs::one_call_cannot_list_a_repository_twice`: `["/a/x", "/a/x/"]` -> id `memory_invalid`.
  - `arbitre_memory.rs::project_set_stores_the_canonical_path`: real temp dir `d`, symlink `l -> d`; `project.set P1 [d]` then `project.set P2 [l]` -> second refused `memory_repo_taken`; `project.list` shows the canonical path of `d` for `P1`.
  - `arbitre_memory.rs::two_projects_never_leave_a_session_unassigned`: after the refusal above, `membership::owner` of a session in `d` is `P1`.

Epic 3A coder receives: see ST-120's closing line (one batch, ST-120 to ST-122).
