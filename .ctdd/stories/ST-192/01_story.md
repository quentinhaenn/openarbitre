# ST-192 — Role cards: what each agent role may see and do (full cycle)

Full cycle: touches authorization (session permissions, the MCP gate) and the executor's launch.

## Origin

Component interaction pass (2026-12-12). At the first steering from the app, a story session launched from the Inbox waited for permission on `gh pr list` and on the Anvil MCP tools: every non-confined session starts in `--permission-mode default` with `--setting-sources project` and no allow rule (`crates/agents/src/adapters/claude_code.rs` `launch_args`; `crates/cli/src/wiring/agents_session.rs` `write_files`), so a background session waits for an answer nobody can give. The two confined roles (`setup`, `inbox-triager`) work because they carry their own mode, rules and action list. At the same time a non-confined session sees 113 MCP actions, 63 of them writing.

Spike (2026-12-13): a `claude --bg` session with `--strict-mcp-config --setting-sources project --permission-mode auto` and a single allow rule ran `gh`, `git log`, `wc` and wrote a file with no prompt. MCP calls in `auto` were not tried.

## Pilot decisions (chat, 2026-12-13)

- D-1 The pilot accepts a card's permissions **once per project**.
- D-2 A role with no card is **refused** at launch; no broad default card.
- D-3 Mode `auto` for the roles that write code or documents (cycle roles, story-writer, orchestrator, my-agent); `setup` and `inbox-triager` stay `dontAsk`.

### Devil's advocate decisions (orchestrator, night of 2026-12-13, to confirm)

- D-4 (DA-1) Option (a): every cycle card and `story-writer` gets `agents_gesture_authorize` and `agents_gesture_by-hand`. The pilot authorizes a command (opening a PR); the executor runs it; `Bash(gh:*)` stays denied. A dedicated "open PR" action comes with a later story (state in the database). The Q-1 sentence "Anvil opens pull requests" is wrong today: Anvil reads them (`prs_list`), the executor opens them on the pilot's authorization.
- D-5 (DA-6) Every `auto` card also denies `Bash(anvil:*)`: agents reach Anvil through MCP only (the git pre-push hook runs `anvil diff summarize` inside `git`, not as a Bash tool call). Known ceiling (ST-141): a process that unsets `ANVIL_SESSION` or calls the local server is `LocalCli`; cards confine Anvil's MCP surface, not the machine (Bash, files and network are the classifier's and the sandbox's). Said in the Architecture and as one line next to Accept in Settings. AC-9 gets a negative case.
- D-6 (DA-20) The launcher never puts the session identity in the process env of `claude --bg`: the `claude` daemon keeps the env of the call that started it and gives it to later background sessions that do not override it (seen: a non-Anvil session treated as an inbox-triager). Identity goes only through the settings file `env` and the MCP config `env`.
- D-7 (DA-7) Known limit, no code: the repository's own `.claude/settings.json` (loaded through `--setting-sources project`) adds rules the digest does not cover. Revisit at onboarding (story 11).
- D-8 (DA-5) Project of a launch: orchestrator = its `orchestrates` project; my-agent and setup as RG-192-10; a repository in two projects is refused `project_ambiguous`; a project named `unassigned` is refused by the registry.
- D-9 (DA-4) The orchestrator card drops `agents_session_launch` (it could call it before; only my-agent was refused). Confirm.
  - (orchestrator, overrides the earlier D-9, to confirm) The orchestrator card KEEPS `agents_session_launch`: no loss of capability, and the sessions it launches still pass the card gate (RG-192-10). my-agent stays refused (its card does not list it).
