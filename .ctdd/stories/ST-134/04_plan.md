# ST-134: plan

Light cycle (Std, no authorization, no executor, no frozen contract unless Open question 1 picks (b)). Size L: seven files of wiring. Owner writes the skeleton and red tests; one fresh coder.

## T-1 Key helpers and the project seam
- Rules: RG-134-1, RG-134-2
- Files: `crates/agents/src/key.rs` (add `scoped`, `unscope`), `crates/agents/tests/key.rs`, `crates/cli/src/wiring/agents_scope.rs` (new: `ProjectOf` trait with `fn of_repo(&self, repo: &str) -> Option<String>` and `fn count(&self) -> usize`; `Found` of `One(key, state)`, `Ambiguous(Vec<project>)`, `None`; `find`, `rows`, `adopt`), `crates/agents/src/refusal.rs` (`PROJECT_REQUIRED`, `NAME_AMBIGUOUS`, `LEGACY_UNSCOPED`)
- Reuse: `key::id`; `arbitre_memory::membership::owner` called from the cli with `same_dir` (`arbitre_memory.rs:149`); `ops::projects` as `arbitre_project.rs:153`.
- Red tests (`crates/agents/tests/key.rs`, where the key tests live):
  - `scoped_joins_the_project_hash_and_the_name`: `scoped("mon-saas","st-76") == "p-9ee5a2deb6734b3c/st-76"`; `scoped("acme","st-76") == "p-0724d383f4f6de0f/st-76"`.
  - `the_name_is_kept_as_it_is`: `scoped("acme","v1/2 x.y") == "p-0724d383f4f6de0f/v1/2 x.y"`; a 40-character name and a name with `.` round-trip through `unscope`.
  - `unscope_reads_the_prefix_shape`: `unscope("p-0724d383f4f6de0f/v1/2 x.y") == (Some("p-0724d383f4f6de0f"), "v1/2 x.y")`; `unscope("st-1") == (None, "st-1")`; `unscope("a/b c") == (None, "a/b c")` (a legacy milestone with `/`); `unscope("p-0724d383f4f6de0g/x") == (None, ..)` (not hex); `unscope("P-0724d383f4f6de0f/x")` is `None` (uppercase).
- `agents_scope.rs` tests (`agents_scope_tests.rs`, a fake `ProjectOf`): `find` with the name in one project returns `One`; in two projects with no project given returns `Ambiguous(["acme","other"])`; with `project: "other"` returns that record; a legacy key is returned as `One` flagged legacy.

## T-2 chantier and the readers of its name
- Rules: RG-134-2, RG-134-3, INV-134-1
- Files: `agents_chantier.rs` (`load` `:363`, `writes` `:414`, the `record(CAT, name, ..)` sites `:1194,1235,1578`, `:1709` list, the `project` field), `agents_end.rs` (`:174,484,566,637,672`), `agents_progress.rs` (`:404` `store_copy`, `:434` `store_rows`), `agents_wake.rs` (`:273,298,305`), `agents_session.rs:821` and `crates/agents/src/session.rs:314` (`copy_path` gains a first segment `p-<16hex>` for new launches), `crates/agents/src/resource.rs:191` (`chantier_of_path` skips an optional `p-<16hex>` first component and returns it with the name; legacy paths keep working), their `_tests.rs`
- Reuse: T-1 `find`/`rows`; the optional `project` input is added to the actions that take `chantier`.
- Red tests (store level, fake `ProjectOf` for projects `a` and `b`):
  - `two_projects_hold_a_chantier_named_st_1`: `a` and `b` each launch `st-1` (sheet commits `c1`, `c2`); the pilot's `show --project b` returns phases of `c2`; a session of `a` reads `c1`.
  - `a_bare_name_held_by_two_projects_is_ambiguous`: pilot `show --chantier st-1` is refused `name_ambiguous`, message contains `a` and `b`.
  - `the_pilot_lists_every_project_and_a_session_its_own`: `a` has `st-1`, `b` has `st-2`; the pilot's list has two rows with `project` `a` and `b`; a session of `a` lists `["st-1"]`.
  - `progress_does_not_read_another_projects_copies`: copies `worktrees/<a-hash>/st-1/s-1` and `<b-hash>/st-1/s-2` with different `.ctdd/stories`; `store_copy` for `a` reads only the first.
  - `sibling_sessions_of_another_project_are_not_resumed`: two sessions with chantier `st-1`, repos of `a` and `b`; waking one finds no sibling.
  - `no_project_for_the_repo_is_refused_project_required`: repo owned by none, and by two.
  - `chantier_of_path_skips_the_project_segment`: `<data>/worktrees/p-0724d383f4f6de0f/st-1/s-1/x` gives `(Some("p-0724d383f4f6de0f"), "st-1")`; the legacy `<data>/worktrees/st-1/s-1/x` gives `(None, "st-1")`.

