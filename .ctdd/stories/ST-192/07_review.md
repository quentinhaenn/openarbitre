# ST-192 PR 1 — Phase 8 review (Full zone)

Reviewed: `git diff main...556ef6c3` (53 files). Read-only on code. Reviewer lens + ponytail-review lens.

## Verdict: approve with follow-ups

No blocking finding. The boundary holds on every path traced: dispatch, `tools/list`, launch gate, acceptance.
F-1 is the one to fix in this PR if the session has room (a few lines). The rest can be follow-ups.

## Security boundary (checked, holds)

- `Dispatcher::confined` (`crates/cli/src/dispatch.rs:172-205`): unproven caller, no session, or pilot → unchanged. Proven: stale stamp → `permissions_not_accepted`, no card → `role_has_no_card`, else `check_action`. Wrong token: `identity_mismatch` for any action outside the claimed card. Only `agents.*` actions on that card reach the handler, which checks the claim itself. That is narrower than `main` (every `agents.*` passed).
- `tools/list` (`crates/cli/src/mcp/call.rs:65-108`): same `who` lookup. Stale, card-less or mismatched-without-card sessions get an empty list. A card filters the enabled `listed` set, in card order. The store is opened only when it already exists (P-12 kept).
- No inner dispatch escapes the card: the only inner caller is `anvil_forecast.rs:213`, and no card lists it.
- `agents.card.accept`: `pilot_only`, so it is refused to sessions and the CLI and absent from `tools/list` (tests `agents_card.rs:330`).
- Launch env: `claude_code.rs:380-382` removes both identity variables. Test `agents_session.rs:1064` launches from a process that holds a parent identity.

## Launch gate (checked, holds)

`launch_of` (`agents_session.rs:899-976`) runs in this order: name, role, `launch_card` (card → project → digest), then the existing gates and `reserve`. A refusal writes nothing: tests compare `writes()` and `nothing_left()` (`agents_session.rs:1124,1147`). Project resolution: orchestrator → `orchestrates`; my-agent and setup → `unassigned`; other roles → the repository's owner, `unassigned` when it has none, `project_ambiguous` when it has two or more. Each branch has its own test (`agents_orchestrator_tests.rs:1327,1345`, `agents_setup_tests.rs:1060`, `agents_scope_tests.rs:607`, `project.rs:400-436`).
`agents.card.accept/list`, `validate_cycle` (`chantier.rs:144`) and `set_project_named` refusing `unassigned` (`memory/src/ops.rs:79-86`) are correct and tested.

## Findings

F-1 [follow-up, fix in this PR if possible] `resume` still passes `ANVIL_SESSION` to the `claude` process (`claude_code.rs:409-411`), and so does `command()` (`:339`, the `claude agents` listing). The orchestrator card lists `agents.session.resume`, so a resume runs inside the orchestrator's `anvil mcp` process, whose env holds `ANVIL_SESSION`. If that call starts the daemon, D-6 comes back: unrelated sessions inherit the orchestrator's id. The token is already removed by `scrub` (its name contains `TOKEN`), so the worst case is `identity_mismatch` noise, not escalation. Fix: remove `ANVIL_SESSION` inside `scrub_from` (`:65`), which covers every caller, and drop the two `env_remove` calls in `launch`. Add one assertion to `scrub_from_marks_the_removals_on_the_command` (`agents/tests/claude_code.rs:104`). The sheet's sentence "resume needs none" is about the args passed, not the env inherited.

F-2 [follow-up] DA-13 departure. RG-192-10 asks for `launch_refused_message` on the item. The code keeps only the id (`agents_chantier.rs:1426`), and the test name makes that the rule (`agents_chantier_tests.rs:1468`). Acceptable for PR 1: PR 2's interface can map `permissions_not_accepted` to "accept in Settings > Agents". But the refusal does not name the project. Record the departure in the sheet (amend RG-192-10), or add the field in PR 2.

F-3 [follow-up] Capability losses beyond D-12, not listed in the sheet:
- `agents.report` is gone from every cycle card but story-writer.
- `anvil.project.list` is on the setup card only. `project.rs:223-225` had to recast bound sessions as `setup` to keep testing it.
- Cycle roles lose `agents.chantier.show/list` and every `anvil.memory.*` read but kg.

Confirm with the pilot, or list them in D-12 as intended.

