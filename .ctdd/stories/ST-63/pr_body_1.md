## Epics and roadmap in the tool: declare and read epics (1/3)

Story ST-63. Plan: `.ctdd/stories/ST-63/04_plan.md` (PR 1 of 3: T-1 to T-3, no dependency). PR 2 (progress join) needs ST-52's server PR; PR 3 (the page) needs ST-52's interface PR.

### What changes
- **T-1, T-2** `crates/cli/src/wiring/agents_epic.rs`: an epic is the record `agents/epic/<name>` (`title`, `milestone`, `repo`, ordered `stories`, `created_at`, `updated_at`), not an item. Actions `agents.epic.open` (last declaration wins), `agents.epic.list`, `agents.epic.drop` (`pilot_only`, interface only). Three registration lines in `wiring/agents.rs`; `crates/agents/` and `crates/core/` untouched.
- **T-3** `CONTRIBUTING.md` (frozen contract bullet, pilot action list, glossary rows), `docs/decisions/ST-63-epics.md` (the why, the CLI line a session runs).
- A-7 answered by Quentin (2026-12-07, option (b)): ST-52's reader also scans `<repo>/.claude/worktrees/*`; recorded in `arbitrations.md`, archi ceiling, plan gate and AC-2.2.

### Trade-offs and where to find them
- Record, not `ItemType::Epic` (A-1, Quentin): no ripple into the stack, `playable`, `blocks`; an epic cannot block an item. `docs/decisions/ST-63-epics.md`.
- `repo` is validated at `open` (absolute, no `..`, existing directory) because it is the one path `list` will hand to ST-52's reader; a re-declaration with another repo is `epic_repo_mismatch`.
- `same_dir` is copied into `agents_epic.rs`: the original is private to the `arbitre` wiring module and widening it touches another file. Third copy means a shared helper.
- `list` returns `stories_finished: 0`, `finished: false` and no `progress` until PR 2 (marked `ponytail:`); the output shape is already the final one.
- Not added to `revalidate` (a fourth line in `agents.rs`): an undecodable epic is reported by `list` in `unreadable`.

### Wrong cases tried
Each broken once, a test failed, restored: repo comparison inverted (`open_refuses_another_repository...`); list unsorted (`list_orders_filters...`); `..` accepted in repo (`repo_must_be_absolute...`); 31 stories accepted (`story_lines_and_limits`); `created_at` moved on re-declaration (`open_creates_then_redeclares...`); duplicate story ids compared case-sensitively (`story_lines_and_limits`); `drop` not `pilot_only` (`agents_epic` binary test: CLI lists it; also the `pilot.rs` names list); drop of an unknown epic accepted (`drop_removes_the_record_only`).

### Mutation catch-up (suspended this sprint)
`crates/cli/src/wiring/agents_epic.rs` (Std zone).

### Arbitration defaults assumed
A-1 (a) answered; A-2 (a), A-3 (a), A-4 (a), A-5 (a), A-6 (a), A-8 (a) as recommended; A-7 answered (b), done in ST-52.

### Checks
`scripts/ci.sh` green locally; conformance replays on the new descriptors green (`--all-features`); phase 8 review follows with PR 3.

### Review fixes (phase 8, `.ctdd/stories/ST-63/07_review.md`)
- `open` of a new epic is refused beyond 50 epics (`epic_invalid` on `name`); re-declaring and dropping are not capped. Test `open_caps_the_number_of_epics_but_not_a_redeclaration`.
- The copied `same_dir` is deleted: `arbitre_agents::resource::same_path` (already shared, tested) decides "same repository".
- Rebased on main (ST-52 PR 1, ST-38b part 2), no conflict.

### Wrong cases tried
- Cap `>=` to `>`: the cap test fails.
- `same_path` replaced by a text comparison: `open_refuses_another_repository_and_leaves_the_record` fails.
