# Review: ST-63 (PR 1 of 3, T-1 to T-3)

Phase 8, PR 1: the `reviewer` and `ponytail:ponytail-review` skills were invoked on `origin/main...HEAD` (rebased on main with ST-52 PR 1 and ST-38b part 2, no conflict). Both returned instructions only; their axes and formats were applied by hand. PR 2 and 3 are reviewed with their own diffs.

## Verdict: APPROVED for PR 1, after the two fixes below

## Conformity
| Rule | Status | Notes |
|---|---|---|
| RG-ST63-1 (open, validation, last wins, repo mismatch) | covered | `open_creates_then_redeclares_keeping_created_at`, `open_refuses_*`, binary test |
| RG-ST63-2 (list, unreadable) | covered | `list_orders_filters_and_never_writes`, `list_reports_an_undecodable_epic_*` |
| RG-ST63-4 (drop record only, pilot only) | covered | `drop_removes_the_record_only`; binary refuses `drop` with `pilot_only` |
| Codec, limits | covered | boundary on every limit (40, 120, 80, 300, 30, 16) |
| Joined progress, page (T-4 to T-7) | not in this PR | `stories_finished` is 0 until PR 2 (stated in the decision file) |

## Reviewer findings
- **Security, repo path**: absolute, no `..`, existing directory, no control character, 300 characters at most. A symlinked directory passes `is_dir`: accepted, the path is display and the argument of ST-52's reader, which uses `symlink_metadata` itself. Rejected as a fix.
- **Security, overwrite across repos**: another repository is `epic_repo_mismatch`, checked under the launch lock, nothing written. Only the pilot's drop frees a name. Covered.
- **Record size**: one record is at most about 30 x 140 characters plus fixed fields. **Applied**: the number of epics was unbounded (any caller could create records with new names forever, and ST-52's reader takes 20 repos at most); `open` of a new name is refused beyond 50 (`epic_invalid` on `name`), re-declaring and dropping are not capped. Test `open_caps_the_number_of_epics_but_not_a_redeclaration`.
- **Same directory**: `same_dir` compared canonical paths and fell back to text when either path no longer exists, so a repository removed and recreated through a symlink could not be re-declared. **Applied** with ponytail finding 1 (below): `arbitre_agents::resource::same_path` resolves the longest existing prefix.
- `drop` runs outside the launch lock: a concurrent `open` of the same name either lands before (dropped) or after (recreated); no torn state. Rejected.
- Refusals: `epic_invalid`, `epic_repo_mismatch`, `epic_unknown`, all with a test on the id and on "nothing written".

## Ponytail findings
- `agents_epic.rs`: the copied `same_dir` (a third copy once `arbitre_memory::same_dir` and this one exist). **Applied**: deleted, `same_path` from `arbitre_agents::resource` used (already in the repo, already tested in `crates/agents/tests/resource.rs`). Net: -7 lines, one source of truth for "same place".
- `valid_repo` repeats ST-52's `check` rule (absolute, no `..`): two copies, three would call for a helper (AGENTS.md "duplicate twice before abstracting"). Rejected for now; ST-52's rule also caps a count and returns another error id.
- `Epic::fields`/`decode`, `int()`, `NAMES`: each has more than one caller or a test. Nothing else to cut.
- net: -7 lines possible, applied (the cap adds 7).

## Wrong cases tried
- Cap: `>=` changed to `>`: `open_caps_the_number_of_epics_but_not_a_redeclaration` fails (the 51st epic is created).
- Same place: `!same_path(..)` replaced by `was != epic.repo`: `open_refuses_another_repository_and_leaves_the_record` fails (the trailing-slash re-declaration is refused).

## Gaps
- Mutation catch-up (suspended this sprint): `crates/cli/src/wiring/agents_epic.rs`.
- No cap on the number of distinct repositories across epics: PR 2 must pass at most 20 repos to the progress reader (ST-52 `check`).
# Review: ST-63 (PR 2 of 3, T-4)

Phase 8, PR 2: the `reviewer` and `ponytail:ponytail-review` skills were invoked on `origin/main...HEAD`. Both returned instructions only; their axes and formats were applied by hand.

## Verdict: APPROVED for PR 2

## Conformity
| Rule | Status | Notes |
|---|---|---|
| RG-ST63-3.1 (one call, distinct repos, lowercase match) | covered | `progress_matches_the_story_id_case_insensitively_*`, `epics_sharing_a_repo_count_once_toward_the_cap` |
| RG-ST63-3.2 (row verbatim, absent when no row) | covered | same test; `a_store_row_wins_over_a_repo_row` |
| RG-ST63-3.3 (`finished`, `stories_finished`, epic `finished`) | covered | `a_story_is_finished_when_*`, `the_epic_is_finished_for_all_stories_*` |
| RG-ST63-3.4 (reader failure gives `reason`, epics intact) | code only | no test: the store cannot be made to fail from this fixture |
| Cap of 20 repos (PR 1 gap) | covered | `at_most_20_distinct_repos_are_read_and_the_rest_is_said` |

## Reviewer findings
- **Output schema**: the output is checked with exactly the declared keys, so a verbatim row would break when ST-52 PR 2 adds `kind`, `title`, `repo`, `plan`. **Applied by design**: the `progress` schema is the row schema of `agents.progress.list` itself (`progress_row()`), so the two cannot drift.
- **Unreadable guard**: `finished` first checked `unreadable` as well as the steps; breaking it changed no test because an unreadable row has no steps. **Applied**: clause deleted, comment says so.
- **Matching by name only** (not scoped to the epic's repo): ST-52's `ponytail:` ceiling, kept, stated in the decision file.
- **Gap**: RG-ST63-3.4 failure path has no test (see table).

## Ponytail findings
- `progress_row()` extracts the schema from the sibling descriptor: 8 lines, replaces a second copy of 9 fields that would drift. Kept.
- The unreadable clause in `finished`: **applied** (-1 line, dead).
- `Progress` alias, `read_progress`: each has one purpose and several uses. Nothing else to cut.
- net: -1 line, applied.

## Wrong cases tried
- Match case-sensitive (`progress.get(&s.id)`): five tests fail.
- `finished` ignoring `skipped`: `a_story_is_finished_when_*` and the epic test fail.
- No-steps counted finished (`!steps.is_empty()` removed): `a_story_is_finished_when_*` fails.
- Repo dedup off: `epics_sharing_a_repo_count_once_toward_the_cap` fails (5 repos reported as beyond the cap).
- Unreadable check removed: no failure; the clause was dead and is deleted.

## Gaps
- Mutation catch-up (suspended this sprint): `crates/cli/src/wiring/agents_epic.rs`.
- RG-ST63-3.4 (reader failure) untested.

# PR 3: the roadmap and overview cards (T-5 to T-7)

## Reviewer findings
- **Frame coverage**: Progress shows epics grouped by project (epic card: milestone, "n of m done", story rows shared with the flat list, Drop). Overview cards carry the story bar, projects with critical + high come first, the others fold under "Show all N projects". Applied.
- **Drop** (A-8): button disabled while the Touch ID window is closed, inline confirmation, `agents.epic.drop` through the pilot route (`run`). No UI test (no component test harness in `crates/web/ui`); the pure parts are tested.
- **"High" has no server source**: ST-49 states only `critical`. High is derived in the client: a non-critical request whose scope is `production` (the "Live product" badge). Kept; a server-stated level replaces it later.
- **Gap**: a declared story with no progress row links to a story page that says "No such story". Not fixed; small follow-up.
- **Inconsistency**: the project home still marks "Needs you now" on critical only (`needsNow`); the overview uses critical + high. Left to avoid touching ST-49's rule here.
- **Visual check** (headless Chrome, temp store): step columns misaligned from card to card, fixed with a fixed-layout table; overview cards set to one per row as in frame 01a.

## Ponytail findings
- `EpicStory.title` unused: applied (deleted).
- `need` called `urgency` twice per project: applied.
- A `cardProgress` wrapper was dropped before review: `summary(ofProject(...))` exists and is tested; the card test calls them together.
- net: -3 lines, applied.

## Wrong cases tried (roadmap.test.ts)
- `projectOf` takes the first of two matches, or no trailing-slash trim: fail.
- `byProject` without "No project" last: fails.
- `outsideEpics` case-sensitive: fails.
- `urgency` counts critical cards as high, or any scope as high: fail.
- `fold` unsorted, zero counted as needing, label counting only the folded: fail.
- `total` taken from the stories length: survived first; a case with `stories_total` 5 and one story was added, fails now.

## Gaps
- Mutation catch-up (suspended): the PR is TypeScript only, outside `cargo mutants`.
- Untested: the Drop button and the fold markup (visual check only).
