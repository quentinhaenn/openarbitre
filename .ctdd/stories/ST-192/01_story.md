# ST-192 — Role cards: what each agent role may see and do (full cycle)

Full cycle: touches authorization (session permissions, the MCP gate) and the executor's launch.

## Origin

Component interaction pass (2026-12-12). At the first steering from the app, a story session launched from the Inbox waited for permission on `gh pr list` and on the Anvil MCP tools: every non-confined session starts in `--permission-mode default` with `--setting-sources project` and no allow rule (`crates/agents/src/adapters/claude_code.rs` `launch_args`; `crates/cli/src/wiring/agents_session.rs` `write_files`), so a background session waits for an answer nobody can give. The two confined roles (`setup`, `inbox-triager`) work because they carry their own mode, rules and action list. At the same time a non-confined session sees 113 MCP actions, 63 of them writing.

Spike (2026-12-13): a `claude --bg` session with `--strict-mcp-config --setting-sources project --permission-mode auto` and a single allow rule ran `gh`, `git log`, `wc` and wrote a file with no prompt. MCP calls in `auto` were not tried.

## Pilot decisions (chat, 2026-12-13)

- D-1 The pilot accepts a card's permissions **once per project**.
- D-2 A role with no card is **refused** at launch; no broad default card.
- D-3 Mode `auto` for the roles that write code or documents (cycle roles, story-writer, orchestrator, my-agent); `setup` and `inbox-triager` stay `dontAsk`.

## Need

Every agent role starts with the rights and the instruction that let it work unattended, and only those; the pilot sees and accepts them once per project.

## Terms

- **Role card**: the one declaration of a role, pure data in `crates/agents`: permission mode, allow rules, built-in tool restriction (optional), visible MCP actions, output action, question action.
- **Card digest**: a hash of a card's mode, allow rules, tools and actions; it changes when any of them changes.

## Acceptance criteria

- AC-1 One card per role: the cycle roles of `builtin_full` (planner, story-writer, specificateur, architecte, devil-advocate, skeleton, codeur, reviewer), orchestrator, my-agent, setup, inbox-triager. `setup` and `inbox-triager` keep their current rules, tools and action lists, now read from their cards.
- AC-2 No launch passes `--permission-mode default`: mode, allow rules and tools come from the role's card.
- AC-3 A launch for a role with no card is refused (`role_has_no_card`), leaving nothing behind (no record, no copy).
- AC-4 `tools/list` of a session's MCP server lists only its card's actions; a call to any other action is refused (`role_forbidden`). The pilot and the local CLI are unchanged.
- AC-5 The pilot accepts a project's cards: an action records, per project, the digest of each accepted card. A launch whose card digest is not accepted for the project of its repository is refused (`permissions_not_accepted`), naming the role and where to accept. A changed card needs a new acceptance.
- AC-6 The acceptance is pilot-only, and the app shows each card (mode, allow rules, actions) with one Accept per project in Settings.
- AC-7 Every card's first instruction names its output action and its question action by their MCP tool names.
- AC-8 First Anvil law, `laws/agents.law`, compiled to `laws/agents.spec`: no launch in mode `default`; a session sees only its card's actions; no launch without the accepted current digest; a card's output and question actions are among its visible actions. Tests tagged, `law verify` passes.
- AC-9 A live check, by hand (ignored test with a reason): a session in `auto` calls an Anvil MCP action of its card with no prompt.

## Out of scope

- The extended context pack (story 7 of the pass), the story-writer's output (story 6), the onboarding screen (story 11): acceptance lives in Settings until then.
- Changing which actions exist.

## Traced facts (read before specifying)