- D-10 (DA-18) Two PRs, each mergeable alone: PR 1 = T-0..T-7 and T-9 (cards, mode, gate, acceptance actions, dispatch, migration, contract, law, DA-20; accept through the pilot route until the screen lands); PR 2 = T-8 (Settings) and the live check T-10.
- D-11 (orchestrator, night of 2026-12-13, to confirm) Conformance: `law.verify` runs the tagged cargo tests (minutes, over the 10 s call bound), so it is exempt from the conformance generic call set (`runs_tests` in `tests/conformance.rs`); `wiring/law_tests.rs` covers it.
- D-12 (orchestrator, night of 2026-12-13, to confirm) No capability loss from the cards: `agents_chantier_review` on the reviewer card; `agents_session_stop`, `agents_session_resume`, `agents_gesture_authorize`, `agents_gesture_by-hand` on the orchestrator card (so `orchestrator_no_merge` stays reachable); `agents_push_list` on every `auto` card.
- D-13 (pilot, 2026-12-13) Review follow-ups F-2 and F-3 decided. F-2: a refused machine launch keeps its refusal message in `launch_refused_message` beside `launch_refused` (add-only; amends RG-192-10 as written), so the pilot sees which project to accept. F-3: the seven cycle cards (planner, specificateur, architecte, devil-advocate, skeleton, codeur, reviewer) get `agents.report` and `agents.chantier.show` back, right after `agents.chantier.submit`; `agents.chantier.list`, `anvil.project.list` and the other `anvil.memory.*` reads stay off the cycle cards.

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

- Spike (2026-12-13, orchestrator, DA-8): in `auto`, MCP calls pass with no prompt, **including actions not in the allow list**. The allow list is therefore not a boundary in `auto`; the server-side gate (RG-192-7) is. AC-9 stays as the live check.
- Spike (2026-12-13, DA-20): the `claude` daemon inherits `ANVIL_SESSION` and the token from the env of the `claude --bg` call that started it. `claude_code.rs` `launch` does `.envs(spec.env)` with exactly those two variables (`agents_session.rs` `LaunchSpec.env`); `resume_args` passes no env and needs none (the saved settings file and MCP config carry the identity).
- Session launch sites: every launch goes through `launch_of`; `launch_next` of the machine keeps only `e.id()` of a refusal.

## Specs

Card table. Tool names are the `anvil` MCP names (`_` for `.`); `mcp__anvil__` is prefixed in rules. `K` = `anvil_kg_search`, `anvil_kg_read`, `anvil_kg_context-for`. `W` = `anvil_kg_node_add`, `anvil_kg_link`. `Q` = `agents_gesture_decide`, `agents_reply`. `G` = `agents_gesture_authorize`, `agents_gesture_by-hand` (D-4: the pilot authorizes a command such as opening a PR, the executor runs it).