## T-3 epic, milestone and verdict
- Rules: RG-134-1, RG-134-2, RG-134-3, INV-134-1
- Files: `agents_epic.rs` (`:556-598` open, `:622` list, `:640` story size lookup, `:693-700` drop; `EPICS_MAX` `:25` counts per project), `agents_dates.rs` (`:56,122,132-160`; optional `project` input), `agents_phase_docs.rs` (`:257,364,380`), tests
- Reuse: T-1; the epic's own `repo` guard stays.
- Red tests:
  - `two_projects_can_each_have_an_epic_named_v1`: both open `v1` (repos of `a` and `b`); both stored, `epic_repo_mismatch` does not fire; `drop --project a` leaves `b`'s.
  - `an_epic_name_with_slash_and_spaces_round_trips`: a 40-character name and `a/b c` through open, list, drop.
  - `a_milestone_text_is_per_project`: milestone `M1 / beta` cited by an epic of each project; `dates.set --milestone "M1 / beta" --target 2026-12-31 --project a` leaves `b`'s target empty; without `project` it is refused `name_ambiguous`.
  - `the_epic_end_date_of_a_does_not_move_b`.
  - `a_verdict_of_project_a_is_not_visible_to_project_b`: verdict `st-1.sheet` decided in `a`; a session of `b` lists none, the pilot lists it with `project: "a"`.
  - `the_epic_cap_counts_per_project`: 50 epics in `a`, `b` opens one.

## T-4 Legacy adoption
- Rules: RG-134-4
- Files: `agents_scope.rs` (`adopt`), one call at the start of each mutating handler of the four categories, `agents_scope_tests.rs`
- Red tests:
  - `a_single_project_adopts_its_legacy_records_on_the_first_write`: legacy chantier `st-1`, epic `v1`, milestone `M1`, verdict `st-1.sheet`, one project `a`; one write of any of them: each is under `p-<a>/..` with `project: "a"` and the old key deleted, same fields.
  - `a_read_never_adopts`: the same store after `list` and `show`: legacy keys still there (store version unchanged).
  - `with_two_projects_legacy_stays_and_a_write_is_refused`: `project: ""` in the pilot list, a write is `legacy_unscoped`, nothing rewritten.
  - `adoption_is_idempotent`: a second write changes no adopted record.
  - `a_session_sees_legacy_only_with_one_project`.

## Checks before push
`cargo fmt --check`; `cargo clippy -p arbitre-agents -p arbitre-cli --all-targets --all-features -- -D warnings`; `cargo test -p arbitre-agents --all-features -q`; `cargo test -p arbitre-cli --all-features -q`.

## Wrong case to try
`unscope` splitting on the first `/` instead of the prefix shape: `unscope("a/b c")` must fail. `find` returning the first of two matches: the ambiguity test must fail.

Closing line for epic E4.2 (ST-134, 135, 136): the coder receives the three committed skeletons, every red test in the order 134, 135, 136, and "make green, touch no test"; the owner runs `git diff --name-only <start>..HEAD`.