F-4 [follow-up] Memory line (RG-192-12). It is now sent only to cards with `anvil.kg.node.add`, so orchestrator, my-agent and devil-advocate lose it. That matches the spec, since the line tells them to write. But nothing tells these three that the read-only kg tools exist. Optional: a read-only variant of the line.

F-5 [follow-up] Sessions started before this PR have no `card` field, so they are `Stale` and refused everything until relaunched (`agents_session.rs:550-575`). This follows the "nothing to save before users" rule. Say it in the PR body.

## Tests (wrong-case reasoning, no code edited)

- Inverting `card_allows` in `check_action` fails `agents_card.rs:155`: `role_forbidden` is expected, and `anvil_kg_search` is expected to pass.
- Inverting the stamp comparison in `who` fails `agents_card.rs:234` in both directions (good stamp passes, forged one refused).
- Dropping `env_remove("ANVIL_SESSION")` fails `agents_session.rs:1085`.
- Moving `launch_card` after `reserve` fails the `writes()` equality at `agents_session.rs:1136,1166`.

Hollow:

F-6 [follow-up] `triage.rs:128` `every_role_with_a_card_has_a_permission_rule` only asserts `!is_empty()`. That is true by construction, and `every_card_action_exists_and_is_not_pilot_only` (`call.rs`) already asserts exact equality. Delete it.

F-7 [follow-up] `listed_for` (`card.rs:347`) is `card_allows` under another name. No production code calls it, so its test (`agents/tests/card.rs:423-438`) and the law's INV-02 prove a tautology. The real proof of INV-02 is `agents_card.rs:79`. Point the law's INV-02 at that test and delete `listed_for`, or have `mcp::call::list` call it.

## Over-engineering (ponytail)

F-8 [follow-up] `CardGate` (`card.rs:56-77`) looks up `card_of` again after `launch_card` already did (`agents_session.rs:985,1015`). `launch_card` can call `card_accepted` directly. Keep the struct only if the law needs the symbol.

F-9 [follow-up] `who` (`agents_session.rs:550`) duplicates the identify-and-mismatch logic of `caller_with` (`:500-515`), message string included. Build it on `caller_with`, or share one mismatch helper.

F-10 [follow-up] The mode word is mapped in three places: `claude_code.rs:111`, `card.rs:319` and `agents_card.rs:106`. Add `Mode::as_str`. The `mcp__anvil__` tool-name format also appears twice (`card.rs:305`, `:374`).

F-11 [follow-up] The comment at `card.rs:253` ("the sheet says 11") belongs in the sheet: fix Architecture to `[Card; 12]` and drop the comment.

Leftovers checked: the old setup/triage constants and checks are gone. `setup::refused` and `triage::forbidden` are still used by `check_plain_role`. No dead rule table remains; the triager and setup lists live only in `CARDS`.

## Applied by the story session (night of 2026-12-13)

- F-1 fixed: `inherited_to_remove` drops `ANVIL_SESSION` for every call of the tool (launch, resume, listing); test `every_call_of_the_tool_drops_the_session_identity`. The launch-only removal is gone (one place).
- F-6 fixed: the hollow `every_role_with_a_card_has_a_permission_rule` deleted.
- Stale "the sheet says 11" comment removed.
- Wrong cases tried: card gate in `confined` → `Ok(())`: 5 tests fail; a stale card let through: `a_launch_stamps_the_card_digest_and_a_session_with_another_digest_is_refused` fails. F-1 clause not mutated: the new test asserts the exact removed list, so dropping the clause leaves only the token and fails it.
- To the pilot: F-2 (refusal message on machine launches), F-3 (actions lost beyond D-12). Follow-ups: F-4, F-5 (PR body), F-7, over-engineering list.

## PR 2a — Settings > Agents (T-8), review by the story session

- Coder diff: `cards.ts`, `Settings.tsx` (`RoleCards`), `inputs.cases.ts` and its golden; no test file touched.
- One card block per project plus "Without a project (my agent, setup)"; Accept through `s.setting` (pilot route, presence handled there), shown only while some card is not accepted; ceiling sentence beside it; actions of a disabled module marked.
- Wrong cases tried: `allAccepted` true on no card → 1 test fails; unassigned row label changed → 1 test fails.
- Not tried in a browser. T-10 (live test) goes in its own PR: this one unblocks launches first.