| Role | Mode | Built-in tools | Visible MCP actions | Output | Question |
|---|---|---|---|---|---|
| planner, specificateur, architecte | auto | all | `agents_chantier_submit`, Q, G, K, W | `agents_chantier_submit` | `agents_gesture_decide` |
| story-writer | auto | all | `agents_chantier_submit`, `agents_report`, Q, G, K, W | `agents_report` (Q-2) | `agents_gesture_decide` |
| devil-advocate | auto | all | `agents_chantier_submit`, Q, G, K | `agents_chantier_submit` | `agents_gesture_decide` |
| skeleton, codeur, reviewer | auto | all | `agents_chantier_submit`, Q, G, K, W | `agents_chantier_submit` | `agents_gesture_decide` |
| orchestrator | auto | all | `agents_orchestrator_say`, Q, K, `agents_progress_list`, `agents_roadmap_left`, `agents_chantier_list`, `agents_chantier_show`, `agents_session_launch`, `agents_session_list`, `agents_epic_list` | `agents_orchestrator_say` | `agents_gesture_decide` |
| my-agent (card name; session role `orchestrator`) | auto | all | `agents_orchestrator_say`, Q, K, `anvil_memory_project_list` | `agents_orchestrator_say` | `agents_gesture_decide` |
| setup | dontAsk | `Read,Grep,Glob` | `anvil_kg_search`, `anvil_kg_read`, `anvil_project_list`, `agents_setup_submit`, `agents_setup_show` (today's `setup::ALLOWED`) | `agents_setup_submit` | `agents_setup_submit` (Q-3) |
| inbox-triager | dontAsk | none (`--tools=`) | `agents_epic_list`, `agents_progress_list`, `inbox_list`, `inbox_propose` (today's `triage::ALLOWED`) | `inbox_propose` | `inbox_propose` (Q-3) |

Pilot amendments to the table (chat, 2026-12-13), applied after the rows above, in this order:

- `C` = `code_map`, `code_slice`, `code_symbol`, `code_impact`: added to every cycle role (planner, specificateur, architecte, story-writer, devil-advocate, skeleton, codeur, reviewer).
- `law_status`: added to every cycle role; `law_compile` to planner and specificateur; `law_verify` to skeleton, codeur and reviewer.
- `diff_summarize`: added to skeleton and codeur (the pre-push hook runs it from the session, and the card gate applies to the CLI of a proven session).
- D-12: `agents_push_list` on every auto card; `agents_chantier_review` on the reviewer; `agents_session_stop`, `agents_session_resume`, `agents_gesture_authorize`, `agents_gesture_by-hand` on the orchestrator (appended after the rows above, in that order, `agents_push_list` last).
- `prs_list`: added to reviewer, orchestrator and my-agent: pull requests are read through Anvil, never through `gh`.

Allow rules of every card: exactly one `mcp__anvil__<action>` per visible action, in the table's order, nothing else. Deny rules of every `auto` card: exactly `Bash(gh:*)` then `Bash(anvil:*)`, in that order (an agent never calls `gh`: Anvil reads pull requests, the executor opens them on the pilot's authorization, D-4; it reaches Anvil through MCP only, D-5). No card lists a `pilot_only` action.

Rules (each is tested; error ids are refusals, add-only):

- **RG-192-1** One card per role of the table (12 cards: 8 cycle roles, orchestrator, my-agent, setup, inbox-triager). `Card.role` is the card name (`my-agent` for the orchestrator with `orchestrates == "my:agent"`): it feeds the digest, the record key and the messages (DA-15). A card is found by `card_of(role, orchestrates)`: `orchestrator` with `orchestrates == "my:agent"` is the my-agent card, any other `orchestrator` the orchestrator card; a role word not in the table has none. Roles are unique across cards.
- **RG-192-2** Mode. `LaunchSpec` carries `mode: Mode`, an enum with exactly `Auto` and `DontAsk` (no `default` variant; `Default` is `DontAsk`, failing closed). `launch_args` passes `--permission-mode auto` or `--permission-mode dontAsk` from it. No argument vector contains `--permission-mode default`, for any card and any `LaunchSpec`. (AC-2)
- **RG-192-3** Allow rules. For every launch, `write_files` writes `permissions.allow` = the card's rules (RG-192-1 table), never empty, and `permissions.deny` = the card's deny rules (`["Bash(gh:*)", "Bash(anvil:*)"]` for an `auto` card, absent for a `dontAsk` card). Known limit (D-7): the repository's own `.claude/settings.json` adds rules the digest does not cover. `setup` and `inbox-triager` get the same strings, in the same order, as `setup::allow_rules()` and `triage::allow_rules()` give today.
- **RG-192-4** Tools. `LaunchSpec.tools` is `Some("Read,Grep,Glob")` for `setup`, `Some("")` for `inbox-triager`, `None` for every other card; `--restricted --tools=<list>` is passed only for `Some`.
- **RG-192-5** No card. A launch for a role with no card is refused `role_has_no_card`, message `no role card for <role>`, before the session record, the work item record, the lock and the copy: the store and the data directory are unchanged. (AC-3)
- **RG-192-6** Visible actions. `tools/list` of a session proven by its token lists exactly its card's actions that exist and are enabled, in card order. An unproven, absent or pilot caller sees what it sees today (every action but the pilot-only). A proven session with no card sees nothing. (AC-4)
- **RG-192-7** Calls. A call by a proven session to an action outside its card is refused before the handler: `role_forbidden`, message `a session of role <role> may not call <action>` (`<role>` is the card name); for `setup` the id stays `setup_forbidden` (`a setup session may not call <action>`) and for `inbox-triager` `triage_forbidden` (`a triager may not call <action>`). A proven session with no card is refused every action `role_has_no_card`. A session of another role may not call `inbox.propose` (today's rule, now implied: no other card lists it). The pilot and the local CLI are unchanged. Three caller outcomes (DA-14): verified (the card applies); unstarted or no session (unproven, as today); identity mismatch (refused `identity_mismatch` for any action outside the caller's claimed card). Tests send valid input, because module-enabled, `pilot_only` and input checks run before the card check (DA-17). (AC-4)
- **RG-192-8** Digest. `digest(card)` is `key::id("", canonical)`, 16 lowercase hex, `canonical` = lines `role`, `mode`, `tools` (`-` when `None`), `output`, `question`, then one line per allow rule, then one per deny rule prefixed `deny `, then one per action, joined by `\n`. Changing the mode, tools, an action, an allow or deny rule, the output or the question changes it; two different cards have different digests. (AC-5)
- **RG-192-9** Acceptance. `agents.card.accept` (`pilot_only`, mutating, input `project`, a project the registry knows or `unassigned`; else `project_invalid`; the registry refuses a project named `unassigned`, D-8) writes, for each of the 12 cards, the record `agents/card/<key::scoped(project, role)>` with fields `project`, `role`, `digest`, `at` (ms); it overwrites the previous one. Output `{project, accepted: [role...]}`. Not on `tools/list`; a session calling it is refused `pilot_only`. (AC-5, AC-6)
- **RG-192-10** Gate. Every launch (`session start`, orchestrator, setup, triage, story, machine) reads the record of its card for the launch's project: orchestrator = its `orchestrates` project; my-agent and setup = `unassigned` (setup runs before its repository is registered); any other role = `ProjectOf::of_repo`, `unassigned` when none (Q-4), and a repository in two projects is refused `project_ambiguous` (D-8) and is refused `permissions_not_accepted` unless the stored digest equals the card's current one; message `the <role> permissions are not accepted for project <project>: accept them in Settings > Agents`. Refusal leaves nothing behind (as RG-192-5). Order in `launch_of`: role valid, card (RG-192-5), digest, then the existing gate. A refused machine launch keeps its message (`launch_refused_message` on the item, DA-13). A resume or a wake is not gated, but see RG-192-17. (AC-5)
- **RG-192-11** Listing. `agents.card.list` (read, input `project`) returns per card `{role, mode, tools, actions (list), output, question, digest, accepted (bool for the project)}` (the allow rules are derived from `actions` in the interface, DA-19), in table order. Settings > Agents shows them with one Accept per project that calls `agents.card.accept`; Accept is the pilot route, behind presence like every `pilot_only` action. (AC-6)
- **RG-192-12** Instruction. A launch message starts with `Your output action is mcp__anvil__<output>. Your question action is mcp__anvil__<question>.` then a blank line and the existing prompt; when both are the same action: `Your output and question action is mcp__anvil__<action>.` It is built in `launch_message`'s caller from the card, so no prompt builder changes. A launch with an empty prompt sends the lead alone (DA-12). The memory line (`MEMORY_LINE`) is added only when the card lists `anvil_kg_node_add`, replacing `ask.role != triage::ROLE` (DA-11). (AC-7)
- **RG-192-13** Card consistency. For every card: `output` and `question` are among its actions; every action is in the build's catalogue and not `pilot_only`; the allow rules are derived from the actions only. (AC-8 INV-03)
- **RG-192-14** Migration. `setup::ALLOWED`, `setup::TOOLS`, `setup::allow_rules`, `triage::ALLOWED`, `triage::TOOLS`, `triage::allow_rules`, `triage::confined` and the two `check_*` functions are removed or become one-line reads of the cards; every existing setup and triage test passes unchanged in what it asserts (same rules, tools, actions, ids, messages), save for constructing launches with a mode and an accepted card, and save these rewritten on purpose (DA-4): `another_session_may_not_propose_but_keeps_its_other_actions` (a story-writer no longer lists `inbox.list`), `confined_roles_are_setup_and_the_triager_only` (every card now writes rules), and the id a non-triager gets calling `inbox.propose` (`role_forbidden`, was `triage_forbidden`). The orchestrator keeps `agents_session_launch` (D-9, orchestrator override) and gains stop, resume, authorize and by-hand (D-12). The existing launch tests are updated by the story session in T-0, never by the coder. (AC-1)
- **RG-192-15** Law. `laws/agents.law` rules INV-01..03 and REF-01..03 are each tagged by a test (`// CTDD: <id>`), and `anvil law verify` passes. (AC-8)
- **RG-192-16** Live (ignored, run by hand): one `auto` session of a card calls an action of its card with no permission prompt; negative cases: `gh --version` and `anvil kg search x` from Bash are refused. `#[ignore = "starts a real session (ST-192 AC-9)"]`. (AC-9)
- **RG-192-17** Stamp (DA-2). The session record carries `card` = the digest of the card at launch. `confined` and `tools/list` of a proven session compare it with the current card digest; on a mismatch (binary updated, session resumed) every action is refused `permissions_not_accepted` (message: relaunch after accepting in Settings > Agents) and `tools/list` is empty. Test: record digest A, current card B, call refused.
- **RG-192-18** Cycle roles (DA-9). `validate_cycle` and the phase edits refuse a role word without a card, `role_has_no_card`, at declaration.
- **RG-192-19** No identity in the launch env (DA-20, D-6). `ClaudeCode::launch` builds a `Command` whose envs contain neither `ANVIL_SESSION` nor `ANVIL_SESSION_TOKEN`; `LaunchSpec.env` is removed (its only content was those two variables); the settings file and the MCP config keep `env`. Test: the built `Command`'s envs. Resume needs none (`resume_args` passes none).

## Architecture

- **Cards**: `crates/agents/src/card.rs`, pure data and functions: `Mode`, `Card { role, mode, tools: Option<&str>, actions: &[&str], output, question, refusal: &str }`, `CARDS: [Card; 11]`, `card_of(role, orchestrates)`, `allow_rules(&Card)`, `digest(&Card)`, `check_action(&Card, action) -> Result<(), Refused>` (id `card.refusal`: `role_forbidden`, `setup_forbidden` or `triage_forbidden`), `lead(&Card) -> String` (RG-192-12). One source of truth; DRY with `setup.rs` and `triage.rs`, which keep their prompts, reserved names and `check_plain_role`. `refusal.rs` gains the three new ids.
- **Launch**: `launcher.rs` `LaunchSpec.mode: Mode` (Full path). `claude_code.rs` `launch_args` prints it. `agents_session.rs`: `launch_of` resolves the card and the project's accepted digest before `reserve`; `make_copy` takes mode, tools and allow rules from the card (replacing `triage::confined` and `ask.tools`, whose callers `launch_setup` and `launch_triage` stop setting it); `launch_message` receives `card::lead + prompt`.
- **Dispatch and `tools/list`**: `session.rs` of the wiring replaces `is_setup` and `role_of` by one `card_of(view, caller)` (proven session to its `&'static Card`, `None` for an unproven caller; a proven role without a card is a distinct outcome). `Dispatcher::confined` becomes: unproven caller passes; proven with card `check_action`; proven without card `role_has_no_card`. `mcp::call::list` gains the same lookup (it opens the store only when `ANVIL_SESSION` is set and the identity is proven; otherwise unchanged, so the store is still never created, P-12) and keeps the card's actions in card order. `tools::listed` is unchanged.
- **Digest and record**: `agents/card/<scoped(project, role)>`, fields `project`, `role`, `digest`, `at`; written by `agents.card.accept` (new `wiring/agents_card.rs`, `Module` actions `agents.card.list` and `.accept`), read by `launch_of`. FNV-1a is not collision-proof; it detects an edit of compiled-in data, not an attacker (`ponytail:` comment; sha2 if cards ever come from a file).
- **Frozen-contract additions** (`docs/contract/ST-192.md`, add-only): error ids `role_has_no_card`, `permissions_not_accepted`, `role_forbidden` (refusals; `setup_forbidden`, `triage_forbidden`, `pilot_only`, `project_invalid` reused); actions `agents.card.list` (read) and `agents.card.accept` (`pilot_only`, in `crates/cli/tests/pilot_only/ST-192.txt`); record `agents/card/<key>`; the field `LaunchSpec.mode` and the type `Mode`; the behaviours that `tools/list` of a proven session is its card and that no launch uses mode `default`. No existing frozen Rust type changes.
- **Migration of setup and triage**: their cards hold today's literal lists and tools, so behaviour is unchanged; their existing wiring tests (`agents_setup_tests`, `agents_triage_tests`, `agents_limit_tests` allow-rule assertion, `removal_tests`, `call.rs` catalogue tests) keep their assertions and read the lists from the cards.
- **App**: `agentSettings.ts` (`cardsOf`, `acceptInput`), `Settings.tsx` Agents section: per project a table of cards (role, mode, tools, allow rules, actions, accepted or not) and one Accept. Zone `Gen`.
- **Ceiling** (`ponytail:` in `card.rs`, one line in Settings beside Accept): cards confine Anvil actions through `anvil mcp` and a proven CLI; Bash, files and network are the classifier's and the sandbox's (ST-141: a process that unsets `ANVIL_SESSION` or calls the local server is `LocalCli`). `Bash(anvil:*)` is denied to close the plain path. Closing ST-141 stays its own story. Digest tests (DA-16): wrong cases are an action dropped, a mode flipped, `tools` `None` vs `Some("")`, a changed derivation prefix.
- **Fixtures** (T-0): existing launch tests use ad hoc roles (`coder`...) and no acceptance; a test helper `accept_cards(store, project)` (plus `unassigned`) accepts every card for the fixture project, and ad hoc roles (`developer`, `coder`, `x`...) move to card roles, in `crates/cli/tests/{agents_session,agents_chantier,agents_wake,agents_orchestrator,agents_setup,agents_triage,serve_agent,project,item_project}.rs` and `crates/cli/src/wiring/agents_{chantier,orchestrator,wake,story,limit_events}_tests.rs`. The story session does it (T-0), so the red tests of later tasks fail only for the new rules.

## Plan

Two PRs, each mergeable alone (D-10). `TF` = tests-first: the story session writes the skeleton and the red tests, a fresh Haiku coder makes them green without touching a test (`docs/decisions/tests-first-coder.md`). `SS` = story session task, never the coder. Symbols the skeleton creates (the only `missing` diagnostics of `law compile`): `RoleCard`, `CardAction`, `listed_for`, `card_allows`, `has_card`, `card_accepted`, `LaunchGate{role,project}`, `card_refusal`, `role_has_no_card`, `permissions_not_accepted`.

**PR 1: cards, mode, gate, acceptance actions, dispatch, migration, law (T-0 to T-7, T-9).**

- **T-0 Fixtures (SS)**: `accept_cards` helper, every launching fixture calls it, ad hoc roles moved to card roles, existing launch tests updated (files in Architecture, Fixtures). Reuse pointer: `crates/cli/tests/agents_session.rs`.
- **T-1 Card skeleton (TF, SS)**: `card.rs` (`RoleCard`, `Mode`, 11 literal cards, `todo!()` for `digest`, `check_action`, `lead`), `refusal.rs` ids. RG-192-1, 8, 12, 13.
- **T-2 Card tests (TF, SS)**: per role table, unique card names, digest wrong cases (DA-16), `check_action` ids and messages, `lead` strings incl. empty prompt, consistency over the catalogue. RG-192-1, 7, 8, 12, 13, laws INV-03.
- **T-3 Mode in the launch (TF, coder)**: `Mode`, `LaunchSpec.mode`, `launch_args`, `write_files` allow and deny rules, `--tools` only for `Some`. RG-192-2, 3, 4, law INV-01.
- **T-3b No identity in the launch env (TF, coder)**: remove `LaunchSpec.env` and `.envs(...)` in `claude_code.rs` `launch`; settings and MCP config keep `env`. RG-192-19. Files: crates/agents/src/{launcher.rs,adapters/claude_code.rs}, crates/agents/tests/claude_code.rs.
- **T-4 Launch gate (TF, coder)**: `launch_of` card then project then digest checks before `reserve`; nothing left behind; `launch_message` lead; memory line from the card; project resolution and `project_ambiguous`; machine keeps the message; `validate_cycle` refuses cardless roles. RG-192-5, 10, 12, 18, laws REF-01, REF-02.
- **T-5 Acceptance actions (TF, coder)**: `agents.card.list`, `agents.card.accept`, record, pilot list file, registry refuses `unassigned`. RG-192-9, 11.
- **T-6 Dispatch, `tools/list`, stamp (TF, coder)**: `card_of(view, caller)`, `confined` rewrite, `list` filter, session record `card` stamp. RG-192-6, 7, 17, laws INV-02, REF-03.
- **T-7 Migration of setup and triage (coder)**: forward or remove the old constants and checks; the rewritten tests of RG-192-14 are done in T-2/T-6 by the story session. RG-192-14.
- **T-9 Contract and law (SS)**: `docs/contract/ST-192.md`, `docs/glossary.md` rows, law tags, `law compile` and `law verify`.

**PR 2: interface and live check (after PR 1 merges).**

- **T-8 Interface (Gen, coder)**: cards block and Accept per project in Settings, the ceiling sentence beside Accept, card actions of a disabled module marked, declared roles without a card listed. RG-192-11.
- **T-10 Live test (SS)**: `crates/cli/tests/agents_card_live.rs` ignored, positive and negative cases. RG-192-16. Reuse: `agents_setup_live.rs`.

Checks before push: `cargo fmt --check`, `cargo clippy` and `cargo test --all-features` for `anvil-agents` and `anvil`, `npm test` in `crates/web/ui` (PR 2), `anvil law compile --check` and `anvil law verify`, `make graph` not needed (no `Cargo.toml` change). Mutation suspended (sprint v4.1). The `diff_summarize` action is on skeleton and codeur only: other roles that push report the hook's failure in the PR body (AGENTS.md).

## Open questions

All settled by the pilot in chat (2026-12-13): the recommendations below are decisions, with Q-1 amended: no Bash allow rule, and `Bash(gh:*)` denied to every `auto` card; pull requests are read with `prs_list`. Every test command of this story runs with `--all-features` (tests need `test-actions`).

- **Q-1** Do cards carry built-in allow rules (`Bash(git:*)`, `Bash(gh:*)`, `Bash(cargo:*)`) or only the MCP ones? The spike ran `gh`, `git log` and a write with one allow rule in `auto`, so the classifier handles Bash. Settled: MCP rules only; `Bash(gh:*)` and `Bash(anvil:*)` denied (D-4, D-5). Revisit if AC-9 shows prompts.
- **Q-2** Story-writer's output: the draft opens a PR and has no phase. Recommendation: `agents_report` now (its list of remaining points), `agents_chantier_submit` also listed for when it runs in a cycle; story 6 replaces it.
- **Q-3** `setup` and `inbox-triager` have no gesture action and keep their action lists (AC-1), so their question action is their output action (`agents_setup_submit`, `inbox_propose`). Recommendation: accept; their proposal is what the pilot answers.
- **Q-4** A repository that belongs to no project: AC-5 names the project of the repository. Recommendation: use the pseudo-project `unassigned` (as `anvil.project.list` does), accepted from Settings like any other, so no launch becomes impossible.
- **Q-5** The orchestrator and my-agent get no `kg_node_add` (read-only memory; my-agent writes none by ST-71). Recommendation: keep it read-only until an orchestrator is seen to need a write.
- **Q-6** Settings shows cards per project; with no project declared yet (onboarding, story 11) only `unassigned` can be accepted. Recommendation: fine until story 11.