- Launch: `launch_args` passes `--permission-mode dontAsk` when `LaunchSpec.tools` is `Some`, else `default` (`claude_code.rs`). `make_copy` writes `permissions.allow` only for `triage::confined(role)` (`setup`, `inbox-triager`), through `write_files`. Every launch goes through `launch_of` (session start, orchestrator, setup, triage, story, machine), the one place to gate.
- Gate: `Dispatcher::confined` (`dispatch.rs`) refuses a proven session of role `setup` (`setup::check_allowed`) or `inbox-triager` (`triage::check_confined`) at call time. **`tools/list` is not filtered by session today** (`mcp::call::list` offers every non-pilot-only action; the `call.rs` tests at 160-200 only walk the catalogue). The confined roles hide nothing, they are refused after the call.
- A session's role is the record's `role`; my-agent is role `orchestrator` with `orchestrates == "my:agent"` (`orchestrator::MY_AGENT`). The cycle roles are the 8 role words of `builtin_full`; `story-writer` also launches outside a cycle (`agents.story.draft`).
- Project of a repository: `scope::ProjectOf::of_repo`; record keys per project: `key::scoped(project, name)`; `key::id` is FNV-1a 64.
- Pilot-only declarations: `ActionDescriptor.pilot_only`, listed per story in `crates/cli/tests/pilot_only/ST-xx.txt`; contract additions go in `docs/contract/ST-xx.md` (not `CONTRIBUTING.md`).

## Specs

Card table. Tool names are the `anvil` MCP names (`_` for `.`); `mcp__anvil__` is prefixed in rules. `K` = `anvil_kg_search`, `anvil_kg_read`, `anvil_kg_context-for`. `W` = `anvil_kg_node_add`, `anvil_kg_link`. `Q` = `agents_gesture_decide`, `agents_reply`.

