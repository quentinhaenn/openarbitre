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
