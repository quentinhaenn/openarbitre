# ST-123: red tests

No skeleton: this story removes code. Run order: `cargo test -p arbitre --all-features --bin arbitre removal_tests`, then the edited tests below.

## New red tests
`crates/cli/src/removal_tests.rs` (wired in `crates/cli/src/modules.rs` as `mod removal_tests`, the catalogue of the whole build):
| Test | Red because |
|---|---|
| `the_catalogue_keeps_only_the_project_registry_of_the_memory` | 17 `arbitre.memory.*` actions other than `project.*` are still in the catalogue |
| `every_kg_action_is_in_the_catalogue` | green at once (ST-122), stays as a guard |
| `the_agents_are_allowed_and_told_the_kg_actions_only` | `setup::ALLOWED` still names `arbitre.memory.search/read/vocabulary`; prompts and `MEMORY_LINE` still name `arbitre.memory` |

## Registry tests moved (green before and after)
`crates/memory/tests/registry.rs` (3 tests) from `crates/memory/tests/ops.rs`. Not unchanged: the three registry tests of `ops.rs` also asserted on v1 notes (`ops::assert`, `ops::knowledge`, `ops::read`) that disappear with v1. Dropped from them: the "old scope keeps its environment" tail (a copy in a v1 note), the whole "global note" test (v1 read rule; the v2 equivalent is `kg_*` reach tests) and the "keeps its notes" check. Kept: repositories disjoint, environment change, removal frees repositories, name `global` refused.

## Existing tests edited to the post-removal expectation (red now or neutral)
- `crates/agents/src/setup.rs` (tests): `ALLOWED` is 5 actions, prompt says `arbitre.kg.search`, allow rules `arbitre_kg_search`, `arbitre_kg_read`, `arbitre_project_list`, `agents_setup_submit`, `agents_setup_show` (3 red).
- `crates/agents/tests/session.rs`: exact new `MEMORY_LINE`. `crates/agents/tests/orchestrator.rs`: my-agent prompt contains `arbitre.kg.search or arbitre.kg.read`.
- `crates/cli/src/mcp/call.rs`, `crates/cli/src/wiring/agents_triage_tests.rs`, `crates/cli/tests/agents_setup.rs`: allowed list / permission rules / refused and allowed tools with the kg names.
- `crates/cli/src/wiring/agents_setup_tests.rs`: the `arbitre.memory.assert` descriptor row of the page-inputs test dropped (the UI breaks until chantier 6).
- `crates/cli/src/wiring/arbitre_memory.rs` (test `the_project_actions_are_the_only_pilot_only_memory_actions`): the mutating list is the two project actions.
- `crates/cli/tests/pilot_only/base.txt`: the six v1 pilot-only names removed (`answer`, `question.list`, `question.show`, `seen`, `vocabulary.set`, `vocabulary.remove`); red until the actions go.
- `crates/sqlite/tests/noop.rs` `index_version_bump_rebuilds_on_open`: written on a `kg-node` instead of v1 `item` + `knowledge` records (green before and after).

## Search-engine tests ported onto `kg-node`
`crates/sqlite/tests/kg_text_engine.rs`, 19 tests, all green now (the FTS table already indexes `kg-node`), ported from `crates/sqlite/tests/index.rs`: trigram FTS5 available, word variant and accent, partition isolation, withdrawn hidden / restore (via `kg-trace` records), short-word bounded scan, 45 matches in pages of 20, pagination stable for any page size (proptest), index equals its rebuild (proptest, add/withdraw/restore), entry carries scope/withdrawal/text, non-node record not indexed, old index version dropped and refilled, reopen is no layout damage, failed write leaves log and index in step (full VFS), short words match any, unicode lowercase, short word ignored next to long, scan pagination with `after`, scan no match, FTS unicode and OR. Dropped (v1 records only): searching by kind names, kinds in the entry text, retitle through `item` titles. `index.rs` is deleted by the coder only after this file is in the tree (brief item 23).

## Decided here, not in the story
- `setup::ALLOWED` loses `arbitre.memory.vocabulary` (no v2 counterpart: the TBox is fixed); 5 entries.
- `setup::KINDS` is left as is (see the brief, item 11): the kinds are the setup page's payload, not memory actions.
- v1 text-index entries already in a store are left; only the writing path goes (brief, item 20).

## Wrong case tried
Registry tests: not broken by hand (moved, unchanged logic). `removal_tests`: seen red against the current tree for the right reasons (output above in the owner session).