| Role | Mode | Built-in tools | Visible MCP actions | Output | Question |
|---|---|---|---|---|---|
| planner, specificateur, architecte | auto | all | `agents_chantier_submit`, Q, K, W | `agents_chantier_submit` | `agents_gesture_decide` |
| story-writer | auto | all | `agents_chantier_submit`, `agents_report`, Q, K, W | `agents_report` (Q-2) | `agents_gesture_decide` |
| devil-advocate | auto | all | `agents_chantier_submit`, Q, K | `agents_chantier_submit` | `agents_gesture_decide` |
| skeleton, codeur, reviewer | auto | all | `agents_chantier_submit`, Q, K, W | `agents_chantier_submit` | `agents_gesture_decide` |
| orchestrator | auto | all | `agents_orchestrator_say`, Q, K, `agents_progress_list`, `agents_roadmap_left`, `agents_chantier_list`, `agents_chantier_show`, `agents_session_list`, `agents_epic_list` | `agents_orchestrator_say` | `agents_gesture_decide` |
| my-agent | auto | all | `agents_orchestrator_say`, Q, K, `anvil_memory_project_list` | `agents_orchestrator_say` | `agents_gesture_decide` |
| setup | dontAsk | `Read,Grep,Glob` | `anvil_kg_search`, `anvil_kg_read`, `anvil_project_list`, `agents_setup_submit`, `agents_setup_show` (today's `setup::ALLOWED`) | `agents_setup_submit` | `agents_setup_submit` (Q-3) |
| inbox-triager | dontAsk | none (`--tools=`) | `agents_epic_list`, `agents_progress_list`, `inbox_list`, `inbox_propose` (today's `triage::ALLOWED`) | `inbox_propose` | `inbox_propose` (Q-3) |

Pilot amendments to the table (chat, 2026-12-13), applied after the rows above, in this order:

- `C` = `code_map`, `code_slice`, `code_symbol`, `code_impact`: added to every cycle role (planner, specificateur, architecte, story-writer, devil-advocate, skeleton, codeur, reviewer).
- `law_status`: added to every cycle role; `law_compile` to planner and specificateur; `law_verify` to skeleton, codeur and reviewer.
- `diff_summarize`: added to skeleton and codeur (the pre-push hook runs it from the session, and the card gate applies to the CLI of a proven session).
- `prs_list`: added to reviewer, orchestrator and my-agent: pull requests are read through Anvil, never through `gh`.

Allow rules of every card: exactly one `mcp__anvil__<action>` per visible action, in the table's order, nothing else. Deny rules of every `auto` card: exactly `Bash(gh:*)` (an agent never calls `gh`: Anvil reads pull requests and opens them, Q-1). No card lists a `pilot_only` action.

Rules (each is tested; error ids are refusals, add-only):

- **RG-192-1** One card per role of the table (11 cards). A card is found by `card_of(role, orchestrates)`: `orchestrator` with `orchestrates == "my:agent"` is the my-agent card, any other `orchestrator` the orchestrator card; a role word not in the table has none. Roles are unique across cards.
- **RG-192-2** Mode. `LaunchSpec` carries `mode: Mode`, an enum with exactly `Auto` and `DontAsk` (no `default` variant; `Default` is `DontAsk`, failing closed). `launch_args` passes `--permission-mode auto` or `--permission-mode dontAsk` from it. No argument vector contains `--permission-mode default`, for any card and any `LaunchSpec`. (AC-2)
- **RG-192-3** Allow rules. For every launch, `write_files` writes `permissions.allow` = the card's rules (RG-192-1 table), never empty, and `permissions.deny` = the card's deny rules (`["Bash(gh:*)"]` for an `auto` card, absent for a `dontAsk` card). `setup` and `inbox-triager` get the same strings, in the same order, as `setup::allow_rules()` and `triage::allow_rules()` give today.
- **RG-192-4** Tools. `LaunchSpec.tools` is `Some("Read,Grep,Glob")` for `setup`, `Some("")` for `inbox-triager`, `None` for every other card; `--restricted --tools=<list>` is passed only for `Some`.
- **RG-192-5** No card. A launch for a role with no card is refused `role_has_no_card`, message `no role card for <role>`, before the session record, the work item record, the lock and the copy: the store and the data directory are unchanged. (AC-3)
- **RG-192-6** Visible actions. `tools/list` of a session proven by its token lists exactly its card's actions that exist and are enabled, in card order. An unproven, absent or pilot caller sees what it sees today (every action but the pilot-only). A proven session with no card sees nothing. (AC-4)
- **RG-192-7** Calls. A call by a proven session to an action outside its card is refused before the handler: `role_forbidden`, message `a <role> session may not call <action>`; for `setup` the id stays `setup_forbidden` (`a setup session may not call <action>`) and for `inbox-triager` `triage_forbidden` (`a triager may not call <action>`). A proven session with no card is refused every action `role_has_no_card`. A session of another role may not call `inbox.propose` (today's rule, now implied: no other card lists it). The pilot and the local CLI are unchanged. (AC-4)
- **RG-192-8** Digest. `digest(card)` is `key::id("", canonical)`, 16 lowercase hex, `canonical` = lines `role`, `mode`, `tools` (`-` when `None`), `output`, `question`, then one line per allow rule, then one per deny rule prefixed `deny `, then one per action, joined by `\n`. Changing the mode, tools, an action, an allow or deny rule, the output or the question changes it; two different cards have different digests. (AC-5)
- **RG-192-9** Acceptance. `agents.card.accept` (`pilot_only`, mutating, input `project`, a project the registry knows or `unassigned`; else `project_invalid`) writes, for each of the 11 cards, the record `agents/card/<key::scoped(project, role)>` with fields `project`, `role`, `digest`, `at` (ms); it overwrites the previous one. Output `{project, accepted: [role...]}`. Not on `tools/list`; a session calling it is refused `pilot_only`. (AC-5, AC-6)
- **RG-192-10** Gate. Every launch (`session start`, orchestrator, setup, triage, story, machine) reads the record of its role for the project of its repository (`unassigned` when none; Q-4) and is refused `permissions_not_accepted` unless the stored digest equals the card's current one; message `the <role> permissions are not accepted for project <project>: accept them in Settings > Agents`. Refusal leaves nothing behind (as RG-192-5). Order in `launch_of`: role valid, card (RG-192-5), digest, then the existing gate. A resume or a wake is not gated (it runs with the settings written at launch and adds no right). (AC-5)
- **RG-192-11** Listing. `agents.card.list` (read, input `project`) returns per card `{role, mode, tools, allow (list), actions (list), output, question, digest, accepted (bool for the project)}`, in table order. Settings > Agents shows them with one Accept per project that calls `agents.card.accept`; Accept is the pilot route, behind presence like every `pilot_only` action. (AC-6)
- **RG-192-12** Instruction. A launch message starts with `Your output action is mcp__anvil__<output>. Your question action is mcp__anvil__<question>.` then a blank line and the existing prompt; when both are the same action: `Your output and question action is mcp__anvil__<action>.` It is built in `launch_message`'s caller from the card, so no prompt builder changes. (AC-7)
- **RG-192-13** Card consistency. For every card: `output` and `question` are among its actions; every action is in the build's catalogue and not `pilot_only`; the allow rules are derived from the actions only. (AC-8 INV-03)
- **RG-192-14** Migration. `setup::ALLOWED`, `setup::TOOLS`, `setup::allow_rules`, `triage::ALLOWED`, `triage::TOOLS`, `triage::allow_rules`, `triage::confined` and the two `check_*` functions are removed or become one-line reads of the cards; every existing setup and triage test passes unchanged in what it asserts (same rules, tools, actions, ids, messages), save for constructing launches with a mode and an accepted card. (AC-1)
- **RG-192-15** Law. `laws/agents.law` rules INV-01..03 and REF-01..03 are each tagged by a test (`// CTDD: <id>`), and `anvil law verify` passes. (AC-8)
- **RG-192-16** Live (ignored, run by hand): one `auto` session of a card calls an action of its card with no permission prompt. `#[ignore = "starts a real session (ST-192 AC-9)"]`. (AC-9)

## Architecture

- **Cards**: `crates/agents/src/card.rs`, pure data and functions: `Mode`, `Card { role, mode, tools: Option<&str>, actions: &[&str], output, question, refusal: &str }`, `CARDS: [Card; 11]`, `card_of(role, orchestrates)`, `allow_rules(&Card)`, `digest(&Card)`, `check_action(&Card, action) -> Result<(), Refused>` (id `card.refusal`: `role_forbidden`, `setup_forbidden` or `triage_forbidden`), `lead(&Card) -> String` (RG-192-12). One source of truth; DRY with `setup.rs` and `triage.rs`, which keep their prompts, reserved names and `check_plain_role`. `refusal.rs` gains the three new ids.
- **Launch**: `launcher.rs` `LaunchSpec.mode: Mode` (Full path). `claude_code.rs` `launch_args` prints it. `agents_session.rs`: `launch_of` resolves the card and the project's accepted digest before `reserve`; `make_copy` takes mode, tools and allow rules from the card (replacing `triage::confined` and `ask.tools`, whose callers `launch_setup` and `launch_triage` stop setting it); `launch_message` receives `card::lead + prompt`.
- **Dispatch and `tools/list`**: `session.rs` of the wiring replaces `is_setup` and `role_of` by one `card_of(view, caller)` (proven session to its `&'static Card`, `None` for an unproven caller; a proven role without a card is a distinct outcome). `Dispatcher::confined` becomes: unproven caller passes; proven with card `check_action`; proven without card `role_has_no_card`. `mcp::call::list` gains the same lookup (it opens the store only when `ANVIL_SESSION` is set and the identity is proven; otherwise unchanged, so the store is still never created, P-12) and keeps the card's actions in card order. `tools::listed` is unchanged.
- **Digest and record**: `agents/card/<scoped(project, role)>`, fields `project`, `role`, `digest`, `at`; written by `agents.card.accept` (new `wiring/agents_card.rs`, `Module` actions `agents.card.list` and `.accept`), read by `launch_of`. FNV-1a is not collision-proof; it detects an edit of compiled-in data, not an attacker (`ponytail:` comment; sha2 if cards ever come from a file).
- **Frozen-contract additions** (`docs/contract/ST-192.md`, add-only): error ids `role_has_no_card`, `permissions_not_accepted`, `role_forbidden` (refusals; `setup_forbidden`, `triage_forbidden`, `pilot_only`, `project_invalid` reused); actions `agents.card.list` (read) and `agents.card.accept` (`pilot_only`, in `crates/cli/tests/pilot_only/ST-192.txt`); record `agents/card/<key>`; the field `LaunchSpec.mode` and the type `Mode`; the behaviours that `tools/list` of a proven session is its card and that no launch uses mode `default`. No existing frozen Rust type changes.
- **Migration of setup and triage**: their cards hold today's literal lists and tools, so behaviour is unchanged; their existing wiring tests (`agents_setup_tests`, `agents_triage_tests`, `agents_limit_tests` allow-rule assertion, `removal_tests`, `call.rs` catalogue tests) keep their assertions and read the lists from the cards.
- **App**: `agentSettings.ts` (`cardsOf`, `acceptInput`), `Settings.tsx` Agents section: per project a table of cards (role, mode, tools, allow rules, actions, accepted or not) and one Accept. Zone `Gen`.
- **Fixtures**: existing launch tests use ad hoc roles (`coder`...) and no acceptance; a test helper accepts every card for the fixture project, and ad hoc roles move to real ones.

## Plan

One PR, in this order. `T` marked **TF** are tests-first: the story session writes the skeleton and the red tests, a fresh Haiku coder makes them green without touching a test (`docs/decisions/tests-first-coder.md`).

- **T-1 Card skeleton (TF)**: `card.rs` types, the 11 literal cards, `todo!()` bodies for `digest`, `check_action`, `lead`; `refusal.rs` ids. Rules RG-192-1, 8, 12, 13. Files: crates/agents/src/card.rs, crates/agents/src/lib.rs, crates/agents/src/refusal.rs. Reuse: `key::id`, `Refused`.
- **T-2 Card tests (TF)**: table per role, unique roles, digest sensitivity per field (wrong case: drop one allow rule), `check_action` ids and messages, `lead` strings, consistency over the catalogue (action exists, not `pilot_only`). Rules RG-192-1, 7, 8, 12, 13, laws INV-03. Files: crates/agents/src/card.rs tests, crates/cli/src/modules.rs or mcp tests for the catalogue walk. Reuse: the catalogue walk of `call.rs` tests.
- **T-3 Mode in the launch (TF)**: `Mode`, `LaunchSpec.mode`, `launch_args`, `write_files` rules for every launch, `--tools` only for `Some`. Rules RG-192-2, 3, 4, law INV-01. Files: crates/agents/src/launcher.rs, crates/agents/src/adapters/claude_code.rs, crates/cli/src/wiring/agents_session.rs, crates/agents/tests/claude_code.rs. Reuse: `an_empty_tool_list_is_one_non_empty_argument` test, `write_files`.
- **T-4 Launch gate (TF)**: `launch_of` card then digest checks before `reserve`; nothing-left-behind assertions; `launch_message` lead. Rules RG-192-5, 10, 12, laws REF-01, REF-02. Files: crates/cli/src/wiring/agents_session.rs, crates/cli/src/wiring/agents_card.rs (read helper). Reuse: `key::scoped`, `ProjectOf::of_repo`, the undo/PROP-ST38a-3 pattern, the fixture of `agents_session_tests`.
- **T-5 Acceptance actions (TF)**: `agents.card.list`, `agents.card.accept`, record, pilot list file. Rules RG-192-9, 11. Files: crates/cli/src/wiring/agents_card.rs, crates/cli/src/wiring/agents.rs (registration), crates/cli/tests/pilot_only/ST-192.txt. Reuse: `descriptors` and the `pilot` closure of `agents_setup.rs`, `trust_set` for record writing.
- **T-6 Dispatch and `tools/list` (TF)**: `card_of` lookup, `confined` rewrite, `list` filtering. Rules RG-192-6, 7, laws INV-02, REF-03. Files: crates/cli/src/dispatch.rs, crates/cli/src/mcp/call.rs, crates/cli/src/wiring/agents_session.rs, crates/cli/src/wiring/agents.rs, crates/cli/src/modules.rs. Reuse: `proven`/`caller`, `Identity`.
- **T-7 Migration of setup and triage**: remove or forward the old constants and checks; fixtures accept cards. Rule RG-192-14. Files: crates/agents/src/setup.rs, crates/agents/src/triage.rs, crates/cli/src/wiring/agents_{setup,triage,limit}_tests.rs, crates/cli/src/removal_tests.rs. Reuse: existing tests as the oracle.
- **T-8 Interface (Gen)**: cards block and Accept in Settings. Rule RG-192-11. Files: crates/web/ui/src/agentSettings.ts (+ test), crates/web/ui/src/screens/Settings.tsx, crates/web/ui/src/inputs.cases.ts. Reuse: `rolesOf`, `declareInput`, `npm test`.
- **T-9 Contract, law, live test**: `docs/contract/ST-192.md`, `docs/glossary.md` rows (role card, card digest), law tags, `law verify`, the ignored live test. Rules RG-192-15, 16. Files: docs/contract/ST-192.md, docs/glossary.md, laws/agents.law, laws/agents.spec, crates/cli/tests/agents_card_live.rs. Reuse: `agents_setup_live.rs`.

Checks before push: `cargo fmt --check`, `cargo clippy` and `cargo test --all-features` for `anvil-agents` and `anvil`, `npm test` in `crates/web/ui`, `anvil law compile --check` and `anvil law verify`, `make graph` not needed (no `Cargo.toml` change). Mutation suspended (sprint v4.1).

## Open questions

All settled by the pilot in chat (2026-12-13): the recommendations below are decisions, with Q-1 amended: no Bash allow rule, and `Bash(gh:*)` denied to every `auto` card; pull requests are read with `prs_list`. Every test command of this story runs with `--all-features` (tests need `test-actions`).

- **Q-1** Do cards carry built-in allow rules (`Bash(git:*)`, `Bash(gh:*)`, `Bash(cargo:*)`) or only the MCP ones? The spike ran `gh`, `git log` and a write with one allow rule in `auto`, so the classifier handles Bash. Recommendation: MCP rules only in v1; a `Bash(gh:*)` rule would also allow `gh pr merge`, which the orchestrator must never do. Revisit if AC-9 shows prompts.
- **Q-2** Story-writer's output: the draft opens a PR and has no phase. Recommendation: `agents_report` now (its list of remaining points), `agents_chantier_submit` also listed for when it runs in a cycle; story 6 replaces it.
- **Q-3** `setup` and `inbox-triager` have no gesture action and keep their action lists (AC-1), so their question action is their output action (`agents_setup_submit`, `inbox_propose`). Recommendation: accept; their proposal is what the pilot answers.
- **Q-4** A repository that belongs to no project: AC-5 names the project of the repository. Recommendation: use the pseudo-project `unassigned` (as `anvil.project.list` does), accepted from Settings like any other, so no launch becomes impossible.
- **Q-5** The orchestrator and my-agent get no `kg_node_add` (read-only memory; my-agent writes none by ST-71). Recommendation: keep it read-only until an orchestrator is seen to need a write.
- **Q-6** Settings shows cards per project; with no project declared yet (onboarding, story 11) only `unassigned` can be accepted. Recommendation: fine until story 11.
